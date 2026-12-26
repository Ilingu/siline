use egui::{Pos2, emath::RectTransform};
use vector2d::Vector2D;

use crate::{Point, curves::FormEntity};

#[derive(Clone, Debug)]
/// A Rust implementation of Bézier Spline
pub struct PaintedCurve {
    pub points: Vec<Point>,
}

impl FormEntity for PaintedCurve {
    fn get_mut_points(&mut self) -> Vec<&mut Point> {
        if self.is_empty() {
            return vec![];
        }

        let mut mut_points = self.points.iter_mut();
        vec![mut_points.next().unwrap(), mut_points.last().unwrap()]
    }
    fn get_points(&self) -> Vec<&Point> {
        if self.is_empty() {
            return vec![];
        }
        vec![self.points.first().unwrap(), self.points.last().unwrap()]
    }

    fn add_ctrl_point(&mut self, _idx: usize) {}
    fn remove_ctrl_point(&mut self, _idx: usize) {
        self.points.clear();
    }

    fn curve_at(&self, u: f64) -> Option<Point> {
        let n = self.len();
        if self.is_empty() {
            return None;
        }

        let u = u.max(0.0);
        let i = u.floor() as usize;
        if i >= n {
            return None;
        }

        let t = 1.0 - (u - i as f64);

        let p1 = self.points.get(i);
        let p2 = self.points.get(i + 1);

        match (p1, p2) {
            (Some(p1), Some(p2)) => Some(p1 * t + p2 * (1.0 - t)),
            _ => None,
        }
    }

    fn len(&self) -> usize {
        self.points.len()
    }
    fn is_empty(&self) -> bool {
        self.len() <= 1
    }
}

impl PaintedCurve {
    pub fn new(points: &[Point]) -> Self {
        Self {
            points: points.to_vec(),
        }
    }

    /// only if C0!
    pub fn from_app(lines: Vec<Vec<Pos2>>, screen_transform: RectTransform, offset: Point) -> Self {
        // let Pos2 { x, y } = screen_transform.transform_pos(p);
        // compute real offset: transform_pos(lines[0][0])-offset
        // then each point += real offset

        let points = lines
            .into_iter()
            .flatten()
            .map(|p| {
                let Pos2 { x, y } = screen_transform.transform_pos(p);
                Vector2D::new(x as f64, y as f64) + offset
            })
            .collect();

        Self { points }
    }
}
