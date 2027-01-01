use std::{error::Error, f64::consts::PI};

use egui::{Pos2, Rect, emath::RectTransform, pos2, vec2};

use crate::{
    NUM_POINTS, Point,
    shape::{ShapeEntity, TAG_PAINTED},
    to_pos2,
};

#[derive(Clone, Debug)]
/// A Rust implementation of Bézier Spline
pub struct PaintedCurve {
    pub points: Vec<Point>,
}

impl ShapeEntity for PaintedCurve {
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
        let n = self.point_len();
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

    fn point_len(&self) -> usize {
        self.points.len()
    }
    fn lenght(&self) -> usize {
        2
    }
    fn is_empty(&self) -> bool {
        self.point_len() <= 1
    }

    fn file_tag(&self) -> u32 {
        TAG_PAINTED
    }
    fn file_points(&self) -> &[Point] {
        &self.points
    }
}

impl PaintedCurve {
    pub fn new(points: &[Point]) -> Self {
        Self {
            points: points.to_vec(),
        }
    }

    pub fn from_parametric(
        (x, y): (&str, &str),
        screen_rect: Rect,
    ) -> Result<Self, Box<dyn Error>> {
        let xexpr: meval::Expr = x.parse()?;
        let yexpr: meval::Expr = y.parse()?;

        let fx = xexpr.bind("t")?;
        let fy = yexpr.bind("t")?;

        let (mut min_x, mut max_x) = (f64::INFINITY, f64::NEG_INFINITY);
        let (mut min_y, mut max_y) = (f64::INFINITY, f64::NEG_INFINITY);

        let raw_points: Vec<Point> = (0..NUM_POINTS)
            .map(|n| {
                let theta = 2.0 * PI * ((n as f64) / (NUM_POINTS as f64));
                let (x, y) = (fx(theta), -fy(theta));

                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);

                Point::new(x, y)
            })
            .collect();

        let screen_transform = egui::emath::RectTransform::from_to(
            Rect::from_min_size(
                pos2(min_x as f32, min_y as f32),
                vec2(max_x as f32, max_y as f32),
            ),
            screen_rect,
        );
        let offset = screen_transform.to().center() * (0.5); // recenter shape

        let points = raw_points
            .iter()
            .map(|p| {
                let Pos2 { x, y } =
                    screen_transform.transform_pos(to_pos2(*p)) * (1.0 / 4.0) + offset.to_vec2();
                Point::new(x as f64, y as f64)
            })
            .collect();

        Ok(Self { points })
    }

    /// only if C0!
    pub fn from_app(
        lines: Vec<Vec<Pos2>>,
        screen_transform: RectTransform,
        offset: Point,
    ) -> Result<Self, String> {
        // is c0
        let mut last_line_last_point: Option<Pos2> = None;
        for line in &lines {
            // check c0
            if let (Some(lllp), Some(f)) = (last_line_last_point, line.first())
                && lllp != *f
            {
                return Err("Not continuous".to_string());
            }
            last_line_last_point = line.last().cloned();
        }

        // convert to struct
        let real_offset = match offset == Point::new(0.0, 0.0) {
            true => Point::new(0.0, 0.0),
            false => lines
                .first()
                .and_then(|l| l.first())
                .map(|p| {
                    let Pos2 { x, y } = screen_transform.transform_pos(*p);
                    offset - Point::new(x as f64, y as f64)
                })
                .ok_or("This curve is empty")?,
        };

        let points: Vec<Point> = lines
            .into_iter()
            .flatten()
            .map(|p| {
                let Pos2 { x, y } = screen_transform.transform_pos(p);
                Point::new(x as f64, y as f64) + real_offset
            })
            .collect();

        // check out of bound
        for p in points.iter() {
            if !screen_transform.to().contains(to_pos2(*p)) {
                return Err("Out of bound".to_string());
            }
        }

        Ok(Self { points })
    }
}
