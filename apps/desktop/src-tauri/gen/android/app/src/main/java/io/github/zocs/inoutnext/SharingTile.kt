package io.github.zocs.inoutnext

import android.app.PendingIntent
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.os.Build
import android.service.quicksettings.Tile
import android.service.quicksettings.TileService

/** Restart only the last confirmed in-process configuration. Cold starts open setup. */
class SharingTile : TileService() {
  override fun onStartListening() { update() }
  override fun onClick() {
    if (SharingService.active.get()) {
      startService(Intent(this, SharingService::class.java).setAction(SharingService.STOP).putExtra("generation", SharingService.generation))
      return
    }
    val accepted = try { SharingService.startNative() } catch (_: UnsatisfiedLinkError) { false }
    if (!accepted) {
      val intent = Intent(this, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
      if (Build.VERSION.SDK_INT >= 34) startActivityAndCollapse(PendingIntent.getActivity(this, 3, intent, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT))
      else { @Suppress("DEPRECATION") startActivityAndCollapse(intent) }
    }
  }
  private fun update() {
    val tile = qsTile ?: return
    val text = SharingService.strings(this)
    tile.state = if (SharingService.active.get()) Tile.STATE_ACTIVE else Tile.STATE_INACTIVE
    tile.label = text.getString(R.string.inout_display_name)
    if (Build.VERSION.SDK_INT >= 29) tile.subtitle = if (SharingService.active.get()) text.getString(R.string.sharing_active_short) else text.getString(R.string.sharing_stopped)
    tile.updateTile()
  }
  companion object {
    fun requestUpdate(context: Context) {
      try { TileService.requestListeningState(context, ComponentName(context, SharingTile::class.java)) } catch (_: RuntimeException) { }
    }
  }
}
