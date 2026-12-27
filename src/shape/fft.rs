use std::f64::consts::PI;

use egui::Pos2;
use rustfft::{
    FftPlanner,
    num_complex::{Complex, c64},
};
use vector2d::Vector2D;

use crate::{N_SAMPLE, NUM_POINTS, shape::Shape};

pub fn compute_km(m: isize, n: isize) -> isize {
    if m <= n / 2 { m } else { m - n }
}

/// x: Vec<(k_m, x_m)>
fn reconstruction_points(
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
fn compressed_fft(x: &mut Vec<(isize, Complex<f64>)>, m: usize, k: usize) {
    const EPSILON: f64 = 1e-10;

    let largest = x.iter().map(|(_, c)| c.norm()).fold(0.0, f64::max);

    x.retain(|(k_m, c)| k_m.unsigned_abs() <= k && c.norm() > largest * EPSILON);
    x.sort_by(|(_, a), (_, b)| b.norm().total_cmp(&a.norm()));
    x.truncate(m); // keep the M largest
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
    fn fft(&self) -> Result<Vec<(isize, Complex<f64>)>, String> {
        if self.curves.is_empty() {
            return Err("This shape is empty".to_string());
        }

        let samples = if self.is_closed() {
            self.sample(N_SAMPLE)
        } else {
            let mut fwd = self.sample(N_SAMPLE / 2);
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
    pub fn compute_reconstructed_shape(
        &self,
        compression_params: Option<(usize, usize)>,
    ) -> Result<Vec<Pos2>, String> {
        let mut frequency_shape = self.fft()?;
        if let Some((m, k)) = compression_params {
            compressed_fft(&mut frequency_shape, m, k);
        }

        let recontructed = reconstruction_points(&frequency_shape, NUM_POINTS, self.is_closed())
            .iter()
            .map(|Complex { re, im }| egui::pos2(*re as f32, *im as f32))
            .collect();

        Ok(recontructed)
    }
}
