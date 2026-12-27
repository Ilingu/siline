use std::f64::consts::PI;

use rustfft::{
    FftPlanner,
    num_complex::{Complex, c64},
};
use vector2d::Vector2D;

use crate::shape::{N_SAMPLE, Shape};

pub fn compute_km(m: isize, n: isize) -> isize {
    if m <= n / 2 { m } else { m - n }
}

/// x: Vec<(k_m, x_m)>
pub fn reconstruction_points(
    x: Vec<(isize, Complex<f64>)>,
    s: usize,
    num_points: usize,
) -> Vec<Complex<f64>> {
    let n = x.len();

    let mut points = Vec::with_capacity(num_points);
    for p in 0..num_points {
        let u_p = (p * s) as f64 / (num_points as f64);

        let z = x.iter().fold(c64(0.0, 0.0), |acc, (k_m, x_m)| {
            let circle = Complex::cis(2.0 * PI * (*k_m as f64) * u_p / (s as f64));
            acc + x_m.scale(1.0 / (n as f64)) * circle
        });
        points.push(z);
    }
    points
}

/*
Largest |c_k|: sort by modulus and keep the M largest.
keep lowest frequencies |k| ≤ K
delete the very very near-zero residue (1e-10)
*/
pub fn compressed_fft(x: &mut Vec<(isize, Complex<f64>)>, m: usize, k: usize) {
    let n = x.len();

    *x = x
        .iter()
        .filter(|(k_m, _)| k_m.unsigned_abs() <= k)
        .cloned()
        .collect::<Vec<_>>();

    x.sort_by(|(_, a), (_, b)| {
        (b.scale(n as f64))
            .norm()
            .total_cmp(&(a.scale(n as f64)).norm())
    });

    if m > x.len() {
        return;
    }
    *x = x[0..m].to_vec(); // keep the M largest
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

        samples.resize(n_sample, 0.0.into());
        samples
    }

    /// takes the fourier transform of the shape
    pub fn fft(&self) -> Result<Vec<(isize, Complex<f64>)>, String> {
        if !self.is_valid() {
            return Err("This shape is not closed".to_string());
        }

        let samples = self.sample(N_SAMPLE);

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
                (k_m, xm)
            })
            .collect::<Vec<_>>();

        Ok(result)
    }
}
