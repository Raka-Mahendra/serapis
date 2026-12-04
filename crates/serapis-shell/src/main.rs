//! The `serapis-shell` binary: open the one window.

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([420.0, 720.0])
            .with_min_inner_size([320.0, 480.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Serapis",
        options,
        Box::new(|_cc| Ok(Box::<serapis_shell::App>::default())),
    )
}
