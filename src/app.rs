use std::f32::consts::TAU;

use egui::{Color32, Sense, Stroke, Vec2, vec2};

use crate::curves::spline::{BezierSpline, OpenSpline};

/// We derive Deserialize/Serialize so we can persist app state on shutdown.
pub struct SilineApp {
    drawing_spline: BezierSpline<OpenSpline>,
}

impl Default for SilineApp {
    fn default() -> Self {
        Self {
            drawing_spline: BezierSpline::default(),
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
            // The top panel is often a good place for a menu bar:

            // egui::MenuBar::new().ui(ui, |ui| {
            //     // NOTE: no File->Quit on web pages!
            //     let is_web = cfg!(target_arch = "wasm32");
            //     if !is_web {
            //         ui.menu_button("File", |ui| {
            //             if ui.button("Quit").clicked() {
            //                 ui.send_viewport_cmd(egui::ViewportCommand::Close);
            //             }
            //         });
            //         ui.add_space(16.0);
            //     }
            // });

            ui.heading("𐆌 Siline 𐆌");

            ui.separator();
        });

        egui::CentralPanel::default().show(ui, |ui| {
            // The central panel the region left after adding TopPanel's and SidePanel's
            ui.heading("eframe template");

            ui.horizontal(|ui| {
                ui.label("Write something: ");
            });

            let size = Vec2::splat(16.0);
            let (response, painter) = ui.allocate_painter(size, Sense::hover());
            let rect = response.rect;
            let c = rect.center();
            let r = rect.width() * 0.5 - 1.0;
            let color = Color32::from_gray(128);
            let stroke = Stroke::new(1.0, color);
            painter.circle_stroke(c, r, stroke);
            painter.line_segment([c - vec2(0.0, r), c + vec2(0.0, r)], stroke);
            painter.line_segment([c, c + r * Vec2::angled(TAU * 1.0 / 8.0)], stroke);
            painter.line_segment([c, c + r * Vec2::angled(TAU * 3.0 / 8.0)], stroke);
        });
    }
}
