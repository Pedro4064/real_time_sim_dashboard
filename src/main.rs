use eframe::egui::{self, Color32, Frame, Margin, Pos2, Shape, Stroke, Vec2};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(Vec2::new(800.0, 600.0)),
        ..Default::default()
    };

    eframe::run_native(
        "Egui Grid Example",
        options,
        Box::new(|_cc| Ok(Box::new(MyApp))),
    )
}

struct MyApp;

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // === Background color ===
        egui::CentralPanel::default()
            .frame(
                Frame::default()
                    .fill(Color32::from_rgb(0x17, 0x18, 0x1E))
                    .inner_margin(Margin::same(10)), // outer padding
            )
            .show(ctx, |ui| {
                let available = ui.available_size();
                let available_width = ui.available_width();
                let half_height = available.y / 2.0 - 5.0;

                // === First row: 4 widgets side by side ===
                egui::Grid::new("top_row")
                    .num_columns(4)
                    // .spacing([10.0, 10.0])
                    .show(ui, |ui| {
                        for i in 0..4 {
                            ui.group(|ui| {
                                ui.visuals_mut().widgets.noninteractive.bg_fill =
                                    Color32::from_rgb(0x28, 0x2E, 0x3A);
                                ui.set_height(half_height);

                                // === Widget #2 → Polar plot ===
                                if i == 1 {
                                    let (rect, _response) = ui.allocate_exact_size(
                                        // ui.available_size(),
                                        Vec2::new(available_width/3.0, half_height),
                                        egui::Sense::hover(),
                                    );

                                    let painter = ui.painter();
                                    let center = rect.center();
                                    let radius = rect.width().min(rect.height()) / 2.5;

                                    // Draw concentric circles
                                    for j in 1..=4 {
                                        painter.circle_stroke(
                                            center,
                                            radius * j as f32 / 4.0,
                                            Stroke::new(1.0, Color32::from_rgb(120, 120, 130)),
                                        );
                                    }

                                    // Draw radial lines (every 45°)
                                    for k in 0..8 {
                                        let angle = k as f32 * std::f32::consts::TAU / 8.0;
                                        let dir = Vec2::angled(angle);
                                        let end = center + dir * radius;
                                        painter.line_segment(
                                            [center, end],
                                            Stroke::new(1.0, Color32::from_rgb(120, 120, 130)),
                                        );
                                    }

                                    // Example data (polar values)
                                    let data = [0.7, 0.9, 0.5, 0.8, 0.6, 0.9, 0.4, 0.7];
                                    let points: Vec<Pos2> = data
                                        .iter()
                                        .enumerate()
                                        .map(|(i, &r)| {
                                            let angle = i as f32 * std::f32::consts::TAU / 8.0;
                                            let dir = Vec2::angled(angle);
                                            center + dir * (radius * r)
                                        })
                                        .collect();

                                    // Connect data points
                                    let mut closed = points.clone();
                                    closed.push(points[0]);
                                    painter.add(Shape::line(
                                        closed,
                                        Stroke::new(2.0, Color32::from_rgb(0, 200, 255)),
                                    ));
                                } else {
                                    ui.centered_and_justified(|ui| {
                                        ui.label(format!("Widget {}", i + 1));
                                    });
                                }
                            });
                        }
                        ui.end_row();
                    });

                ui.add_space(10.0);

                // === Second row: big widget ===
                ui.group(|ui| {
                    ui.visuals_mut().widgets.noninteractive.bg_fill =
                        Color32::from_rgb(0x28, 0x2E, 0x3A);
                    ui.set_height(half_height);
                    ui.centered_and_justified(|ui| {
                        ui.heading("Big Widget");
                    });
                });
            });
    }
}
