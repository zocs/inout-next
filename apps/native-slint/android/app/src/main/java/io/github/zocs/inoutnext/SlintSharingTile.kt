package io.github.zocs.inoutnext

import android.app.PendingIntent
import android.content.Intent
import android.os.Build
import android.service.quicksettings.Tile
import android.service.quicksettings.TileService

/** An active tile stops sharing; a cold/inactive tile opens explicit setup. */
class SlintSharingTile : TileService() {
    companion object { init { System.loadLibrary("share_native_slint") }; @JvmStatic external fun stateNative(): Int }
    override fun onStartListening() {
        super.onStartListening()
        qsTile?.apply { label = getString(R.string.inout_display_name); state = if (stateNative() == 1) Tile.STATE_ACTIVE else Tile.STATE_INACTIVE; updateTile() }
    }
    override fun onClick() {
        super.onClick()
        if (stateNative() == 1) {
            SlintSharingService.stopNative(SlintActivity.sessionGeneration)
            qsTile?.apply { state = Tile.STATE_INACTIVE; updateTile() }
        } else {
            val launch = Intent(this, SlintActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
            if (Build.VERSION.SDK_INT >= 34) startActivityAndCollapse(PendingIntent.getActivity(this, 7102, launch, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE))
            else { @Suppress("DEPRECATION") startActivityAndCollapse(launch) }
        }
    }
}
