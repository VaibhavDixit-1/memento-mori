pub mod core;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_saf::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            core::storage::workspace_status, core::storage::set_workspace, core::storage::init_layout,
            core::storage::list_tree, core::storage::read_text, core::storage::write_text_atomic,
            core::storage::append_line, core::storage::move_file, core::storage::delete_file,
            core::index::rebuild_index, core::index::sync_index, core::index::index_summary, core::index::lookup_record, core::index::list_tasks,
            core::records::list_records, core::records::get_record, core::records::create_record, core::records::update_record, core::records::set_archived,
            core::records::set_task_flag, core::records::transition_task, core::records::trash_task, core::records::restore_task,
            core::records::permanently_delete_task, core::records::promote_task
        ])
        .setup(|app| {
            let _ = core::storage::workspace_status(app.handle().clone());
            if let Ok(root) = core::storage::root_path(app.handle()) { let _ = core::storage::start_watcher(app.handle(), &root); }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
