use eframe::egui::{CentralPanel, Ui};
use eframe::{App, Frame};

/// The desktop app. Empty for now: the graph view will be drawn here.
pub struct DesktopApp;

impl App for DesktopApp {
    /// Called by eframe whenever the window needs a new frame. egui is immediate mode:
    /// the whole UI is described again on every frame.
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        CentralPanel::default().show(ui, |ui| {
            ui.heading("Yggdrasil");
            ui.label("The agent graph will grow here.");
        });
    }
}
