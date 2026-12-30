package io.github.zocs.inoutnext

import android.Manifest
import android.app.Activity
import android.app.AlertDialog
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.Settings
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import java.io.File
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean

/** File-service preview adapter. Grants are checked before selection and start;
 * paths come from native controls, never HTTP. SAF/cloud documents need a provider. */
class FolderAccess(private val activity: Activity) {
  private val worker = Executors.newSingleThreadExecutor()
  private val selecting = AtomicBoolean(false)
  private val chinese: Boolean get() = activity.resources.configuration.locales[0].language == "zh"
  private fun text(en: String, zh: String) = if (chinese) zh else en
  private fun granted(): Boolean = if (Build.VERSION.SDK_INT >= 30) Environment.isExternalStorageManager()
    else activity.checkSelfPermission(Manifest.permission.READ_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED

  private fun requestAccess(invoke: Invoke) {
    activity.runOnUiThread {
      try {
        if (Build.VERSION.SDK_INT >= 30) {
          activity.startActivity(Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION, Uri.parse("package:" + activity.packageName)))
        } else activity.requestPermissions(arrayOf(Manifest.permission.READ_EXTERNAL_STORAGE, Manifest.permission.WRITE_EXTERNAL_STORAGE), 5051)
      } catch (_: RuntimeException) {
        if (Build.VERSION.SDK_INT >= 30) activity.startActivity(Intent(Settings.ACTION_MANAGE_ALL_FILES_ACCESS_PERMISSION))
      } finally { invoke.reject("Allow file access in Android settings, then choose the folder again.") }
    }
  }

  fun check(invoke: Invoke, root: String) {
    worker.execute {
      try {
        val folder = File(root).canonicalFile
        val privateFiles = activity.filesDir.canonicalFile
        val privateRoot = File(privateFiles, "shared")
        val internal = folder == privateRoot
        if (!internal && !granted()) { requestAccess(invoke); return@execute }
        if (!folder.isDirectory || !folder.canRead()) invoke.reject("The selected folder is unavailable") else invoke.resolve()
      } catch (_: Exception) { invoke.reject("The selected folder is unavailable") }
    }
  }

  fun common(invoke: Invoke) {
    worker.execute {
      val entries = org.json.JSONArray()
      for ((id, kind) in listOf("downloads" to Environment.DIRECTORY_DOWNLOADS, "pictures" to Environment.DIRECTORY_PICTURES, "camera" to Environment.DIRECTORY_DCIM, "documents" to Environment.DIRECTORY_DOCUMENTS)) {
        try {
          val folder = Environment.getExternalStoragePublicDirectory(kind).canonicalFile
          if (folder.isDirectory) { val item = JSObject(); item.put("id", id); item.put("path", folder.path); entries.put(item) }
        } catch (_: Exception) { }
      }
      val reply = JSObject(); reply.put("folders", entries); invoke.resolve(reply)
    }
  }

  fun shortcut(invoke: Invoke, id: String) {
    if (!granted()) { requestAccess(invoke); return }
    val kind = when (id) {
      "downloads" -> Environment.DIRECTORY_DOWNLOADS
      "pictures" -> Environment.DIRECTORY_PICTURES
      "camera" -> Environment.DIRECTORY_DCIM
      "documents" -> Environment.DIRECTORY_DOCUMENTS
      else -> { invoke.reject("The selected folder is unavailable"); return }
    }
    worker.execute {
      try {
        val folder = Environment.getExternalStoragePublicDirectory(kind).canonicalFile
        if (!folder.isDirectory || !folder.canRead()) { invoke.reject("The selected folder is unavailable"); return@execute }
        val reply = JSObject(); reply.put("path", folder.path); invoke.resolve(reply)
      } catch (_: Exception) { invoke.reject("The selected folder is unavailable") }
    }
  }

  fun choose(invoke: Invoke, previous: String?) {
    if (!granted()) { requestAccess(invoke); return }
    if (!selecting.compareAndSet(false, true)) { invoke.reject("Folder selection is already open"); return }
    val finished = AtomicBoolean(false)
    fun finish(path: String?) {
      if (finished.compareAndSet(false, true)) {
        selecting.set(false)
        val reply = JSObject()
        reply.put("path", path ?: org.json.JSONObject.NULL)
        invoke.resolve(reply)
      }
    }
    fun show(folder: File, page: Int = 0) {
      worker.execute {
        try {
          val current = folder.canonicalFile
          val directories = mutableListOf<File>()
          var truncated = false
          var skipped = 0
          if (Build.VERSION.SDK_INT >= 26) current.toPath().let { path ->
            java.nio.file.Files.newDirectoryStream(path).use { entries ->
              for (entry in entries) {
                if (java.nio.file.Files.isDirectory(entry, java.nio.file.LinkOption.NOFOLLOW_LINKS)) {
                  if (skipped < page * 512) { skipped++; continue }
                  if (directories.size == 512) { truncated = true; break }
                  directories.add(entry.toFile())
                }
              }
            }
          } else {
            val entries = current.listFiles() ?: throw java.io.IOException("Folder unavailable")
            for (entry in entries) if (entry.isDirectory) {
              if (skipped < page * 512) { skipped++; continue }
              if (directories.size == 512) { truncated = true; break }
              directories.add(entry)
            }
          }
          directories.sortBy { it.name.lowercase() }
          activity.runOnUiThread {
            if (finished.get()) return@runOnUiThread
            if (activity.isFinishing || activity.isDestroyed) { finish(null); return@runOnUiThread }
            val actions = mutableListOf(text("Use this folder", "选择此文件夹"), text("Parent folder", "上级文件夹"))
            if (page > 0) actions.add(text("Previous folders", "上一页文件夹"))
            if (truncated) actions.add(text("More folders", "下一页文件夹"))
            val labels = (actions + directories.map { it.name }).toTypedArray()
            AlertDialog.Builder(activity).setTitle(current.path + if (page > 0 || truncated) " · ${page + 1}" else "")
              .setItems(labels) { _, which ->
                if (which == 0) finish(current.path)
                else if (which == 1) show(current.parentFile ?: current)
                else if (page > 0 && which == 2) show(current, page - 1)
                else if (truncated && which == actions.size - 1) show(current, page + 1)
                else show(directories[which - actions.size])
              }
              .setNegativeButton(text("Cancel", "取消")) { _, _ -> finish(null) }
              .setOnCancelListener { finish(null) }.show()
          }
        } catch (_: Exception) {
          activity.runOnUiThread {
            if (finished.get()) return@runOnUiThread
            if (activity.isFinishing || activity.isDestroyed) { finish(null); return@runOnUiThread }
            AlertDialog.Builder(activity).setMessage(text("This folder cannot be read. Choose another folder.", "无法读取此文件夹，请选择其他文件夹。"))
              .setPositiveButton(text("Internal storage", "内部存储")) { _, _ -> show(Environment.getExternalStorageDirectory()) }
              .setNegativeButton(text("Cancel", "取消")) { _, _ -> finish(null) }.setOnCancelListener { finish(null) }.show()
          }
        }
      }
    }
    val external = Environment.getExternalStorageDirectory()
    show(if (previous != null && previous.startsWith(external.path)) File(previous) else external)
  }
}
