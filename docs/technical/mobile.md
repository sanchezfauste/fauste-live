# Android (`fl-mobile`, `mobile/android`)

The same program, with its two processes held by the system (spec §3.4).

| Process | Kotlin | Rust |
|---|---|---|
| Activity | `MainActivity`: the window, the choosing of files, Back, the bars | `window.rs`: `android_main` and `System` for Android |
| `:engine` | `EngineService`: foreground, awake, focus, notification | `engine.rs`: starts `fl_app::host` and says what it does |

Both load `libfl_mobile.so` and talk through the local socket of
[the two processes](processes.md).

## Who keeps what alive

- The activity binds the service while it exists. The service starts the engine.
- `Outside` (`fl-app/src/outside.rs`) says whether the show needs the device. The
  service looks at it four times a second; when it does, it goes to the foreground
  with a partial wake lock, and lets go a minute after.
- With the engine killed, the system starts the service again if the activity is there;
  the window connects by itself and never starts a process.
- One engine that falls inside its process is started again up to three times in a row.
- The process of the activity ends with it, on purpose: the window library cannot
  start twice in one process.

## Files

Everything is under the private folder of the application: `data/shows/<id>/` has a
show and, in `media/`, its audio. `fl_store::shelf` lists, adopts and deletes them.
The choosers of the system give no paths, so `Copies.kt` copies what is chosen into
`cache/in`, and Rust moves it to its place. To take a show out, `portable` writes it
in `cache/out` and Kotlin copies it to the folder that the operator chooses.

## The network

The permission `INTERNET` is only for [the control from another device](remote.md). The
application opens no connection until the operator asks for it.

## The sound

The default device of AAudio follows the system and is not listed: the engine opens it
all the same, and the interface calls it *Output of the system*. The outputs that are
listed have stable names ([Fauste Core](https://github.com/sanchezfauste/fauste-core)).
When the system does not give the low-latency path, a notice says that the sound has
no priority; an emulator never gives it.

When headphones, Bluetooth or a USB card go, Android moves the sound to the speaker.
`EngineService` hears of it first and calls `Outside::set_gone`: the streams of the default
device are lost and are not opened again until something is plugged, or the operator
chooses *Output of the system* in the notice (N7).

The focus is asked for only while something sounds. Losing it changes nothing but a
notice (N4).

## Building

It needs a JDK 17 or later, the Android SDK with NDK 27, `cargo-ndk`, and the Rust targets
`aarch64-linux-android` and `x86_64-linux-android`.

```sh
scripts/package/android.sh debug                  # an APK to install and debug
ABIS=x86_64 scripts/package/android.sh release    # only for an emulator, and faster
scripts/package/android.sh release                # APK and AAB
scripts/check-mobile-isolation.sh                 # N9: `unsafe` only in fl-mobile
```

Without the release key (`FAUSTE_ANDROID_KEYSTORE` and the others that the script
names) they are signed with the test key.

## Trying it

```sh
adb shell am start -n com.sanchezfauste.faustelive/.MainActivity
adb shell kill -9 "$(adb shell pidof com.sanchezfauste.faustelive)"         # the window
adb shell kill -9 "$(adb shell pidof com.sanchezfauste.faustelive:engine)"  # the engine
adb shell dumpsys activity services com.sanchezfauste.faustelive
adb emu gsm call 5551234                                                    # a call
```

`kill` needs `adb root`, which an emulator without a store allows.
