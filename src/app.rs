use std::f32::consts::TAU;

use egui::{Color32, Sense, Stroke, Vec2, pos2, vec2};

use crate::curves::{
    bezier::CubicBezier,
    spline::{BezierSpline, OpenSpline},
};

/// We derive Deserialize/Serialize so we can persist app state on shutdown.
pub struct SilineApp {
    drawing_spline: BezierSpline<OpenSpline>,
}

impl Default for SilineApp {
    fn default() -> Self {
        Self {
            drawing_spline: BezierSpline::new(CubicBezier::new([
                pos2(50.0, 50.0),
                pos2(60.0, 250.0),
                pos2(200.0, 200.0),
                pos2(250.0, 50.0),
            ])),
        }
    }
}

impl SilineApp {
    /// Called once before the first frame.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // This is also where you can customize the look and feel of egui using
        // `cc.egui_ctx.set_visuals` and `cc.egui_ctx.set_fonts`.

        // Load previous app state (if any).
        // Note that you must enable the `persistence` feature for this to work.
        Default::default()
    }
}

impl eframe::App for SilineApp {
    /// Called each time the UI needs repainting, which may be many times per second.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Put your widgets into a `SidePanel`, `TopBottomPanel`, `CentralPanel`, `Window` or `Area`.
        // For inspiration and more examples, go to https://emilk.github.io/egui

        egui::Panel::top("top_panel").show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading("𐆌 Siline 𐆌");
            });
        });

        egui::CentralPanel::default().show(ui, |ui| {
            // The central panel the region left after adding TopPanel's and SidePanel's

            let (response, painter) =
                ui.allocate_painter(Vec2::new(ui.available_width(), 800.0), Sense::hover());
            let rect = response.rect;
            let c = rect.center();
            let r = rect.width() * 0.5 - 1.0;

            painter.add(self.drawing_spline.clone());
        });
    }
}
