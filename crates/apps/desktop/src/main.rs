//! `yggdrasil`: the desktop app. Opens the main window.

mod domains {
    pub mod window;
}

use domains::window::{DesktopApp, window_options};

fn main() -> eframe::Result {
    eframe::run_native(
        "Yggdrasil",
        window_options(),
        Box::new(|_creation| Ok(Box::new(DesktopApp))),
    )
}
