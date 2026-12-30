package io.github.zocs.inoutnext

import android.app.*
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder

/** Foreground ownership for the retained Rust host; Stop is explicit. */
class SlintSharingService : Service() {
    companion object { @JvmStatic external fun stopNative(generation: Long) }
    private var stopped = false
    private var generation = 0L
    private var address = "Starting sharing…"
    override fun onCreate() {
        super.onCreate()
        getSystemService(NotificationManager::class.java).createNotificationChannel(NotificationChannel("sharing", "File sharing", NotificationManager.IMPORTANCE_LOW))
    }
    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val requested = intent?.getLongExtra("generation", 0) ?: 0
        if (intent?.action == "STOP") {
            if (requested == generation && requested == SlintActivity.sessionGeneration) { stopOwned(); stopSelf() }
            return START_NOT_STICKY
        }
        if (requested != SlintActivity.sessionGeneration || requested <= 0) return START_NOT_STICKY
        generation = requested; stopped = false
        intent?.getStringExtra("address")?.let { address = it }
        val open = PendingIntent.getActivity(this, 0, Intent(this, SlintActivity::class.java), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        val stopIntent = Intent(this, SlintSharingService::class.java).setAction("STOP").setData(android.net.Uri.parse("inout:stop:$generation")).putExtra("generation", generation)
        val stop = PendingIntent.getService(this, 1, stopIntent, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        val notice = Notification.Builder(this, "sharing").setSmallIcon(android.R.drawable.stat_sys_upload)
            .setContentTitle(getString(R.string.inout_display_name)).setContentText(address).setOngoing(true).setVisibility(Notification.VISIBILITY_PRIVATE)
            .setContentIntent(open)
            .addAction(Notification.Action.Builder(android.R.drawable.ic_menu_view, "Open", open).build())
            .addAction(Notification.Action.Builder(android.R.drawable.ic_menu_close_clear_cancel, "Stop", stop).build()).build()
        if (Build.VERSION.SDK_INT >= 29) startForeground(7100, notice, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC) else startForeground(7100, notice)
        return START_NOT_STICKY
    }
    private fun stopOwned() { if (!stopped && generation == SlintActivity.sessionGeneration) { stopped = true; stopNative(generation) } }
    override fun onTaskRemoved(rootIntent: Intent?) { stopOwned(); stopSelf() }
    override fun onTimeout(startId: Int, fgsType: Int) { stopOwned(); stopSelf() }
    override fun onDestroy() { stopOwned(); stopForeground(STOP_FOREGROUND_REMOVE); super.onDestroy() }
    override fun onBind(intent: Intent?): IBinder? = null
}
