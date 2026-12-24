package com.sanchezfauste.faustelive

import android.content.Context

/** The calls of the engine, in its process (crates/fl-mobile/src/engine.rs). */
object Engine {
    init {
        System.loadLibrary("fl_mobile")
    }

    /** Bit of [state]: the engine runs. */
    const val RUNS = 1

    /** Bit of [state]: the show is on, or something sounds or waits. */
    const val ACTIVE = 2

    /** Starts it, if it does not run. */
    external fun start(context: Context, home: String)

    external fun state(): Int

    /** The name of the show. */
    external fun show(): String

    /** The cues that sound, one by line. */
    external fun sounding(): String

    /** Another application took the sound of the device. */
    external fun soundTaken()

    /**
     * What the system played through was unplugged, and it goes on through the
     * speaker: the show does not follow it (N7).
     */
    external fun setGone(gone: Boolean)

    /** Saves and ends. It waits for a moment. */
    external fun close(home: String)
}
