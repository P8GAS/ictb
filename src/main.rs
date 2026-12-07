mod bench;
mod shoot;

use eframe::{egui, run_native};

use crate::{bench::Bench, shoot::Shoot};

fn main() -> eframe::Result<()> {
    run_native(
        "Shooting simulator",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size((800.0, 400.0)),
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(Simulator::new(cc)))),
    )
}

struct Simulator {
    result: Option<f32>,
}

impl Simulator {
    fn new(_cc: &eframe::CreationContext<'_>) -> Simulator {
        Simulator { result: None }
    }
}

impl eframe::App for Simulator {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("simulator");
            if ui.button("Start Bench").clicked() {
                let shoot: Shoot = Shoot::new(2.1, 4.5, 7.24, 3.048).unwrap();
                let bench: Bench = Bench::new(10000, shoot);

                self.result = Some(bench.run());
            }
            if let Some(p) = self.result {
                ui.label(format!("{:.1} % de swish", p * 100.0));
            }
        });
    }
}
