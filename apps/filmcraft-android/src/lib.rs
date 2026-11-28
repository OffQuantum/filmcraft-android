//! Native Android host for the shared FilmCraft engine and editor UI.
//! The first milestone is launching and editing the built-in demo, not a full mobile release.
#![cfg(target_os = "android")]

use filmcraft_engine::{Session, autosave::{self, AutosaveConfig}};
use filmcraft_ui_egui::FilmcraftApp;
use winit::platform::android::activity::AndroidApp;

// SAFETY: android-activity calls this exported Rust ABI symbol with its own AndroidApp.
// No unsafe operations are performed in the entry point.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
fn android_main(android_app: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_tag("FilmCraftAndroid")
            .with_max_level(log::LevelFilter::Info),
    );
    let Some(data_dir) = android_app.internal_data_path() else {
        log::error!("Android did not supply a private application data directory");
        return;
    };
    let data_dir = data_dir.join("filmcraft");
    if let Err(error) = std::fs::create_dir_all(&data_dir) {
        log::error!("Cannot create private data directory: {error}");
        return;
    }
    if autosave::default_data_dir().as_ref() != Some(&data_dir) {
        if let Err(error) = autosave::set_data_dir_override(data_dir.clone()) {
            log::error!("Cannot select private data directory: {error}");
            return;
        }
    }

    let options = eframe::NativeOptions {
        android_app: Some(android_app),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    let result = eframe::run_native(
        "FilmCraft Android (experimental)",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_embed_viewports(true);
            filmcraft_ui_egui::framework::install_headless(&cc.egui_ctx);
            let mut session = Session::default();
            if let Err(error) = session.start_autosave(AutosaveConfig::new(data_dir.clone())) {
                log::warn!("Autosave unavailable: {error}");
            }
            if session.recovery_candidates().is_empty() {
                if let Err(error) = session.execute("file.openDemoProject", serde_json::json!({})) {
                    log::warn!("Demo project unavailable: {error}");
                }
            }
            let mut app = FilmcraftApp::new(session);
            app.disable_updates();
            if let Some(state) = cc.wgpu_render_state.clone() {
                app.set_wgpu(state);
            }
            app.ui.status = "Experimental Android port: system file picker and audio are not connected yet.".into();
            log::info!("FilmCraft native editor created");
            Ok(Box::new(app))
        }),
    );
    if let Err(error) = result {
        log::error!("Native editor failed: {error}");
    }
}
