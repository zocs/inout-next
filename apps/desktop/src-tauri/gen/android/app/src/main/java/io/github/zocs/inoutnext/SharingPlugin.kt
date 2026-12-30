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

@InvokeArg
class CommonFolderArgs { lateinit var id: String }
@InvokeArg
class SharingUpdateArgs { lateinit var address: String; var tools: Boolean = false; var generation: Long = 0 }
@InvokeArg
class SharingStartArgs { var generation: Long = 0 }
@InvokeArg
class SharingLocaleArgs { lateinit var locale: String }

@TauriPlugin
class SharingPlugin(private val activity: Activity) : Plugin(activity) {
  private val folders = FolderAccess(activity)

  @Command
  fun commonFolders(invoke: Invoke) { folders.common(invoke) }

  @Command
  fun chooseFolder(invoke: Invoke) { folders.choose(invoke, invoke.parseArgs(FolderArgs::class.java).previous) }

  @Command
  fun chooseCommonFolder(invoke: Invoke) { folders.shortcut(invoke, invoke.parseArgs(CommonFolderArgs::class.java).id) }

  @Command
  fun updateSharing(invoke: Invoke) {
    val args = invoke.parseArgs(SharingUpdateArgs::class.java)
    activity.startService(Intent(activity, SharingService::class.java).setAction(SharingService.UPDATE).putExtra("address", args.address).putExtra("tools", args.tools).putExtra("generation", args.generation))
    invoke.resolve()
  }

  @Command
  fun checkFolderAccess(invoke: Invoke) { folders.check(invoke, invoke.parseArgs(FolderAccessArgs::class.java).root) }
  @Command
  fun startSharing(invoke: Invoke) {
    try {
      SharingService.startFailure = null
      val generation = invoke.parseArgs(SharingStartArgs::class.java).generation
      val intent = Intent(activity, SharingService::class.java).putExtra("generation", generation)
      if (Build.VERSION.SDK_INT >= 26) activity.startForegroundService(intent) else activity.startService(intent)
      val handler = Handler(Looper.getMainLooper())
      val deadline = android.os.SystemClock.uptimeMillis() + 5000
      val wait = object : Runnable {
        override fun run() {
          if (SharingService.running.get() && SharingService.generation == generation) {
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
  fun sharingFailed(invoke: Invoke) {
    activity.runOnUiThread {
      val text = SharingService.strings(activity).getString(R.string.sharing_restart_failed)
      android.widget.Toast.makeText(activity, text, android.widget.Toast.LENGTH_LONG).show()
      SharingService.failure(activity)
      try { activity.startActivity(Intent(activity, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_REORDER_TO_FRONT)) } catch (_: RuntimeException) { }
      invoke.resolve()
    }
  }
  @Command
  fun setLocale(invoke: Invoke) {
    val locale = invoke.parseArgs(SharingLocaleArgs::class.java).locale
    activity.getSharedPreferences("sharing-presentation", Context.MODE_PRIVATE).edit().putString("locale", locale).apply()
    if (SharingService.running.get() && SharingService.active.get()) activity.startService(Intent(activity, SharingService::class.java).setAction(SharingService.UPDATE).putExtra("generation", SharingService.generation).putExtra("address", SharingService.address).putExtra("tools", SharingService.tools))
    SharingTile.requestUpdate(activity); invoke.resolve()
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
