package com.sanchezfauste.faustelive

import android.Manifest
import android.content.ActivityNotFoundException
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.ServiceConnection
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.Process
import android.util.Log
import android.view.KeyEvent
import android.view.WindowManager
import androidx.activity.OnBackPressedCallback
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.content.FileProvider
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import com.google.androidgamesdk.GameActivity
import java.io.File
import java.io.FileNotFoundException
import java.io.IOException
import java.util.concurrent.Executors

/**
 * The window is drawn in Rust (`android_main` of crates/fl-mobile). This
 * activity holds the service of the engine while it is there, and asks the
 * operator for files with what the system has.
 */
class MainActivity : GameActivity() {
    private val handler = Handler(Looper.getMainLooper())
    private val worker = Executors.newSingleThreadExecutor()
    private val copies by lazy { Copies(applicationContext) }

    /** Where what is chosen is copied, or what is copied to where is chosen. */
    private var folder = File("")

    private val oneFile = registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        bring(listOfNotNull(uri))
    }
    private val manyFiles =
        registerForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { bring(it) }
    private val show = registerForActivityResult(ActivityResultContracts.OpenDocumentTree()) { uri ->
        answer { uri?.let { listOf(copies.treeInto(it, folder).path) }.orEmpty() }
    }
    private val place = registerForActivityResult(ActivityResultContracts.OpenDocumentTree()) { uri ->
        answer { uri?.let { listOf(copies.folderTo(folder, it)) }.orEmpty() }
    }
    private val permission =
        registerForActivityResult(ActivityResultContracts.RequestPermission()) { }

    /** While it is bound, the system starts the engine again if it falls. */
    private val engine = object : ServiceConnection {
        override fun onServiceConnected(name: ComponentName?, service: IBinder?) = Unit
        override fun onServiceDisconnected(name: ComponentName?) = Unit
    }

    private val follow = object : Runnable {
        override fun run() {
            if (Native.keepOn()) {
                window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
            } else {
                window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
            }
            handler.postDelayed(this, POLL_MS)
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        bindService(
            Intent(this, EngineService::class.java),
            engine,
            Context.BIND_AUTO_CREATE or Context.BIND_IMPORTANT,
        )
        // Before the window, which looks for it once.
        copyNotices()
        super.onCreate(savedInstanceState)
        if (Build.VERSION.SDK_INT >= 33) {
            permission.launch(Manifest.permission.POST_NOTIFICATIONS)
        }
        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() = Native.back()
        })
        ViewCompat.setOnApplyWindowInsetsListener(window.decorView) { view, insets ->
            val covered = insets.getInsets(
                WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()
            )
            Native.setInsets(covered.left, covered.top, covered.right, covered.bottom)
            ViewCompat.onApplyWindowInsets(view, insets)
        }
        handler.post(follow)
    }

    /**
     * The process of the window ends with it, and the engine is in another
     * one: the next window starts clean.
     */
    override fun onDestroy() {
        handler.removeCallbacks(follow)
        unbindService(engine)
        Process.killProcess(Process.myPid())
        super.onDestroy()
    }

    /** GameActivity would give the key to the window, which does not know it. */
    override fun onKeyDown(keyCode: Int, event: KeyEvent): Boolean =
        keyCode == KeyEvent.KEYCODE_BACK || super.onKeyDown(keyCode, event)

    override fun onKeyUp(keyCode: Int, event: KeyEvent): Boolean {
        if (keyCode == KeyEvent.KEYCODE_BACK) {
            Native.back()
            return true
        }
        return super.onKeyUp(keyCode, event)
    }

    /** From Rust: the window ended. */
    @Suppress("unused")
    fun leave() = runOnUiThread { finishAndRemoveTask() }

    /** From Rust: out of sight, with the show going on. */
    @Suppress("unused")
    fun hide() = runOnUiThread { moveTaskToBack(true) }

    /** From Rust: `Pick` of window.rs. It answers with [Native.picked]. */
    @Suppress("unused")
    fun pick(what: Int, folder: String) = runOnUiThread {
        this.folder = File(folder)
        try {
            when (what) {
                0 -> oneFile.launch(AUDIO)
                1 -> manyFiles.launch(AUDIO)
                2 -> show.launch(null)
                else -> place.launch(null)
            }
        } catch (e: ActivityNotFoundException) {
            Native.picked(emptyArray(), e.message ?: "no application to choose files")
        }
    }

    /** From Rust: a file of the application, with whatever shows it. */
    @Suppress("unused")
    fun open(path: String) = runOnUiThread {
        try {
            val uri = FileProvider.getUriForFile(this, "$packageName.files", File(path))
            startActivity(
                Intent(Intent.ACTION_VIEW)
                    .setDataAndType(uri, "text/html")
                    .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            )
        } catch (e: RuntimeException) {
            Log.w(TAG, "nothing opens $path", e)
        }
    }

    private fun bring(files: List<Uri>) = answer { files.map { copies.fileInto(it, folder).path } }

    /** Copies away from the window, and says how it went. */
    private fun answer(work: () -> List<String>) {
        worker.execute {
            try {
                Native.picked(work().toTypedArray(), "")
            } catch (e: IOException) {
                Native.picked(emptyArray(), e.message ?: e.toString())
            } catch (e: RuntimeException) {
                // Whoever gives the files may fail in any way.
                Native.picked(emptyArray(), e.message ?: e.toString())
            }
        }
    }

    /** The notices of the libraries, which only a release has. */
    private fun copyNotices() {
        val copy = File(filesDir, NOTICES)
        try {
            assets.open(NOTICES).use { input ->
                copy.parentFile?.mkdirs()
                copy.outputStream().use { input.copyTo(it) }
            }
        } catch (e: FileNotFoundException) {
            copy.delete()
        } catch (e: IOException) {
            Log.w(TAG, "the notices are not copied", e)
        }
    }

    private companion object {
        const val TAG = "fauste"
        const val POLL_MS = 500L
        const val NOTICES = "licenses/THIRD-PARTY.html"

        /** Some systems do not know every audio format as such. */
        val AUDIO = arrayOf("audio/*", "application/ogg", "application/octet-stream")
    }
}
