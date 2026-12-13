use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::{collections::HashSet, fs, path::PathBuf};
use tauri::{AppHandle, Manager};
use crate::core::{codecs::{is_conflict_name, parse_markdown}, storage::{list_tree_sync, root_path}};

fn db_path(app: &AppHandle) -> Result<PathBuf, String> { app.path().app_cache_dir().map(|p| p.join("index.sqlite")).map_err(|e| e.to_string()) }
fn open(app: &AppHandle) -> Result<Connection, String> { let p=db_path(app)?; fs::create_dir_all(p.parent().unwrap()).map_err(|e|e.to_string())?; let c=Connection::open(p).map_err(|e|e.to_string())?; c.execute_batch("CREATE TABLE IF NOT EXISTS records(path TEXT PRIMARY KEY, kind TEXT, mtime INTEGER, size INTEGER, id TEXT, title TEXT, status TEXT, extra TEXT); CREATE TABLE IF NOT EXISTS conflicts(path TEXT PRIMARY KEY);").map_err(|e|e.to_string())?; Ok(c) }
#[derive(Serialize)]#[serde(rename_all="camelCase")]pub struct IndexSummary{pub records:u64,pub conflicts:u64}
#[tauri::command] pub async fn rebuild_index(app:AppHandle)->Result<IndexSummary,String>{tauri::async_runtime::spawn_blocking(move||sync(&app,true)).await.map_err(|e|e.to_string())?}
#[tauri::command] pub async fn sync_index(app:AppHandle)->Result<IndexSummary,String>{tauri::async_runtime::spawn_blocking(move||sync(&app,false)).await.map_err(|e|e.to_string())?}
pub fn sync_index_now(app:AppHandle)->Result<IndexSummary,String>{sync(&app,false)}
fn sync(app:&AppHandle, full:bool)->Result<IndexSummary,String>{
 let root=root_path(app)?;let c=open(app)?;if full{c.execute("DELETE FROM records",[]).map_err(|e|e.to_string())?;c.execute("DELETE FROM conflicts",[]).map_err(|e|e.to_string())?;}
 let mut seen=HashSet::new();let mut conflict_seen=HashSet::new();
 for entry in list_tree_sync(app.clone())?{let p=entry.path.clone();if is_conflict_name(&p){conflict_seen.insert(p.clone());c.execute("INSERT OR REPLACE INTO conflicts(path) VALUES(?)",[&p]).map_err(|e|e.to_string())?;continue}if entry.is_dir||!(p.ends_with(".md")||p.ends_with(".jsonl")){continue}seen.insert(p.clone());let mtime=entry.modified_ms as i64;let existing:Option<(i64,i64)>=c.query_row("SELECT mtime,size FROM records WHERE path=?",[&p],|r|Ok((r.get(0)?,r.get(1)?))).ok();if !full && existing==Some((mtime as i64,entry.size as i64)){continue}
  let kind=kind_for(&p);let text=fs::read_to_string(root.join(&p)).unwrap_or_default();let(id,title,status,extra)=if p.ends_with(".md"){match parse_markdown(&text){Ok(r)=>{let id=r.fields.get("id").and_then(|v|v.as_str()).unwrap_or("").to_string();let title=r.fields.get("title").or_else(||r.fields.get("name")).and_then(|v|v.as_str()).unwrap_or("").to_string();let status=r.fields.get("status").and_then(|v|v.as_str()).unwrap_or("").to_string();let extra=serde_json::to_string(&r.fields).unwrap_or_default();(id,title,status,extra)},Err(_)=>(String::new(),String::new(),String::new(),String::new())}}else{(String::new(),String::new(),String::new(),String::new())};
  c.execute("INSERT OR REPLACE INTO records VALUES(?,?,?,?,?,?,?,?)",params![p,kind,mtime,entry.size,id,title,status,extra]).map_err(|e|e.to_string())?;
 }
 let existing:Vec<String>={let mut stmt=c.prepare("SELECT path FROM records").map_err(|e|e.to_string())?;stmt.query_map([],|r|r.get(0)).map_err(|e|e.to_string())?.collect::<Result<_,_>>().map_err(|e|e.to_string())?};for p in existing{if !seen.contains(&p){c.execute("DELETE FROM records WHERE path=?",[p]).map_err(|e|e.to_string())?;}}
 let old_conflicts:Vec<String>={let mut stmt=c.prepare("SELECT path FROM conflicts").map_err(|e|e.to_string())?;stmt.query_map([],|r|r.get(0)).map_err(|e|e.to_string())?.collect::<Result<_,_>>().map_err(|e|e.to_string())?};for p in old_conflicts{if !conflict_seen.contains(&p){c.execute("DELETE FROM conflicts WHERE path=?",[p]).map_err(|e|e.to_string())?;}}
 let records=c.query_row("SELECT count(*) FROM records",[],|r|r.get(0)).map_err(|e|e.to_string())?;let conflicts=c.query_row("SELECT count(*) FROM conflicts",[],|r|r.get(0)).map_err(|e|e.to_string())?;Ok(IndexSummary{records,conflicts})
}
fn kind_for(p:&str)->&str{if p.starts_with("areas/"){"area"}else if p.starts_with("projects/"){"project"}else if p.starts_with("tasks/done/"){"done_task"}else if p.starts_with("tasks/trash/"){"trashed_task"}else if p.starts_with("tasks/"){"task"}else{"time"}}
#[tauri::command]pub async fn index_summary(app:AppHandle)->Result<IndexSummary,String>{tauri::async_runtime::spawn_blocking(move||sync(&app,false)).await.map_err(|e|e.to_string())?}
#[derive(Serialize)]#[serde(rename_all="camelCase")]pub struct IndexedRecord{pub path:String,pub kind:String,pub id:String,pub title:String,pub status:String,pub extra:serde_json::Value}
#[tauri::command]pub fn lookup_record(app:AppHandle,kind:String,id:String)->Result<Option<IndexedRecord>,String>{let c=open(&app)?;c.query_row("SELECT path,kind,id,title,status,extra FROM records WHERE kind=? AND id=?",params![kind,id],|r|{let raw:String=r.get(5)?;Ok(IndexedRecord{path:r.get(0)?,kind:r.get(1)?,id:r.get(2)?,title:r.get(3)?,status:r.get(4)?,extra:serde_json::from_str(&raw).unwrap_or(serde_json::Value::Null)})}).optional().map_err(|e|e.to_string())}
