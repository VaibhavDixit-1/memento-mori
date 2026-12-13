const COMMANDS: &[&str] = &["pick_workspace", "workspace_status", "init_layout", "list_tree", "read_text", "write_text_atomic", "append_line", "move_file", "delete_file", "rebuild_index", "index_summary", "lookup_record"];
fn main() { tauri_plugin::Builder::new(COMMANDS).android_path("android").try_build().expect("failed to build SAF plugin"); }
