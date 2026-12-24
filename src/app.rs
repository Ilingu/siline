use std::{collections::HashSet, f32::consts::TAU};

use egui::{Color32, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2, emath, epaint, pos2, vec2};
use vector2d::Vector2D;

use crate::{
    Point,
    curves::{Form, FormEntity, line::Line, spline::Spline},
    to_pos2,
};

pub struct SilineApp {
    open_settings: bool,
    drawing_form: Form,
}

impl Default for SilineApp {
    fn default() -> Self {
        let default_form = Form {
            entities: vec![
                Box::new(Spline::new(&[
                    Vector2D::new(50.0, 50.0),
                    Vector2D::new(60.0, 250.0),
                    Vector2D::new(200.0, 200.0),
                    Vector2D::new(225.0, 225.0),
                    Vector2D::new(250.0, 50.0),
                ])),
                Box::new(Spline::new(&[
                    Vector2D::new(250.0, 50.0),
                    Vector2D::new(500.0, 250.0),
                    Vector2D::new(350.0, 350.0),
                    Vector2D::new(350.0, 400.0),
                ])),
                Box::new(Line::new(
                    Vector2D::new(350.0, 400.0),
                    Vector2D::new(50.0, 600.0),
                )),
            ],
        };

        Self {
            drawing_form: default_form,
            open_settings: true,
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

    pub fn drawing_ui(&mut self, ui: &mut Ui) -> egui::Response {
        let (response, painter) = ui.allocate_painter(
            Vec2::new(ui.available_width() / 2.0, ui.available_height()),
            Sense::hover(),
        );

        let control_point_radius = 8.0;
        let to_screen = emath::RectTransform::from_to(
            Rect::from_min_size(Pos2::ZERO, response.rect.size()),
            response.rect,
        );

        let mut mark_for_addition = None;
        let mut mark_for_deletion = None;

        let mut linked_point: Option<Point> = None;
        let control_point_shapes: Vec<Shape> = self
            .drawing_form
            .entities
            .iter_mut()
            .flat_map(|e| {
                let raw_points = e.get_mut_points();
                let form_len = raw_points.len();

                raw_points
                    .into_iter()
                    .enumerate()
                    .map(move |(i, x)| (x, i == form_len - 1))
            })
            .enumerate()
            .filter_map(|(i, (point, is_last))| {
                // check if this point is linked to the previous one, if yes don't display it
                if let Some(lp) = linked_point {
                    *point = lp;
                    linked_point = None;
                    return None;
                }

                let size = Vec2::splat(2.0 * control_point_radius);

                let point_in_screen = to_screen.transform_pos(to_pos2(*point));
                let point_rect = Rect::from_center_size(point_in_screen, size);
                let point_id = response.id.with(i);

                let point_interaction = ui.interact(point_rect, point_id, Sense::click_and_drag());

                // if double clicked: add new control point between the clicked one and the next/prev
                if point_interaction.secondary_clicked() {
                    mark_for_addition = Some(i);
                }
                // if triple clicked: delete point
                if point_interaction.double_clicked() {
                    mark_for_deletion = Some(i);
                }

                *point += {
                    let Vec2 { x, y } = point_interaction.drag_delta();
                    Vector2D::new(x as f64, y as f64)
                };
                *point = {
                    let Pos2 { x, y } = to_screen.from().clamp(to_pos2(*point));
                    Vector2D::new(x as f64, y as f64)
                };

                let point_in_screen = to_screen.transform_pos(to_pos2(*point));
                let stroke = ui.style().interact(&point_interaction).fg_stroke;

                if is_last {
                    linked_point = Some(*point)
                }

                Some(Shape::circle_stroke(
                    point_in_screen,
                    control_point_radius,
                    stroke,
                ))
            })
            .collect();

        painter.add(self.drawing_form.clone());
        painter.extend(control_point_shapes);

        self.drawing_form
            .handle_edit(mark_for_addition, mark_for_deletion);

        response
    }

    pub fn draw_plot(&mut self, ui: &mut Ui) {}

    pub fn settings_view(&mut self, ui: &mut Ui) {
        egui::Window::new("𐆌 Siline 𐆌")
            .open(&mut self.open_settings)
            .resizable([true, false]) // resizable so we can shrink if the text edit grows
            .default_width(280.0)
            .constrain_to(ui.available_rect_before_wrap())
            .show(ui, |ui| {
                ui.label("Welcome to the widget gallery!");
                ui.end_row();

                // drop down to select the type of entity to add: spline, line, painted shape
                // then btn to add it on click
            });
    }
}

impl eframe::App for SilineApp {
    /// Called each time the UI needs repainting, which may be many times per second.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Put your widgets into a `SidePanel`, `TopBottomPanel`, `CentralPanel`, `Window` or `Area`.
        // For inspiration and more examples, go to https://emilk.github.io/egui

        self.open_settings = true;
        self.settings_view(ui);

        egui::CentralPanel::default().show(ui, |ui| {
            // The central panel the region left after adding TopPanel's and SidePanel's

            self.drawing_ui(ui);
        });
    }
}
