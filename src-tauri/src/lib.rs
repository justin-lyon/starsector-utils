mod commands;
mod db;
mod error;
mod game;
mod saves;

use tauri::{App, AppHandle, Manager, WebviewWindowBuilder};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
use tauri_plugin_log::{RotationStrategy, TimezoneStrategy};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    log_panics();
    tauri::Builder::default()
        // This has to come first, so a second copy closes before it does anything.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _folder| {
            show_window(app)
        }))
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .timezone_strategy(TimezoneStrategy::UseLocal)
                .max_file_size(1_000_000)
                .rotation_strategy(RotationStrategy::KeepOne)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            log::info!("Mothballed {}", app.package_info().version);
            if let Err(error) = open(app) {
                log::error!("The app couldn't open: {error}");
                explain(app.handle(), &error);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::campaigns::list_campaigns,
            commands::campaigns::read_campaign,
            commands::favorites::list_favorite_ships,
            commands::favorites::set_favorite_ship,
            commands::fittings::delete_fitting,
            commands::fittings::list_drafts,
            commands::fittings::list_fittings,
            commands::fittings::save_draft,
            commands::fittings::save_fittings,
            commands::fleets::delete_fleet,
            commands::fleets::list_fleets,
            commands::fleets::save_fleet,
            commands::fleets::save_fleet_order,
            commands::game_data::find_install_folder,
            commands::game_data::get_setup,
            commands::game_data::load_game_data,
            commands::game_data::set_install_folder,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// Open the database, then the window. The window's commands all need the
/// database, so `tauri.conf.json` leaves creating the window to this.
fn open(app: &App) -> error::Result<()> {
    let folder = app.path().app_data_dir()?;
    let file = folder.join("mothballed.db");
    db::copy_from_starsector_utils(
        &folder.with_file_name("io.jlyon.starsector-utils/starsector-utils.db"),
        &file,
    )?;
    let db = db::Database::open(&file)?;
    app.manage(db);
    for config in &app.config().app.windows {
        WebviewWindowBuilder::from_config(app, config)?.build()?;
    }
    Ok(())
}

/// Say why the app can't open, then close it.
fn explain(app: &AppHandle, error: &error::Error) {
    let handle = app.clone();
    app.dialog()
        .message(error.to_string())
        .title("Mothballed Can’t Open")
        .kind(MessageDialogKind::Error)
        .show(move |_| handle.exit(1));
}

/// Bring the window to the front, for when the app is opened a second time.
fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Put crashes in the log as well as the usual place.
fn log_panics() {
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        log::error!("Crashed: {panic}");
        log::logger().flush();
        usual(panic);
    }));
}
