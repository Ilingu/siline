use crate::{
    Point,
    shape::{ShapeEntity, TAG_SPLINE},
};

#[derive(Clone, Debug)]
/// A Rust implementation of Bézier Spline
pub struct Spline {
    pub points: Vec<Point>,
}

impl ShapeEntity for Spline {
    fn curve_at(&self, u: f64) -> Option<Point> {
        let n = self.point_len();
        if self.is_empty() {
            return None;
        }

        let u = u.max(0.0);
        let i = u.floor() as usize;
        if i >= n {
            return None;
        }

        let t = u - i as f64;

        let coeff = Self::evaluated_polynoms(t);

        let pi = self.points.get(i).cloned();
        let mi = self.get_mean_point(i);
        let pip1 = self.points.get(i + 1).cloned();
        let mip1 = self.get_mean_point(i + 1);

        pi.zip(mi)
            .zip(pip1)
            .zip(mip1)
            .map(|(((pi, mi), pip1), mip1)| {
                pi * coeff[0] + mi * coeff[1] + pip1 * coeff[2] + mip1 * coeff[3]
            })
    }

    fn get_points(&self) -> Vec<&Point> {
        if self.is_empty() {
            return vec![];
        }
        self.points.iter().collect()
    }
    fn get_mut_points(&mut self) -> Vec<&mut Point> {
        if self.is_empty() {
            return vec![];
        }
        self.points.iter_mut().collect()
    }

    fn add_ctrl_point(&mut self, idx: usize) {
        let pa = self.points.get(idx);
        let pb = if idx == 0 {
            self.points.get(idx + 1)
        } else {
            self.points.get(idx - 1)
        };

        if let (Some(pa), Some(pb)) = (pa, pb) {
            let new_ctrl_point = (pa + pb) / 2.0;
            self.points.insert(idx, new_ctrl_point);
        }
    }
    fn remove_ctrl_point(&mut self, idx: usize) {
        if idx < self.point_len() {
            self.points.remove(idx);
        }
    }

    fn point_len(&self) -> usize {
        self.points.len()
    }
    fn lenght(&self) -> usize {
        self.point_len()
    }
    fn is_empty(&self) -> bool {
        self.point_len() <= 1
    }

    fn file_tag(&self) -> u32 {
        TAG_SPLINE
    }
    fn file_points(&self) -> &[Point] {
        &self.points
    }
}

impl Spline {
    pub fn new(ctrl: &[Point]) -> Self {
        Self {
            points: ctrl.to_vec(),
        }
    }

    pub fn add_ctrl_point(&mut self, i: usize, p: Point) -> Result<(), String> {
        if self.point_len() < i {
            return Err("out of bounds".to_string());
        }

        self.points.insert(i, p);
        Ok(())
    }

    fn evaluated_polynoms(t: f64) -> [f64; 4] {
        [
            2.0 * t.powi(3) - 3.0 * t.powi(2) + 1.0,
            t.powi(3) - 2.0 * t.powi(2) + t,
            -2.0 * t.powi(3) + 3.0 * t.powi(2),
            t.powi(3) - t.powi(2),
        ]
    }

    fn get_mean_point(&self, i: usize) -> Option<Point> {
        let n = self.point_len();
        if self.is_empty() {
            return None;
        }

        let sub = |ia: usize, ib: usize| -> Option<Point> {
            let pa = self.points.get(ia).cloned();
            let pb = self.points.get(ib).cloned();

            pa.zip(pb).map(|(a, b)| a - b)
        };

        if i == 0 {
            sub(1, 0)
        } else if i == n - 1 {
            sub(n - 1, n - 2)
        } else {
            sub(i + 1, i - 1).map(|p| p / 2.0)
        }
    }
}
