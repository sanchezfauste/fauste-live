package com.sanchezfauste.faustelive

/** The calls of the window (crates/fl-mobile/src/window.rs). None waits. */
object Native {
    init {
        System.loadLibrary("fl_mobile")
    }

    /** What the bars of the system and the cutout cover, in physical pixels. */
    external fun setInsets(left: Int, top: Int, right: Int, bottom: Int)

    /** Back: one step in the window, or out of it. */
    external fun back()

    /** Whether the show needs the screen on. */
    external fun keepOn(): Boolean

    /** The answer to [MainActivity.pick]. An empty list: nothing was chosen. */
    external fun picked(paths: Array<String>, error: String)
}
