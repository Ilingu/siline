use egui::{
    Color32, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2, emath, epaint::PathShape, pos2, vec2,
};
use rustfft::num_complex::Complex;
use std::{
    io::{Cursor, Read},
    sync::mpsc::{Receiver, Sender, channel},
};
use vector2d::Vector2D;

use crate::{
    N_SAMPLE, Point,
    shape::{
        Shape,
        curves::{
            CurveKind, DEFAULT_CURVES, line::Line, painted_curve::PaintedCurve, spline::Spline,
        },
        fft::ReconstructedShape,
    },
    spawn, to_pos2,
};

pub struct SilineApp {
    // views
    open_painting_win: bool,
    open_settings_win: bool,

    // controls
    has_changed: bool,
    selected_curve_kind: CurveKind,
    parametric_curve: (String, String),
    remove_idx: String,
    /// (M,K)
    compression: Option<(usize, usize)>,
    /// (M,K)
    n_sample: usize,
    live_mode: bool,
    force_compute_fft: bool,
    num_harmonics: usize,
    /// epicycles, between 0 (beginning) and 1 (end)
    animation_tick: Option<f64>,
    animation_pause: bool,
    animation_speed: f64,
    booting_app: bool,

    // the shape
    drawing_shape: Shape,
    drawing_rect: Option<egui::Rect>,
    plotting_rect: Option<egui::Rect>,
    fft_result: Option<Result<ReconstructedShape, String>>,
    cached_reconstructed_shape: egui::Shape,

    // painting
    /// in 0-1 normalized coordinates
    painting_lines: Vec<Vec<Pos2>>,
    painting_stroke: Stroke,
    painting_rect: Option<egui::Rect>,
    painting_error: String,

    // importing/exporting
    tx: Sender<(String, Vec<u8>)>,
    rx: Receiver<(String, Vec<u8>)>,
    file: Option<(String, Vec<u8>)>,
}

impl Default for SilineApp {
    fn default() -> Self {
        let default_shape = Shape {
            curves: vec![
                Box::new(Spline::new(&[
                    Point::new(50.0, 50.0),
                    Point::new(60.0, 250.0),
                    Point::new(200.0, 200.0),
                    Point::new(225.0, 225.0),
                    Point::new(250.0, 50.0),
                ])),
                Box::new(Spline::new(&[
                    Point::new(250.0, 50.0),
                    Point::new(500.0, 250.0),
                    Point::new(350.0, 350.0),
                    Point::new(350.0, 400.0),
                ])),
                Box::new(Line::new(Point::new(350.0, 400.0), Point::new(50.0, 600.0))),
            ],
        };

        let (tx, rx) = channel();

        Self {
            open_painting_win: false,
            open_settings_win: true,

            has_changed: true,
            selected_curve_kind: CurveKind::default(),
            parametric_curve: (String::default(), String::default()),
            remove_idx: String::default(),
            compression: None,
            n_sample: N_SAMPLE,
            live_mode: false,
            force_compute_fft: false,
            num_harmonics: 5,
            animation_tick: None,
            animation_pause: false,
            animation_speed: 0.001,
            booting_app: true,

            drawing_shape: default_shape,
            cached_reconstructed_shape: egui::Shape::Noop,
            drawing_rect: None,
            plotting_rect: None,
            fft_result: None,

            painting_lines: vec![],
            painting_stroke: Stroke::new(1.0, Color32::from_rgb(25, 200, 100)),
            painting_rect: None,
            painting_error: String::default(),

            tx,
            rx,
            file: None,
        }
    }
}

// Helpers
impl SilineApp {
    pub fn compute_fft_reconstruction_and_cache(&mut self, to_screen: egui::emath::RectTransform) {
        self.fft_result = None;

        match self.drawing_shape.compute_reconstructed_shape(
            self.n_sample,
            to_screen,
            self.compression,
        ) {
            Ok(rs) => {
                self.cached_reconstructed_shape = egui::Shape::Path(PathShape::line(
                    rs.reconstructed_points.clone(),
                    Stroke::new(2.0, Color32::YELLOW),
                ));

                self.fft_result = Some(Ok(rs));
            }
            Err(why) => self.fft_result = Some(Err(why)),
        };

        self.has_changed = false;
        self.force_compute_fft = false;
    }
}

// Drawing
impl SilineApp {
    /// Called once before the first frame.
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        // This is also where you can customize the look and feel of egui using
        // `cc.egui_ctx.set_visuals` and `cc.egui_ctx.set_fonts`.

        // Load previous app state (if any).
        // Note that you must enable the `persistence` feature for this to work.
        Default::default()
    }

    pub fn draw_shape(&mut self, ui: &mut Ui) -> egui::Response {
        let (response, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
        if self.booting_app
            && let Ok(c) = PaintedCurve::from_parametric(DEFAULT_CURVES[0], response.rect)
        {
            self.drawing_shape.curves.clear();
            self.drawing_shape.add_curve(Box::new(c));
            self.drawing_shape.make_closed();
            self.has_changed = true;
            self.booting_app = false;
        }

        let control_point_radius = 8.0;
        let to_screen = emath::RectTransform::from_to(
            Rect::from_min_size(Pos2::ZERO, response.rect.size()),
            response.rect,
        );
        self.drawing_rect = Some(response.rect);

        let mut mark_for_addition = None;
        let mut mark_for_deletion = None;

        let mut linked_point: Option<Point> = None;
        let control_point_shapes: Vec<egui::Shape> = self
            .drawing_shape
            .curves
            .iter_mut()
            .flat_map(|e| {
                let raw_points = e.get_mut_points();
                let shape_len = raw_points.len();

                raw_points
                    .into_iter()
                    .enumerate()
                    .map(move |(i, x)| (x, i == shape_len - 1))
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
                    if x != 0.0 || y != 0.0 {
                        self.has_changed = true;
                    }

                    Point::new(x as f64, y as f64)
                };
                *point = {
                    let Pos2 { x, y } = to_screen.from().clamp(to_pos2(*point));
                    Point::new(x as f64, y as f64)
                };

                let point_in_screen = to_screen.transform_pos(to_pos2(*point));
                let stroke = ui.style().interact(&point_interaction).fg_stroke;

                if is_last {
                    linked_point = Some(*point)
                }

                Some(egui::Shape::circle_stroke(
                    point_in_screen,
                    control_point_radius,
                    stroke,
                ))
            })
            .collect();

        painter.add(self.drawing_shape.clone());
        painter.extend(control_point_shapes);

        self.drawing_shape
            .handle_edit(mark_for_addition, mark_for_deletion);
        if mark_for_addition.is_some() || mark_for_deletion.is_some() {
            self.has_changed = true;
        }

        response
    }

    pub fn plot_reconstruction(&mut self, ui: &mut Ui) -> egui::Response {
        let (response, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
        self.plotting_rect = Some(response.rect);

        if let Some(vrect) = self.drawing_rect {
            let to_screen = emath::RectTransform::from_to(vrect, response.rect);

            // re compute cache
            if (self.live_mode && self.has_changed) || self.force_compute_fft {
                self.animation_tick = None;
                self.compute_fft_reconstruction_and_cache(to_screen);
            }

            // display static cache if not animated
            if self.animation_tick.is_none() {
                painter.add(self.cached_reconstructed_shape.clone());
            }

            self.handle_epicycle_animation(ui, to_screen);
        }

        response
    }

    fn handle_epicycle_animation(&mut self, ui: &mut Ui, to_screen: emath::RectTransform) {
        // data extraction
        let tick = match self.animation_tick.as_mut() {
            Some(t) if (0.0..=1.0).contains(t) => t,
            _ => {
                self.animation_tick = None;
                return;
            }
        };

        let (mut reconstructed_points, harmonics) = match &self.fft_result {
            Some(Ok(rs)) => (rs.reconstructed_points.clone(), &rs.harmonics),
            _ => {
                self.animation_tick = None;
                return;
            }
        };

        let mut offset = to_screen.transform_pos(Pos2::ZERO);

        let truncate_len = (*tick * (reconstructed_points.len() as f64)).floor() as usize;
        reconstructed_points.truncate(truncate_len);

        // partial reconstructed shape.
        let partial_shape = egui::Shape::Path(PathShape::line(
            reconstructed_points,
            egui::epaint::PathStroke::new(2.0, Color32::RED),
        ));

        // epicycles
        let mut circles: Vec<egui::Shape> = vec![];
        let mut lines: Vec<egui::Shape> = vec![];

        let span = if self.drawing_shape.is_closed() {
            1.0
        } else {
            0.5
        };

        for (f, c) in harmonics {
            let r = c.norm();
            let current_value = {
                let cv =
                    *c * Complex::cis(2.0 * std::f64::consts::PI * (*f as f64) * (*tick) * span);
                vec2(cv.re as f32, cv.im as f32)
            };

            let circle =
                egui::Shape::circle_stroke(offset, r as f32, Stroke::new(1.0, Color32::DARK_GRAY));
            let line = egui::Shape::line_segment(
                [offset, offset + current_value],
                Stroke::new(1.0, Color32::WHITE),
            );

            offset += current_value;

            circles.push(circle);
            lines.push(line);
        }

        ui.painter().add(partial_shape);
        ui.painter().extend(circles);
        ui.painter().extend(lines);

        if !self.animation_pause {
            *tick += self.animation_speed;
            ui.request_repaint();
        }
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
            .default_pos(pos2(ui.available_width() - 550.0, 10.0))
            .show(ui, |ui| {
                ui.label("Paint with your mouse/touch!");
                if !self.painting_error.is_empty() {
                    ui.label(RichText::new(&self.painting_error).color(Color32::RED));
                }
                self.ui_control(ui);
                egui::Frame::canvas(ui.style()).show(ui, |ui| {
                    self.ui_content(ui);
                });
            });
    }

    pub fn settings_view(&mut self, ui: &mut Ui) {
        egui::Window::new("𐆌 Siline 𐆌")
            .open(&mut self.open_settings_win.clone())
            .resizable([true, true]) // resizable so we can shrink if the text edit grows
            .vscroll(true)
            .default_width(280.0)
            .default_height(480.0)
            .default_pos(pos2(ui.available_width() - 290.0, 10.0))
            .constrain_to(ui.available_rect_before_wrap())
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("Welcome to Siline!")
                            .font(egui::FontId::proportional(24.0))
                            .color(Color32::WHITE),
                    );
                });

                ui.label("Double click on a control point to delete it.");
                ui.label("Right click on a spline control point to add a new control point.");
                ui.separator();

                // curve option
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("curve_kind_combo")
                        .selected_text(self.selected_curve_kind.label())
                        .show_ui(ui, |ui| {
                            for kind in CurveKind::ALL {
                                ui.selectable_value(
                                    &mut self.selected_curve_kind,
                                    kind,
                                    kind.label(),
                                );
                            }
                        });

                    if ui.button("Add").clicked() {
                        match self.selected_curve_kind {
                            CurveKind::PaintedShape => self.open_painting_win = true,
                            _ => self
                                .drawing_shape
                                .add_default_curve(self.selected_curve_kind),
                        }

                        self.has_changed = true;
                    }
                    ui.toggle_value(&mut self.open_painting_win, "🖊️ Painting");
                });

                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            let label = ui.label("x(t)");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.parametric_curve.0)
                                    .hint_text("sin(t)^3"),
                            )
                            .labelled_by(label.id);
                        });

                        ui.horizontal(|ui| {
                            let label = ui.label("y(t)");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.parametric_curve.1)
                                    .hint_text("(13*cos(t)-5*cos(2*t)-2*cos(3*t)-cos(4*t))/16"),
                            )
                            .labelled_by(label.id);
                        });
                    });

                    ui.vertical(|ui| {
                        if ui.button("Add parametric").clicked()
                            && let Some(drect) = self.drawing_rect
                            && let Ok(c) = PaintedCurve::from_parametric(
                                (&self.parametric_curve.0, &self.parametric_curve.1),
                                drect,
                            )
                        {
                            self.drawing_shape.curves.clear();
                            self.drawing_shape.add_curve(Box::new(c));
                            self.has_changed = true;
                        }
                        if ui.button("Random parametric").clicked()
                            && let Some(drect) = self.drawing_rect
                        {
                            let curve = DEFAULT_CURVES[fastrand::usize(..DEFAULT_CURVES.len())];
                            if let Ok(c) = PaintedCurve::from_parametric(curve, drect) {
                                self.drawing_shape.curves.clear();
                                self.drawing_shape.add_curve(Box::new(c));
                                self.parametric_curve = (curve.0.to_string(), curve.1.to_string());
                                self.has_changed = true;
                            }
                        }
                    });
                });

                if ui.button("Close shape").clicked() {
                    self.drawing_shape.make_closed();
                    self.has_changed = true;
                }

                ui.separator();

                // manage curves
                ui.horizontal(|ui| {
                    ui.label(format!("Curves: {}", self.drawing_shape.curves_len()));
                    if ui.button("Clear shape").clicked() {
                        self.drawing_shape.curves.clear();
                        self.has_changed = true;
                    }
                });
                if !self.drawing_shape.curves.is_empty() {
                    ui.horizontal(|ui| {
                        ui.label("Remove ith curve");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.remove_idx)
                                .hint_text("Curve index"),
                        );
                        if ui.button("Remove").clicked() {
                            if let Ok(i) = self.remove_idx.parse::<usize>()
                                && i < self.drawing_shape.curves_len()
                            {
                                self.drawing_shape.curves.remove(i);
                            }
                            self.remove_idx = String::default();
                            self.has_changed = true;
                        }
                    });
                }

                ui.separator();

                // fft controls
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("FFT")
                            .font(egui::FontId::proportional(16.0))
                            .color(Color32::WHITE),
                    );
                });
                if let Some(Err(why)) = &self.fft_result {
                    ui.label(RichText::new(why).color(Color32::RED));
                }

                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.live_mode, "Live Mode");
                    if !self.live_mode && ui.button("Compute FFT").clicked() {
                        self.force_compute_fft = true
                    }
                });

                ui.horizontal(|ui| {
                    let label = ui.label("Number of sample:");
                    let drag = ui
                        .add(
                            egui::DragValue::new(&mut self.n_sample)
                                .speed(1.0)
                                .range(0..=10_000),
                        )
                        .labelled_by(label.id);
                    if drag.changed() {
                        self.compression = None;
                        self.has_changed = true;
                    }
                });

                // fft compression
                let compression =
                    ui.checkbox(&mut self.compression.is_some(), "Enable compression");
                if compression.clicked() {
                    self.compression = match self.compression {
                        Some(_) => None,
                        None => Some((self.n_sample / 2, 1000)),
                    };
                    self.has_changed = true;
                }

                #[allow(non_snake_case)]
                if let Some((M, K)) = self.compression.as_mut() {
                    ui.horizontal(|ui| {
                        let label = ui.label("M:");
                        let slider = ui
                            .add(
                                egui::Slider::new(M, 0..=self.n_sample)
                                    .prefix("Keeping the ")
                                    .suffix(" largest amplitude.")
                                    .step_by(1.0),
                            )
                            .labelled_by(label.id);
                        if slider.changed() {
                            self.has_changed = true;
                        }
                    });

                    let (freq_bound, amp_bound) = match &self.fft_result {
                        Some(Ok(fft_res)) => fft_res.largest,
                        _ => (1_000_000, 1000.0),
                    };
                    ui.horizontal(|ui| {
                        let label = ui.label("K:");
                        let slider = ui
                            .add(
                                egui::Slider::new(K, 0..=freq_bound)
                                    .prefix("Keeping frequencies |k| <= ")
                                    .suffix(" Hz")
                                    .step_by(1.0),
                            )
                            .labelled_by(label.id);
                        if slider.changed() {
                            self.has_changed = true;
                        }
                    });

                    ui.label(format!("Largest amplitude is {amp_bound:.2}"));
                    ui.label(format!("Largest frequency is {freq_bound} Hz"));
                }

                // display main harmonics
                ui.collapsing("Click to see the main harmonics", |ui| {
                    ui.add(
                        egui::DragValue::new(&mut self.num_harmonics)
                            .prefix("Displaying ")
                            .suffix(" harmonics.")
                            .range(0..=self.n_sample)
                            .speed(1),
                    );

                    let main_harmonics = {
                        let mh = self.fft_result.as_ref().and_then(|res| {
                            res.as_ref()
                                .map(|rs| {
                                    let max_idx = self.num_harmonics.min(rs.harmonics.len());
                                    rs.harmonics.get(0..max_idx)
                                })
                                .ok()
                        });
                        match mh {
                            Some(Some(fft_res)) => fft_res,
                            Some(None) => {
                                ui.label("Not enough terms");
                                return;
                            }
                            _ => {
                                ui.label("💡 Compute the FFT first!");
                                return;
                            }
                        }
                    };

                    // table
                    let headers = ["Frequency", "Amplitude", "Phase (rad)"];
                    egui_extras::TableBuilder::new(ui)
                        .striped(true)
                        .resizable(true)
                        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                        .columns(egui_extras::Column::auto().at_least(80.0), 2)
                        .column(egui_extras::Column::remainder())
                        .header(22.0, |mut header| {
                            for title in headers {
                                header.col(|ui| {
                                    ui.strong(title);
                                });
                            }
                        })
                        .body(|body| {
                            body.rows(18.0, main_harmonics.len(), |mut row| {
                                let (f, c) = &main_harmonics[row.index()];
                                row.col(|ui| {
                                    ui.label(format!("{} Hz", f));
                                });
                                row.col(|ui| {
                                    ui.label(format!("{:.2}", c.norm()));
                                });
                                row.col(|ui| {
                                    ui.label(format!("{:.2}", c.arg()));
                                });
                            });
                        });

                    // dancing strings
                    egui::Frame::canvas(ui.style()).show(ui, |ui| {
                        if main_harmonics.is_empty() {
                            return;
                        }
                        ui.request_repaint();
                        let time = ui.input(|i| i.time);

                        let desired_size = ui.available_width() * vec2(1.0, 0.35);
                        let (_id, rect) = ui.allocate_space(desired_size);

                        let to_screen = emath::RectTransform::from_to(
                            Rect::from_x_y_ranges(0.0..=1.0, -1.0..=1.0),
                            rect,
                        );

                        let largest_amp = main_harmonics
                            .iter()
                            .find(|(f, _)| *f != 0)
                            .map(|(_, c)| c.norm())
                            .unwrap_or(main_harmonics[0].1.norm());

                        let mut shapes = vec![];
                        for (f, c) in main_harmonics {
                            let mode = *f as f64;
                            if mode == 0.0 {
                                continue;
                            }

                            let n = 120;
                            let speed = 1.5;

                            let points: Vec<Pos2> = (0..=n)
                                .map(|i| {
                                    let t = i as f64 / (n as f64);
                                    let amp = (time * speed * mode).sin() * mode.signum();
                                    let y = (c.norm() / largest_amp)
                                        * amp
                                        * (t * core::f64::consts::TAU * 0.5 * mode).sin();
                                    to_screen * pos2(t as f32, y as f32)
                                })
                                .collect();

                            shapes.push(egui::Shape::line(
                                points,
                                egui::epaint::PathStroke::new(1.5, Color32::WHITE),
                            ));
                        }

                        ui.painter().extend(shapes);
                    });
                });

                match self.animation_tick {
                    Some(tick) => {
                        ui.horizontal(|ui| {
                            ui.label(format!("{}%", (tick * 100.0).floor() as usize));

                            let pause_status = if self.animation_pause {
                                "Resume"
                            } else {
                                "Pause"
                            };
                            ui.toggle_value(&mut self.animation_pause, pause_status);
                            if ui.button("Stop").clicked() {
                                self.animation_tick = None;
                            }

                            let label = ui.label("Speed:");
                            ui.add(
                                egui::Slider::new(&mut self.animation_speed, 1e-6..=0.01)
                                    .suffix(" %/frame")
                                    .step_by(1e-5)
                                    .drag_value_speed(0.1),
                            )
                            .labelled_by(label.id);
                        });
                    }
                    None => {
                        if ui.button("See the epicycles animation").clicked() {
                            self.animation_tick = Some(0.0);
                        }
                    }
                }

                ui.separator();

                // save and export options
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("Import")
                            .font(egui::FontId::proportional(16.0))
                            .color(Color32::WHITE),
                    );
                    if ui.button("Open file (.fs or .app)...").clicked() {
                        let tx = self.tx.clone();
                        let ctx = ui.ctx().clone();
                        // Create the dialog on the UI thread (macOS needs this)
                        let dialog = rfd::AsyncFileDialog::new().pick_file();
                        spawn(async move {
                            if let Some(file) = dialog.await {
                                let bytes = file.read().await;
                                let _ = tx.send((file.file_name(), bytes));
                                ctx.request_repaint(); // wake the UI up
                            }
                        });
                    }
                });

                ui.separator();

                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("Save and export")
                            .font(egui::FontId::proportional(16.0))
                            .color(Color32::WHITE),
                    );
                });

                ui.horizontal(|ui| {
                    if ui.button("Export drawing").clicked() {
                        let bytes = self.drawing_shape.to_file();
                        let ctx = ui.ctx().clone();

                        // Create the dialog on the UI thread (macOS needs this)
                        let dialog = rfd::AsyncFileDialog::new()
                            .set_file_name("export.app")
                            .save_file();

                        spawn(async move {
                            // None means the user cancelled
                            if let Some(file) = dialog.await {
                                let _ = file.write(&bytes).await.map_err(|e| e.to_string());
                                ctx.request_repaint();
                            }
                        });
                    }

                    if ui.button("Export FFT").clicked()
                        && let Some(Ok(rs)) = &self.fft_result
                    {
                        let bytes = rs.to_file(
                            self.drawing_shape.is_closed(),
                            self.n_sample,
                            self.compression,
                        );
                        let ctx = ui.ctx().clone();

                        // Create the dialog on the UI thread (macOS needs this)
                        let dialog = rfd::AsyncFileDialog::new()
                            .set_file_name("export.fs")
                            .save_file();

                        spawn(async move {
                            // None means the user cancelled
                            if let Some(file) = dialog.await {
                                let _ = file.write(&bytes).await.map_err(|e| e.to_string());
                                ctx.request_repaint();
                            }
                        });
                    }
                });
            });
    }
}

// Painting
impl SilineApp {
    pub fn ui_control(&mut self, ui: &mut egui::Ui) -> egui::Response {
        ui.horizontal(|ui| {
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
                let last_shape = self
                    .drawing_shape
                    .curves
                    .last()
                    .map(|e| e.get_points())
                    .unwrap_or_default();

                if let (Some(frect), Some(prect)) = (self.drawing_rect, self.painting_rect) {
                    let screen_tranform = emath::RectTransform::from_to(
                        Rect::from_min_size(Pos2::ZERO, prect.square_proportions()),
                        frect,
                    );

                    let curve_res = PaintedCurve::from_app(
                        self.painting_lines.clone(),
                        screen_tranform,
                        **last_shape.last().unwrap_or(&&Vector2D::default()),
                    );
                    match curve_res {
                        Ok(curve) => {
                            self.drawing_shape.add_curve(Box::new(curve));
                            self.painting_lines.clear();
                            self.painting_error = String::default();
                            self.has_changed = true;
                        }
                        Err(why) => self.painting_error = why,
                    }
                }
            }

            if ui.button("Clear Painting").clicked() {
                self.painting_lines.clear();
                self.painting_error = String::default();
            }
            if ui.button("Cancel").clicked() {
                self.painting_lines.clear();
                self.open_painting_win = false;
                self.painting_error = String::default();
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
        // polling&logic
        if let Ok(file) = self.rx.try_recv() {
            self.file = Some(file);
        }

        if let Some((_, bytes)) = self.file.take()
            && bytes.len() >= 56
        /* min file size */
        {
            let mut r = Cursor::new(&bytes);

            // read format
            let mut magic = [0u8; 4];
            let _ = r.read_exact(&mut magic);
            match &magic {
                b"SHAP" => {
                    // .app file
                    if let Ok(s) = Shape::from_file(&bytes) {
                        self.drawing_shape = s;
                    }
                }
                b"HARM" => {
                    // in .fs (fourier series) file
                    if let (Some(vrect), Some(prect)) = (self.drawing_rect, self.plotting_rect) {
                        let to_screen = emath::RectTransform::from_to(vrect, prect);

                        // .fs file
                        if let Ok(rs) = ReconstructedShape::from_file(&bytes, to_screen) {
                            self.cached_reconstructed_shape = egui::Shape::Path(PathShape::line(
                                rs.reconstructed_points.clone(),
                                Stroke::new(2.0, Color32::YELLOW),
                            ));

                            self.live_mode = false;
                            self.drawing_shape.curves.clear();
                            self.has_changed = false;
                            self.fft_result = Some(Ok(rs));
                        }
                    }
                }
                _ => {}
            }
        }

        // UI
        self.settings_view(ui);
        self.painting_view(ui);

        egui::CentralPanel::default().show(ui, |ui| {
            let rect = ui.available_rect_before_wrap();

            ui.columns(2, |columns| {
                self.draw_shape(&mut columns[0]);
                self.plot_reconstruction(&mut columns[1]);
            });

            ui.painter().vline(
                rect.center().x,
                rect.y_range(),
                ui.visuals().widgets.noninteractive.bg_stroke,
            );
        });
    }
}
