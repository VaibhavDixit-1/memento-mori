use serde::{Deserialize, Serialize};
use tauri::{plugin::{Builder, TauriPlugin, PluginApi, PluginHandle}, AppHandle, Manager, State, Wry};

#[derive(Clone)] struct Saf(Option<PluginHandle<Wry>>);
#[derive(Serialize)] #[serde(rename_all="camelCase")] struct PathArgs<'a>{path:&'a str}
#[derive(Serialize)] #[serde(rename_all="camelCase")] struct TextArgs<'a>{path:&'a str,text:&'a str}
#[derive(Serialize)] #[serde(rename_all="camelCase")] struct MoveArgs<'a>{from:&'a str,to:&'a str}
#[derive(Deserialize,Serialize)] #[serde(rename_all="camelCase")] struct WorkspaceStatus{root:Option<String>,device_id:Option<String>}
#[derive(Deserialize,Serialize)] #[serde(rename_all="camelCase")] struct TextResponse{text:String}
#[derive(Deserialize,Serialize)] #[serde(rename_all="camelCase")] pub struct TreeEntry{pub path:String,pub is_dir:bool,pub size:u64,pub modified_ms:u64}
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

pub fn init() -> TauriPlugin<Wry>{Builder::new("saf").invoke_handler(tauri::generate_handler![pick_workspace,workspace_status,init_layout,list_tree,read_text,write_text_atomic,append_line,move_file,delete_file]).setup(|app: &AppHandle<Wry>,api:PluginApi<Wry,()>|{
  #[cfg(target_os="android")] let handle:Option<PluginHandle<Wry>>=Some(api.register_android_plugin("com.ovid.mementomori","SafPlugin")?);
  #[cfg(not(target_os="android"))] let handle:Option<PluginHandle<Wry>>=None;
  app.manage(Saf(handle)); Ok(())
}).build()}

pub fn list_tree_app(app: &AppHandle) -> Result<Vec<TreeEntry>, String> { call(&app.state::<Saf>(), "listTree", ()) }
pub fn read_text_app(app: &AppHandle, path: &str) -> Result<String, String> { call::<_,TextResponse>(&app.state::<Saf>(), "readText", PathArgs{path}).map(|v|v.text) }
pub fn write_text_app(app: &AppHandle, path: &str, text: &str) -> Result<(), String> { call(&app.state::<Saf>(), "writeTextAtomic", TextArgs{path,text}) }
pub fn move_file_app(app: &AppHandle, from: &str, to: &str) -> Result<(), String> { call(&app.state::<Saf>(), "moveFile", MoveArgs{from,to}) }
pub fn delete_file_app(app: &AppHandle, path: &str) -> Result<(), String> { call(&app.state::<Saf>(), "deleteFile", PathArgs{path}) }
