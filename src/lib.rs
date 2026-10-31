mod app;
pub mod curves;
use std::f64::consts::PI;

pub use app::SilineApp;
use rustfft::num_complex::{Complex, c64};

pub fn reconstruction_points(
    x: Vec<Complex<f64>>,
    s: usize,
    num_points: usize,
) -> Vec<Complex<f64>> {
    let n = x.len();

    let mut points = Vec::with_capacity(num_points);
    for p in 0..num_points {
        let u_p = (p * s) as f64 / (num_points as f64);

        let z = x.iter().enumerate().fold(c64(0.0, 0.0), |acc, (m, x_m)| {
            let km = if m <= n / 2 { m } else { m - n };
            let exponent = 2.0 * PI * (km as f64) * u_p / (s as f64);
            acc + x_m.scale(1.0 / (n as f64)) * c64(exponent.cos(), exponent.sin())
        });
        points.push(z);
    }
    points
}

pub fn differentiation(f: fn(f64) -> f64, at: f64) -> f64 {
    let h = f64::EPSILON.cbrt() * at.abs().max(1.0);
    (f(at + h) - f(at - h)) / (2.0 * h)
}

pub fn compressed_fft(x: Vec<Complex<f64>>, m: usize, k: usize) -> Vec<Complex<f64>> {
    /*
    Largest |c_k|: sort by modulus and keep the M largest.
    keep lowest frequencies |k| ≤ K
    delete the very very near-zero residue (1e-10)
    */
    todo!()
}
