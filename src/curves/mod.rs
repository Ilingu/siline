use dyn_clone::DynClone;
use egui::{
    Color32,
    epaint::{PathShape, PathStroke},
};

use crate::{Point, to_pos2};

pub mod line;
pub mod spline;

const N_SAMPLE: usize = 4096;
const NUM_POINTS: usize = 2000;

pub trait FormEntity: std::fmt::Debug + DynClone {
    fn get_mut_points(&mut self) -> Vec<&mut Point>;
    fn get_points(&self) -> Vec<&Point>;

    fn add_ctrl_point(&mut self, idx: usize);
    fn remove_ctrl_point(&mut self, idx: usize);

    fn curve_at(&self, u: f64) -> Option<Point>;

    fn len(&self) -> usize;
    fn is_empty(&self) -> bool;
}
dyn_clone::clone_trait_object!(FormEntity);

pub type Entity = Box<dyn FormEntity>;

#[derive(Debug, Default, Clone)]
pub struct Form {
    pub entities: Vec<Entity>,
}

impl Form {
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

    pub fn add_entity(&mut self, entity: Entity) {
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

    fn add_ctrl_into(&mut self, idx: usize) {
        if let Some((i, j)) = self.get_entity_position_from_ctrl_point(idx) {
            self.entities.get_mut(i).unwrap().add_ctrl_point(j);
        }
    }

    fn remove_ctrl_from(&mut self, idx: usize) {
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

    pub fn len(&self) -> usize {
        self.entities.iter().fold(0, |acc, curr| acc + curr.len())
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    //  /// it estimates the right number of sample to stay into the shannon criteria
    // fn sample(&self, n_sample: usize) -> Result<Vec<Complex<f64>>, String> {
    //     let samples = (0..n_sample)
    //         .map(|n| {
    //             let u = (n as f64) * (self.bezier_curves.len() as f64) / (n_sample as f64);
    //             self.curve_at(u).map(|p| c64(p.x, p.y))
    //         })
    //         .collect::<Option<Vec<_>>>()
    //         .ok_or("Fail to sample this spline".to_string())?;
    //     Ok(samples)
    // }

    // /// takes the fourier transform of a **closed** spline
    // pub fn fft(&self) -> Result<Vec<(isize, Complex<f64>)>, String> {
    //     let samples = self.sample(N_SAMPLE)?;

    //     let mut planner = FftPlanner::<f64>::new();
    //     let fft = planner.plan_fft_forward(samples.len());

    //     let mut buffer = samples;
    //     fft.process(&mut buffer);

    //     let n = buffer.len();
    //     let result = buffer
    //         .into_iter()
    //         .enumerate()
    //         .map(|(m, xm)| {
    //             let k_m = compute_km(m as isize, n as isize);
    //             (k_m, xm)
    //         })
    //         .collect::<Vec<_>>();

    //     Ok(result)
    // }
}

impl From<Form> for egui::epaint::Shape {
    fn from(form: Form) -> Self {
        let mut points = Vec::with_capacity(form.entities.len() * NUM_POINTS);
        for f in form.entities {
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
