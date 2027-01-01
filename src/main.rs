mod device;
mod ui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([850.0, 620.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Generically",
        options,
        Box::new(|cc| {
            ui::apply_material_theme(&cc.egui_ctx);
            Ok(Box::<ui::GenericallyApp>::default())
        }),
    )
}
