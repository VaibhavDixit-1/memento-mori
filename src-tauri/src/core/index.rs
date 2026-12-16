use crate::core::{codecs::{is_conflict_name, parse_markdown}, records::{self, RecordSummary}};
use chrono::DateTime;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::Value;
use std::{collections::HashSet, fs, path::PathBuf};
use tauri::{AppHandle, Manager};

fn db_path(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().app_cache_dir().map(|path| path.join("index.sqlite")).map_err(|error| error.to_string())
}

fn open(app: &AppHandle) -> Result<Connection, String> {
    let path = db_path(app)?;
    fs::create_dir_all(path.parent().ok_or("Index has no parent directory")?).map_err(|error| error.to_string())?;
    let connection = Connection::open(path).map_err(|error| error.to_string())?;
    connection.execute_batch("CREATE TABLE IF NOT EXISTS records(path TEXT PRIMARY KEY, kind TEXT, mtime INTEGER, size INTEGER, id TEXT, title TEXT, status TEXT, extra TEXT, revision TEXT NOT NULL DEFAULT ''); CREATE TABLE IF NOT EXISTS conflicts(path TEXT PRIMARY KEY);").map_err(|error| error.to_string())?;
    let has_revision = {
        let mut statement = connection.prepare("PRAGMA table_info(records)").map_err(|error| error.to_string())?;
        let columns = statement.query_map([], |row| row.get::<_, String>(1)).map_err(|error| error.to_string())?;
        columns.collect::<Result<Vec<_>, _>>().map_err(|error| error.to_string())?.iter().any(|name| name == "revision")
    };
    if !has_revision { connection.execute("ALTER TABLE records ADD COLUMN revision TEXT NOT NULL DEFAULT ''", []).map_err(|error| error.to_string())?; }
    Ok(connection)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexSummary { pub records: u64, pub conflicts: u64 }

#[tauri::command]
pub async fn rebuild_index(app: AppHandle) -> Result<IndexSummary, String> {
    tauri::async_runtime::spawn_blocking(move || sync(&app, true)).await.map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn sync_index(app: AppHandle) -> Result<IndexSummary, String> {
    tauri::async_runtime::spawn_blocking(move || sync(&app, false)).await.map_err(|error| error.to_string())?
}

pub fn sync_index_now(app: AppHandle) -> Result<IndexSummary, String> { sync(&app, false) }

pub fn status_name(value: Option<&Value>) -> String {
    let Some(value) = value else { return String::new(); };
    if let Some(status) = value.as_str() { return status.to_owned(); }
    let Some(entries) = value.as_object() else { return String::new(); };
    entries.iter().filter_map(|(name, timestamp)| {
        let timestamp = timestamp.as_str()?;
        let parsed = DateTime::parse_from_rfc3339(timestamp).ok()?;
        Some((parsed, name.clone()))
    }).max_by_key(|(timestamp, _)| timestamp.timestamp_millis()).map(|(_, name)| name).unwrap_or_default()
}

fn kind_for(path: &str) -> &str {
    if path.starts_with("areas/") { "area" }
    else if path.starts_with("projects/") { "project" }
    else if path.starts_with("tasks/done/") { "done_task" }
    else if path.starts_with("tasks/trash/") { "trashed_task" }
    else if path.starts_with("tasks/") { "task" }
    else { "time" }
}

fn sync(app: &AppHandle, full: bool) -> Result<IndexSummary, String> {
    let connection = open(app)?;
    if full {
        connection.execute("DELETE FROM records", []).map_err(|error| error.to_string())?;
        connection.execute("DELETE FROM conflicts", []).map_err(|error| error.to_string())?;
    }
    let mut seen = HashSet::new();
    let mut conflict_seen = HashSet::new();
    for entry in records::workspace_entries(app)? {
        let path = entry.path;
        if is_conflict_name(&path) {
            conflict_seen.insert(path.clone());
            connection.execute("INSERT OR REPLACE INTO conflicts(path) VALUES(?)", [&path]).map_err(|error| error.to_string())?;
            continue;
        }
        if entry.is_dir || !(path.ends_with(".md") || path.ends_with(".jsonl")) { continue; }
        let modified_ms = entry.modified_ms as i64;
        let raw = match records::read_workspace_file(app, &path) { Ok(raw) => raw, Err(_) => continue };
        let revision = records::content_hash(&raw);
        let old: Option<(i64, i64, String)> = connection.query_row("SELECT mtime,size,revision FROM records WHERE path=?", [&path], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?))).optional().map_err(|error| error.to_string())?;
        if cache_matches(old.as_ref(), modified_ms, entry.size as i64, &revision, full) {
            seen.insert(path);
            continue;
        }
        let (id, title, status, extra) = if path.ends_with(".md") {
            let parsed = match parse_markdown(&raw) { Ok(parsed) => parsed, Err(_) => continue };
            let id = parsed.fields.get("id").and_then(Value::as_str).unwrap_or_default().to_owned();
            let record_kind = kind_for(&path);
            if (path.starts_with("areas/") || path.starts_with("projects/") || path.starts_with("tasks/")) &&
                (record_kind == "time" || !records::record_path_matches(&path,record_kind,&id)) { continue; }
            let title = parsed.fields.get("title").or_else(|| parsed.fields.get("name")).and_then(Value::as_str).unwrap_or_default().to_owned();
            let status = status_name(parsed.fields.get("status"));
            let extra = serde_json::to_string(&parsed.fields).map_err(|error| error.to_string())?;
            (id, title, status, extra)
        } else {
            (String::new(), String::new(), String::new(), String::new())
        };
        connection.execute("INSERT OR REPLACE INTO records(path,kind,mtime,size,id,title,status,extra,revision) VALUES(?,?,?,?,?,?,?,?,?)", params![path, kind_for(&path), modified_ms, entry.size as i64, id, title, status, extra, revision]).map_err(|error| error.to_string())?;
        seen.insert(path);
    }

    let cached: Vec<String> = {
        let mut statement = connection.prepare("SELECT path FROM records").map_err(|error| error.to_string())?;
        statement.query_map([], |row| row.get(0)).map_err(|error| error.to_string())?.collect::<Result<_, _>>().map_err(|error| error.to_string())?
    };
    for path in cached { if !seen.contains(&path) { connection.execute("DELETE FROM records WHERE path=?", [path]).map_err(|error| error.to_string())?; } }
    let old_conflicts: Vec<String> = {
        let mut statement = connection.prepare("SELECT path FROM conflicts").map_err(|error| error.to_string())?;
        statement.query_map([], |row| row.get(0)).map_err(|error| error.to_string())?.collect::<Result<_, _>>().map_err(|error| error.to_string())?
    };
    for path in old_conflicts { if !conflict_seen.contains(&path) { connection.execute("DELETE FROM conflicts WHERE path=?", [path]).map_err(|error| error.to_string())?; } }
    let records = connection.query_row("SELECT count(*) FROM records", [], |row| row.get(0)).map_err(|error| error.to_string())?;
    let conflicts = connection.query_row("SELECT count(*) FROM conflicts", [], |row| row.get(0)).map_err(|error| error.to_string())?;
    Ok(IndexSummary { records, conflicts })
}

pub fn list_container_summaries(app: &AppHandle, kind: &str, include_archived: bool, query: Option<&str>) -> Result<Vec<RecordSummary>, String> {
    if !matches!(kind, "area" | "project") { return Err("Unsupported record kind".into()); }
    sync(app, false)?;
    let connection = open(app)?;
    let mut statement = connection.prepare("SELECT path,mtime,id,title,status,extra FROM records WHERE kind=? ORDER BY mtime DESC,title,id").map_err(|error| error.to_string())?;
    let rows = statement.query_map([kind], |row| {
        let raw: String = row.get(5)?;
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?, row.get::<_, String>(2)?, row.get::<_, String>(3)?, row.get::<_, String>(4)?, raw))
    }).map_err(|error| error.to_string())?;
    let needle = query.unwrap_or_default().trim().to_lowercase();
    let mut result = Vec::new();
    let mut seen_ids = HashSet::new();
    for row in rows {
        let (path, modified_ms, id, title, status, raw) = row.map_err(|error| error.to_string())?;
        if !seen_ids.insert(id.clone()) { return Err(format!("More than one {kind} file uses ID {id}. Resolve the duplicate files before continuing.")); }
        let fields: serde_json::Map<String, Value> = serde_json::from_str(&raw).unwrap_or_default();
        let archived = status == "archived";
        if archived && !include_archived { continue; }
        if !needle.is_empty() && !title.to_lowercase().contains(&needle) { continue; }
        let area_id = fields.get("area").and_then(Value::as_str).filter(|value| !value.is_empty()).map(str::to_owned);
        let color = fields.get("color").and_then(Value::as_str).filter(|value| !value.is_empty()).map(str::to_owned);
        let icon = fields.get("icon").and_then(Value::as_str).filter(|value| !value.is_empty()).map(str::to_owned);
        let created = fields.get("created").and_then(Value::as_str).map(str::to_owned);
        result.push(RecordSummary { kind: kind.into(), id, path, title, status, area_id, color, icon, archived, created, modified_ms: modified_ms.max(0) as u128 });
    }
    result.sort_by(|a, b| created_key(b).cmp(&created_key(a)).then_with(|| a.title.cmp(&b.title)).then_with(|| a.id.cmp(&b.id)));
    Ok(result)
}

fn created_key(record: &RecordSummary) -> i64 {
    record.created.as_deref().and_then(|value| DateTime::parse_from_rfc3339(value).ok()).map(|value| value.timestamp_millis()).unwrap_or(record.modified_ms as i64)
}

#[derive(Clone)]
struct TaskRow { kind: String, path: String, id: String, title: String, status: String, fields: serde_json::Map<String, Value>, modified_ms: i64 }

fn linked_id(value: Option<&Value>) -> Option<String> { value.and_then(Value::as_str).filter(|value| !value.is_empty()).map(str::to_owned) }

fn resolve_task_context(id: &str, tasks: &std::collections::HashMap<String, TaskRow>, project_areas: &std::collections::HashMap<String, String>, seen: &mut HashSet<String>) -> (Option<String>, Option<String>) {
    if !seen.insert(id.to_owned()) { return (None, None); }
    let Some(task) = tasks.get(id) else { return (None, None); };
    if let Some(area) = linked_id(task.fields.get("area")) { return (Some(area), None); }
    if let Some(project) = linked_id(task.fields.get("project")) { return (project_areas.get(&project).cloned(), Some(project)); }
    if let Some(parent) = linked_id(task.fields.get("parent")) { return resolve_task_context(&parent, tasks, project_areas, seen); }
    (None, None)
}

fn cache_matches(old: Option<&(i64, i64, String)>, modified_ms: i64, size: i64, revision: &str, full: bool) -> bool {
    !full && old.is_some_and(|(old_modified, old_size, old_revision)| *old_modified == modified_ms && *old_size == size && old_revision == revision)
}

pub fn list_tasks_for(app: &AppHandle, collection: &str, query: Option<&str>, area_id: Option<&str>, project_id: Option<&str>) -> Result<Vec<records::TaskSummary>, String> {
    if !matches!(collection, "inbox" | "active" | "flagged" | "completed" | "trash" | "area" | "project") { return Err("Unsupported task collection".into()); }
    if collection == "area" && area_id.is_none() { return Err("Choose an Area first".into()); }
    if collection == "project" && project_id.is_none() { return Err("Choose a Project first".into()); }
    sync(app, false)?;
    let connection = open(app)?;
    let mut statement = connection.prepare("SELECT path,kind,mtime,id,title,status,extra FROM records WHERE kind IN ('task','done_task','trashed_task')").map_err(|error| error.to_string())?;
    let rows = statement.query_map([], |row| {
        let raw: String = row.get(6)?;
        let fields: serde_json::Map<String, Value> = serde_json::from_str(&raw).unwrap_or_default();
        Ok(TaskRow { path: row.get(0)?, kind: row.get(1)?, modified_ms: row.get(2)?, id: row.get(3)?, title: row.get(4)?, status: row.get(5)?, fields })
    }).map_err(|error| error.to_string())?;
    let mut tasks = std::collections::HashMap::new();
    let mut task_rows = Vec::new();
    for row in rows { let row = row.map_err(|error| error.to_string())?; if tasks.insert(row.id.clone(), row.clone()).is_some() { return Err(format!("More than one Task file uses ID {}. Resolve the duplicate files before continuing.",row.id)); } task_rows.push(row); }
    let mut project_areas = std::collections::HashMap::new();
    let mut project_statement = connection.prepare("SELECT id,extra FROM records WHERE kind='project'").map_err(|error| error.to_string())?;
    let projects = project_statement.query_map([], |row| {
        let raw: String = row.get(1)?;
        let fields: serde_json::Map<String, Value> = serde_json::from_str(&raw).unwrap_or_default();
        Ok((row.get::<_,String>(0)?, linked_id(fields.get("area"))))
    }).map_err(|error| error.to_string())?;
    for project in projects { let (id,area)=project.map_err(|error| error.to_string())?; if let Some(area)=area { project_areas.insert(id,area); } }
    let needle = query.unwrap_or_default().trim().to_lowercase();
    let mut result = Vec::new();
    for row in task_rows {
        let mut visited = HashSet::new();
        let (effective_area,effective_project) = resolve_task_context(&row.id,&tasks,&project_areas,&mut visited);
        let parent_id=linked_id(row.fields.get("parent"));
        let flag_color=row.fields.get("flag").and_then(Value::as_str).map(str::to_owned);
        let flagged=flag_color.is_some();
        let include = match collection {
            "inbox" => row.kind == "task" && effective_area.is_none() && effective_project.is_none(),
            "active" => row.kind == "task",
            "flagged" => row.kind == "task" && flagged,
            "completed" => row.kind == "done_task",
            "trash" => row.kind == "trashed_task",
            "area" => row.kind == "task" && effective_area.as_deref() == area_id,
            "project" => row.kind == "task" && effective_project.as_deref() == project_id,
            _ => false,
        };
        if !include || (!needle.is_empty() && !row.title.to_lowercase().contains(&needle)) { continue; }
        let created=row.fields.get("created").and_then(Value::as_str).map(str::to_owned);
        result.push(records::TaskSummary { kind:row.kind,path:row.path,id:row.id,title:row.title,status:row.status,area_id:effective_area,project_id:effective_project,parent_id,flag_color,created,modified_ms:row.modified_ms.max(0) as u128 });
    }
    result.sort_by(|a,b| {
        let sort_time = |task: &records::TaskSummary| {
            task.created.as_deref().and_then(|value| DateTime::parse_from_rfc3339(value).ok()).map(|value| value.timestamp_millis()).unwrap_or(task.modified_ms as i64)
        };
        sort_time(b).cmp(&sort_time(a)).then_with(|| a.title.cmp(&b.title)).then_with(|| a.id.cmp(&b.id))
    });
    Ok(result)
}

#[tauri::command]
pub async fn list_tasks(app: AppHandle, collection: String, query: Option<String>, area_id: Option<String>, project_id: Option<String>) -> Result<Vec<records::TaskSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || list_tasks_for(&app,&collection,query.as_deref(),area_id.as_deref(),project_id.as_deref())).await.map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn index_summary(app: AppHandle) -> Result<IndexSummary, String> {
    tauri::async_runtime::spawn_blocking(move || sync(&app, false)).await.map_err(|error| error.to_string())?
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexedRecord { pub path: String, pub kind: String, pub id: String, pub title: String, pub status: String, pub extra: Value }

#[tauri::command]
pub async fn lookup_record(app: AppHandle, kind: String, id: String) -> Result<Option<IndexedRecord>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        sync(&app, false)?;
        let connection = open(&app)?;
        connection.query_row("SELECT path,kind,id,title,status,extra FROM records WHERE kind=? AND id=?", params![kind,id], |row| {
            let raw: String = row.get(5)?;
            Ok(IndexedRecord { path: row.get(0)?, kind: row.get(1)?, id: row.get(2)?, title: row.get(3)?, status: row.get(4)?, extra: serde_json::from_str(&raw).unwrap_or(Value::Null) })
        }).optional().map_err(|error| error.to_string())
    }).await.map_err(|error| error.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn status_map_uses_latest_instant_across_offsets() {
        let value = serde_json::json!({ "open": "2026-12-15T09:00:00+05:30", "done": "2026-12-15T04:00:00Z", "wont": "2026-12-15T10:00:00+05:30" });
        assert_eq!(status_name(Some(&value)), "wont");
    }
    #[test] fn record_paths_determine_container_kind() {
        assert_eq!(kind_for("areas/a.md"), "area");
        assert_eq!(kind_for("projects/p.md"), "project");
        assert_eq!(kind_for("tasks/done/2026-12/t.md"), "done_task");
    }
    #[test] fn task_context_inherits_nearest_assignment_and_allows_override() {
        let task = |id: &str, fields: serde_json::Map<String, Value>| TaskRow { kind:"task".into(),path:format!("tasks/{id}.md"),id:id.into(),title:String::new(),status:"open".into(),fields,modified_ms:0 };
        let mut root_fields = serde_json::Map::new(); root_fields.insert("project".into(),Value::String("p1".into()));
        let mut child_fields = serde_json::Map::new(); child_fields.insert("parent".into(),Value::String("root".into()));
        let mut grandchild_fields = serde_json::Map::new(); grandchild_fields.insert("parent".into(),Value::String("child".into())); grandchild_fields.insert("area".into(),Value::String("a2".into()));
        let tasks = [("root".into(),task("root",root_fields)),("child".into(),task("child",child_fields)),("grandchild".into(),task("grandchild",grandchild_fields))].into_iter().collect();
        let projects = [("p1".into(),"a1".into())].into_iter().collect();
        assert_eq!(resolve_task_context("child",&tasks,&projects,&mut HashSet::new()),(Some("a1".into()),Some("p1".into())));
        assert_eq!(resolve_task_context("grandchild",&tasks,&projects,&mut HashSet::new()),(Some("a2".into()),None));
    }
    #[test] fn task_context_cycle_does_not_recurse_forever() {
        let mut first = serde_json::Map::new(); first.insert("parent".into(),Value::String("b".into()));
        let mut second = serde_json::Map::new(); second.insert("parent".into(),Value::String("a".into()));
        let tasks = [("a".into(),TaskRow{kind:"task".into(),path:"tasks/a.md".into(),id:"a".into(),title:String::new(),status:"open".into(),fields:first,modified_ms:0}),
            ("b".into(),TaskRow{kind:"task".into(),path:"tasks/b.md".into(),id:"b".into(),title:String::new(),status:"open".into(),fields:second,modified_ms:0})].into_iter().collect();
        assert_eq!(resolve_task_context("a",&tasks,&Default::default(),&mut HashSet::new()),(None,None));
    }
    #[test] fn index_cache_checks_content_hash_even_when_metadata_matches() {
        let old=(10_i64,20_i64,"old-hash".to_owned());
        assert!(!cache_matches(Some(&old),10,20,"new-hash",false));
        assert!(cache_matches(Some(&old),10,20,"old-hash",false));
        assert!(!cache_matches(Some(&old),10,20,"old-hash",true));
    }
}
