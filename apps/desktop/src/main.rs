#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agent_demo;
mod commands;
mod model;

use std::path::PathBuf;

use tauri::Manager;

use crate::commands::{
    AppState, bootstrap, commit_all_previews, commit_preview, data_path_for, dismiss_preview,
    parse_file, rate_review, reset_demo, run_agent,
};

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| PathBuf::from(".stellar-companion"));
            let data_path = data_path_for(&app_data_dir);
            app.manage(AppState::load_or_seed(data_path));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            bootstrap,
            parse_file,
            dismiss_preview,
            commit_preview,
            commit_all_previews,
            rate_review,
            run_agent,
            reset_demo
        ])
        .run(tauri::generate_context!())
        .expect("Tauri application failed to start");
}
