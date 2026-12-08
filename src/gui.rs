use crate::{bench::Bench, shot::Shot};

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
            self.display_events(ui);
            self.display_result(ui);
        });
    }
}
