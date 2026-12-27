use dyn_clone::DynClone;
use egui::{
    Color32,
    epaint::{PathShape, PathStroke},
};

use crate::{Point, to_pos2};

pub mod curves;
pub mod fft;

const N_SAMPLE: usize = 4096;
const NUM_POINTS: usize = 2000;

pub trait ShapeEntity: std::fmt::Debug + DynClone {
    fn get_mut_points(&mut self) -> Vec<&mut Point>;
    fn get_points(&self) -> Vec<&Point>;

    fn add_ctrl_point(&mut self, idx: usize);
    fn remove_ctrl_point(&mut self, idx: usize);

    fn curve_at(&self, u: f64) -> Option<Point>;

    fn len(&self) -> usize;
    fn is_empty(&self) -> bool;
}
dyn_clone::clone_trait_object!(ShapeEntity);

pub type Curve = Box<dyn ShapeEntity>;

#[derive(Debug, Default, Clone)]
pub struct Shape {
    pub entities: Vec<Curve>,
}

impl Shape {
    fn is_valid(&self) -> bool {
        if self.entities.is_empty() {
            return false;
        }

        let f = self
            .entities
            .first()
            .and_then(|l| l.get_points().first().cloned());
        let l = self
            .entities
            .last()
            .and_then(|l| l.get_points().last().cloned());

        match (f, l) {
            (Some(a), Some(b)) => a.eq(b),
            _ => false,
        }
    }

    pub fn make_c0(&mut self) {
        let points = self.entities.iter_mut().flat_map(|e| {
            let raw_points = e.get_mut_points();
            let form_len = raw_points.len();

            raw_points
                .into_iter()
                .enumerate()
                .map(move |(i, x)| (x, i == form_len - 1))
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

    pub fn add_entity(&mut self, entity: Curve) {
        self.entities.push(entity);
    }

    pub fn get_entity_position_from_ctrl_point(&self, gidx: usize) -> Option<(usize, usize)> {
        let mut curr_idx = 0;

        for (i, entity) in self.entities.iter().enumerate() {
            let length = entity.len();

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
            self.entities.get_mut(i).unwrap().add_ctrl_point(j);
        }
    }

    fn remove_ctrl_from(&mut self, idx: usize) {
        self.entities = self
            .entities
            .clone()
            .into_iter()
            .filter(|e| !e.is_empty())
            .collect();

        if let Some((i, j)) = self.get_entity_position_from_ctrl_point(idx) {
            let entity = self.entities.get_mut(i).unwrap();
            if entity.len() == 2 {
                self.entities.remove(i);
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
    pub fn len(&self) -> usize {
        self.entities.iter().fold(0, |acc, curr| acc + curr.len())
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl From<Shape> for egui::epaint::Shape {
    fn from(shape: Shape) -> Self {
        let mut points = Vec::with_capacity(shape.entities.len() * NUM_POINTS);
        for f in shape.entities {
            for n in 0..NUM_POINTS {
                let u = (n as f64) * (f.len() as f64) / (NUM_POINTS as f64);
                if let Some(y) = f.curve_at(u).map(to_pos2) {
                    points.push(y);
                }
            }
        }

        Self::Path(PathShape::line(points, PathStroke::new(2.0, Color32::RED)))
    }
}
