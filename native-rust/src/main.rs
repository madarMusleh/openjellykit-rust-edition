mod app;
mod catalog;
mod processing;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([820.0, 560.0])
            .with_title("OpenJellyKit"),
        ..Default::default()
    };
    eframe::run_native(
        "OpenJellyKit",
        options,
        Box::new(|creation| Ok(Box::new(app::OpenJellyKitApp::new(creation)))),
    )
}
