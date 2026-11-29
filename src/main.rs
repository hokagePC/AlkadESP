
use eframe::egui;

struct Player {
    name: String,
    distance: f32,
    x: f32,
    y: f32,
}

struct AlkadESP {
    esp: bool,
    boxes: bool,
    names: bool,
    distances: bool,
    players: Vec<Player>,
}

impl Default for AlkadESP {
    fn default() -> Self {
        Self {
            esp: true,
            boxes: true,
            names: true,
            distances: true,
            players: vec![
                Player {
                    name: "Player_01".into(),
                    distance: 25.0,
                    x: 180.0,
                    y: 140.0,
                },
                Player {
                    name: "Player_02".into(),
                    distance: 56.0,
                    x: 380.0,
                    y: 220.0,
                },
                Player {
                    name: "Player_03".into(),
                    distance: 87.0,
                    x: 520.0,
                    y: 110.0,
                },
            ],
        }
    }
}

impl eframe::App for AlkadESP {
    fn update(
        &mut self,
        ctx: &egui::Context,
        _frame: &mut eframe::Frame,
    ) {
        egui::SidePanel::left("menu")
            .default_width(190.0)
            .show(ctx, |ui| {
                ui.heading("ALKAD ESP");
                ui.separator();

                ui.checkbox(&mut self.esp, "ESP");
                ui.checkbox(&mut self.boxes, "Box ESP");
                ui.checkbox(&mut self.names, "Player Names");
                ui.checkbox(&mut self.distances, "Distance");

                ui.separator();
                ui.label("Demo players:");

                for player in &self.players {
                    ui.label(format!(
                        "{} - {:.0}m",
                        player.name,
                        player.distance
                    ));
                }
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            let painter = ui.painter();
            let rect = ui.max_rect();

            painter.rect_filled(
                rect,
                0.0,
                egui::Color32::from_rgb(18, 20, 25),
            );

            if self.esp {
                for player in &self.players {
                    let pos = egui::pos2(
                        rect.left() + player.x,
                        rect.top() + player.y,
                    );

                    let box_rect = egui::Rect::from_center_size(
                        pos,
                        egui::vec2(45.0, 90.0),
                    );

                    if self.boxes {
                        painter.rect_stroke(
                            box_rect,
                            0.0,
                            egui::Stroke::new(
                                2.0,
                                egui::Color32::GREEN,
                            ),
                            egui::StrokeKind::Outside,
                        );
                    }

                    if self.names {
                        painter.text(
                            pos - egui::vec2(0.0, 55.0),
                            egui::Align2::CENTER_CENTER,
                            &player.name,
                            egui::FontId::proportional(14.0),
                            egui::Color32::WHITE,
                        );
                    }

                    if self.distances {
                        painter.text(
                            pos + egui::vec2(0.0, 55.0),
                            egui::Align2::CENTER_CENTER,
                            format!("{:.0}m", player.distance),
                            egui::FontId::proportional(13.0),
                            egui::Color32::LIGHT_BLUE,
                        );
                    }
                }
            }
        });

        ctx.request_repaint();
    }
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "ALKAD ESP",
        options,
        Box::new(|_cc| Ok(Box::new(AlkadESP::default()))),
    )
                          }
