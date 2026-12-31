use std::{
    error::Error,
    io::{Cursor, Read},
};

use dyn_clone::DynClone;
use egui::{
    Color32,
    epaint::{PathShape, PathStroke},
};

use crate::{
    NUM_POINTS, Point,
    shape::curves::{CurveKind, line::Line, painted_curve::PaintedCurve, spline::Spline},
    to_pos2,
};

pub mod curves;
pub mod fft;

pub const TAG_SPLINE: u32 = 0;
pub const TAG_PAINTED: u32 = 1;
pub const TAG_LINE: u32 = 2;

pub trait ShapeEntity: std::fmt::Debug + DynClone {
    fn get_mut_points(&mut self) -> Vec<&mut Point>;
    fn get_points(&self) -> Vec<&Point>;

    fn add_ctrl_point(&mut self, idx: usize);
    fn remove_ctrl_point(&mut self, idx: usize);

    fn curve_at(&self, u: f64) -> Option<Point>;

    fn point_len(&self) -> usize;
    fn lenght(&self) -> usize;
    fn is_empty(&self) -> bool;

    fn file_tag(&self) -> u32;
    fn file_points(&self) -> &[Point];
}
dyn_clone::clone_trait_object!(ShapeEntity);

pub type Curve = Box<dyn ShapeEntity>;

#[derive(Debug, Default, Clone)]
pub struct Shape {
    pub curves: Vec<Curve>,
}

impl Shape {
    pub fn is_closed(&self) -> bool {
        if self.curves.is_empty() {
            return false;
        }

        let f = self
            .curves
            .first()
            .and_then(|l| l.get_points().first().cloned());
        let l = self
            .curves
            .last()
            .and_then(|l| l.get_points().last().cloned());

        match (f, l) {
            (Some(a), Some(b)) => a.eq(b),
            _ => false,
        }
    }

    pub fn make_c0(&mut self) {
        // all intermediate point are c0
        let points = self.curves.iter_mut().flat_map(|e| {
            let raw_points = e.get_mut_points();
            let shape_len = raw_points.len();

            raw_points
                .into_iter()
                .enumerate()
                .map(move |(i, x)| (x, i == shape_len - 1))
        });

        let mut linked_point: Option<Point> = None;
        for (point, is_last) in points {
            // check if this point is linked to the previous one, if yes don't display it
            if let Some(lp) = linked_point.take() {
                *point = lp;
                continue;
            }

            if is_last {
                linked_point = Some(*point)
            }
        }
    }

    pub fn make_closed(&mut self) {
        if self.is_empty() {
            return;
        }

        self.make_c0();

        // last point to the first
        let first_curve = self.curves.first().unwrap().clone();
        let last_curve = self.curves.last_mut().unwrap();

        **last_curve.get_mut_points().last_mut().unwrap() =
            **first_curve.get_points().first().unwrap();
    }

    pub fn add_curve(&mut self, curve: Curve) {
        self.curves.push(curve);
    }

    pub fn add_default_curve(&mut self, curve_kind: CurveKind) {
        // convert to struct
        let offset = self
            .curves
            .last()
            .and_then(|e| e.get_points().last().cloned())
            .cloned()
            .unwrap_or(Point::new(0.0, 0.0));

        match curve_kind {
            CurveKind::Spline => self.add_curve(Box::new(Spline::new(&[
                Point::new(0.0, 0.0) + offset,
                Point::new(10.0, 10.0) + offset,
                Point::new(20.0, 20.0) + offset,
            ]))),
            CurveKind::Line => self.add_curve(Box::new(Line::new(
                Point::new(0.0, 0.0) + offset,
                Point::new(10.0, 10.0) + offset,
            ))),
            _ => {}
        };
    }

    /// gidx is always from the curve "lenght" not "point_len"
    pub fn get_entity_position_from_ctrl_point(&self, gidx: usize) -> Option<(usize, usize)> {
        let mut curr_idx = 0;

        for (i, entity) in self.curves.iter().enumerate() {
            let length = entity.lenght();

            if curr_idx + (length - 1) >= gidx {
                return Some((i, gidx - curr_idx));
            }

            curr_idx += length;
        }

        None
    }
}

impl Shape {
    fn add_ctrl_into(&mut self, idx: usize) {
        if let Some((i, j)) = self.get_entity_position_from_ctrl_point(idx) {
            self.curves.get_mut(i).unwrap().add_ctrl_point(j);
        }
    }

    fn remove_ctrl_from(&mut self, idx: usize) {
        self.curves.retain(|e| !e.is_empty());

        if let Some((i, j)) = self.get_entity_position_from_ctrl_point(idx) {
            let entity = self.curves.get_mut(i).unwrap();
            if entity.point_len() == 2 {
                self.curves.remove(i);
            } else {
                entity.remove_ctrl_point(j);
            }
        }
    }

    pub fn handle_edit(
        &mut self,
        mark_for_addition: Option<usize>,
        mark_for_deletion: Option<usize>,
    ) {
        // check if linked point also...
        match (mark_for_addition, mark_for_deletion) {
            (Some(i), None) => self.add_ctrl_into(i),
            (None, Some(i)) => self.remove_ctrl_from(i),
            _ => {} // not supported and should have no reason to
        }
    }
}

impl Shape {
    pub fn point_len(&self) -> usize {
        self.curves
            .iter()
            .fold(0, |acc, curr| acc + curr.point_len())
    }
    pub fn curves_len(&self) -> usize {
        self.curves.len()
    }
    pub fn is_empty(&self) -> bool {
        self.curves_len() == 0 || self.point_len() <= 1
    }
}

impl From<Shape> for egui::epaint::Shape {
    fn from(shape: Shape) -> Self {
        let mut points = Vec::with_capacity(shape.curves.len() * NUM_POINTS);
        for f in shape.curves {
            for n in 0..NUM_POINTS {
                let u = (n as f64) * (f.point_len() as f64) / (NUM_POINTS as f64);
                if let Some(y) = f.curve_at(u).map(to_pos2) {
                    points.push(y);
                }
            }
        }

        Self::Path(PathShape::line(points, PathStroke::new(2.0, Color32::RED)))
    }
}

/* IMPORT&EXPORT */

fn read_u32(r: &mut impl Read) -> std::io::Result<u32> {
    let mut b = [0u8; 4];
    r.read_exact(&mut b)?;
    Ok(u32::from_le_bytes(b))
}

fn read_u64(r: &mut impl Read) -> std::io::Result<u64> {
    let mut b = [0u8; 8];
    r.read_exact(&mut b)?;
    Ok(u64::from_le_bytes(b))
}

fn read_f64(r: &mut impl Read) -> std::io::Result<f64> {
    Ok(f64::from_bits(read_u64(r)?))
}

// The only two functions that depend on the definition of Point
fn write_point(out: &mut Vec<u8>, p: &Point) {
    out.extend_from_slice(&p.x.to_le_bytes());
    out.extend_from_slice(&p.y.to_le_bytes());
}

fn read_point(r: &mut impl Read) -> std::io::Result<Point> {
    let x = read_f64(r)?;
    let y = read_f64(r)?;
    Ok(Point { x, y })
}

impl Shape {
    pub fn to_file(&self) -> Vec<u8> {
        let mut out = Vec::new();

        // write format
        out.extend_from_slice(b"SHAP");
        out.extend_from_slice(&1u32.to_le_bytes());

        // write curves
        out.extend_from_slice(&(self.curves.len() as u64).to_le_bytes());
        for curve in &self.curves {
            let points = curve.file_points();
            out.extend_from_slice(&curve.file_tag().to_le_bytes());
            out.extend_from_slice(&(points.len() as u64).to_le_bytes());
            for p in points {
                write_point(&mut out, p);
            }
        }

        out
    }

    pub fn from_file(file: &[u8]) -> Result<Self, Box<dyn Error>> {
        let mut r = Cursor::new(file);

        // read format
        let mut magic = [0u8; 4];
        r.read_exact(&mut magic)?;
        if &magic != b"SHAP" {
            return Err("bad magic".into());
        }
        if read_u32(&mut r)? != 1 {
            return Err("unsupported filetype".into());
        }

        // read curves
        let curve_count = read_u64(&mut r)?;
        let mut curves: Vec<Curve> = Vec::new();
        for _ in 0..curve_count {
            let tag = read_u32(&mut r)?;
            let point_count = read_u64(&mut r)?;

            let mut points = Vec::new();
            for _ in 0..point_count {
                points.push(read_point(&mut r)?);
            }

            let curve: Curve = match tag {
                TAG_SPLINE => Box::new(Spline { points }),
                TAG_PAINTED => Box::new(PaintedCurve { points }),
                TAG_LINE => Box::new(Line {
                    points: points
                        .try_into()
                        .map_err(|_| "line must have exactly 2 points")?,
                }),
                _ => return Err(format!("unknown curve type {tag}").into()),
            };
            curves.push(curve);
        }

        Ok(Shape { curves })
    }
}
