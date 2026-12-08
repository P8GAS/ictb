mod bench;
mod gui;
mod shot;

use eframe::{egui, run_native};

use gui::Gui;

fn main() -> eframe::Result<()> {
    run_native(
        "Shooting simulator",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size((800.0, 400.0)),
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(Gui::new(cc)))),
    )
}
