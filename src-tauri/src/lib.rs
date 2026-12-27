mod commands;
mod db;
mod error;
mod game;
mod saves;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let db = db::Database::open(&app.path().app_data_dir()?.join("starsector-utils.db"))?;
            app.manage(db);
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
            commands::game_data::find_install_folder,
            commands::game_data::get_setup,
            commands::game_data::load_game_data,
            commands::game_data::set_install_folder,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
