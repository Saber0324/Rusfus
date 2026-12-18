use eframe::{App, CreationContext, Frame, NativeOptions, run_native};
use egui::{CentralPanel, Ui};

#[derive(Default)]
struct Lufus;

fn main() -> eframe::Result {
    let native_options = NativeOptions::default();
    run_native(
        "Lufus",
        native_options,
        Box::new(|cc| Ok(Box::new(Lufus::new(cc)))),
    )
}

impl Lufus {
    fn new(_cc: &CreationContext<'_>) -> Self {
        Self
    }
}

impl App for Lufus {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        CentralPanel::default().show(ui, |ui| {
            ui.heading("Hello World!");
        });
    }
}
