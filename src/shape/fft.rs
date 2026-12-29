use std::f64::consts::PI;

use egui::Pos2;
use rustfft::{
    FftPlanner,
    num_complex::{Complex, c64},
};
use vector2d::Vector2D;

use crate::{NUM_POINTS, shape::Shape};

pub fn compute_km(m: isize, n: isize) -> isize {
    if m <= n / 2 { m } else { m - n }
}

/// x: Vec<(k_m, x_m)>
fn reconstruct_points(
    x: &[(isize, Complex<f64>)],
    num_points: usize,
    closed: bool,
) -> Vec<Complex<f64>> {
    let span = if closed { 1.0 } else { 0.5 };

    (0..num_points)
        .map(|p| {
            let t = span * p as f64 / num_points as f64;
            x.iter().fold(c64(0.0, 0.0), |acc, (k_m, x_m)| {
                acc + *x_m * Complex::cis(2.0 * PI * (*k_m as f64) * t)
            })
        })
        .collect()
}

/*
Largest |x_k|: sort by modulus and keep the M largest.
keep lowest frequencies |k| ≤ K
delete the very very near-zero residue (1e-10)
*/
/// compress in place and returns (largest_freq, largest_mod)
#[allow(non_snake_case)]
fn compressed_fft(x: &mut Vec<(isize, Complex<f64>)>, M: usize, K: usize) -> (usize, f64) {
    const EPSILON: f64 = 1e-10;

    let largest_freq = x
        .iter()
        .map(|(k_m, _)| k_m.unsigned_abs())
        .fold(0, usize::max);
    let largest_amp = x.iter().map(|(_, c)| c.norm()).fold(0.0, f64::max);

    x.retain(|(k_m, c)| k_m.unsigned_abs() <= K && c.norm() > largest_amp * EPSILON);
    x.sort_by(|(_, a), (_, b)| b.norm().total_cmp(&a.norm()));
    x.truncate(M); // keep the M largest

    (largest_freq, largest_amp)
}

pub struct ReconstructedShape {
    pub reconstructed_points: Vec<Pos2>,
    /// Vec<(k_m, x_m)>
    pub harmonics: Vec<(isize, Complex<f64>)>,
    /// (largest_freq, largest_amp)
    pub largest: (usize, f64),
}

impl Shape {
    fn sample(&self, n_sample: usize) -> Vec<Complex<f64>> {
        let num_sample_per_entity = n_sample / self.curves.len();

        let mut samples = Vec::with_capacity(n_sample);
        for f in &self.curves {
            for n in 0..num_sample_per_entity {
                let u = (n as f64) * (f.point_len() as f64) / (num_sample_per_entity as f64);
                if let Some(Vector2D { x, y }) = f.curve_at(u) {
                    samples.push(c64(x, y));
                }
            }
        }

        samples
    }

    /// takes the fourier transform of the shape
    fn fft(&self, n_sample: usize) -> Result<Vec<(isize, Complex<f64>)>, String> {
        if self.curves.is_empty() {
            return Err("This shape is empty".to_string());
        }

        let samples = if self.is_closed() {
            self.sample(n_sample)
        } else {
            let mut fwd = self.sample(n_sample / 2);
            let bwd: Vec<_> = fwd.iter().rev().copied().collect();
            fwd.extend(bwd);
            fwd
        };

        let mut planner = FftPlanner::<f64>::new();
        let fft = planner.plan_fft_forward(samples.len());

        let mut buffer = samples;
        fft.process(&mut buffer);

        let n = buffer.len();
        let result = buffer
            .into_iter()
            .enumerate()
            .map(|(m, xm)| {
                let k_m = compute_km(m as isize, n as isize);
                (k_m, xm.scale(1.0 / n as f64))
            })
            .collect::<Vec<_>>();

        Ok(result)
    }

    /// compression_params: (m,k)
    ///
    /// returns (Vec<Point of reconstructed shape>, Option<(largest_freq, largest_mod)>), the option is Some when compression
    /// is enabled
    #[allow(clippy::type_complexity)]
    pub fn compute_reconstructed_shape(
        &self,
        n_sample: usize,
        to_screen: egui::emath::RectTransform,
        compression_params: Option<(usize, usize)>,
    ) -> Result<ReconstructedShape, String> {
        let mut frequency_shape = self.fft(n_sample)?;
        let largest = match compression_params {
            Some((m, k)) => compressed_fft(&mut frequency_shape, m, k),
            None => compressed_fft(&mut frequency_shape, n_sample, usize::MAX),
        };

        let reconstructed_points =
            reconstruct_points(&frequency_shape, NUM_POINTS, self.is_closed())
                .iter()
                .map(|Complex { re, im }| egui::pos2(*re as f32, *im as f32))
                .map(|p| to_screen.transform_pos(p))
                .collect();

        Ok(ReconstructedShape {
            reconstructed_points,
            harmonics: frequency_shape,
            largest,
        })
    }
}
