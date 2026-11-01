mod app;
pub mod curves;
use std::f64::consts::PI;

pub use app::SilineApp;
use egui::{Pos2, pos2};
use nalgebra::Vector2;
use rustfft::num_complex::{Complex, c64};

fn compute_km(m: isize, n: isize) -> isize {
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

pub fn differentiation(f: fn(f64) -> f64, at: f64) -> f64 {
    let h = f64::EPSILON.cbrt() * at.abs().max(1.0);
    (f(at + h) - f(at - h)) / (2.0 * h)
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

/* HELPERS */

pub fn to_vector2(p: Pos2) -> Vector2<f64> {
    Vector2::new(p.x as f64, p.y as f64)
}
pub fn to_pos2(p: Vector2<f64>) -> Pos2 {
    pos2(p.x as f32, p.y as f32)
}
