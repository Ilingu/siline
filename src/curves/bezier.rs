use egui::Pos2;
use nalgebra::{Matrix1x4, Matrix2x4, Vector2, matrix};

use crate::to_vector2;

const CHARACTERISTIC_MATRIX: nalgebra::Matrix4<f64> = matrix![
    1.0, 0.0, 0.0, 0.0;
    -3.0, 3.0, 0.0, 0.0;
    3.0, -6.0, 3.0, 0.0;
    -1.0, 3.0, -3.0, 1.0;
];

#[derive(Clone, Copy, Debug)]
/// A rust implementation of Cubic Bézier Curves
pub struct CubicBezier {
    /// P1
    pub startpoint: Vector2<f64>,
    /// [P2, P3]
    pub control_points: [Vector2<f64>; 2],
    /// P4
    pub endpoint: Vector2<f64>,
}

impl CubicBezier {
    pub fn new(points: [Pos2; 4]) -> Self {
        let [s, c1, c2, e] = points.map(to_vector2);
        Self {
            startpoint: s,
            control_points: [c1, c2],
            endpoint: e,
        }
    }

    /// compute the point of the bezier curve at 0<=t<=1
    pub fn curve_at(&self, t: f64) -> Vector2<f64> {
        let t = t.clamp(0.0, 1.0);
        let tm: Matrix1x4<f64> = matrix![1.0, t, t.powi(2), t.powi(3);];
        let pm: Matrix2x4<f64> = Matrix2x4::from_columns(&[
            self.startpoint,
            self.control_points[0],
            self.control_points[1],
            self.endpoint,
        ]);

        let bernstein: Matrix1x4<f64> = tm * CHARACTERISTIC_MATRIX;
        pm * bernstein.transpose()
    }
}
