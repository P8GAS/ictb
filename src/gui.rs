use egui::{Pos2, Stroke, Vec2};

use crate::{bench::Bench, shot::RIM_RADIUS, shot::Shot};

pub struct Gui {
    result: Option<f32>,
    shot: Shot,
}

impl Gui {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Gui {
        Gui {
            result: None,
            shot: Shot::new(2.1, 4.5, 7.24, 3.048).expect("shooting parameters checked"),
        }
    }

    pub fn display_settings(&mut self, ui: &mut egui::Ui) {
        let rh: f32 = *self.shot.release_height();
        let hp: f32 = *self.shot.highest_point();
        let bd: f32 = *self.shot.basket_distance();

        if let Some(r) = setting_slider(ui, "Release height", rh, 1.0..=3.2) {
            self.shot.set_release_height(r);
        }

        if let Some(h) = setting_slider(ui, "Highest reached height", hp, 3.6..=7.0) {
            self.shot.set_highest_point(h);
        }

        if let Some(b) = setting_slider(ui, "Basket distance", bd, 0.3..=28.65) {
            self.shot.set_basket_distance(b);
        }
    }

    pub fn display_result(&self, ui: &mut egui::Ui) {
        if let Some(p) = self.result {
            ui.label(format!("{:.1} % de swish", p * 100.0));
        }
    }

    pub fn display_events(&mut self, ui: &mut egui::Ui) {
        if ui.button("release Bench").clicked() {
            let bench: Bench = Bench::new(10000, self.shot.clone());

            self.result = Some(bench.run());
        }
    }

    pub fn display_plot(&mut self, ui: &mut egui::Ui) {
        let size: Vec2 = egui::vec2(ui.available_width(), ui.available_height());
        let (response, painter) = ui.allocate_painter(size, egui::Sense::hover());
        let mut rect = response.rect.shrink(8.0);
        rect.min.x += 30.0; // just to be pretty
        rect.max.x -= 100.0; // set the rect.right() to the basket x

        let scale: f32 = (rect.width() / 16.0).min(rect.height() / 7.0);

        self.display_trajectory(&painter, rect, scale);
        self.display_basket(&painter, rect, scale);
    }

    pub fn display_trajectory(&mut self, painter: &egui::Painter, rect: egui::Rect, scale: f32) {
        let duration: f32 = self.shot.get_rising_time() + self.shot.get_falling_time();

        let parts: i32 = 50;

        for i in 0..=parts {
            let t: f32 = duration * (i as f32 / parts as f32);
            let (x, y) = self
                .shot
                .position_at(t, self.shot.get_vx(), self.shot.get_vy());
            let point: Pos2 = self.to_screen(x, y, scale, rect);

            painter.circle_filled(point, 2.5, egui::Color32::from_rgb(155, 255, 200));
        }
    }

    pub fn display_basket(&mut self, painter: &egui::Painter, rect: egui::Rect, scale: f32) {
        let front_rim: Pos2 = self.to_screen(
            *self.shot.basket_distance() - RIM_RADIUS,
            *self.shot.basket_height(),
            scale,
            rect,
        );

        let back_rim: Pos2 = self.to_screen(
            *self.shot.basket_distance() + RIM_RADIUS,
            *self.shot.basket_height(),
            scale,
            rect,
        );

        let stroke: Stroke = Stroke {
            width: (4.0),
            color: (egui::Color32::from_rgb(255, 105, 0)),
        };

        painter.line_segment([front_rim, back_rim], stroke);
    }

    pub fn to_screen(&mut self, x: f32, y: f32, scale: f32, rect: egui::Rect) -> Pos2 {
        egui::pos2(
            rect.right() + (x - self.shot.basket_distance()) * scale,
            rect.bottom() - y * scale,
        )
    }
}

fn setting_slider(
    ui: &mut egui::Ui,
    label: &str,
    mut value: f32,
    range: std::ops::RangeInclusive<f32>,
) -> Option<f32> {
    let slider = egui::Slider::new(&mut value, range)
        .text(label)
        .suffix(" m")
        .step_by(0.01);

    ui.add(slider).changed().then_some(value)
}

impl eframe::App for Gui {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            self.display_settings(ui);
            ui.horizontal(|ui| {
                self.display_events(ui);
                self.display_result(ui);
            });

            self.display_plot(ui);
        });
    }
}
