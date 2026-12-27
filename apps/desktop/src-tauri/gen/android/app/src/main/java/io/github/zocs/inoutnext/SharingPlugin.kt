package io.github.zocs.inoutnext

import android.Manifest
import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Handler
import android.os.Looper
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin

@InvokeArg
class AddressArgs { lateinit var address: String }

@InvokeArg
class FolderArgs { var previous: String? = null }

@InvokeArg
class FolderAccessArgs { lateinit var root: String }

@TauriPlugin
class SharingPlugin(private val activity: Activity) : Plugin(activity) {
  private val folders = FolderAccess(activity)

  @Command
  fun chooseFolder(invoke: Invoke) { folders.choose(invoke, invoke.parseArgs(FolderArgs::class.java).previous) }

  @Command
  fun checkFolderAccess(invoke: Invoke) { folders.check(invoke, invoke.parseArgs(FolderAccessArgs::class.java).root) }
  @Command
  fun startSharing(invoke: Invoke) {
    try {
      SharingService.startFailure = null
      val intent = Intent(activity, SharingService::class.java)
      if (Build.VERSION.SDK_INT >= 26) activity.startForegroundService(intent) else activity.startService(intent)
      val handler = Handler(Looper.getMainLooper())
      val deadline = android.os.SystemClock.uptimeMillis() + 5000
      val wait = object : Runnable {
        override fun run() {
          if (SharingService.running.get()) {
            invoke.resolve()
            handler.postDelayed({ requestNotificationPermission() }, 1000)
          } else if (SharingService.startFailure != null || android.os.SystemClock.uptimeMillis() >= deadline) {
            activity.stopService(intent)
            invoke.reject("Android could not establish background sharing")
          } else handler.postDelayed(this, 25)
        }
      }
      handler.post(wait)
    } catch (error: RuntimeException) { invoke.reject("Android could not start background sharing") }
  }

  private fun requestNotificationPermission() {
    if (Build.VERSION.SDK_INT < 33 || activity.isFinishing || activity.isDestroyed) return
    if (activity.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED) return
    val preferences = activity.getSharedPreferences("sharing-notification", Context.MODE_PRIVATE)
    if (!preferences.getBoolean("requested", false)) {
      preferences.edit().putBoolean("requested", true).apply()
      activity.requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 5050)
    }
  }

  @Command
  fun stopSharing(invoke: Invoke) {
    activity.stopService(Intent(activity, SharingService::class.java))
    invoke.resolve()
  }

  @Command
  fun copyAddress(invoke: Invoke) {
    val address = invoke.parseArgs(AddressArgs::class.java).address
    activity.getSystemService(ClipboardManager::class.java).setPrimaryClip(ClipData.newPlainText("Sharing address", address))
    invoke.resolve()
  }
}
