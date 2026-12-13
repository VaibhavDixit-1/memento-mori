package com.ovid.mementomori

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import java.util.UUID
import org.json.JSONArray
import org.json.JSONObject
import androidx.documentfile.provider.DocumentFile
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import androidx.activity.result.ActivityResult
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch

@InvokeArg class PathArgs { lateinit var path: String }
@InvokeArg class TextArgs { lateinit var path: String; lateinit var text: String }
@InvokeArg class MoveArgs { lateinit var from: String; lateinit var to: String }
@InvokeArg class LookupArgs { lateinit var kind: String; lateinit var id: String }

@TauriPlugin
class SafPlugin(private val activity: Activity) : Plugin(activity) {
  private val scope = CoroutineScope(Dispatchers.IO + SupervisorJob())
  private val prefs get() = activity.getSharedPreferences("workspace", Activity.MODE_PRIVATE)
  @Command fun pickWorkspace(invoke: Invoke) {
    val intent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION or Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION)
    startActivityForResult(invoke, intent, "workspacePicked")
  }
  @ActivityCallback private fun workspacePicked(invoke: Invoke, result: ActivityResult) {
    val data = result.data
    val uri = data?.data
    if (result.resultCode != Activity.RESULT_OK || uri == null) { invoke.reject("Folder selection cancelled"); return }
    val flags = data.flags and (Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
    activity.contentResolver.takePersistableUriPermission(uri, flags)
    val deviceId = prefs.getString("device_id", null) ?: UUID.randomUUID().toString().replace("-", "").take(8)
    prefs.edit().putString("root_uri", uri.toString()).putString("device_id", deviceId).apply()
    invoke.resolveObject(mapOf("root" to uri.toString(), "deviceId" to deviceId))
  }
  private fun root(): DocumentFile { val uri = prefs.getString("root_uri", null) ?: throw IllegalStateException("No workspace selected"); return DocumentFile.fromTreeUri(activity, Uri.parse(uri)) ?: throw IllegalStateException("Workspace URI is unavailable") }
  private fun file(path: String, create: Boolean = false): DocumentFile {
    require(!path.startsWith("/") && path.split('/').none { it == ".." || it.isEmpty() }) { "Invalid workspace path" }
    val parts = path.split('/'); var dir = root()
    for (part in parts.dropLast(1)) { dir = dir.findFile(part) ?: if (create) dir.createDirectory(part) ?: throw IllegalStateException("Could not create folder") else throw IllegalStateException("Folder not found: $part") }
    val name = parts.last(); return dir.findFile(name) ?: if (create) dir.createFile("application/octet-stream", name) ?: throw IllegalStateException("Could not create file") else throw IllegalStateException("File not found: $path")
  }
  private fun guardConflict(path: String) {
    val parts=path.split("/"); val name=parts.last(); val parentPath=parts.dropLast(1)
    var parent=root(); for(part in parentPath) parent=parent.findFile(part) ?: return
    if(parent.listFiles().any{it.name?.startsWith(name)==true && it.name?.contains(".sync-conflict-")==true}) throw IllegalStateException("Conflict copy exists for $path")
  }
  @Command fun readText(invoke: Invoke) { scope.launch { try { val a=invoke.parseArgs(PathArgs::class.java); val f=file(a.path); val text=activity.contentResolver.openInputStream(f.uri)!!.bufferedReader().use { it.readText() }; invoke.resolveObject(mapOf("text" to text)) } catch(e:Exception){invoke.reject(e.message ?: "Read failed")} }
  }
  @Command fun writeTextAtomic(invoke: Invoke) { scope.launch { try { val a=invoke.parseArgs(TextArgs::class.java); guardConflict(a.path); val target=file(a.path,true); val temp=file(a.path+".atomic-tmp",true); activity.contentResolver.openOutputStream(temp.uri,"wt")!!.bufferedWriter().use{it.write(a.text)}; if(target.uri!=temp.uri) target.delete(); if(!temp.renameTo(target.name ?: "file")) throw IllegalStateException("Atomic replace failed"); invoke.resolve() } catch(e:Exception){invoke.reject(e.message ?: "Write failed")} }
  }
  @Command fun appendLine(invoke: Invoke) { scope.launch { try { val a=invoke.parseArgs(TextArgs::class.java); guardConflict(a.path); val f=file(a.path,true); val last=if(f.length()>0) activity.contentResolver.openInputStream(f.uri)!!.use{it.readBytes().lastOrNull()} else null; activity.contentResolver.openOutputStream(f.uri,"wa")!!.use{out->if(last!=null && last!=10.toByte())out.write(10);out.write(a.text.toByteArray());out.write(10)}; invoke.resolve() } catch(e:Exception){invoke.reject(e.message ?: "Append failed")} }
  }
  @Command fun listTree(invoke: Invoke) {
    scope.launch {
      try {
        fun walk(dir: DocumentFile, prefix: String): List<Map<String, Any>> {
          val rows = mutableListOf<Map<String, Any>>()
          for (entry in dir.listFiles()) {
            val name = entry.name ?: continue
            val path = if (prefix.isEmpty()) name else "$prefix/$name"
            rows.add(mapOf("path" to path, "isDir" to entry.isDirectory, "size" to entry.length(), "modifiedMs" to entry.lastModified()))
            if (entry.isDirectory) rows.addAll(walk(entry, path))
          }
          return rows
        }
        invoke.resolveObject(walk(root(), ""))
      } catch(e: Exception) { invoke.reject(e.message ?: "List failed") }
    }
  }
  @Command fun moveFile(invoke: Invoke) { scope.launch {
    try {
      val a = invoke.parseArgs(MoveArgs::class.java)
      guardConflict(a.from); guardConflict(a.to)
      val from = file(a.from)
      val targetParts = a.to.split("/")
      var parent = root()
      for (part in targetParts.dropLast(1)) {
        parent = parent.findFile(part) ?: parent.createDirectory(part) ?: throw IllegalStateException("Could not create destination folder")
      }
      if (parent.findFile(targetParts.last()) != null) throw IllegalStateException("Destination already exists")
      val moved = runCatching { DocumentsContract.moveDocument(activity.contentResolver, from.uri, from.parentFile!!.uri, parent.uri) }.getOrNull()
      if (moved == null) {
        val destination = parent.createFile("application/octet-stream", from.name ?: targetParts.last()) ?: throw IllegalStateException("Could not create destination")
        activity.contentResolver.openInputStream(from.uri)!!.use { input -> activity.contentResolver.openOutputStream(destination.uri, "wt")!!.use { output -> input.copyTo(output) } }
        if (!from.delete()) throw IllegalStateException("Could not remove the original after copy")
      }
      val landed = parent.findFile(from.name ?: targetParts.last())
      if (targetParts.last() != (from.name ?: targetParts.last())) landed?.renameTo(targetParts.last())
      invoke.resolve()
    } catch(e:Exception) { invoke.reject(e.message ?: "Move failed") }
  }
  }
  @Command fun deleteFile(invoke: Invoke) { scope.launch { try { val a=invoke.parseArgs(PathArgs::class.java); if(!file(a.path).delete()) throw IllegalStateException("Delete failed"); invoke.resolve() } catch(e:Exception){invoke.reject(e.message ?: "Delete failed")} }
  }
  @Command fun initLayout(invoke: Invoke) { scope.launch { try { fun mkdir(path:String){var d=root();for(p in path.split('/'))d=d.findFile(p)?:d.createDirectory(p)?:throw IllegalStateException("Could not create $p")}; listOf("areas","projects","tasks","tasks/done","tasks/trash","time").forEach(::mkdir);invoke.resolve() }catch(e:Exception){invoke.reject(e.message ?: "Layout failed")} }
  }
  @Command fun workspaceStatus(invoke: Invoke) { val deviceId=prefs.getString("device_id", null) ?: java.util.UUID.randomUUID().toString().replace("-", "").take(8).also { prefs.edit().putString("device_id",it).apply() }; invoke.resolveObject(mapOf("root" to prefs.getString("root_uri", null), "deviceId" to deviceId)) }
  private fun syncIndex(full: Boolean): Map<String, Int> {
    val previous=if(full) JSONObject() else runCatching { JSONObject(prefs.getString("index_snapshot", "{}")) }.getOrDefault(JSONObject())
    val snapshot=JSONObject(); val conflicts=JSONArray()
    fun walk(dir:DocumentFile,prefix:String){dir.listFiles().forEach { f -> val name=f.name ?: return@forEach; val path=if(prefix.isEmpty())name else "$prefix/$name"; if(name.contains(".sync-conflict-")){conflicts.put(path)}; if(f.isDirectory){walk(f,path)} else if(name.endsWith(".md") || name.endsWith(".jsonl")) {
      val mtime=f.lastModified(); val size=f.length(); val old=previous.optJSONObject(path); val record=if(old!=null && old.optLong("mtime")==mtime && old.optLong("size")==size) JSONObject(old.toString()) else {
        val raw=runCatching{activity.contentResolver.openInputStream(f.uri)!!.bufferedReader().use{it.readText()}}.getOrDefault("")
        val front=raw.substringAfter("---", "").substringBefore("---", "")
        fun field(key:String)=Regex("(?m)^"+Regex.escape(key)+":\\s*(?:\"([^\"]*)\"|'([^']*)'|([^\\n#]+))").find(front)?.let{it.groupValues.drop(1).firstOrNull{v->v.isNotBlank()}?.trim()}.orEmpty()
        JSONObject().put("id",field("id")).put("title",field("title").ifEmpty{field("name")}).put("status",field("status")).put("extra",front).put("raw",if(name.endsWith(".jsonl"))raw else "")
      }; record.put("path",path).put("kind",when{path.startsWith("areas/")->"area";path.startsWith("projects/")->"project";path.startsWith("tasks/done/")->"done_task";path.startsWith("tasks/trash/")->"trashed_task";path.startsWith("tasks/")->"task";else->"time"}).put("mtime",mtime).put("size",size);snapshot.put(path,record)
    } } }
    walk(root(),""); prefs.edit().putString("index_snapshot",snapshot.toString()).putString("index_conflicts",conflicts.toString()).apply()
    return mapOf("records" to snapshot.length(),"conflicts" to conflicts.length())
  }
  @Command fun rebuildIndex(invoke: Invoke) { scope.launch { try { invoke.resolveObject(syncIndex(true)) } catch(e:Exception){invoke.reject(e.message ?: "Index failed")} }
  }
  @Command fun indexSummary(invoke: Invoke) { scope.launch { try { invoke.resolveObject(syncIndex(false)) } catch(e:Exception){invoke.reject(e.message ?: "Index failed")} }
  }
  @Command fun lookupRecord(invoke: Invoke) { scope.launch { try { syncIndex(false); val a=invoke.parseArgs(LookupArgs::class.java); val cache=JSONObject(prefs.getString("index_snapshot","{}")); var found:JSONObject?=null; val keys=cache.keys(); while(keys.hasNext()){val value=cache.getJSONObject(keys.next());if(value.optString("kind")==a.kind && value.optString("id")==a.id){found=value;break}}; invoke.resolveObject(mapOf("record" to found?.let{mapOf("path" to it.optString("path"),"kind" to it.optString("kind"),"id" to it.optString("id"),"title" to it.optString("title"),"status" to it.optString("status"),"extra" to it.optString("extra"))})) }catch(e:Exception){invoke.reject(e.message ?: "Lookup failed")} }
  }
}
