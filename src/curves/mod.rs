use egui::{
    Color32, Pos2,
    epaint::{PathShape, PathStroke},
    pos2,
};

use crate::Point;

pub mod spline;

const N_SAMPLE: usize = 4096;
const NUM_POINTS: usize = 2000;

#[derive(Debug, Clone, Copy)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

pub trait FormEntity {
    fn curve_at(&self, u: f64) -> Option<Point>;
    fn len(&self) -> usize;
}

pub struct Form<T: FormEntity> {
    forms: Vec<T>,
}

impl<T: FormEntity> Form<T> {
    fn is_valid(&self) -> bool {
        todo!()
    }

    pub fn draw(&self) -> Result<Point, String> {
        todo!()
    }

    pub fn add_form(&mut self, form: T) {
        self.forms.push(form);
    }

    pub fn len(&self) -> usize {
        self.forms.iter().fold(0, |acc, curr| acc + curr.len())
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

impl<T: FormEntity> From<Form<T>> for egui::epaint::Shape {
    fn from(form: Form<T>) -> Self {
        let mut points = Vec::with_capacity(form.forms.len() * NUM_POINTS);
        for f in form.forms {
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

fn to_pos2(p: Point) -> Pos2 {
    pos2(p.x as f32, p.y as f32)
}
