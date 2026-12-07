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
        let mut height = *self.shot.highest_point();

        let hp_slider = egui::Slider::new(&mut height, 3.06..=6.0)
            .text("Highest point of the shot")
            .step_by(0.01);

        if ui.add(hp_slider).changed() {
            self.shot.set_highest_point(height);
        }
    }

    pub fn display_result(&self, ui: &mut egui::Ui) {
        if let Some(p) = self.result {
            ui.label(format!("{:.1} % de swish", p * 100.0));
        }
    }

    pub fn display_events(&mut self, ui: &mut egui::Ui) {
        if ui.button("Start Bench").clicked() {
            let bench: Bench = Bench::new(10000, self.shot.clone());

            self.result = Some(bench.run());
        }
    }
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
