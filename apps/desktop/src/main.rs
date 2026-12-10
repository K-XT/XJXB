#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agent_demo;
mod agent_progress;
mod agent_runtime;
mod agent_smart;
mod commands;
mod e2e_config;
mod extraction_quality;
mod knowledge_exchange;
mod llm;
mod model;
mod ocr;
mod ocr_assets;
mod persistence;
mod response_style;
mod workbuddy;

use std::path::PathBuf;

use tauri::Manager;

use crate::commands::{
    AppState, agent_cancel, bootstrap, clear_external_agent, commit_all_previews, commit_preview,
    create_knowledge_point, create_node, data_path_for, delete_node, dismiss_preview,
    export_and_save, export_knowledge_capsule, export_tree, external_agent_status, ingest_poll,
    ingest_status, llm_config_clear_key, llm_config_get, llm_config_save, llm_test_connection,
    merge_knowledge_points, model_health, move_node, ocr_page_asset, parse_file,
    pick_files_and_parse, rate_review, rename_node, reset_data, response_style_questionnaire,
    restart_ingest, restore_knowledge_revision, restore_storage_backup, retry_preview_ocr,
    run_agent, save_response_style, scan_gaps, search_knowledge, set_preview_target_node,
    split_knowledge_point, storage_status, sync_external_agent, undo_last_change,
    update_knowledge_point, update_ocr_block, update_preview_candidate, verify_ocr_page,
    workbuddy_analyze_material, workbuddy_config_save, workbuddy_create_task,
    workbuddy_extract_knowledge, workbuddy_get_task, workbuddy_list_tasks, workbuddy_login,
    workbuddy_logout, workbuddy_model_save, workbuddy_models, workbuddy_profile,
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

fn requested_build_profile() -> Option<String> {
    let args = std::env::args().skip(1);
    for arg in args {
        if let Some(value) = arg.strip_prefix("--check-build-profile=") {
            return Some(value.to_owned());
        }
        if arg == "--check-build-profile" {
            return Some(String::new());
        }
    }
    None
}

fn print_build_profile(requested: &str) {
    let profile = if cfg!(feature = "e2e-seams") {
        "e2e-seams"
    } else {
        "production"
    };
    let payload = serde_json::json!({
        "requested": requested,
        "profile": profile,
        "e2eSeams": cfg!(feature = "e2e-seams"),
        "e2eRuntimeEnabled": e2e_config::runtime_enabled(),
    });
    println!("{payload}");
}

fn main() {
    if let Some(requested) = requested_build_profile() {
        print_build_profile(&requested);
        return;
    }
    #[allow(unused_mut)]
    let mut context = tauri::generate_context!();
    #[cfg(feature = "e2e-seams")]
    match e2e_config::app_directories_override() {
        Ok(Some(overrides)) => {
            context.config_mut().app.app_directories_override = Some(overrides);
        }
        Ok(None) => {}
        Err(message) => {
            eprintln!("E2E 目录配置无效：{message}");
            std::process::exit(2);
        }
    }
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
            ocr_page_asset,
            parse_file,
            dismiss_preview,
            set_preview_target_node,
            update_preview_candidate,
            update_ocr_block,
            verify_ocr_page,
            retry_preview_ocr,
            commit_preview,
            commit_all_previews,
            rate_review,
            response_style_questionnaire,
            save_response_style,
            storage_status,
            restore_storage_backup,
            undo_last_change,
            run_agent,
            agent_cancel,
            search_knowledge,
            ingest_status,
            restart_ingest,
            ingest_poll,
            pick_files_and_parse,
            scan_gaps,
            export_tree,
            export_and_save,
            create_node,
            create_knowledge_point,
            update_knowledge_point,
            restore_knowledge_revision,
            split_knowledge_point,
            merge_knowledge_points,
            rename_node,
            move_node,
            delete_node,
            reset_data,
            llm_config_get,
            llm_config_save,
            llm_config_clear_key,
            llm_test_connection,
            model_health,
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
        .run(context)
        .expect("Tauri application failed to start");
}
