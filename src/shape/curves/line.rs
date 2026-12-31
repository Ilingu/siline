use crate::{
    Point,
    shape::{ShapeEntity, TAG_LINE},
};

#[derive(Clone, Debug)]
/// A Rust implementation of Bézier Spline
pub struct Line {
    pub points: [Point; 2],
}

impl ShapeEntity for Line {
    fn get_mut_points(&mut self) -> Vec<&mut Point> {
        if self.is_empty() {
            return vec![];
        }
        self.points.iter_mut().collect()
    }
    fn get_points(&self) -> Vec<&Point> {
        if self.is_empty() {
            return vec![];
        }
        self.points.iter().collect()
    }

    fn add_ctrl_point(&mut self, _idx: usize) {}
    fn remove_ctrl_point(&mut self, _idx: usize) {}

    fn curve_at(&self, u: f64) -> Option<Point> {
        let [p1, p2] = self.points;

        let u = u.max(0.0);
        let t = 1.0 - (u / 2.0);

        Some(p1 * t + p2 * (1.0 - t))
    }

    fn point_len(&self) -> usize {
        2
    }
    fn lenght(&self) -> usize {
        self.point_len()
    }
    fn is_empty(&self) -> bool {
        false
    }

    fn file_tag(&self) -> u32 {
        TAG_LINE
    }
    fn file_points(&self) -> &[Point] {
        &self.points
    }
}

impl Line {
    pub fn new(ps: Point, pe: Point) -> Self {
        Self { points: [ps, pe] }
    }
}
