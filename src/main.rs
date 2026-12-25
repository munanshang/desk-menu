#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
#[cfg(windows)]
mod autostart;
#[cfg(windows)]
mod hotkey;
mod icons;
mod model;
mod scanner;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod win;
mod yyb;
mod theme;
mod update;

use eframe::egui;

fn main() -> eframe::Result<()> {
    update::cleanup_stale_artifacts();

    let cfg = model::load_config();
    let startup_launch = std::env::args().any(|arg| arg == "--startup");
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("DESK MENU · 我的桌面")
        .with_decorations(false)
        .with_inner_size([1360.0, 860.0])
        .with_min_inner_size([960.0, 620.0])
        .with_icon(icons::app_icon_data())
        .with_visible(!startup_launch)
        .with_maximized(cfg.start_maximized);
    if cfg.always_on_top {
        viewport = viewport.with_always_on_top();
    }

    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };

    eframe::run_native(
        "DESK MENU · 我的桌面",
        options,
        Box::new(|cc| {
            setup_fonts(&cc.egui_ctx);
            Ok(Box::new(app::MenuApp::new(cc)))
        }),
    )
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let candidates = [
        "C:/Windows/Fonts/Deng.ttf",
        "C:/Windows/Fonts/simhei.ttf",
        "C:/Windows/Fonts/NotoSansSC-VF.ttf",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("chinese".to_owned(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .push("chinese".to_owned());
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .push("chinese".to_owned());
            break;
        }
    }
    ctx.set_fonts(fonts);
}
