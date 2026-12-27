mod app;
pub mod shape;
use std::f64::consts::PI;

pub use app::SilineApp;
use egui::{Pos2, pos2};
use rustfft::num_complex::{Complex, c64};

use vector2d::Vector2D;

pub type Point = Vector2D<f64>;

pub fn differentiation(f: fn(f64) -> f64, at: f64) -> f64 {
    let h = f64::EPSILON.cbrt() * at.abs().max(1.0);
    (f(at + h) - f(at - h)) / (2.0 * h)
}

pub fn to_pos2(p: Point) -> Pos2 {
    pos2(p.x as f32, p.y as f32)
}
