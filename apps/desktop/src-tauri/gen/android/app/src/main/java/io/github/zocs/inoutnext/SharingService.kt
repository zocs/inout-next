package io.github.zocs.inoutnext

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import java.util.concurrent.atomic.AtomicBoolean

/** Process ownership for explicitly started sharing; never starts the Rust host itself. */
class SharingService : Service() {
  companion object {
    const val STOP = "io.github.zocs.inoutnext.STOP_SHARING"
    private const val CHANNEL = "active-sharing"
    private const val NOTICE = 5050
    val running = AtomicBoolean(false)
    @Volatile var startFailure: String? = null
    @JvmStatic external fun stopNative()
  }

  override fun onCreate() {
    super.onCreate()
    if (Build.VERSION.SDK_INT >= 26) {
      val channel = NotificationChannel(CHANNEL, getString(R.string.sharing_channel), NotificationManager.IMPORTANCE_LOW)
      getSystemService(NotificationManager::class.java).createNotificationChannel(channel)
    }
  }

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    if (intent?.action == STOP) { stopSharing(); return START_NOT_STICKY }
    try {
      val reopen = PendingIntent.getActivity(this, 0, Intent(this, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
      val stop = PendingIntent.getService(this, 1, Intent(this, SharingService::class.java).setAction(STOP), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
      val builder = if (Build.VERSION.SDK_INT >= 26) Notification.Builder(this, CHANNEL) else Notification.Builder(this)
      val notification = builder.setSmallIcon(android.R.drawable.stat_sys_upload)
        .setContentTitle(getString(R.string.inout_display_name))
        .setContentText(getString(R.string.sharing_active))
        .setOngoing(true).setContentIntent(reopen)
        .addAction(Notification.Action.Builder(android.R.drawable.ic_menu_close_clear_cancel, getString(R.string.sharing_stop), stop).build()).build()
      if (Build.VERSION.SDK_INT >= 29) startForeground(NOTICE, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)
      else startForeground(NOTICE, notification)
      running.set(true)
      startFailure = null
    } catch (error: RuntimeException) {
      startFailure = "Android denied the sharing foreground service"
      stopSharing()
    }
    return START_NOT_STICKY
  }

  private fun stopSharing() {
    if (running.getAndSet(false)) stopNative()
    if (Build.VERSION.SDK_INT >= 24) stopForeground(STOP_FOREGROUND_REMOVE) else stopForeground(true)
    stopSelf()
  }

  override fun onTaskRemoved(rootIntent: Intent?) { stopSharing() }
  override fun onTimeout(startId: Int, fgsType: Int) { stopSharing() }
  override fun onDestroy() {
    if (running.getAndSet(false)) stopNative()
    super.onDestroy()
  }
  override fun onBind(intent: Intent?): IBinder? = null
}
