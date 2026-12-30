package io.github.zocs.inoutnext

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.res.Configuration
import android.content.pm.ServiceInfo
import android.net.Uri
import android.os.Build
import android.os.IBinder
import android.os.LocaleList
import java.util.Locale
import java.util.concurrent.atomic.AtomicBoolean

/** Native foreground ownership; only Rust readiness may advertise active sharing. */
class SharingService : Service() {
  private var sessionGeneration = 0L
  companion object {
    const val STOP = "io.github.zocs.inoutnext.STOP_SHARING"
    const val UPDATE = "io.github.zocs.inoutnext.UPDATE_SHARING"
    private const val CHANNEL = "active-sharing"
    private const val NOTICE = 5050
    val running = AtomicBoolean(false)
    val active = AtomicBoolean(false)
    @Volatile var generation = 0L
    @Volatile var address = ""
    @Volatile var tools = false
    @Volatile var startFailure: String? = null
    @JvmStatic external fun stopNative(generation: Long)
    @JvmStatic external fun startNative(): Boolean
    fun strings(context: Context): Context {
      val locale = context.getSharedPreferences("sharing-presentation", Context.MODE_PRIVATE).getString("locale", "") ?: ""
      if (locale !in listOf("en", "zh-Hans", "zh-Hant")) return context
      val configuration = Configuration(context.resources.configuration)
      configuration.setLocales(LocaleList(Locale.forLanguageTag(locale)))
      return context.createConfigurationContext(configuration)
    }
    fun failure(context: Context) {
      val text = strings(context)
      val manager = context.getSystemService(NotificationManager::class.java)
      if (Build.VERSION.SDK_INT >= 26) manager.createNotificationChannel(NotificationChannel("sharing-problems", text.getString(R.string.sharing_channel), NotificationManager.IMPORTANCE_DEFAULT))
      val open = PendingIntent.getActivity(context, 4, Intent(context, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
      val builder = if (Build.VERSION.SDK_INT >= 26) Notification.Builder(context, "sharing-problems") else Notification.Builder(context)
      try { manager.notify(5051, builder.setSmallIcon(android.R.drawable.stat_sys_warning).setContentTitle(text.getString(R.string.inout_display_name)).setContentText(text.getString(R.string.sharing_restart_failed)).setContentIntent(open).setAutoCancel(true).setVisibility(Notification.VISIBILITY_PRIVATE).build()) } catch (_: RuntimeException) { }
    }
  }
  override fun onCreate() {
    super.onCreate()
    if (Build.VERSION.SDK_INT >= 26) getSystemService(NotificationManager::class.java).createNotificationChannel(NotificationChannel(CHANNEL, strings(this).getString(R.string.sharing_channel), NotificationManager.IMPORTANCE_LOW))
  }
  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    val requested = intent?.getLongExtra("generation", 0) ?: 0
    if (intent?.action == STOP) {
      if (requested == generation && sessionGeneration == generation) stopSharing()
      return START_NOT_STICKY
    }
    if (intent?.action == UPDATE) {
      if (requested != generation || !running.get()) return START_NOT_STICKY
      address = intent.getStringExtra("address") ?: ""; tools = intent.getBooleanExtra("tools", false)
      active.set(true)
    } else {
      if (requested <= 0 || requested < generation) return START_NOT_STICKY
      generation = requested; sessionGeneration = requested; active.set(false); address = ""; tools = false
    }
    try {
      val text = strings(this)
      val reopen = PendingIntent.getActivity(this, 0, Intent(this, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
      val stopIntent = Intent(this, SharingService::class.java).setAction(STOP).setData(Uri.parse("inout:stop:" + generation)).putExtra("generation", generation)
      val stop = PendingIntent.getService(this, 1, stopIntent, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
      val builder = if (Build.VERSION.SDK_INT >= 26) Notification.Builder(this, CHANNEL) else Notification.Builder(this)
      val notification = builder.setSmallIcon(R.drawable.ic_sharing).setContentTitle(text.getString(R.string.inout_display_name))
        .setContentText(if (active.get()) address else text.getString(R.string.sharing_starting)).setVisibility(Notification.VISIBILITY_PRIVATE).setOngoing(true).setContentIntent(reopen)
        .addAction(Notification.Action.Builder(android.R.drawable.ic_menu_view, text.getString(R.string.sharing_open), reopen).build())
        .addAction(Notification.Action.Builder(android.R.drawable.ic_menu_close_clear_cancel, text.getString(R.string.sharing_stop), stop).build()).build()
      if (Build.VERSION.SDK_INT >= 29) startForeground(NOTICE, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC) else startForeground(NOTICE, notification)
      running.set(true); startFailure = null; SharingTile.requestUpdate(this)
    } catch (_: RuntimeException) { startFailure = "Android denied the sharing foreground service"; stopSharing() }
    return START_NOT_STICKY
  }
  private fun stopSharing() {
    if (sessionGeneration != generation) return
    active.set(false); SharingTile.requestUpdate(this)
    if (running.getAndSet(false)) stopNative(sessionGeneration)
    if (Build.VERSION.SDK_INT >= 24) stopForeground(STOP_FOREGROUND_REMOVE) else stopForeground(true)
    stopSelf()
  }
  override fun onTaskRemoved(rootIntent: Intent?) { stopSharing() }
  override fun onTimeout(startId: Int, fgsType: Int) { stopSharing() }
  override fun onDestroy() {
    if (sessionGeneration == generation) {
      active.set(false); SharingTile.requestUpdate(this)
      if (running.getAndSet(false)) stopNative(sessionGeneration)
    }
    super.onDestroy()
  }
  override fun onBind(intent: Intent?): IBinder? = null
}
