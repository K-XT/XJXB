#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agent_demo;
mod agent_smart;
mod commands;
mod knowledge_exchange;
mod llm;
mod model;
mod workbuddy;

use std::path::PathBuf;

use tauri::Manager;

use crate::commands::{
    AppState, bootstrap, clear_external_agent, commit_all_previews, commit_preview,
    create_knowledge_point, create_node, data_path_for, delete_node, dismiss_preview,
    export_knowledge_capsule, export_tree, external_agent_status, ingest_poll, ingest_status,
    llm_config_clear_key, llm_config_get, llm_config_save, llm_test_connection, move_node,
    parse_file, pick_files_and_parse, rate_review, rename_node, reset_data, restart_ingest,
    run_agent, scan_gaps, sync_external_agent, workbuddy_analyze_material, workbuddy_config_save,
    workbuddy_create_task, workbuddy_extract_knowledge, workbuddy_get_task, workbuddy_list_tasks,
    workbuddy_login, workbuddy_logout, workbuddy_model_save, workbuddy_models, workbuddy_profile,
    workbuddy_qr_cancel, workbuddy_qr_poll, workbuddy_qr_start, workbuddy_redeem, workbuddy_status,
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
            reset_data,
            llm_config_get,
            llm_config_save,
            llm_config_clear_key,
            llm_test_connection,
            workbuddy_status,
            workbuddy_config_save,
            workbuddy_login,
            workbuddy_qr_start,
            workbuddy_qr_poll,
            workbuddy_qr_cancel,
            workbuddy_logout,
            workbuddy_profile,
            workbuddy_models,
            workbuddy_model_save,
            workbuddy_analyze_material,
            workbuddy_extract_knowledge,
            workbuddy_create_task,
            workbuddy_list_tasks,
            workbuddy_get_task,
            workbuddy_redeem,
            export_knowledge_capsule,
            external_agent_status,
            sync_external_agent,
            clear_external_agent
        ])
        .run(tauri::generate_context!())
        .expect("Tauri application failed to start");
}
