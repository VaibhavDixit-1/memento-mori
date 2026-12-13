use serde::{Deserialize, Serialize};
use tauri::{plugin::{Builder, TauriPlugin, PluginApi, PluginHandle}, AppHandle, Manager, State, Wry};

#[derive(Clone)] struct Saf(Option<PluginHandle<Wry>>);
#[derive(Serialize)] #[serde(rename_all="camelCase")] struct PathArgs<'a>{path:&'a str}
#[derive(Serialize)] #[serde(rename_all="camelCase")] struct TextArgs<'a>{path:&'a str,text:&'a str}
#[derive(Serialize)] #[serde(rename_all="camelCase")] struct MoveArgs<'a>{from:&'a str,to:&'a str}
#[derive(Serialize)] #[serde(rename_all="camelCase")] struct LookupArgs<'a>{kind:&'a str,id:&'a str}
#[derive(Deserialize,Serialize)] #[serde(rename_all="camelCase")] struct WorkspaceStatus{root:Option<String>,device_id:Option<String>}
#[derive(Deserialize,Serialize)] #[serde(rename_all="camelCase")] struct TextResponse{text:String}
#[derive(Deserialize,Serialize)] #[serde(rename_all="camelCase")] struct TreeEntry{path:String,is_dir:bool,size:u64,modified_ms:u64}
#[derive(Deserialize,Serialize)] #[serde(rename_all="camelCase")] struct IndexSummary{records:u64,conflicts:u64}
#[derive(Deserialize,Serialize)] #[serde(rename_all="camelCase")] struct LookupResponse{record:Option<IndexedRecord>}
#[derive(Deserialize,Serialize)] #[serde(rename_all="camelCase")] struct IndexedRecord{path:String,kind:String,id:String,title:String,status:String,extra:String}
fn call<I:Serialize,O:for<'de>Deserialize<'de>>(state:&Saf,command:&str,args:I)->Result<O,String>{
  #[cfg(target_os="android")] { return state.0.as_ref().ok_or("SAF plugin unavailable")?.run_mobile_plugin(command,args).map_err(|e|e.to_string()); }
  #[cfg(not(target_os="android"))] { let _=(state,command,args); Err("SAF bridge is available on Android only".into()) }
}
#[tauri::command] fn pick_workspace(s:State<'_,Saf>)->Result<WorkspaceStatus,String>{call(&s,"pickWorkspace",())}
#[tauri::command] fn workspace_status(s:State<'_,Saf>)->Result<WorkspaceStatus,String>{call(&s,"workspaceStatus",())}
#[tauri::command] fn init_layout(s:State<'_,Saf>)->Result<(),String>{call(&s,"initLayout",())}
#[tauri::command] fn list_tree(s:State<'_,Saf>)->Result<Vec<TreeEntry>,String>{call(&s,"listTree",())}
#[tauri::command] fn read_text(s:State<'_,Saf>,path:String)->Result<String,String>{call::<_,TextResponse>(&s,"readText",PathArgs{path:&path}).map(|v|v.text)}
#[tauri::command] fn write_text_atomic(s:State<'_,Saf>,path:String,text:String)->Result<(),String>{call(&s,"writeTextAtomic",TextArgs{path:&path,text:&text})}
#[tauri::command] fn append_line(s:State<'_,Saf>,path:String,line:String)->Result<(),String>{call(&s,"appendLine",TextArgs{path:&path,text:&line})}
#[tauri::command] fn move_file(s:State<'_,Saf>,from:String,to:String)->Result<(),String>{call(&s,"moveFile",MoveArgs{from:&from,to:&to})}
#[tauri::command] fn delete_file(s:State<'_,Saf>,path:String)->Result<(),String>{call(&s,"deleteFile",PathArgs{path:&path})}
#[tauri::command] fn rebuild_index(s:State<'_,Saf>)->Result<IndexSummary,String>{call(&s,"rebuildIndex",())}
#[tauri::command] fn index_summary(s:State<'_,Saf>)->Result<IndexSummary,String>{call(&s,"indexSummary",())}
#[tauri::command] fn lookup_record(s:State<'_,Saf>,kind:String,id:String)->Result<Option<IndexedRecord>,String>{call::<_,LookupResponse>(&s,"lookupRecord",LookupArgs{kind:&kind,id:&id}).map(|v|v.record)}

pub fn init() -> TauriPlugin<Wry>{Builder::new("saf").invoke_handler(tauri::generate_handler![pick_workspace,workspace_status,init_layout,list_tree,read_text,write_text_atomic,append_line,move_file,delete_file,rebuild_index,index_summary,lookup_record]).setup(|app: &AppHandle<Wry>,api:PluginApi<Wry,()>|{
  #[cfg(target_os="android")] let handle:Option<PluginHandle<Wry>>=Some(api.register_android_plugin("com.ovid.mementomori","SafPlugin")?);
  #[cfg(not(target_os="android"))] let handle:Option<PluginHandle<Wry>>=None;
  app.manage(Saf(handle)); Ok(())
}).build()}
