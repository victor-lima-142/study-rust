mod ui;
mod monitor;

use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow};

const APP_ID: &str = "com.systemmonitor.app";

fn main() {
    let app = Application::builder()
        .application_id(APP_ID)
        .build();

    app.connect_activate(build_ui);
    app.run();
}

fn build_ui(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("System Monitor")
        .default_width(600)
        .default_height(500)
        .build();

    let content = ui::create_ui(&window);
    window.set_child(Some(&content));
    window.present();
}