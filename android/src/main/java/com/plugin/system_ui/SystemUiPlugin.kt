package com.plugin.system_ui

import android.app.Activity
import android.content.pm.ActivityInfo
import android.webkit.WebView
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@InvokeArg
internal class StyleArgs {
    lateinit var style: String
}

@InvokeArg
internal class VisibleArgs {
    var visible: Boolean = true
}

@InvokeArg
internal class EnabledArgs {
    var enabled: Boolean = true
}

@InvokeArg
internal class HiddenArgs {
    var hidden: Boolean = false
}

@InvokeArg
internal class OrientationArgs {
    lateinit var orientation: String
}

@TauriPlugin
class SystemUiPlugin(private val activity: Activity) : Plugin(activity) {
    private lateinit var insetsController: WindowInsetsControllerCompat

    override fun load(webView: WebView) {
        insetsController = WindowInsetsControllerCompat(
            activity.window,
            activity.window.decorView
        )
    }

    @Command
    fun setStatusBarStyle(invoke: Invoke) {
        val args = invoke.parseArgs(StyleArgs::class.java)
        activity.runOnUiThread {
            insetsController.isAppearanceLightStatusBars = (args.style == "dark")
        }
        invoke.resolve(JSObject().put("value", true))
    }

    @Command
    fun setStatusBarVisible(invoke: Invoke) {
        val args = invoke.parseArgs(VisibleArgs::class.java)
        activity.runOnUiThread {
            if (args.visible) {
                insetsController.show(WindowInsetsCompat.Type.statusBars())
            } else {
                insetsController.hide(WindowInsetsCompat.Type.statusBars())
            }
        }
        invoke.resolve(JSObject().put("value", true))
    }

    @Command
    fun setNavigationBarStyle(invoke: Invoke) {
        val args = invoke.parseArgs(StyleArgs::class.java)
        activity.runOnUiThread {
            insetsController.isAppearanceLightNavigationBars = (args.style == "dark")
        }
        invoke.resolve(JSObject().put("value", true))
    }

    @Command
    fun setHomeIndicatorAutoHidden(invoke: Invoke) {
        // No-op on Android (iOS-only feature)
        invoke.resolve(JSObject().put("value", true))
    }

    @Command
    fun setEdgeToEdge(invoke: Invoke) {
        val args = invoke.parseArgs(EnabledArgs::class.java)
        activity.runOnUiThread {
            WindowCompat.setDecorFitsSystemWindows(activity.window, !args.enabled)
        }
        invoke.resolve(JSObject().put("value", true))
    }

    @Command
    fun setImmersiveMode(invoke: Invoke) {
        val args = invoke.parseArgs(EnabledArgs::class.java)
        activity.runOnUiThread {
            if (args.enabled) {
                insetsController.hide(WindowInsetsCompat.Type.systemBars())
                insetsController.systemBarsBehavior =
                    WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
            } else {
                insetsController.show(WindowInsetsCompat.Type.systemBars())
                insetsController.systemBarsBehavior =
                    WindowInsetsControllerCompat.BEHAVIOR_DEFAULT
            }
        }
        invoke.resolve(JSObject().put("value", true))
    }

    @Command
    fun setOrientation(invoke: Invoke) {
        val args = invoke.parseArgs(OrientationArgs::class.java)
        activity.runOnUiThread {
            activity.requestedOrientation = when (args.orientation) {
                "portrait" -> ActivityInfo.SCREEN_ORIENTATION_PORTRAIT
                "landscape" -> ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE
                "auto" -> ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED
                else -> {
                    invoke.reject("Invalid orientation: ${args.orientation}")
                    return@runOnUiThread
                }
            }
        }
        invoke.resolve(JSObject().put("value", true))
    }
}
