use nalgebra::Vector2;
use rustfft::{
    FftPlanner,
    num_complex::{Complex, c64},
};
use std::marker::PhantomData;

use crate::curves::{N_SAMPLE, bezier::CubicBezier};

#[derive(Clone, Debug)]
/// A Rust implementation of Bézier Spline
pub struct BezierSpline<S> {
    bezier_curves: Vec<CubicBezier>,
    _state: PhantomData<S>,
}

impl<S> Default for BezierSpline<S> {
    fn default() -> Self {
        Self {
            bezier_curves: Default::default(),
            _state: PhantomData,
        }
    }
}

impl<S> BezierSpline<S> {
    pub fn new(starting_bezier: CubicBezier) -> Self {
        Self {
            bezier_curves: vec![starting_bezier],
            _state: PhantomData,
        }
    }

    pub fn curve_at(&self, u: f64) -> Option<Vector2<f64>> {
        if self.bezier_curves.is_empty() {
            return None;
        }
        let u = u.max(0.0);

        let bezier_idx = u.floor() as usize;
        let t = u - bezier_idx as f64;

        Some(self.bezier_curves.get(bezier_idx)?.curve_at(t))
    }

    /// must be C0
    pub fn add_curve(&mut self, mut curve: CubicBezier) -> Result<(), String> {
        let last_endpoint = self
            .bezier_curves
            .last()
            .ok_or("Empty spline".to_string())?
            .endpoint;
        curve.startpoint = last_endpoint; // C0

        self.bezier_curves.push(curve);
        Ok(())
    }

    /// Make the spline C1, without locking points
    pub fn make_it_c1(&mut self) -> Result<(), String> {
        if self.bezier_curves.len() <= 1 {
            return Err("A spline with only one segment is already C1!".to_string());
        }

        let spline_clone = self.bezier_curves.clone();
        for (i, curve) in self.bezier_curves.iter_mut().enumerate().skip(1) {
            let prev_curve = spline_clone.get(i - 1).ok_or("impossible error")?;
            curve.control_points[0] = 2.0 * curve.startpoint - prev_curve.control_points[1]; // P4=2*P3-P2
        }

        Ok(())
    }

    pub fn to_closed_spline(&self) -> Result<BezierSpline<ClosedSpline>, String> {
        let (startpoint, endpoint) = {
            let s = self.bezier_curves.first();
            let e = self.bezier_curves.last();
            let (s, e) = s.zip(e).ok_or("Empty spline".to_string())?;
            (s.startpoint, e.endpoint)
        };

        if startpoint != endpoint {
            return Err("Not closed".to_string());
        }

        Ok(BezierSpline {
            bezier_curves: self.bezier_curves.clone(),
            _state: PhantomData,
        })
    }
}

// Spline state
pub struct OpenSpline;
pub struct ClosedSpline;

impl BezierSpline<ClosedSpline> {
    /// it estimates the right number of sample to stay into the shannon criteria
    fn sample(&self, n_sample: usize) -> Result<Vec<Complex<f64>>, String> {
        let samples = (0..n_sample)
            .map(|n| {
                let u = (n as f64) * (self.bezier_curves.len() as f64) / (n_sample as f64);
                self.curve_at(u).map(|p| c64(p.x, p.y))
            })
            .collect::<Option<Vec<_>>>()
            .ok_or("Fail to sample this spline".to_string())?;
        Ok(samples)
    }

    /// takes the fourier transform of a **closed** spline
    pub fn fft(&self) -> Result<Vec<Complex<f64>>, String> {
        let samples = self.sample(N_SAMPLE)?;

        let mut planner = FftPlanner::<f64>::new();
        let fft = planner.plan_fft_forward(samples.len());

        let mut buffer = samples;
        fft.process(&mut buffer);

        Ok(buffer)
    }
}
