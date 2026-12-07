package ai.githubforksync.rn

import android.graphics.Color
import android.os.Build
import android.view.WindowInsetsController
import com.facebook.react.bridge.ReactApplicationContext
import java.io.File
import org.json.JSONArray
import org.json.JSONObject

/**
 * Rust gfs-state 的同步 TurboModule。
 *
 * create() 负责 Android 沙盒路径、Keystore 数据密钥与启动参数，随后把 JSON
 * 交给 Rust；其余方法都是纯透传。业务规则不在这里实现。
 */
class NativeGfsCoreModule(reactContext: ReactApplicationContext) :
    NativeGfsCoreSpec(reactContext) {

    private val context = reactContext
    private var handle: Long = 0

    override fun getName(): String = NAME

    override fun create(optionsJson: String): String {
        val options = JSONObject(optionsJson)
        val activity = context.currentActivity

        val dataDir = File(context.filesDir, "github-fork-sync").apply { mkdirs() }
        val logDir = File(dataDir, "logs").apply { mkdirs() }
        val settings = File(dataDir, "settings.json")
        val vault = File(dataDir, "tokens.dat")
        val key = VaultKeyStore.getOrCreate(context)

        val page = activity?.intent?.getStringExtra("page")
            ?: options.optString("page").takeIf { it.isNotEmpty() }
            ?: "repos"
        val theme = activity?.intent?.getStringExtra("theme")
            ?: options.optString("theme").takeIf { it.isNotEmpty() }
        val fixture = activity?.intent?.getBooleanExtra("fixture", false)
            ?: options.optBoolean("fixture", false)

        val config = JSONObject()
            .put("settings_path", settings.absolutePath)
            .put("vault_path", vault.absolutePath)
            .put("log_dir", logDir.absolutePath)
            .put("vault_key", JSONArray(key.map { it.toInt() and 0xFF }))
            .put("page", page)
            .put("fixture", fixture)
            .put("viewport_width", options.optDouble("viewportWidth", 390.0))
        if (theme != null) {
            config.put("theme", theme)
        }

        if (handle != 0L) {
            nativeDestroy(handle)
            handle = 0
        }
        handle = nativeCreate(config.toString())
        if (handle == 0L) {
            throw IllegalStateException(nativeLastError())
        }
        return nativeInitial(handle)
    }

    override fun call(method: String, argsJson: String): String =
        if (handle == 0L) errorJson("应用尚未初始化")
        else nativeCall(handle, method, argsJson)

    override fun meta(): String =
        if (handle == 0L) errorJson("应用尚未初始化") else nativeMeta(handle)

    override fun rows(): String =
        if (handle == 0L) errorJson("应用尚未初始化") else nativeRows(handle)

    override fun pump(): Boolean = handle != 0L && nativePump(handle)

    override fun effects(): String =
        if (handle == 0L) errorJson("应用尚未初始化") else nativeEffects(handle)

    override fun scrollTarget(): Double =
        if (handle == 0L) -1.0 else nativeScrollTarget(handle).toDouble()

    override fun destroy() {
        if (handle != 0L) {
            nativeDestroy(handle)
            handle = 0
        }
    }

    override fun launchOptions(): String {
        val activity = context.currentActivity
        val page = activity?.intent?.getStringExtra("page")
        val theme = activity?.intent?.getStringExtra("theme")
        val fixture = activity?.intent?.getBooleanExtra("fixture", false) ?: false
        val scenario = activity?.intent?.getStringExtra("scenario")
        return JSONObject()
            .put("fixture", fixture)
            .put("page", page ?: JSONObject.NULL)
            .put("theme", theme ?: JSONObject.NULL)
            .put("scenario", scenario ?: JSONObject.NULL)
            .toString()
    }

    override fun appVersion(): String = nativeVersion()

    override fun navPages(): String = nativeNavPages()

    override fun setSystemBars(dark: Boolean) {
        val activity = context.currentActivity ?: return
        activity.runOnUiThread {
            val window = activity.window
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                window.navigationBarColor = Color.TRANSPARENT
                window.statusBarColor = Color.TRANSPARENT
                window.isNavigationBarContrastEnforced = false
                val mask =
                    WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS or
                        WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS
                window.insetsController?.setSystemBarsAppearance(
                    if (dark) 0 else mask,
                    mask,
                )
            }
        }
    }

    override fun invalidate() {
        destroy()
        super.invalidate()
    }

    private fun errorJson(message: String): String =
        JSONObject().put("ok", false).put("error", message).toString()

    private external fun nativeCreate(configJson: String): Long
    private external fun nativeLastError(): String
    private external fun nativeInitial(handle: Long): String
    private external fun nativeCall(handle: Long, method: String, argsJson: String): String
    private external fun nativeMeta(handle: Long): String
    private external fun nativeRows(handle: Long): String
    private external fun nativePump(handle: Long): Boolean
    private external fun nativeEffects(handle: Long): String
    private external fun nativeScrollTarget(handle: Long): Long
    private external fun nativeDestroy(handle: Long)
    private external fun nativeVersion(): String
    private external fun nativeNavPages(): String

    companion object {
        const val NAME = "NativeGfsCore"

        init {
            System.loadLibrary("gfsbridge")
        }
    }
}
