use std::{collections::HashSet, f32::consts::TAU};

use egui::{
    Color32, Pos2, Rect, RichText, Sense, Shape, Stroke, Ui, Vec2,
    emath::{self},
    epaint, pos2, vec2,
};
use vector2d::Vector2D;

use crate::{
    Point,
    curves::{Form, FormEntity, line::Line, painted_curve::PaintedCurve, spline::Spline},
    to_pos2,
};

pub struct SilineApp {
    // views
    open_painting_win: bool,
    open_settings_win: bool,

    // controls
    has_changed: bool,

    // the form
    drawing_form: Form,
    form_rect: Option<Rect>,

    // painting
    /// in 0-1 normalized coordinates
    painting_lines: Vec<Vec<Pos2>>,
    painting_stroke: Stroke,
    painting_rect: Option<Rect>,
}

impl Default for SilineApp {
    fn default() -> Self {
        let default_form = Form {
            entities: vec![
                // Box::new(Spline::new(&[
                //     Vector2D::new(50.0, 50.0),
                //     Vector2D::new(60.0, 250.0),
                //     Vector2D::new(200.0, 200.0),
                //     Vector2D::new(225.0, 225.0),
                //     Vector2D::new(250.0, 50.0),
                // ])),
                // Box::new(Spline::new(&[
                //     Vector2D::new(250.0, 50.0),
                //     Vector2D::new(500.0, 250.0),
                //     Vector2D::new(350.0, 350.0),
                //     Vector2D::new(350.0, 400.0),
                // ])),
                // Box::new(Line::new(
                //     Vector2D::new(350.0, 400.0),
                //     Vector2D::new(50.0, 600.0),
                // )),
            ],
        };

        Self {
            open_painting_win: false,
            open_settings_win: true,

            has_changed: false,

            drawing_form: default_form,
            form_rect: None,

            painting_lines: vec![],
            painting_stroke: Stroke::new(1.0, Color32::from_rgb(25, 200, 100)),
            painting_rect: None,
        }
    }
}

// Drawing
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
        self.form_rect = Some(response.rect);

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
                if let Some(lp) = linked_point.take() {
                    *point = lp;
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

    pub fn draw_plot(&mut self, ui: &mut Ui) -> egui::Response {
        let (response, painter) = ui.allocate_painter(
            Vec2::new(ui.available_width() / 2.0, ui.available_height()),
            Sense::hover(),
        );

        // painter.add(self.drawing_form.clone());

        response
    }
}

// Views
impl SilineApp {
    pub fn painting_view(&mut self, ui: &mut Ui) {
        egui::Window::new("🖊️ Painting")
            .open(&mut self.open_painting_win.clone())
            .default_size(vec2(512.0, 512.0))
            .vscroll(false)
            .constrain_to(ui.available_rect_before_wrap())
            .show(ui, |ui| {
                ui.label("Paint with your mouse/touch!");
                self.ui_control(ui);
                egui::Frame::canvas(ui.style()).show(ui, |ui| {
                    self.ui_content(ui);
                });
            });
    }

    pub fn settings_view(&mut self, ui: &mut Ui) {
        egui::Window::new("𐆌 Siline 𐆌")
            .open(&mut self.open_settings_win.clone())
            .resizable([true, false]) // resizable so we can shrink if the text edit grows
            .default_width(280.0)
            .constrain_to(ui.available_rect_before_wrap())
            .show(ui, |ui| {
                ui.label("Welcome to the widget gallery!");
                ui.end_row();

                if ui.button("🖊️ Painting").clicked() {
                    self.open_painting_win = !self.open_painting_win;
                }

                // drop down to select the type of entity to add: spline, line, painted shape
                // then btn to add it on click
            });
    }
}

// Painting
impl SilineApp {
    pub fn ui_control(&mut self, ui: &mut egui::Ui) -> egui::Response {
        ui.horizontal(|ui| {
            let lines = self.painting_lines.clone();
            let is_c0 = || -> bool {
                let mut last_line_last_point: Option<Pos2> = None;
                for line in &lines {
                    if let (Some(lllp), Some(f)) = (last_line_last_point, line.first())
                        && lllp != *f
                    {
                        return false;
                    }

                    last_line_last_point = line.last().cloned();
                }
                true
            };

            let mut make_c0 = || {
                let mut last_line_last_point: Option<Pos2> = None;
                for line in self.painting_lines.iter_mut() {
                    if let (Some(lllp), Some(f)) = (last_line_last_point, line.first_mut()) {
                        *f = lllp;
                    }

                    last_line_last_point = line.last().cloned();
                }
            };

            ui.label("Stroke:");
            ui.add(&mut self.painting_stroke);
            ui.separator();

            let btn_add = ui.button("Add Curve");
            let btn_c0 = ui.button("Make C0");

            if btn_c0.clicked() {
                make_c0();
            }
            if btn_add.clicked() {
                let offset = self
                    .drawing_form
                    .entities
                    .last()
                    .map(|e| e.get_points())
                    .unwrap_or_default();

                match (is_c0(), self.form_rect, self.painting_rect) {
                    (true, Some(frect), Some(prect)) => {
                        let screen_tranform = emath::RectTransform::from_to(
                            Rect::from_min_size(Pos2::ZERO, prect.square_proportions()),
                            frect,
                        );

                        let curve = PaintedCurve::from_app(
                            lines,
                            screen_tranform,
                            **offset.last().unwrap_or(&&Vector2D::default()),
                        );
                        self.drawing_form.add_entity(Box::new(curve));

                        self.painting_lines.clear();
                    }
                    (false, _, _) => {
                        ui.label(RichText::new("Curve is not C0!").color(Color32::RED));
                    }
                    _ => {
                        ui.label(RichText::new("Error. Relaunch the app.").color(Color32::RED));
                    }
                }
            }

            if ui.button("Clear Painting").clicked() {
                self.painting_lines.clear();
            }
            if ui.button("Cancel").clicked() {
                self.painting_lines.clear();
                self.open_painting_win = false;
            }
        })
        .response
    }

    pub fn ui_content(&mut self, ui: &mut Ui) -> egui::Response {
        let (mut response, painter) =
            ui.allocate_painter(ui.available_size_before_wrap(), Sense::drag());

        let to_screen = emath::RectTransform::from_to(
            Rect::from_min_size(Pos2::ZERO, response.rect.square_proportions()),
            response.rect,
        );
        let from_screen = to_screen.inverse();
        self.painting_rect = Some(response.rect);

        if self.painting_lines.is_empty() {
            self.painting_lines.push(vec![]);
        }

        let current_line = self.painting_lines.last_mut().unwrap();

        if let Some(pointer_pos) = response.interact_pointer_pos() {
            let canvas_pos = from_screen * pointer_pos;
            if current_line.last() != Some(&canvas_pos) {
                current_line.push(canvas_pos);
                response.mark_changed();
            }
        } else if !current_line.is_empty() {
            self.painting_lines.push(vec![]);
            response.mark_changed();
        }

        let shapes = self
            .painting_lines
            .iter()
            .filter(|line| line.len() >= 2)
            .map(|line| {
                let points: Vec<Pos2> = line.iter().map(|p| to_screen * *p).collect();
                egui::Shape::line(points, self.painting_stroke)
            });

        painter.extend(shapes);

        response
    }
}

impl eframe::App for SilineApp {
    /// Called each time the UI needs repainting
    // For inspiration and more examples, go to https://emilk.github.io/egui
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.settings_view(ui);
        self.painting_view(ui);

        egui::CentralPanel::default().show(ui, |ui| {
            self.drawing_ui(ui);
            // self.draw_plot(ui);
        });
    }
}
