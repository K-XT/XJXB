#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agent_demo;
mod commands;
mod model;

use std::path::PathBuf;

use tauri::Manager;

use crate::commands::{
    AppState, bootstrap, commit_all_previews, commit_preview, create_knowledge_point, create_node,
    data_path_for, delete_node, dismiss_preview, export_tree, ingest_poll, ingest_status,
    move_node, parse_file, pick_files_and_parse, rate_review, rename_node, reset_data,
    restart_ingest, run_agent, scan_gaps,
};

fn demo_dir_from_args() -> Option<PathBuf> {
    if cfg!(not(feature = "demo-fixtures")) {
        return None;
    }
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if let Some(value) = arg.strip_prefix("--demo-dir=") {
            return Some(PathBuf::from(value));
        }
        if arg == "--demo-dir" {
            return args.next().map(PathBuf::from);
        }
    }
    std::env::var_os("SC_DESKTOP_DEMO_DIR").map(PathBuf::from)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| PathBuf::from(".stellar-companion"));
            let demo_dir = demo_dir_from_args();
            let data_path = data_path_for(&app_data_dir, demo_dir.is_some());
            app.manage(AppState::load_or_prepare(data_path, demo_dir));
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
            ingest_status,
            restart_ingest,
            ingest_poll,
            pick_files_and_parse,
            scan_gaps,
            export_tree,
            create_node,
            create_knowledge_point,
            rename_node,
            move_node,
            delete_node,
            reset_data
        ])
        .run(tauri::generate_context!())
        .expect("Tauri application failed to start");
}
