# Fauste Live — Technical documentation

For developers and maintainers. The binding design is the spec,
[`docs/superpowers/specs/2026-12-24-fauste-live-design.md`](../superpowers/specs/2026-12-24-fauste-live-design.md).
These pages describe what is **implemented**.

| Document | Content |
|---|---|
| [The show model](model.md) | `fl-model`: the show, GO and the standby cue, stops, editing and undo, the patch |
| [The engine](engine.md) | `fl-engine`: preparing cues, the mixer, devices that are lost, threads |
| [Files](store.md) | `fl-store`: the show file, backups, what stays on each computer |
| [The processes](processes.md) | `fl-link` and `fl-app`: how the engine and the interface find each other, talk and fall |
| [The interface](interface.md) | The window of `fl-app`: its parts, what protects the show, drawing, texts |
| [Projection](projection.md) | `fl-video`, and the process of `fl-app` that shows pictures and videos |
| [Android](mobile.md) | `fl-mobile` and `mobile/android`: the service of the engine, files, building |
| [MIDI and OSC](control.md) | `fl-control`: control from outside, learning a press, and the messages of the cues |
| [Control from another device](remote.md) | `fl-link/src/remote`: who enters, the encrypted channel, the age of an order |
| [Release process](release-process.md) | Versions, packages, how a release is made and checked |
| [Testing](testing.md) | What each kind of test proves, what runs on demand, what is not proved |
| [Latency of GO](latency.md) | What was measured, how, and what is pending |
