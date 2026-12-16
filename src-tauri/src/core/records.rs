use crate::core::{codecs::{self, MarkdownRecord}, storage};
use chrono::{DateTime, Local, SecondsFormat};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::Path};
use tauri::AppHandle;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordDocument {
    pub kind: String,
    pub id: String,
    pub path: String,
    pub revision: String,
    pub fields: BTreeMap<String, Value>,
    pub body: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordSummary {
    pub kind: String,
    pub id: String,
    pub path: String,
    pub title: String,
    pub status: String,
    pub area_id: Option<String>,
    pub color: Option<String>,
    pub icon: Option<String>,
    pub archived: bool,
    pub created: Option<String>,
    pub modified_ms: u128,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskSummary {
    pub kind: String,
    pub id: String,
    pub path: String,
    pub title: String,
    pub status: String,
    pub area_id: Option<String>,
    pub project_id: Option<String>,
    pub parent_id: Option<String>,
    pub flag_color: Option<String>,
    pub created: Option<String>,
    pub modified_ms: u128,
}

fn timestamp() -> String { Local::now().to_rfc3339_opts(SecondsFormat::Millis, false) }

fn is_supported_kind(kind: &str) -> bool { matches!(kind, "area" | "project" | "task") }
fn directory(kind: &str) -> Result<&'static str, String> {
    match kind { "area" => Ok("areas"), "project" => Ok("projects"), "task" => Ok("tasks"), _ => Err("Unsupported record kind".into()) }
}
fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 80 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}
pub fn is_task_path(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    let valid_file = |name: &str| name.strip_suffix(".md").is_some_and(valid_id);
    let valid_month = |month: &str| {
        let bytes = month.as_bytes();
        bytes.len() == 7 && bytes[4] == b'-' && bytes[..4].iter().all(u8::is_ascii_digit) && bytes[5..].iter().all(u8::is_ascii_digit) &&
            (1..=12).contains(&((bytes[5] - b'0') * 10 + (bytes[6] - b'0')))
    };
    match parts.as_slice() {
        ["tasks", name] | ["tasks", "trash", name] => valid_file(name),
        ["tasks", "done", month, name] => valid_month(month) && valid_file(name),
        _ => false,
    }
}
pub fn record_path_matches(path: &str, kind: &str, id: &str) -> bool {
    if !valid_id(id) { return false; }
    match kind {
        "area" => path == format!("areas/{id}.md"),
        "project" => path == format!("projects/{id}.md"),
        "task" | "done_task" | "trashed_task" => is_task_path(path) && Path::new(path).file_stem().and_then(|name| name.to_str()) == Some(id),
        _ => false,
    }
}
pub fn content_hash(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}
fn hash(text: &str) -> String { content_hash(text) }

pub fn workspace_entries(app: &AppHandle) -> Result<Vec<storage::TreeEntry>, String> {
    #[cfg(target_os = "android")]
    { tauri_plugin_saf::list_tree_app(app).map(|rows| rows.into_iter().map(|row| storage::TreeEntry { path: row.path, is_dir: row.is_dir, size: row.size, modified_ms: row.modified_ms.into() }).collect()) }
    #[cfg(not(target_os = "android"))]
    { storage::list_tree_sync(app.clone()) }
}
pub fn read_workspace_file(app: &AppHandle, path: &str) -> Result<String, String> {
    #[cfg(target_os = "android")]
    { tauri_plugin_saf::read_text_app(app, path) }
    #[cfg(not(target_os = "android"))]
    { let root = storage::root_path(app)?; std::fs::read_to_string(root.join(path)).map_err(|e| e.to_string()) }
}
fn write_text(app: &AppHandle, path: &str, text: &str) -> Result<(), String> {
    #[cfg(target_os = "android")]
    { tauri_plugin_saf::write_text_app(app, path, text) }
    #[cfg(not(target_os = "android"))]
    { storage::write_text_atomic(app.clone(), path.to_string(), text.to_string()) }
}
fn move_text_file(app: &AppHandle, from: &str, to: &str) -> Result<(), String> {
    #[cfg(target_os = "android")]
    { tauri_plugin_saf::move_file_app(app, from, to) }
    #[cfg(not(target_os = "android"))]
    { storage::move_file(app.clone(), from.to_owned(), to.to_owned()) }
}
fn delete_text_file(app: &AppHandle, path: &str) -> Result<(), String> {
    #[cfg(target_os = "android")]
    { tauri_plugin_saf::delete_file_app(app, path) }
    #[cfg(not(target_os = "android"))]
    { storage::delete_file(app.clone(), path.to_owned()) }
}

fn find_document(app: &AppHandle, kind: &str, id: &str) -> Result<Option<(String, String, MarkdownRecord)>, String> {
    let directory = directory(kind)?;
    let mut found = None;
    for entry in workspace_entries(app)? {
        if entry.is_dir || !entry.path.starts_with(&format!("{directory}/")) || !entry.path.ends_with(".md") { continue; }
        if kind == "task" && !is_task_path(&entry.path) { continue; }
        let name = Path::new(&entry.path).file_name().and_then(|v| v.to_str()).unwrap_or_default();
        if codecs::is_conflict_name(name) { continue; }
        let text = match read_workspace_file(app, &entry.path) { Ok(text) => text, Err(_) => continue };
        let parsed = match codecs::parse_markdown(&text) { Ok(record) => record, Err(_) => continue };
        if parsed.fields.get("id").and_then(Value::as_str) == Some(id) {
            let path_kind = if kind != "task" { kind } else if entry.path.starts_with("tasks/done/") { "done_task" } else if entry.path.starts_with("tasks/trash/") { "trashed_task" } else { "task" };
            if !record_path_matches(&entry.path,path_kind,id) { return Err(format!("The {kind} record with ID {id} is stored at an invalid path and is read-only.")); }
            if found.is_some() { return Err(format!("More than one {kind} file uses ID {id}. Resolve the duplicate files before editing.")); }
            found = Some((entry.path, text, parsed));
        }
    }
    Ok(found)
}

fn to_document(kind: &str, path: String, text: String, parsed: MarkdownRecord) -> RecordDocument {
    let id = parsed.fields.get("id").and_then(Value::as_str).unwrap_or_default().to_owned();
    RecordDocument { kind: kind.into(), id, path, revision: hash(&text), fields: parsed.fields, body: parsed.body }
}

fn validate_name(fields: &BTreeMap<String, Value>) -> Result<(), String> {
    let name = fields.get("name").and_then(Value::as_str).unwrap_or_default().trim();
    if name.is_empty() { return Err("Enter a name before saving".into()); }
    Ok(())
}

fn validate_task_title(fields: &BTreeMap<String, Value>) -> Result<(), String> {
    if fields.get("title").and_then(Value::as_str).unwrap_or_default().trim().is_empty() { return Err("Enter a task title before saving".into()); }
    Ok(())
}

fn direct_link(fields: &BTreeMap<String, Value>, key: &str) -> Option<String> {
    fields.get(key).and_then(Value::as_str).filter(|value| !value.is_empty()).map(str::to_owned)
}

fn validate_task_links(app: &AppHandle, id: Option<&str>, fields: &BTreeMap<String, Value>, previous: Option<&BTreeMap<String, Value>>) -> Result<(), String> {
    let area = direct_link(fields, "area");
    let project = direct_link(fields, "project");
    if area.is_some() && project.is_some() { return Err("A task can be assigned to one Area or one Project, not both".into()); }
    if let Some(area_id) = area.as_deref() {
        let unchanged = previous.and_then(|fields| direct_link(fields, "area")).as_deref() == Some(area_id);
        if !unchanged && !active_area_exists(app, area_id)? { return Err("Choose an active Area".into()); }
    }
    if let Some(project_id) = project.as_deref() {
        let unchanged = previous.and_then(|fields| direct_link(fields, "project")).as_deref() == Some(project_id);
        let existing = find_document(app, "project", project_id)?;
        if let Some((_, _, project_doc)) = existing {
            if !unchanged && project_doc.fields.get("status").and_then(Value::as_str).unwrap_or("active") != "active" { return Err("Choose an active Project".into()); }
        } else if !unchanged { return Err("Choose an existing Project".into()); }
    }
    if let Some(parent_id) = direct_link(fields, "parent").as_deref() {
        if id == Some(parent_id) { return Err("A task cannot be its own parent".into()); }
        let unchanged = previous.and_then(|fields| direct_link(fields, "parent")).as_deref() == Some(parent_id);
        let parent_doc = find_document(app, "task", parent_id)?;
        let Some((path, _, parent)) = parent_doc else {
            if unchanged { return Ok(()); }
            return Err("Choose an existing parent task".into());
        };
        if !unchanged && (path.starts_with("tasks/done/") || path.starts_with("tasks/trash/")) { return Err("Choose an active parent task".into()); }
        let mut cursor = direct_link(&parent.fields, "parent");
        let mut visited = std::collections::HashSet::new();
        while let Some(ancestor) = cursor {
            if id == Some(ancestor.as_str()) { return Err("This parent would create a task cycle".into()); }
            if !visited.insert(ancestor.clone()) { return Err("The existing parent links contain a cycle".into()); }
            cursor = find_document(app, "task", &ancestor)?.and_then(|(_, _, doc)| direct_link(&doc.fields, "parent"));
        }
    }
    Ok(())
}

fn active_area_exists(app: &AppHandle, id: &str) -> Result<bool, String> {
    let Some((_, _, doc)) = find_document(app, "area", id)? else { return Ok(false); };
    Ok(doc.fields.get("status").and_then(Value::as_str).unwrap_or("active") == "active")
}

fn write_parsed(app: &AppHandle, path: &str, parsed: &MarkdownRecord) -> Result<(), String> {
    let text = codecs::serialize_markdown(parsed)?;
    write_text(app, path, &text)?;
    let _ = crate::core::index::sync_index_now(app.clone());
    Ok(())
}

#[tauri::command]
pub async fn list_records(app: AppHandle, kind: String, include_archived: bool, query: Option<String>) -> Result<Vec<RecordSummary>, String> {
    if !matches!(kind.as_str(), "area" | "project") { return Err("Unsupported record kind".into()); }
    tauri::async_runtime::spawn_blocking(move || crate::core::index::list_container_summaries(&app, &kind, include_archived, query.as_deref())).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn get_record(app: AppHandle, kind: String, id: String) -> Result<Option<RecordDocument>, String> {
    if !is_supported_kind(&kind) || !valid_id(&id) { return Err("Invalid record kind or ID".into()); }
    tauri::async_runtime::spawn_blocking(move || {
        Ok(find_document(&app, &kind, &id)?.map(|(path,text,parsed)| to_document(&kind,path,text,parsed)))
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn create_record(app: AppHandle, kind: String, mut fields: BTreeMap<String, Value>, body: String) -> Result<RecordDocument, String> {
    if !is_supported_kind(&kind) { return Err("Unsupported record kind".into()); }
    tauri::async_runtime::spawn_blocking(move || {
        if kind == "task" {
            validate_task_title(&fields)?;
            let title = fields.get("title").and_then(Value::as_str).unwrap_or_default().trim().to_owned();
            fields.insert("title".into(), Value::String(title));
            validate_task_links(&app, None, &fields, None)?;
        } else {
            validate_name(&fields)?;
            let name = fields.get("name").and_then(Value::as_str).unwrap_or_default().trim().to_owned();
            fields.insert("name".into(), Value::String(name));
        }
        if kind == "project" {
            if let Some(area) = fields.get("area").and_then(Value::as_str).filter(|v| !v.is_empty()) {
                if !active_area_exists(&app, area)? { return Err("Choose an active Area".into()); }
            }
        }
        let mut id = None;
        for _ in 0..8 {
            let candidate = codecs::short_id();
            let expected = format!("{}/{candidate}.md", directory(&kind)?);
            let collision = workspace_entries(&app)?.iter().any(|entry| {
                entry.path == expected || (kind == "task" && entry.path.starts_with("tasks/") && entry.path.ends_with(&format!("/{candidate}.md")))
            });
            if !collision && find_document(&app, &kind, &candidate)?.is_none() { id = Some(candidate); break; }
        }
        let id = id.ok_or("Could not generate an unused record ID. Try again.")?;
        fields.insert("id".into(), Value::String(id.clone()));
        if kind == "task" {
            fields.insert("status".into(), serde_json::json!({ "open": timestamp() }));
            validate_task_flag(&mut fields)?;
        } else {
            fields.insert("status".into(), Value::String("active".into()));
        }
        fields.insert("created".into(), Value::String(timestamp()));
        for key in ["area", "project", "parent", "color", "icon"] { if fields.get(key).and_then(Value::as_str).is_some_and(str::is_empty) { fields.remove(key); } }
        let path = format!("{}/{id}.md", directory(&kind)?);
        if workspace_entries(&app)?.iter().any(|entry| entry.path == path) { return Err("A record already uses this ID. Try again.".into()); }
        let mut doc = MarkdownRecord::new(fields, body);
        write_parsed(&app, &path, &doc)?;
        doc = codecs::parse_markdown(&read_workspace_file(&app, &path)?)?;
        let text = read_workspace_file(&app, &path)?;
        Ok(to_document(&kind, path, text, doc))
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn update_record(app: AppHandle, kind: String, id: String, fields: BTreeMap<String, Value>, clear_fields: Vec<String>, body: String, expected_revision: String) -> Result<RecordDocument, String> {
    if !is_supported_kind(&kind) || !valid_id(&id) { return Err("Invalid record kind or ID".into()); }
    if fields.contains_key("status") || fields.contains_key("created") { return Err("Status and creation time are managed by lifecycle operations.".into()); }
    tauri::async_runtime::spawn_blocking(move || {
        let Some((path, source, mut parsed)) = find_document(&app, &kind, &id)? else { return Err("This record no longer exists. Refresh the list and try again.".into()); };
        if hash(&source) != expected_revision { return Err("This synced file changed while it was open. Reload it before editing.".into()); }
        let mut merged = parsed.fields.clone();
        for (key,value) in fields { if key != "id" { merged.insert(key,value); } }
        for key in clear_fields { if matches!(key.as_str(), "area" | "project" | "parent" | "color" | "icon") { merged.remove(&key); } }
        if kind == "task" {
            validate_task_flag(&mut merged)?;
            validate_task_status(&parsed)?;
            validate_task_title(&merged)?;
            let title = merged.get("title").and_then(Value::as_str).unwrap_or_default().trim().to_owned();
            merged.insert("title".into(), Value::String(title));
            validate_task_links(&app, Some(&id), &merged, Some(&parsed.fields))?;
        } else {
            validate_name(&merged)?;
            let name = merged.get("name").and_then(Value::as_str).unwrap_or_default().trim().to_owned();
            merged.insert("name".into(), Value::String(name));
        }
        if kind == "project" {
            let before = parsed.fields.get("area").and_then(Value::as_str).unwrap_or_default();
            let after = merged.get("area").and_then(Value::as_str).unwrap_or_default();
            if before != after && !after.is_empty() && !active_area_exists(&app, after)? { return Err("Choose an active Area".into()); }
        }
        merged.insert("id".into(), Value::String(id.clone()));
        parsed.fields = merged;
        parsed.body = body;
        write_parsed(&app, &path, &parsed)?;
        let text = read_workspace_file(&app, &path)?;
        let parsed = codecs::parse_markdown(&text)?;
        Ok(to_document(&kind,path,text,parsed))
    }).await.map_err(|e| e.to_string())?
}

fn validate_task_flag(fields: &mut BTreeMap<String, Value>) -> Result<(), String> {
    if let Some(value) = fields.get("flag") {
        if !value.is_null() && !value.as_str().is_some_and(|v| matches!(v, "red" | "yellow" | "green" | "blue")) {
            return Err("Task flag must be red, yellow, green, blue, or empty".into());
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn set_archived(app: AppHandle, kind: String, id: String, archived: bool, expected_revision: String) -> Result<RecordDocument, String> {
    if !matches!(kind.as_str(), "area" | "project") || !valid_id(&id) { return Err("Invalid record kind or ID".into()); }
    tauri::async_runtime::spawn_blocking(move || {
        let Some((path,source,mut parsed)) = find_document(&app,&kind,&id)? else { return Err("This record no longer exists. Refresh the list and try again.".into()); };
        if hash(&source) != expected_revision { return Err("This synced file changed while it was open. Reload it before editing.".into()); }
        parsed.fields.insert("status".into(),Value::String(if archived {"archived"} else {"active"}.into()));
        write_parsed(&app,&path,&parsed)?;
        let text=read_workspace_file(&app,&path)?;
        let parsed=codecs::parse_markdown(&text)?;
        Ok(to_document(&kind,path,text,parsed))
    }).await.map_err(|e|e.to_string())?
}

#[derive(Clone)]
struct FileEdit { from: String, to: String, before: String, after: String }

fn apply_file_edits(app: &AppHandle, edits: Vec<FileEdit>) -> Result<(), String> {
    let entries = workspace_entries(app)?;
    let existing: std::collections::HashSet<String> = entries.iter().map(|entry| entry.path.clone()).collect();
    let sources: std::collections::HashSet<String> = edits.iter().map(|edit| edit.from.clone()).collect();
    let mut destinations = std::collections::HashSet::new();
    for edit in &edits {
        if !destinations.insert(edit.to.clone()) { return Err("Two records would use the same destination".into()); }
        if edit.to != edit.from && existing.contains(&edit.to) && !sources.contains(&edit.to) { return Err(format!("Destination already exists: {}", edit.to)); }
    }
    let mut applied: Vec<FileEdit> = Vec::new();
    for edit in edits {
        if edit.from != edit.to {
            if let Err(error) = move_text_file(app, &edit.from, &edit.to) {
                let rollback = rollback_file_edits(app, &applied);
                return Err(match rollback { Ok(()) => error, Err(rollback) => format!("{error}. Rollback also failed: {rollback}") });
            }
        }
        if let Err(error) = write_text(app, &edit.to, &edit.after) {
            applied.push(edit);
            let rollback = rollback_file_edits(app, &applied);
            return Err(match rollback { Ok(()) => error, Err(rollback) => format!("{error}. Rollback also failed: {rollback}") });
        }
        applied.push(edit);
    }
    let _ = crate::core::index::sync_index_now(app.clone());
    Ok(())
}

fn rollback_file_edits(app: &AppHandle, edits: &[FileEdit]) -> Result<(), String> {
    let mut errors = Vec::new();
    for edit in edits.iter().rev() {
        if edit.from != edit.to {
            let current = workspace_entries(app)?.iter().any(|entry| entry.path == edit.to);
            let original_exists = workspace_entries(app)?.iter().any(|entry| entry.path == edit.from);
            if current && !original_exists {
                if let Err(error) = move_text_file(app, &edit.to, &edit.from) { errors.push(error); continue; }
            }
        }
        let restore_path = if workspace_entries(app)?.iter().any(|entry| entry.path == edit.from) { &edit.from } else { &edit.to };
        if let Err(error) = write_text(app, restore_path, &edit.before) { errors.push(error); }
    }
    if errors.is_empty() { Ok(()) } else { Err(errors.join("; ")) }
}

#[derive(Clone)]
struct TaskFile { path: String, source: String, record: MarkdownRecord }

fn all_task_files(app: &AppHandle) -> Result<Vec<TaskFile>, String> {
    let mut files = Vec::new();
    for entry in workspace_entries(app)? {
        if entry.is_dir || !is_task_path(&entry.path) { continue; }
        if codecs::is_conflict_name(Path::new(&entry.path).file_name().and_then(|value| value.to_str()).unwrap_or_default()) { continue; }
        let source = match read_workspace_file(app, &entry.path) { Ok(source) => source, Err(_) => continue };
        let record = match codecs::parse_markdown(&source) { Ok(record) => record, Err(_) => continue };
        files.push(TaskFile { path: entry.path, source, record });
    }
    Ok(files)
}

fn task_status(record: &MarkdownRecord) -> String { crate::core::index::status_name(record.fields.get("status")) }

fn validate_task_status(record: &MarkdownRecord) -> Result<(), String> {
    let Some(Value::Object(history)) = record.fields.get("status") else { return Err("Task status history is malformed; the file is read-only.".into()); };
    let has_known = history.keys().any(|key| matches!(key.as_str(), "open" | "done" | "wont"));
    if history.is_empty() || !has_known || history.values().any(|value| value.as_str().and_then(|raw| DateTime::parse_from_rfc3339(raw).ok()).is_none()) {
        return Err("Task status history is malformed; the file is read-only.".into());
    }
    Ok(())
}

fn change_task_status(record: &mut MarkdownRecord, status: &str) -> Result<(), String> {
    validate_task_status(record)?;
    let Some(Value::Object(history)) = record.fields.get_mut("status") else { return Err("Task status history is malformed; the file is read-only.".into()); };
    history.insert(status.to_owned(), Value::String(timestamp()));
    Ok(())
}

fn done_path(id: &str) -> String { format!("tasks/done/{}/{id}.md", Local::now().format("%Y-%m")) }
fn active_path(id: &str) -> String { format!("tasks/{id}.md") }
fn trash_path(id: &str) -> String { format!("tasks/trash/{id}.md") }

fn task_children<'a>(files: &'a [TaskFile], parent_id: &str) -> Vec<&'a TaskFile> {
    files.iter().filter(|file| direct_link(&file.record.fields, "parent").as_deref() == Some(parent_id)).collect()
}

fn descendants<'a>(files: &'a [TaskFile], parent_id: &str, seen: &mut std::collections::HashSet<String>) -> Vec<&'a TaskFile> {
    let mut result = Vec::new();
    for child in task_children(files, parent_id) {
        let id = child.record.fields.get("id").and_then(Value::as_str).unwrap_or_default();
        if id.is_empty() || !seen.insert(id.to_owned()) { continue; }
        result.push(child);
        result.extend(descendants(files, id, seen));
    }
    result
}

#[tauri::command]
pub async fn set_task_flag(app: AppHandle, id: String, flag: Option<String>, expected_revision: String) -> Result<RecordDocument, String> {
    if !valid_id(&id) { return Err("Invalid task ID".into()); }
    if flag.as_deref().is_some_and(|v| !matches!(v, "red" | "yellow" | "green" | "blue")) { return Err("Choose red, yellow, green, blue, or no flag".into()); }
    tauri::async_runtime::spawn_blocking(move || {
        let Some((path, source, mut record)) = find_document(&app, "task", &id)? else { return Err("This task no longer exists. Refresh the list and try again.".into()); };
        if path.starts_with("tasks/trash/") { return Err("Restore this task from Trash first.".into()); }
        validate_task_status(&record)?;
        if hash(&source) != expected_revision { return Err("This synced file changed while it was open. Reload it before editing.".into()); }
        match flag { Some(value) => { record.fields.insert("flag".into(), Value::String(value)); }, None => { record.fields.remove("flag"); } }
        write_parsed(&app, &path, &record)?;
        let text = read_workspace_file(&app, &path)?;
        let parsed = codecs::parse_markdown(&text)?;
        Ok(to_document("task", path, text, parsed))
    }).await.map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn transition_task(app: AppHandle, id: String, status: String, expected_revision: String, children_action: Option<String>) -> Result<RecordDocument, String> {
    if !valid_id(&id) || !matches!(status.as_str(), "open" | "done" | "wont") { return Err("Invalid task status change".into()); }
    tauri::async_runtime::spawn_blocking(move || {
        let Some((path, source, mut record)) = find_document(&app, "task", &id)? else { return Err("This task no longer exists. Refresh the list and try again.".into()); };
        if path.starts_with("tasks/trash/") { return Err("Restore this task from Trash first.".into()); }
        if hash(&source) != expected_revision { return Err("This synced file changed while it was open. Reload it before editing.".into()); }
        let files = all_task_files(&app)?;
        let child_rows = descendants(&files, &id, &mut std::collections::HashSet::new());
        let open_children: Vec<_> = child_rows.iter().filter(|child| child.path.starts_with("tasks/") && !child.path.starts_with("tasks/done/") && !child.path.starts_with("tasks/trash/") && task_status(&child.record) == "open").collect();
        let mut edits = Vec::new();
        if status != "open" && !open_children.is_empty() {
            match children_action.as_deref() {
                Some("done") | Some("wont") => {
                    let child_status = children_action.as_deref().unwrap();
                    for child in open_children {
                        let child_id = child.record.fields.get("id").and_then(Value::as_str).unwrap_or_default();
                        let mut updated = child.record.clone();
                        change_task_status(&mut updated, child_status)?;
                        edits.push(FileEdit { from: child.path.clone(), to: done_path(child_id), before: child.source.clone(), after: codecs::serialize_markdown(&updated)? });
                    }
                }
                Some("cancel") => return Err("No changes made.".into()),
                _ => return Err("Open subtasks remain. Choose done, wont, or cancel before completing this task.".into()),
            }
        }
        if status == "open" {
            if path.starts_with("tasks/trash/") { return Err("Restore this task from Trash first.".into()); }
            if let Some(parent) = direct_link(&record.fields, "parent") {
                if let Some((parent_path,_,_)) = find_document(&app,"task",&parent)? {
                    if parent_path.starts_with("tasks/done/") || parent_path.starts_with("tasks/trash/") { return Err("Reopen the parent task first.".into()); }
                }
            }
        }
        change_task_status(&mut record, &status)?;
        let to = if status == "open" { active_path(&id) } else { done_path(&id) };
        edits.push(FileEdit { from:path, to:to.clone(), before:source, after:codecs::serialize_markdown(&record)? });
        apply_file_edits(&app, edits)?;
        let text = read_workspace_file(&app, &to)?;
        let parsed = codecs::parse_markdown(&text)?;
        Ok(to_document("task",to,text,parsed))
    }).await.map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn trash_task(app: AppHandle, id: String, expected_revision: String, children_action: Option<String>) -> Result<(), String> {
    if !valid_id(&id) { return Err("Invalid task ID".into()); }
    tauri::async_runtime::spawn_blocking(move || {
        let Some((path, source, record)) = find_document(&app, "task", &id)? else { return Err("This task no longer exists. Refresh the list and try again.".into()); };
        if path.starts_with("tasks/trash/") { return Err("This task is already in Trash.".into()); }
        validate_task_status(&record)?;
        if hash(&source) != expected_revision { return Err("This synced file changed while it was open. Reload it before editing.".into()); }
        let files = all_task_files(&app)?;
        let children = task_children(&files,&id);
        let mut edits = Vec::new();
        if !children.is_empty() {
            match children_action.as_deref() {
                Some("subtree") => {
                    for child in descendants(&files,&id,&mut std::collections::HashSet::new()) {
                        let child_id=child.record.fields.get("id").and_then(Value::as_str).unwrap_or_default();
                        edits.push(FileEdit{from:child.path.clone(),to:trash_path(child_id),before:child.source.clone(),after:child.source.clone()});
                    }
                }
                Some("reparent") => {
                    let parent_of_parent = match direct_link(&record.fields,"parent") {
                        Some(parent_id) => find_document(&app,"task",&parent_id)?.and_then(|(parent_path,_,_)| {
                            if parent_path.starts_with("tasks/done/") || parent_path.starts_with("tasks/trash/") { None } else { Some(parent_id) }
                        }),
                        None => None,
                    };
                    for child in children {
                        let mut updated=child.record.clone();
                        if let Some(parent)=parent_of_parent.clone() {
                            updated.fields.insert("parent".into(),Value::String(parent));
                        } else {
                            updated.fields.remove("parent");
                        }
                        if parent_of_parent.is_none() && direct_link(&child.record.fields,"area").is_none() && direct_link(&child.record.fields,"project").is_none() {
                            let (area,project)=effective_task_context(&app,&files,&child.record.fields)?;
                            if let Some(project)=project { updated.fields.insert("project".into(),Value::String(project)); }
                            else if let Some(area)=area { updated.fields.insert("area".into(),Value::String(area)); }
                        }
                        edits.push(FileEdit{from:child.path.clone(),to:child.path.clone(),before:child.source.clone(),after:codecs::serialize_markdown(&updated)?});
                    }
                }
                Some("cancel") => return Err("No changes made.".into()),
                _ => return Err("This task has subtasks. Choose reparent, trash subtree, or cancel.".into()),
            }
        }
        edits.push(FileEdit{from:path,to:trash_path(&id),before:source,after:record_text(&record)?});
        apply_file_edits(&app,edits)
    }).await.map_err(|error| error.to_string())?
}

fn record_text(record: &MarkdownRecord) -> Result<String, String> { codecs::serialize_markdown(record) }

fn effective_task_context(app: &AppHandle, files: &[TaskFile], fields: &BTreeMap<String,Value>) -> Result<(Option<String>,Option<String>),String> {
    let mut current=fields.clone();
    let mut seen=std::collections::HashSet::new();
    loop {
        if let Some(area)=direct_link(&current,"area") { return Ok((Some(area),None)); }
        if let Some(project)=direct_link(&current,"project") {
            let area=find_document(app,"project",&project)?.and_then(|(_,_,doc)|direct_link(&doc.fields,"area"));
            return Ok((area,Some(project)));
        }
        let Some(parent)=direct_link(&current,"parent") else { return Ok((None,None)); };
        if !seen.insert(parent.clone()) { return Err("The existing parent links contain a cycle".into()); }
        let Some(parent)=files.iter().find(|file|file.record.fields.get("id").and_then(Value::as_str)==Some(parent.as_str())) else { return Ok((None,None)); };
        current=parent.record.fields.clone();
    }
}

#[tauri::command]
pub async fn restore_task(app: AppHandle, id: String, expected_revision: String) -> Result<RecordDocument, String> {
    if !valid_id(&id) { return Err("Invalid task ID".into()); }
    tauri::async_runtime::spawn_blocking(move || {
        let Some((path,source,mut record))=find_document(&app,"task",&id)? else{return Err("This task no longer exists. Refresh the list and try again.".into());};
        if !path.starts_with("tasks/trash/"){return Err("Only tasks in Trash can be restored.".into());}
        if hash(&source)!=expected_revision{return Err("This synced file changed while it was open. Reload it before editing.".into());}
        if let Some(parent)=direct_link(&record.fields,"parent"){
            if let Some((parent_path,_,_))=find_document(&app,"task",&parent)?{
                if parent_path.starts_with("tasks/done/")||parent_path.starts_with("tasks/trash/"){return Err("Restore the parent task first, or edit this task to choose an active parent.".into());}
            }
        }
        change_task_status(&mut record,"open")?;
        let target=active_path(&id);
        apply_file_edits(&app,vec![FileEdit{from:path,to:target.clone(),before:source,after:codecs::serialize_markdown(&record)?}])?;
        let text=read_workspace_file(&app,&target)?;
        let parsed=codecs::parse_markdown(&text)?;
        Ok(to_document("task",target,text,parsed))
    }).await.map_err(|error|error.to_string())?
}

#[tauri::command]
pub async fn permanently_delete_task(app: AppHandle, id: String, confirmed: bool) -> Result<(), String> {
    if !valid_id(&id) { return Err("Invalid task ID".into()); }
    if !confirmed { return Err("Confirm permanent deletion before continuing.".into()); }
    tauri::async_runtime::spawn_blocking(move || {
        let Some((path,_,_))=find_document(&app,"task",&id)? else{return Err("This task no longer exists.".into());};
        if !path.starts_with("tasks/trash/"){return Err("Permanent deletion is available only from Trash.".into());}
        if !task_children(&all_task_files(&app)?,&id).is_empty(){return Err("Reparent or remove this task's subtasks from Trash first.".into());}
        delete_text_file(&app,&path)?;
        let _=crate::core::index::sync_index_now(app.clone());
        Ok(())
    }).await.map_err(|error|error.to_string())?
}

#[tauri::command]
pub async fn promote_task(app: AppHandle, id: String, expected_revision: String) -> Result<RecordDocument, String> {
    if !valid_id(&id) { return Err("Invalid task ID".into()); }
    tauri::async_runtime::spawn_blocking(move || {
        let Some((path,source,task))=find_document(&app,"task",&id)? else{return Err("This task no longer exists. Refresh the list and try again.".into());};
        validate_task_status(&task)?;
        if hash(&source)!=expected_revision{return Err("This synced file changed while it was open. Reload it before editing.".into());}
        if path!=active_path(&id)||direct_link(&task.fields,"parent").is_some()||direct_link(&task.fields,"project").is_some(){return Err("Only an active root task outside a Project can be promoted.".into());}
        let target=format!("projects/{id}.md");
        let mut project_fields=task.fields.clone();
        let title=project_fields.remove("title").and_then(|value|value.as_str().map(str::to_owned)).unwrap_or_default();
        project_fields.remove("flag");project_fields.remove("parent");project_fields.remove("project");
        project_fields.insert("name".into(),Value::String(title));
        project_fields.insert("status".into(),Value::String("active".into()));
        let project=MarkdownRecord::new(project_fields,task.body.clone());
        let mut edits=vec![FileEdit{from:path,to:target.clone(),before:source,after:codecs::serialize_markdown(&project)?}];
        for child in task_children(&all_task_files(&app)?,&id){
            let mut updated=child.record.clone();updated.fields.remove("parent");updated.fields.remove("area");updated.fields.insert("project".into(),Value::String(id.clone()));
            edits.push(FileEdit{from:child.path.clone(),to:child.path.clone(),before:child.source.clone(),after:codecs::serialize_markdown(&updated)?});
        }
        apply_file_edits(&app,edits)?;
        let text=read_workspace_file(&app,&target)?;
        let parsed=codecs::parse_markdown(&text)?;
        Ok(to_document("project",target,text,parsed))
    }).await.map_err(|error|error.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn revision_changes_with_content() { assert_ne!(hash("one"),hash("two")); }
    #[test] fn identifiers_are_path_safe() { assert!(valid_id("a1b2-c3")); assert!(!valid_id("../bad")); assert!(!valid_id("")); }
    #[test] fn kind_paths_are_fixed() { assert_eq!(directory("area").unwrap(),"areas"); assert!(directory("../../tasks").is_err()); }
    #[test] fn task_paths_match_stable_ids_and_known_layout() {
        assert!(is_task_path("tasks/a1b2.md"));
        assert!(is_task_path("tasks/done/2026-12/a1b2.md"));
        assert!(is_task_path("tasks/trash/a1b2.md"));
        assert!(!is_task_path("tasks/archive/a1b2.md"));
        assert!(!is_task_path("tasks/done/2026-13/a1b2.md"));
        assert!(!is_task_path("tasks/../a1b2.md"));
        assert!(record_path_matches("tasks/done/2026-12/a1b2.md","done_task","a1b2"));
        assert!(!record_path_matches("tasks/a1b2.md","task","b2a1"));
    }
    #[test] fn task_status_history_must_be_a_timestamp_map_before_editing() {
        let valid=MarkdownRecord::new([("status".into(),serde_json::json!({"open":"2026-12-15T09:00:00+05:30"}))].into_iter().collect(),String::new());
        assert!(validate_task_status(&valid).is_ok());
        let scalar=MarkdownRecord::new([("status".into(),Value::String("open".into()))].into_iter().collect(),String::new());
        assert!(validate_task_status(&scalar).is_err());
    }
    #[test] fn task_flag_colors_validate() {
        let mut fields = BTreeMap::new();
        fields.insert("flag".into(), Value::String("blue".into()));
        assert!(validate_task_flag(&mut fields).is_ok());
        fields.insert("flag".into(), Value::String("purple".into()));
        assert!(validate_task_flag(&mut fields).is_err());
    }
}
