use std::f32::consts::TAU;

use egui::{Color32, Pos2, Rect, Sense, Stroke, Ui, Vec2, emath, epaint, pos2, vec2};

use crate::curves::{Form, FormEntity, spline::Spline};

/// We derive Deserialize/Serialize so we can persist app state on shutdown.
pub struct SilineApp<T: FormEntity> {
    drawing_form: Form<T>,
}

// impl<T: FormEntity> Default for SilineApp<T> {
//     fn default() -> Self {
//         Self {
//             drawing_form: Spline::new(CubicBezier::new([
//                 pos2(50.0, 50.0),
//                 pos2(60.0, 250.0),
//                 pos2(200.0, 200.0),
//                 pos2(250.0, 50.0),
//             ])),
//         }
//     }
// }

impl SilineApp {
    /// Called once before the first frame.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // This is also where you can customize the look and feel of egui using
        // `cc.egui_ctx.set_visuals` and `cc.egui_ctx.set_fonts`.

        // Load previous app state (if any).
        // Note that you must enable the `persistence` feature for this to work.
        Default::default()
    }

    pub fn drawing_ui(&mut self, ui: &mut Ui) -> egui::Response {
        let (response, painter) =
            ui.allocate_painter(Vec2::new(ui.available_width(), 800.0), Sense::hover());

        let to_screen = emath::RectTransform::from_to(
            Rect::from_min_size(Pos2::ZERO, response.rect.size()),
            response.rect,
        );

        let control_point_radius = 8.0;

        let raw_points = self.drawing_spline.get_points();
        let segments_num = raw_points.len();

        /* TODO: rewrite spline into UI spline: just a vec of points  */
        // let control_point_shapes: Vec<epaint::Shape> = raw_points
        //     .iter()
        //     .flatten()
        //     .enumerate()
        //     .filter_map(|(i, point)| {
        //         let (seg_idx, point_idx) = (i.div_euclid(4), i.rem_euclid(4));
        //         if point_idx == 0 && seg_idx != 0 && seg_idx != segments_num - 1 {
        //             return None;
        //         }

        //         let size = Vec2::splat(2.0 * control_point_radius);

        //         let point_in_screen = to_screen.transform_pos(*point);
        //         let point_rect = Rect::from_center_size(point_in_screen, size);
        //         let point_id = response.id.with(i);
        //         let point_response = ui.interact(point_rect, point_id, Sense::drag());

        //         self.drawing_spline.modify_point(i%4, , delta)
        //         *point += point_response.drag_delta();
        //         // *point = to_screen.from().clamp(*point);

        //         let point_in_screen = to_screen.transform_pos(*point);
        //         let stroke = ui.style().interact(&point_response).fg_stroke;

        //         Some(epaint::Shape::circle_stroke(
        //             point_in_screen,
        //             control_point_radius,
        //             stroke,
        //         ))
        //     })
        //     .collect();

        painter.add(self.drawing_spline.clone());

        response
    }

    pub fn draw_plot(&mut self, ui: &mut Ui) {}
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

            self.drawing_ui(ui);
        });
    }
}
