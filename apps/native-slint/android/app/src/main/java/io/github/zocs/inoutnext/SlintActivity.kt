package io.github.zocs.inoutnext

import android.Manifest
import android.app.AlertDialog
import android.app.NativeActivity
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.Settings
import java.util.concurrent.Executors
import android.widget.EditText
import android.text.InputType

/** Host-only directory grants and dialogs; no WebView or HTTP path access. */
class SlintActivity : NativeActivity() {
    companion object {
        init { System.loadLibrary("share_native_slint") }
        @Volatile var sessionGeneration = 0L
    }
    private val worker = Executors.newSingleThreadExecutor()
    @Volatile private var selection = ""
    @Volatile private var selectedFiles: String? = null
    @Volatile private var editedText: String? = null
    @Volatile private var editedPort: String? = null
    @Volatile private var editedKey: String? = null
    fun editText(value: String): String { runOnUiThread {
        val input = EditText(this).apply { setText(value); inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_MULTI_LINE; minLines = 4 }
        AlertDialog.Builder(this).setTitle("Shared text").setView(input).setPositiveButton("Done") { _, _ -> editedText = input.text.toString() }.setNegativeButton("Cancel", null).show()
    }; return "" }
    fun takeText(): String = editedText?.let { editedText = null; org.json.JSONObject().put("text", it).toString() } ?: ""
    fun editKey(value: String): String { runOnUiThread {
        val input = EditText(this).apply { setText(value); inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD; isSingleLine = true }
        AlertDialog.Builder(this).setTitle("Access key").setView(input).setPositiveButton("Done") { _, _ -> editedKey = input.text.toString() }.setNegativeButton("Cancel", null).show()
    }; return "" }
    fun takeKey(): String = editedKey?.let { editedKey = null; org.json.JSONObject().put("text", it).toString() } ?: ""
    fun editPort(value: String): String { runOnUiThread {
        val input = EditText(this).apply { setText(value); inputType = InputType.TYPE_CLASS_NUMBER; isSingleLine = true }
        AlertDialog.Builder(this).setTitle("File port").setView(input).setPositiveButton("Done") { _, _ -> editedPort = input.text.toString() }.setNegativeButton("Cancel", null).show()
    }; return "" }
    fun takePort(): String = editedPort?.let { editedPort = null; org.json.JSONObject().put("text", it).toString() } ?: ""
    @Volatile private var appearance = ""
    fun systemAppearance(): String = if (resources.configuration.uiMode and android.content.res.Configuration.UI_MODE_NIGHT_MASK == android.content.res.Configuration.UI_MODE_NIGHT_YES) "dark" else "light"
    @Suppress("DEPRECATION")
    fun setAppearance(value: String): String {
        if (appearance == value) return ""
        appearance = value
        runOnUiThread {
            val dark = value == "dark"
            window.statusBarColor = if (dark) android.graphics.Color.rgb(22,22,23) else android.graphics.Color.rgb(242,242,247)
            window.navigationBarColor = if (dark) android.graphics.Color.rgb(22,22,23) else android.graphics.Color.rgb(242,242,247)
            if (Build.VERSION.SDK_INT >= 30) {
                val flags = android.view.WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS or android.view.WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS
                window.insetsController?.setSystemBarsAppearance(if (dark) 0 else flags, flags)
            } else {
                    val flags = android.view.View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR or android.view.View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR
                    window.decorView.systemUiVisibility = if (dark) window.decorView.systemUiVisibility and flags.inv() else window.decorView.systemUiVisibility or flags
            }
        }; return ""
    }
    private fun granted() = if (Build.VERSION.SDK_INT >= 30) Environment.isExternalStorageManager()
        else checkSelfPermission(Manifest.permission.READ_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED
    private fun requestGrant() { runOnUiThread {
        try {
            if (Build.VERSION.SDK_INT >= 30) startActivity(Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION, Uri.parse("package:$packageName")))
            else requestPermissions(arrayOf(Manifest.permission.READ_EXTERNAL_STORAGE, Manifest.permission.WRITE_EXTERNAL_STORAGE), 7101)
        } catch (_: RuntimeException) { }
    } }
    fun initialFolder(): String = Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS).path
    fun commonFolders(): String = org.json.JSONArray().apply {
        for ((name, kind) in listOf("Downloads" to Environment.DIRECTORY_DOWNLOADS, "Pictures" to Environment.DIRECTORY_PICTURES, "DCIM" to Environment.DIRECTORY_DCIM, "Documents" to Environment.DIRECTORY_DOCUMENTS))
            put(org.json.JSONArray(listOf(name, Environment.getExternalStoragePublicDirectory(kind).path)))
    }.toString()
    fun takeFolder(): String { val result = selection; selection = ""; return result }
    fun takeStop(): String = ""
    fun chooseFolder(): String {
        if (!granted()) { requestGrant(); return "Allow file access, then choose the folder again." }
        showFolder(initialFolder()); return ""
    }
    fun chooseFiles(): String {
        if (!granted()) { requestGrant(); return "Allow file access, then choose files again." }
        showFolder(initialFolder(), files = true); return ""
    }
    fun takeFiles(): String { val result = selectedFiles ?: return ""; selectedFiles = null; return result }
    private external fun browseNative(path: String, files: Boolean, page: Int): String
    private fun showFolder(folder: String, files: Boolean = false, page: Int = 0) { worker.execute {
        if (!granted()) { requestGrant(); return@execute }
        val listing = try { org.json.JSONObject(browseNative(folder, files, page)) } catch (_: RuntimeException) { null }
        runOnUiThread {
            if (isFinishing || isDestroyed) return@runOnUiThread
            if (listing == null || listing.has("error") || !granted()) { AlertDialog.Builder(this).setMessage("Folder unavailable. Check file access permission.").setPositiveButton("OK", null).show(); return@runOnUiThread }
            val current = listing.getString("path")
            val rows = listing.getJSONArray("entries")
            val children = (0 until rows.length()).map { rows.getJSONObject(it) }
            val labels = children.map { (if (it.getBoolean("directory")) "▸ " else "") + it.getString("name") }.toMutableList()
            if (page > 0) labels.add("Previous page")
            if (listing.getBoolean("next")) labels.add("Next page")
            val dialog = AlertDialog.Builder(this).setTitle(current)
                .setItems(labels.toTypedArray()) { _, index ->
                    if (index < children.size) {
                        val child = children[index]
                        if (child.getBoolean("directory")) showFolder(child.getString("path"), files)
                        else if (granted()) selectedFiles = org.json.JSONArray(listOf(child.getString("path"))).toString()
                    } else if (page > 0 && index == children.size) showFolder(current, files, page - 1)
                    else showFolder(current, files, page + 1)
                }
                .setNeutralButton("Up") { _, _ -> listing.optString("parent").takeIf { it.isNotEmpty() && it != "null" }?.let { showFolder(it, files) } }
                .setNegativeButton("Cancel", null)
            if (!files) dialog.setPositiveButton("Use this folder") { _, _ -> if (granted()) selection = current }
            dialog.show()
        }
    } }
    override fun onResume() {
        super.onResume()
        if (sessionGeneration > 0 && !granted()) SlintSharingService.stopNative(sessionGeneration)
    }
    fun prepareSharing(path: String): String {
        if (!granted()) { requestGrant(); return "Allow file access in Android settings before starting." }
        if (path.isEmpty()) return "Choose a folder."
        sessionGeneration += 1
        runOnUiThread {
            if (Build.VERSION.SDK_INT >= 33 && checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED)
                requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 7102)
            val intent = Intent(this, SlintSharingService::class.java).putExtra("generation", sessionGeneration)
            try { if (Build.VERSION.SDK_INT >= 26) startForegroundService(intent) else startService(intent) }
            catch (_: RuntimeException) { SlintSharingService.stopNative(sessionGeneration) }
        }
        return ""
    }
    fun sharingGeneration(): String = sessionGeneration.toString()
    fun sharingState(address: String): String { runOnUiThread {
        if (address.isEmpty()) stopService(Intent(this, SlintSharingService::class.java))
        else startService(Intent(this, SlintSharingService::class.java).putExtra("address", address).putExtra("generation", sessionGeneration))
    }; return "" }
    fun copyText(value: String): String { runOnUiThread { getSystemService(android.content.ClipboardManager::class.java).setPrimaryClip(android.content.ClipData.newPlainText("inout", value)) }; return "" }
    fun openLink(value: String): String { runOnUiThread { try { startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(value))) } catch (_: RuntimeException) { } }; return "" }
    fun showQr(value: String): String { runOnUiThread {
        val data = org.json.JSONObject(value)
        val side = data.getInt("size")
        if (side <= 0 || side > 177) return@runOnUiThread
        val scale = 8; val width = (side + 8) * scale
        val pixels = IntArray(width * width) { android.graphics.Color.WHITE }
        val dark = data.getJSONArray("dark")
        for (i in 0 until dark.length()) { val index = dark.getInt(i); val x = index % side + 4; val y = index / side + 4
            for (dy in 0 until scale) for (dx in 0 until scale) pixels[(y * scale + dy) * width + x * scale + dx] = android.graphics.Color.BLACK
        }
        val bitmap = android.graphics.Bitmap.createBitmap(pixels, width, width, android.graphics.Bitmap.Config.ARGB_8888)
        val view = android.widget.ImageView(this).apply { setImageBitmap(bitmap); adjustViewBounds = true }
        AlertDialog.Builder(this).setTitle(data.getString("address")).setView(view).setPositiveButton("Done", null).show()
    }; return "" }
    override fun onDestroy() { worker.shutdownNow(); super.onDestroy() }
}
