mod app;
pub mod shape;

pub use app::SilineApp;
use egui::{Pos2, pos2};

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

#[cfg(not(target_arch = "wasm32"))]
pub fn spawn(f: impl std::future::Future<Output = ()> + Send + 'static) {
    std::thread::spawn(move || pollster::block_on(f));
}

#[cfg(target_arch = "wasm32")]
pub fn spawn(f: impl std::future::Future<Output = ()> + 'static) {
    wasm_bindgen_futures::spawn_local(f);
}
