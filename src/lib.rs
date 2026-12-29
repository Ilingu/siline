mod app;
pub mod shape;

pub use app::SilineApp;
use egui::{Pos2, Vec2, pos2};

use vector2d::Vector2D;

pub type Point = Vector2D<f64>;

const N_SAMPLE: usize = 4096;
const NUM_POINTS: usize = 2000;

pub fn differentiation(f: fn(f64) -> f64, at: f64) -> f64 {
    let h = f64::EPSILON.cbrt() * at.abs().max(1.0);
    (f(at + h) - f(at - h)) / (2.0 * h)
}

pub fn to_pos2(p: Point) -> Pos2 {
    pos2(p.x as f32, p.y as f32)
}

pub fn curve_centroid(points: &[Pos2]) -> Option<Pos2> {
    let mut sum = Vec2::ZERO;
    let mut total = 0.0;

    for p in points.windows(2) {
        let li = p[0].distance(p[1]);
        let mi = (p[0] + p[1].to_vec2()) / 2.0;

        sum += li * mi.to_vec2();
        total += li;
    }

    match total == 0.0 {
        true => points.first().cloned(),
        false => Some((sum / total).to_pos2()),
    }
}
