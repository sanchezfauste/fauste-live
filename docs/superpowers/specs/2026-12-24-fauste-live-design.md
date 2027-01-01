# Fauste Live — Design Spec

- **Date:** 2026-12-24
- **Status:** Built, phases 0 to 8; what is left to try on real shows is in the roadmap of the README
- **Scope of this document:** the product vision and the architecture for every phase, and the full detail of **Phase 1**. Later phases get their own spec → plan → implementation cycle; only their boundaries are fixed here.
- **Related:** the [Fauste Core design](https://github.com/sanchezfauste/fauste-core/blob/master/docs/superpowers/specs/2026-12-24-fauste-core-design.md), which is Phase 0.

---

## 1. Purpose

Fauste Live is a desktop application that fires sound cues during a live show: theatre, dance, events or any other performance. An operator prepares a list of cues and, during the show, presses **GO** to play the next one.

**The absolute priority is that it does not fail during the show.** Where a feature and reliability conflict, reliability wins.

It is a sibling of Fauste Player: same method, same documentation, same visual identity, same technology.

### Goals

- Linux, Windows and macOS from one Rust codebase; Android after 1.0 on the same core.
- The audio goes on if the interface freezes, crashes or is killed.
- GO is immediate and its latency is measured, not assumed.
- Any number of outputs. Music can leave through output 1 and an effect through output 2, each on its own channel of the mixing desk, or everything through one. The show decides; the application sets no limit.
- A simple show stays simple: one stereo output and nothing to configure.
- No internet connection, account or update is ever needed or attempted during a show.

### Non-goals

- Multitrack audio editing.
- Radio playout: that is Fauste Player.
- Timecode, lighting, plugins and a synchronised backup computer: possible later, with their own specs. The backup computer is the answer to a failed computer; Phase 1 does not protect from that.

### Anti-goals (a failure even if it technically works)

- A sound that starts by itself after a start, a crash or a reconnection.
- Sound that jumps to an output nobody chose, such as the laptop's speaker.
- An operator who cannot stop the sound because the window does not answer.
- A cue that fails silently: every failure is seen, before the show if possible.

### 1.1 Language rule

The same as Fauste Player: all code, comments, documents and commits in English. Interface texts are Fluent messages; `en-US` is the source, and the ten other languages of the family are translated with AI in the same change and marked as such: a test asks for the same messages in all of them.

### 1.2 Product names

The rule, the allowed exceptions and the checks are those of the Fauste Core design, §3. They apply from the first commit. Hardware is described by what it is ("an 8-output USB interface").

### 1.3 Glossary

| Concept | Code term | Notes |
|---|---|---|
| The document: cues, outputs, notes | `Show` | |
| One step of the list | `Cue` | |
| The list, in order | `CueList` | one per show in Phase 1 |
| A titled part of the list, which may hold others | `Scene` | an act is a scene with scenes |
| The cue GO will fire | `standby` | theatre practice |
| Fire the standby cue | `go` | |
| A named destination of the sound | `Output` | "Main", "Effects"; part of the show |
| Which device channels an output uses on this computer | `Patch` | not part of the show |
| A cue's level into an output | `Send` | mixing desk term |
| A sounding instance of a cue | `Voice` | |
| Stop everything with a fade | `fade_stop_all` | |
| Stop everything now | `panic` | |
| The process that plays | engine | |
| The process with the window | interface | |

## 2. Approaches considered

1. **One process, as in Fauste Player.** The simplest. It survives a freeze or an error of the interface code, but a crash inside the graphics driver ends the process and the sound.
2. **Two processes, engine and interface (chosen by the maintainer).** The sound survives any failure of the interface. The cost is a link between them, with its start, its end and its failures to design and test on every system.
3. **One process and a watchdog that restarts it.** Cheap, but it leaves seconds of silence, and something would have to start playing by itself.

The technology is Rust and egui, as in Fauste Player. Its real-time path is already proven there not to allocate (`assert_no_alloc` around the render), and it survives the loss of a device. Nothing found so far disqualifies it; the GO latency (§8) is still to be measured, and a bad result reopens this decision.

## 3. Architecture

```
  Interface process                         Engine process
 ┌──────────────────────┐   commands      ┌──────────────────────────────┐
 │ egui window          │ ──────────────► │ director: the show, the rules│
 │ no state of its own  │                 │ undo, saving, log            │
 │ beyond the view      │ ◄────────────── │        │                     │
 └──────────────────────┘ state, meters   │        ▼                     │
                                          │ readers ──► voices ──► mixer │
                                          │             per device ──► 🔊│
                                          └──────────────────────────────┘
```

### 3.1 Crates

| Crate | Responsibility |
|---|---|
| `fl-model` | The show, the rules of §4 as pure functions, configuration. No I/O, no threads |
| `fl-engine` | Director thread, preloading, voices, mixer, device loss, latency measurement |
| `fl-store` | Show files, patches, configuration, backups, migrations |
| `fl-link` | The messages between the processes and the local connection |
| `fl-control` | What arrives by MIDI and OSC (Phase 6), as orders for the engine |
| `fl-app` | The `fauste-live` binary: the interface, and the engine when started as `fauste-live engine` |
| `fl-mobile` | Android (Phase 5): the activity, the service of the engine and their calls |

From Fauste Core: `fc-backends`, `fc-dsp`, `fc-decode`. The resampler and the ramps of Fauste Player move to Fauste Core with the plan that needs them here.

`unsafe_code` is forbidden in every crate but `fl-mobile` (N9). `unwrap`, `expect` and `panic` are denied outside tests.

### 3.2 The two processes

- **P1** The user starts `fauste-live`. It becomes the interface, looks for a running engine of the same user and connects to it; without one, it starts one.
- **P2** The engine owns everything that matters: the show, the standby cue, undo, saving and the log. The interface sends commands and draws what it receives. Losing the interface loses nothing but the view.
- **P3** If the connection ends without a goodbye, the engine goes on and starts a new interface, which shows the show as it is. After `interface.max_restarts` (3) in `interface.restart_window_secs` (60) it stops trying and keeps playing; starting `fauste-live` by hand always reconnects.
- **P4** If the interface freezes, the operator starts `fauste-live` again: the engine drops the interface that has not answered for `interface.unresponsive_ms` (3000) and accepts the new one. If the old one does answer, it is brought to the front instead.
- **P5** Closing the window while something sounds asks first and offers **Stop and close** or **Cancel**. Closing ends both processes, after saving.
- **P6** If the engine dies, the sound stops. The interface says so and starts another, with the show open, the standby cue where it was, and nothing playing. A show that had reached its end comes back at its end, not at its first cue.
- **P7** The engine never waits for the interface. Outgoing messages go through a bounded queue; if the interface is slow, only the latest state is kept.
- **P8** The link is local to the computer and the user (a Unix socket, a named pipe on Windows). It opens no network port. Messages have a maximum size and a version; both processes are the same program, and a different version is refused with an explanation.
- **P9** Reading an audio file can only damage the cue it belongs to: a decoder error or panic marks that cue as broken.

On Android the two processes are the activity and a service (§3.4).

### 3.3 Threads of the engine

| Thread | Priority | Work |
|---|---|---|
| Device callback, one per device | real time | the mixer; never allocates, frees, locks, logs, does I/O or panics |
| Director | above normal | receives commands and events, applies the rules, sends commands to the mixers. It wakes at once when something arrives, so a GO never waits for a poll. It also looks at the sound every 10 ms while something sounds, loads or is lost, and every 250 ms otherwise |
| Preparers | above normal | decode and resample the start of the next cues. One of them is always left for the standby cue, and there are more when all of them wait for disks that do not answer |
| Feeders, one per long file | above normal | keep its buffer full, so that a disk that hangs silences only its file |
| Devices | normal | opening and closing a device, which may take long; one short-lived thread each time |
| Store | normal | saving and the log |
| Link | normal | the connection with the interface |

The mixer receives memory through a lock-free queue and gives it back through another, as in Fauste Player. While a device is lost, a virtual clock renders its mixer.

### 3.4 On Android (Phase 5)

The application is the same, with a layout for small screens (U17 to U19). The system, and not the program, decides which processes live, so:

- **N1** The engine runs in a service with a process of its own, and the interface in that of the activity, with the messages of §3.2. The show goes on without its interface, whether it was closed, killed or fell. If the engine falls, P6.
- **N2** While the show is in Show, or something sounds or waits, the service is in the foreground with a notification, and the processor and the screen stay on. It is let go a minute later.
- **N3** After the system ends the application nothing plays by itself: the show opens with the standby where it was.
- **N4** Nothing outside controls the sound: the media buttons do nothing. When another application takes the sound of the device, the show goes on and a notice says so.
- **N5** The application keeps each show in a folder of its own with a copy of its audio, because it cannot count on files of others. It lists, opens and deletes them. It asks for no permission to read files, and has none for the network.
- **N6** A show comes from, and goes to, a folder that the operator chooses, in the format of S7: the same show works on a computer and on a phone.
- **N7** The sound leaves through the output that the system chooses, or through one that is assigned (§4.5). When what the system played through is unplugged, the show does not follow it to the speaker of the device: the output is lost, as in R22 to R25, until something is plugged again or the operator accepts the speaker.
- **N8** Back undoes one step of the interface. From the list it closes the application or, while N2 holds, sends it to the background.
- **N9** `unsafe` is allowed only in `fl-mobile`, the crate that talks to the system, and each use says why it is right.

## 4. Rules of the show (normative, Phase 1)

Each rule has at least one test with its number.

### 4.1 Cues

- **R1** Every cue has: a number (free text, such as `12.5`), a name, notes, a colour and a kind. The order in the list is what counts; the number is a label and may repeat or be empty.
- **R2** Kinds in Phase 1:
  - **Audio:** a file, a level in dB, and a send level for each output (by default, 0 dB to the show's first output and off to the others).
  - **Fade:** a target cue, a final level, a duration, a curve, and whether to stop the target at the end.
  - **Stop:** a target cue, or everything, with a fade time (0 is a cut with a de-click).
- **R3** Audio cues play whole and in stereo in Phase 1. A mono file sounds on both sides; a file with more channels is reduced to stereo. Trimming, fades in, loops and more channels are Phase 2.

### 4.2 GO and standby

- **R4** GO fires the standby cue and, once it has fired, moves the standby to the next cue in the list. After the last cue there is no standby, and GO does nothing but say so.
- **R5** A second GO within `go.min_interval_ms` (300; 0–2000, 0 turns it off) of an accepted one is ignored, and the screen shows it. A key held down counts once.
- **R6** The operator can put any cue on standby. That never changes what sounds.
- **R7** GO on a broken cue (missing or unreadable file) plays nothing, and the cue **stays on standby**, however many times GO is pressed. A large notice says why and which key skips it. An operator who hears nothing tends to press GO again, and that must never fire the next cue early. Skipping is always deliberate (R6).
- **R8** GO on a cue that is not loaded yet plays it as soon as it can. Until it sounds it stays on standby, a notice says it is loading, and further GOs are ignored. If it turns out to be broken, R7 applies. Putting another cue on standby abandons the waiting one, which then never sounds. The log records how late it was.
- **R9** Firing a cue that is already sounding starts it again from the beginning; the previous voice ends with a de-click. Different cues overlap without limit but the configured capacity (`engine.max_voices`, 64).

### 4.3 Fades and stops

- **R10** A fade starts from the level the voice has at that moment and replaces a fade in progress on it. With no voice sounding it does nothing but say so. One that stops its target also discards it if it still waits (R41), as a stop does.
- **R11** **Fade stop all** fades every voice to silence in `stop.fade_ms` (2000) and stops it. It also abandons a cue waiting to load (R8). Used again while it fades, it is a panic.
- **R12** **Panic** silences everything with a de-click (`engine.declick_ms`, 5) and discards every pending action.
- **R13** Neither moves the standby, so GO can go on with the show.
- **R31** The operator can also stop one sounding cue, with the same fade of `stop.fade_ms`. Used again on it while it fades, it cuts it.

### 4.4 Safety

- **R14** Nothing plays by itself after a start, a crash or the opening of a show, except a cue at its time of the day, which the operator accepted (R103).
- **R15** A sounding cue cannot be deleted, and its file cannot be changed, not even by undo. Its levels change at once, smoothly.
- **R16** Undo and redo cover editing only, never GO, stops, fades or the standby. `edit.undo_levels` is 200. Turning the levels of one cue is one step while the changes are closer than `edit.merge_ms` (1000).

### 4.5 Outputs

- **R17** A show has one or more named outputs, mono or stereo. A new show has one, **Main**, in stereo. There is no maximum but memory.
- **R18** The patch says, for each output, the device and its channels **on this computer**. It is kept on the computer, by show, never in the show file. In another theatre only the patch changes.
- **R19** An output with no patch plays on the system's default device, and the screen marks it as not assigned. So a show with four outputs opens anywhere, sounds complete and loses no cue.
- **R20** A stereo cue sent to a mono output is summed at −6 dB per side. Several outputs may share channels; they are added.
- **R21** Outputs may be on different devices at once. Each device has its own clock, so two long sounds on two devices can drift apart. The patch screen says it and recommends one device for what must stay together.

### 4.6 A lost device

- **R22** If a device disappears, the show goes on in silence on it. Voices keep advancing on a virtual clock, other devices are not affected, and GO works as always.
- **R23** A large notice names the device and the outputs it leaves without sound, until it returns.
- **R24** When the same device returns, the sound comes back by itself, at the place where it would be. This is not a new start in the sense of R14.
- **R25** Sound never moves to another device by itself. The notice has a button, **Send to another output**, which changes the patch for the affected outputs at once.

### 4.7 Scenes

- **R26** A scene is a title in the list, with a number and a name. It holds what follows it, up to the next scene of its level or of a higher one. Scenes hold other scenes, without a limit of levels: act, scene, cues. What comes before the first scene belongs to none.
- **R27** A scene is never fired. For GO and the standby the list is only its cues, so GO goes from the last cue of a scene to the first one of the next.
- **R28** A scene moves whole, with all it holds, and never takes cues from the scene where it lands. Deleting one removes its title alone, and its cues stay where they are, or also all it holds (R15 applies).
- **R29** A new cue is offered the next number of its scene: after `2.6`, `2.7`. The operator can change it.
- **R30** The numbers that exist never change by themselves, because they may be written in the script. **Renumber** changes them on request, for one scene or for the whole show, and can be undone.

### 4.8 Rehearsal and show

- **R32** The application is in one of two modes, **Rehearsal** or **Show**, and the operator changes it at any moment. The change alters nothing that sounds and is not part of undo. The mode is kept on the computer: it comes back after a failure and stays when another show is opened. The first time it is Rehearsal. The engine enforces it, not only the interface.
- **R33** In Rehearsal any cue can be played from its row. The standby does not move, so the next GO is still the one that was due. It does only what that cue does, at once: no wait before it and nothing after it. A cue that is not loaded plays as soon as it can; meanwhile another play takes its place, and a stop, a panic or the change to Show abandons it. Another play of the same cue within `go.min_interval_ms` of its last play or stop is ignored.
- **R34** In Rehearsal a sounding cue can be taken to any moment of its file. It goes on with the level and the fades it had, with a de-click. A cue that is stopping cannot be moved.
- **R35** In Show neither is possible: only GO, and the panel (R47), start a sound. GO, the standby, the stops and stopping one cue (R31) are the same in both modes. What else Show locks is Phase 3.

### 4.9 The part that plays (Phase 2)

- **R36** An audio cue may have a start and an end inside its file, a fade in and a fade out. Without them it plays whole. The fade out ends at the end of the part; if the length of the file is not known and there is no end, there is none.
- **R37** An audio cue may have one loop, or several one after another (R147), with its own start and end inside the part, and a number of passes or none, which is for ever. The passes join without a gap. The fade in is heard only the first time, and the fade out only after the loop.
- **R38** The operator can **leave the loop** of a cue that sounds: the pass in progress ends and the sound goes on to what follows the loop. It works in both modes, from the strip of what sounds and with a cue of its own kind, **Leave loop**, which GO fires. It cannot be taken back.
- **R39** Changes of R36 and R37 on a cue that sounds are heard the next time it is fired. A start after the end, a loop outside the part or one shorter than 50 ms plays as if it were not there, and the editor says so.
- **R40** Moving in a cue with a loop (R34): before the end of the loop it loops again, with all its passes; after it, it does not.

### 4.10 Waits and chains (Phase 2)

- **R41** Every cue may wait before it does what it does. The wait starts with GO, which moves the standby at once. A cue that waits is seen with what sounds and can be stopped alone (R31), which discards it.
- **R42** Every cue says what comes after it: nothing (the default), **continue** (the next cue of the list is fired a time after this one starts) or **follow** (a time after this one ends by itself; one that is stopped fires nothing). A chain moves the standby past every cue that it will fire, so GO is always for the first one that nobody will fire.
- **R43** Two more kinds: **Wait**, which lasts a time and does nothing, and **Group**, which fires at once cues of the list or of the panel, each with its wait and without what comes after them. A group ends when all it started has ended. What it fires is not after it: its chain and the standby pass over it.
- **R44** A chain that reaches a cue that is broken says so and goes on with what comes after it. One that is loading holds its chain until it can sound.
- **R45** Fade stop all and panic discard everything that waits (R12). A stop cue of everything discards what other chains hold, and stopping one cue, what waits to fire it. A chain follows the list as it is when each moment comes; a cue that is deleted is not fired. Nothing that waited fires after a start, a crash or the opening of a show (R14). A chain is not a way round R5: GO is accepted as always.
- **R46** A group that holds itself, also through other groups, fires each cue once.

### 4.11 The panel (Phase 2)

- **R47** A show has a panel of cues that are fired freely, in both modes, each with a button and, if the operator wants, a key. They are not in the list: GO never reaches them, and firing one never moves the standby.
- **R48** The first `panel.ready` (32) cues of the panel are kept ready besides those of E1, within the limit of memory and after them.
- **R49** A press on a panel cue that sounds does what the cue says: stop with its fade (the default), start again, or another one over it. Within `go.min_interval_ms` of a press, another one does not stop what it started. Nothing comes after a cue of the panel. A key is of one button, and never one of the keys of the show.

### 4.12 Files with more channels (Phase 2)

- **R50** For a file with more than two channels, the cue says which of them go to the left and to the right of what it plays. By default they are reduced to stereo as in R3. Each one plays at its own level, and several may go to one side. What the file does not have is ignored and the check says so (R52); with nothing left, it plays as by default, never in silence.

### 4.13 Editing in Show (Phase 3)

- **R51** In Show the show cannot be changed: edits, undo, redo, and opening or starting another show are refused with a notice. Going to Rehearsal takes one click and interrupts nothing, so a real need is never far. What belongs to the computer stays open, because it may be what saves the show: the device and the channels of each output, and the settings. So does saving a copy.

### 4.14 Check before the show (Phase 3)

- **R52** The check lists what would not work, the gravest first. **It will fail:** a file that is missing or cannot be read, a cue that acts on one that is not there, a group with nothing to fire, an audio cue with no output, an output whose device is not there. **To be looked at:** values of a part that are ignored (R39), an output with no assignment (R19), files outside the folder of the show (S2). Each one leads to its cue or its output.
- **R53** On request it also reads every file to its end, which finds the damage that its first seconds do not show. The interface does it, away from the engine, and it can be stopped.
- **R54** Going to Show is never refused because of the check. It says how many things would fail, and leads to them.

### 4.15 Ducking (Phase 6)

- **R55** An audio cue may lower the others while it sounds: by how much, how long they take to go down and how long to return. It is the one that speaks who says it, so a music needs no change for each voice over it. It reaches all that sounds and all that starts meanwhile, except other cues that also lower.
- **R56** It ends when the cue ends or begins to stop, and what was lowered returns to where it would be: the fades and the changes of level go on underneath. With several at once the deepest counts; they are not added. A cue that is stopping stays lowered until it ends.
- **R57** It has no effect on GO, the standby, the chains or the report, and a change of it is heard at once on what sounds.

### 4.16 Pre-listen (Phase 6)

- **R58** The operator can listen to an audio cue in their headphones, in both modes and from any moment of its file. It plays as the cue says, at its level, once at a time; another one takes its place. It is not a voice of the show: it moves no standby, fires nothing, is not in the report, lowers nothing and is lowered by nothing.
- **R59** The headphones are a device and its channels, chosen on the computer for every show, and with none chosen there is no pre-listen. **It never reaches the audience by mistake:** it is refused on a channel that an output of the show uses, it ends if an output takes its channel, and it never goes to another device or to the one of the system.
- **R60** The show goes first: its files are prepared before, and a pre-listen that fails, loses its device or ends changes nothing of what sounds. **Fade stop all** leaves it, and **panic** silences it too.

### 4.17 Control from outside (Phase 6)

- **R61** The show can be controlled by MIDI and by OSC, each of them off until the operator turns it on. What arrives does the same as the operator: GO, fade and stop all, panic, the next and the previous cue on standby, and a button of the panel. Every rule holds for it, first of all R5 and those of the mode, and it can never edit.
- **R62** The operator teaches each message by sending it: a note, a controller or a program of any MIDI input. Meanwhile it does nothing to the show. A message does one thing. One press is one message, however the device sends it: the release does nothing, and a pedal that sweeps its values counts once until it goes back below the middle.
- **R63** OSC has its own addresses, under `/fauste`. A number 0 or a false as first argument is a release and does nothing. It listens to this computer only, unless the operator opens it to the network, which the application says is not protected.
- **R163** By OSC, the output in each place has its level in decibels, its fader from 0 to 1 and its mute, which without a value turns. There a 0 is a value and not a release.
- **R164** A controller can be taught to be the fader of an output, or its mute. The fader takes the level only from when it passes by it, and lets go if the level is moved from another place, so nothing jumps. Its steps have silence, 0 dB and the top.
- **R64** An order that could not be attended to within a second is discarded, because a late GO is worse than none. The two that stop are always done.
- **R65** Nothing outside holds the show: an input that is unplugged is told and is taken again when it returns, a port that is busy is told, and what cannot be understood is ignored.

### 4.18 Control from another device (Phase 6)

- **R66** Another device with this application, such as a phone, can control the show over the local network, once the operator turns it on. It shows a code, and only who types it enters. What goes through the network is encrypted with a standard protocol. There are no accounts and nothing goes to the internet. A new code leaves everybody out.
- **R67** The other device sees the show, what sounds and the notices, and does what fires, moves and stops, under the same rules as the operator. It cannot edit, change the mode or the settings, or reach the files, whatever it sends.
- **R68** The age of an order is known without comparing clocks, and R64 holds for it: a GO that the network held for more than a second is not done, and the one who pressed it is told. One that was not sent when the connection fell is never sent later.
- **R69** A device that is slow, frozen or gone never holds the show or the others. After three seconds of silence both sides take the connection for lost and say so. The device comes back by itself, and nothing sounds because of it.
- **R70** On the device, the operator chooses to play here or to control another one. While it controls another one it plays nothing itself, and it goes back to its own show when the operator says so.

### 4.19 What the sound is like (Phase 7)

- **R71** Every audio file of the show is read once, in the window, and what it is like is kept on the computer: its waveform, where it sounds and its loudness. The engine takes no part. Nothing of the show waits for it, and losing it only costs time.
- **R72** In Show, no file is read for this while something sounds. The disk and the processor are then for the sound.
- **R73** **Trim silences** moves the start and the end of a cue to where its file sounds: from the first to the last moment that reaches `analysis.silence_db` (60) below full scale, with `analysis.margin_ms` (20) more at each side. It only makes the part shorter, it never cuts a loop, and a file that never sounds is left as it is.
- **R74** **Match levels** gives a cue the level at which the part that it plays reaches `analysis.loudness_db` (16) below full scale (LUFS, ITU-R BS.1770), never with a true peak over `analysis.peak_db` (1) below. What is too short to be measured (0.4 s), or silent, is left as it is.
- **R75** Both are done when the operator asks, for a cue, a scene or the whole show, as one step of undo. They are edits, so Show refuses them (R51). Only R156 changes a level without being asked, and nothing changes a part.
- **R156** The level of an audio that enters the show, in the list or the panel, or as the new file of a cue, is matched (R74) without asking, in Rehearsal and while the cue does not sound; what could not be measured then is measured later. `analysis.match_new` turns it off. The cues of a show that is opened are never touched: **Match levels** is there for them.
- **R157** It only changes a cue that is still at 0 dB, the level with which it entered: what the operator chose stays. It is no step of undo, as if the cue had entered with that level, so to undo takes back what the operator did.

### 4.20 Levels and proof of the outputs (Phase 7)

- **R76** Each output has a level on this computer, kept with its patch and never in the show. It is over the level of every cue that goes to it and changes with no jump in what sounds. It can be changed in Show, because a room with an audience asks for it. An output of a show that was never here is at 0 dB.
- **R162** Each output can be muted on this computer, also in Show. It keeps its level, changes with no jump, and stays muted after closing. Nobody has to look for why there is no sound: its meter says so always, and so does the check.
- **R77** In Rehearsal an output can be tried with a tone of 1 kHz, `output.tone_db` (18) below full scale and at the level of the output, for `output.tone_ms` (1000): in stereo, the left and then the right. It is no cue: the show does not know of it. The stops and going to Show end it, and Show refuses it.

### 4.21 Files that change (Phase 7)

- **R78** A file of the show that is changed on the disk by another program is noticed within some seconds, once it has stopped changing. Its length, its waveform and its state are found out again, and so is one that is no longer there.
- **R79** What sounds goes on with what it had. In Rehearsal, the cues of a changed file are prepared again. In Show they stay as they were prepared, so a change on the disk never holds a GO, and they are prepared again when Rehearsal comes back. A cue that was broken is prepared again in both.

### 4.22 Pages of the panel (Phase 7)

- **R80** Each button is on a page, by its name. The pages are in the order of their first buttons. Deleting a page deletes its buttons, in one step of undo, and is refused while one of them sounds.
- **R81** The keys of the buttons work whatever page is seen, and a page on which something sounds says so.

## 5. Playing without delay

- **E1** The engine keeps ready the standby cue and the next `preload.cues` (8), and any cue the operator selects. Moving the standby changes what is ready.
- **E2** Ready means that the first `preload.head_secs` (2) are decoded, converted to the device's rate and in memory, and the reader has filled the buffer that follows. A file of up to `preload.whole_secs` (30) is kept whole.
- **E3** The rest is read ahead from disk, `preload.buffer_secs` (5) in advance. The callback never touches the disk.
- **E4** `preload.memory_mb` (1024) limits the total. The standby cue always has priority; when the limit is reached, the furthest cues wait and the screen shows they are not ready.
- **E5** The interface marks each cue as ready, loading or broken.
- **E6** A cue sent to outputs on two devices has one voice per device, each at that device's rate.
- **E7** Changing the patch or a device's rate prepares the affected cues again.
- **E8** If the operating system refuses real-time priority, the screen shows a warning.

## 6. The show file

- **S1** A show is one JSON file with a `schema_version`. A file from a newer version is refused with an explanation, never half-read.
- **S2** Media files stay where they are in Phase 1. Their paths are relative when they are under the show's folder, so that a copied folder still works. The portable project is Phase 3.
- **S3** Every edit is saved by itself within `store.save_debounce_ms` (1000). Writing is atomic, and the last `store.backups` (10) versions are kept. A new show is kept in the application's data folder until it is given a place.
- **S4** If the file cannot be written, the show goes on, the screen warns, and a copy goes to the data folder.
- **S5** Unknown or damaged values fall back to their defaults with a log line; a damaged file opens the newest good backup and says so.
- **S7** (Phase 3) **Save with its media** writes the show and a copy of every file that it uses to a new folder, with relative paths, so that the folder works on any computer. It runs away from the engine, shows its progress and can be stopped. The show that is open does not change. A file that is missing is said, and the rest is copied.
- **S8** A show is an `.fshow` file. Those of earlier versions, `.fauste-live`, open and are saved where they are. On Windows and Linux the system opens a show with the application: if a window is there, that one opens it, with the same limits as from its menu (not in Show, not while something sounds).
- **S6** `FAUSTE_LIVE_HOME` moves every file of the application to one folder, for tests and portable use.

## 7. Interface

Same identity as Fauste Player: the dark Nocturne theme, square corners, Inter and Phosphor, and the same meaning of colours. Red is sounding, green is on standby, amber warns.

```
┌ The Winter Play ─────────────────────────── ⚙ Settings  21:04:37 ┐
│ ┌──────────┐  STANDBY                                            │
│ │    GO    │  2.3  Storm begins                                  │
│ │  (space) │  "When Anna closes the window"                      │
│ └──────────┘                              [Fade stop] [PANIC]    │
├──────┬───────────────────────────┬────────┬────────┬─────────────┤
│  #   │ CUE                       │ KIND   │ TIME   │ OUTPUTS     │
│ 1  ▸ │ The arrival        6 cues │        │        │             │
│ 2  ▾ │ The storm                 │        │        │             │
│ 2.1  │ Overture                  │ audio  │ 03:20  │ Main        │
│ 2.2 ●│ Rain (red)                │ audio  │ -01:12 │ Main        │
│ 2.3 ▶│ Storm begins (green)      │ audio  │ 00:45  │ Effects     │
│ 2.4  │ Rain down                 │ fade   │ 00:05  │ → 2.2       │
│ 2.5  │ Silence                   │ stop   │ 00:02  │ everything  │
├──────┴───────────────────────────┴────────┴────────┴─────────────┤
│ SOUNDING   2.2 Rain ▓▓▓▓▓▓░░░░  -01:12        Main ▮▮▮  Eff ▯▯▯  │
└──────────────────────────────────────────────────────────────────┘
```

- **U1** Keys: Space is GO, Escape is fade stop all and a second Escape is panic, the up and down arrows move the standby. They work from anywhere in the main window except while typing in a text field; there Escape first leaves the field, and with a menu open it first closes the menu. A held key counts once. They can be changed.
- **U2** Selecting a cue opens its details to edit. Files are added with a button or dropped from the file manager.
- **U3** GO, stop and the state of the devices are always visible. Outputs, settings and the other pages take the place of the list, and no menu covers GO or the stops.
- **U4** The interface never waits for files or devices.
- **U5** Every control has a name for assistive technology, and colour is never the only sign.

- **U6** Notices take no room while there is none. One that comes is a strip at the end of the list, or of what is open over it, above what sounds: the list gets shorter at its end, and no control, row or button of the panel moves (a list that was scrolled to its end moves by what it loses). With several, it shows the gravest and how many more there are.
- **U7** Scenes fold and unfold. That is only a view: it is not saved in the show and changes nothing that GO does. A folded scene that holds the standby cue or one that sounds says so in its title.
- **U8** With a broken cue on standby, GO looks switched off.
- **U9** Each cue that sounds has its own meter, after its level and its fades and before its sends, besides those of the outputs.
- **U10** Choosing audio files starts in the folder of the last time, if it is still there. It is kept on the computer, not in the show.
- **U11** The mode is always seen in the bar and changes with one click. Going from one mode to the other moves no control.
- **U12** A cue is played from its details or from the menu of its row, only in Rehearsal, and the same button of the details stops it, in both modes. The rows have no button: a press by mistake would be a sound. The press that follows a play does not stop it by accident.
- **U13** In Rehearsal a click on the progress of a sounding cue takes it there (R34); a drag does nothing. In Show the progress only informs.
- **U14** The waveform of a cue has a page in its window (U42), with the marks of its start, end and loop to be dragged, its fades, and the same values as numbers. In Rehearsal a click takes there the cue, if it sounds. The waveform is drawn by the interface, away from the engine; until it is ready the numbers work.
- **U15** What waits (R41) is in the strip of what sounds, with the time that is left. The rows of a chain are joined by a sign.
- **U16** The panel is opened beside or in place of the list and covers no control. Its buttons act when they are pressed.
- **U17** (Phase 5) On a small screen, less than 900 points wide or 560 tall, the parts are arranged for it, upright or on its side. GO and the stops are always there and in the same place, and so is the standby while the list is seen (U58); only the keyboard, while the operator writes, covers them.
- **U18** On a small screen, selecting a row shows what can be done with it: edit, put on standby, the same menu that a computer has with the right button, and leave it. The details open over the list when they are asked for (U58).
- **U19** With fingers, what is touched is at least 48 points in the list and for GO and the stops, and 40 elsewhere. Rows are not dragged. What is inside something that scrolls acts when the finger is lifted, so that scrolling fires nothing; GO and the stops act when they are touched.
- **U20** (Phase 7) The waveform of what a cue plays is seen on the page of its part, behind its button of the panel, in the row of what sounds, where it takes the place of the plain bar, and under the standby cue. Until it is known, and on a device that controls another computer, the plain bar is there.
- **U21** The time that is left turns red and beats in the last `interface.end_warning_secs` (10; 0 turns it off) of a cue, in the row of what sounds and on its button. A cue in a loop with no end has none.
- **U22** The meter of each output has a scale, with as many figures as fit and the ticks of a ruler between them, one for each decibel, or one for more of them where there is less room; the levels near full scale have more room than the quiet ones, and all the meters share it. The two ends always have theirs: 0, and -∞ for what is under the scale; as that is no number of decibels, the ticks over it part that end evenly. Where there is room, the meters of the outputs are somewhat wider. It holds its last peak for `interface.peak_hold_ms` (2000), and says the highest one since it was last cleared. One that goes over full scale leaves a sign that stays until the operator clears it. This is how the sum of several cues is seen.
- **U23** Audio files that are dropped go to where they are dropped: the panel, on the page that is seen, or the list. When the system does not say where, they go to the list if it is seen.
- **U24** The border between the list and the panel can be moved, and stays there. Neither gets narrower than it can be used.
- **U42** **Configure…** opens the window of an audio cue, with what it plays of its file, its level and outputs, its picture if it has one, and what it does to the others. It can be moved and resized, but never covers GO, the stops, the standby, the notices or what sounds, and no key of the show stops working. It follows the cue that is selected. The details keep what is changed most. On a small screen it is over the list (U58).
- **U44** The ends of a fader and its middle (0 dB, or the centre) hold it when the pointer is near, so that they are easy to reach. The keys and the figure go to any value.
- **U45** A file that does not say how long it is, as some MP3, is as long as it was when it was read whole (R71). From then on it has its progress and its time, except on a device that controls another computer.
- **U46** The row of a cue that sounds says what it played and of how much, besides what is left. In a card (U55) it is beside the buttons, with the level under it, and nothing is written over the waveform. On a phone it is over its waveform (U62).
- **U47** The faders are those of a mixing desk, as in the rest of the family: a cap over a slot with its marks, as many figures as fit and the ticks of a ruler between them (U22), finer near the top than near silence. The cap goes with the pointer from where it was, so a press changes nothing and no sound jumps. Two clicks on the cap bring it to where nothing changes, and Ctrl (⌘ on macOS) or Shift make it ten times finer. The wheel scrolls and never moves one.
- **U48** Where there is room, the settings, the outputs, the check and whatever else is opened are windows over the list, as that of a cue (U42): they are moved and resized, stay between the controls and the notices or what sounds, and stop neither GO nor the keys. While one other than that of a cue is open, the keys that change the list do nothing. The settings have their sections at the left, and the outputs are the first. On a small screen they are as U58 says, and the question of closing (P5) takes the place of the list.
- **U49** A button of the panel is painted in the colour of its cue: its line, a veil and its waveform. While it sounds, that colour fills it from the left as far as it has played, with a line at the edge; red, if it has none. It also has a sign, because no state depends on colour alone (U5), and others for a loop and for stopping the rest. All of a button fires it: nothing on it does something else. Its details are in its menu, which a right click opens, or a finger that stays on it, without firing. The buttons get smaller as there are more of them, until all of the page are seen; then they are scrolled to. A long name takes two lines. The colour is also chosen in the menu of a button. The panel has its own stop, which says how much sounds on all its pages and never reaches the list.
- **U53** The list has a column for each time of a cue: **before** it, how long it lasts, and **after** it, with the sign of continue or follow. The one that runs is a bar that fills, with what has passed inside. The kind of a cue is a sign beside its number, with its name in words when the pointer is over it. In a narrow list the outputs have no column, and on a small screen the times go back to signs beside the name, except those that run (U62).
- **U54** The names of the pages are always seen in the panel, with the buttons that make one, rename it and delete it. Page down and Page up, which can be changed, turn them; after the last comes the first. A button that already had one of those keys keeps it.
- **U55** Where the window is at least 1260 points wide, what sounds is a column of cards at the right, with the waveform, what was played and of how much, what is left, the level and the three buttons (U51); the outputs are in a strip under everything. It is always there, also in silence, so nothing moves. With the panel open the details of a cue, which would not fit, are a window over the panel, or over the list if the cue is of the panel. In a narrower window what sounds stays under the list.
- **U57** The mixer has a strip for each output, side by side as in a desk: its name, its highest peak, an upright fader with its scale, its meter with another and as tall, its figure and its mute. It is a window over the list, which stops neither GO nor the keys, and is used in Show too.
- **U58** On a phone, what is opened (the details of a cue, its window, the mixer, the settings and the rest) is over everything but GO and the stops, which do not move. Upright, a line above it says what GO fires and how much sounds; on its side, the standby stays beside it. A notice that comes is under it (U6). A tablet, at least 1000 points tall, has room for it between the standby and what sounds. Its title and the way out are always seen. The settings are the list of their sections, and then one of them; the details of a cue are in two parts, its own and what goes before and after it. The faders are for a finger: as wide as the page, with their figure above, and in the mixer the strips share all the room. A finger that goes across a fader, or over a figure, scrolls and changes nothing; a figure is changed by typing it. Two fingers bring the waveform near.
- **U59** The large controls that pause and stop, and those of each cue that sounds, have a sign, filled so that it is read from afar: two bars to pause, a triangle to go on, a square to stop at once, and one that goes down to fade and stop. The stop of one cue, and that of the panel, have the one of what they will do: to fade, and the square when a press would cut (R31, R90). The large controls have it with their name: over it, or beside it where they are low. GO has only its word.
- **U60** When the standby moves, the list follows it. While it is in the upper half of what is seen nothing moves; past it, it goes up to under the cue before it, so that what comes next is always seen. Selecting a cue moves the list only if it was out of it.
- **U61** While a stop fades, a band goes over the button that began it, with its edge from left to right, as long as the fade, and its sign is the square: one more press cuts. That of everything does the same, and its name does not change. What is paused blinks in amber on the button that makes it go on.
- **U62** A phone shows of what sounds the same as a computer. In the list, the time of a cue that runs is a box that fills, with what is left inside, and that of its wait or of what comes after it beside it. Under the list each cue that sounds is a card, with its waveform, which takes it to another moment in Rehearsal, what it played, what is left, its level and the three buttons. There is always room for two of them, also in silence, so that no button moves when another sound begins; with more, they scroll, and the title says how many there are, with an arrow. Over what is open, the line of the standby says what is left of the cue that ends first. The button of the menu is amber when the check finds something, and the menu says how many.
- **U25** Every page can be used on a phone in every language: a long text takes more lines, and its control stays on the screen.

## 8. Latency of GO

- **L1** Objective: **under 30 ms at the 99th percentile** from the key press received by the interface to the sound leaving the device, with the cue ready, at 48 kHz with 256 frames, on a direct output.
- **L2** The engine measures each GO: key to engine, engine to first sample rendered, and the delay the device reports. The log keeps them, and the page of the outputs shows what each device adds.
- **L3** Shared outputs (a sound server or a system mixer) and Bluetooth add a delay outside our control. The screen shows it and warns when it is above `output.warn_delay_ms` (30; 0–1000, 0 turns it off); the objective does not apply to them.
- **L4** The first engine plan ends with a real measurement, recorded in `docs/technical/latency.md`: at least 1000 GOs per system on real computers, plus a loop-back recording through a cable to check what the device reports. If the objective is not met, the design is reviewed before the interface is built.

## 9. Errors and log

- The log of each run is a local file with rotation. It records every GO, stop, fade, notice, device loss and return, and every counter that grows (late cues, empty buffers, device underruns). Exporting a show report is Phase 3.
- Crash reports are local files. Nothing is sent anywhere.
- The engine contains a panic of a reader, the store or the link, and goes on: a file that makes a decoder panic is a broken cue, the saver is started again, and a connection that falls is only that one. The log records it. If the director itself falls, the engine process ends and P6 applies.

### 9.1 Awake (Phase 3)

- **A1** While the show is in Show, or something sounds or waits, the computer is kept from sleeping and its screen from turning off, by the means of the system. If the system refuses, the log says so and the screen warns in Show.

### 9.2 Report of the show (Phase 3)

- **I1** From the moment that the mode changes to Show until it leaves it, the engine writes a report: each GO, start, stop, end and notice, with the time of day, the number and the name of the cue. It is a text table (CSV) in the data folder, one for each show, written as it happens, so a failure loses nothing of it.
- **I2** The last `report.kept` (100) reports are kept. The window opens their folder.

## 10. Testing

- **Rules:** one test per rule of §4, on the pure model, plus random sequences that check invariants (nothing sounds without a GO, or a play in Rehearsal; one GO never fires two cues; after a panic everything is silent).
- **Engine:** the Offline backend, with time driven by the test. Sample-exact starts, fades, stops and de-clicks. `assert_no_alloc` around the render.
- **Provoked failures**, on the three systems in CI where possible:
  - the interface killed, frozen and restarted while something sounds, with the rendered audio compared to a run without the failure;
  - a device lost and returned in the middle of a cue;
  - slow, missing, truncated and damaged files; a folder that becomes read-only. A full disk takes the same path.
- **Load:** 64 voices on several outputs with no empty buffer on the reference computer.
- **Long run:** 8 simulated hours with random GOs (run on demand) and 2 real hours on a real device before each release.
- **Interface:** `egui_kittest`, as in Fauste Player.
- **Untrusted data:** fuzz targets for the show file and for the link messages.

## 11. Repository, README and website

- The workflow, CI, releases, hooks, review agents and documents are those of Fauste Player, adapted. `CLAUDE.md` is the canonical guide. The main branch is `master`.
- **README:** the same order of sections as Fauste Player: icon, name, one-line description, badges, links, introduction, AI-assistance notice, screenshot, contents, features, platform support, install, build from source, develop, how it is built, versioning, roadmap, documentation, working with AI agents, contributing, security, disclaimer, licence.
- **Website:** the landing page uses Fauste Player's template and style sheet: header, description, two buttons, screenshot, features, downloads by system, footer. Its texts live in one file per language.
- **The Fauste family:** the same block in every README and in the footer of every landing page, with a line and a link for each sibling. Adding it to Fauste Player and Fauste Keys needs the maintainer's separate approval.
- **Icon:** of the same family as Fauste Player's, with a motif of its own, approved by the maintainer.
- Licence `GPL-3.0-or-later` with the attribution term in `NOTICE`, as in Fauste Player. Every dependency's licence is checked by `cargo deny`; its notices ship with every release.

### 11.1 Packages (Phase 4)

- **K1** Every release has, for each system: Linux `.tar.gz`, `.deb`, `.rpm` and AppImage (x86_64 and aarch64); Windows `.zip` and `.msi`; macOS `.tar.gz` and a universal `.dmg`. Each file has its SHA-256.
- **K2** The engine outlives its interface in every package, as P3 asks. CI kills the interface of the packages of Linux and macOS and checks it. A format that runs the application in a sandbox, or a store, is only offered after the same check.
- **K3** Every package carries the licence, `NOTICE` and the notices of the libraries, and the About page opens them.
- **K4** A package never updates the application by itself, and one that is installed while a show is open does not harm it: on Linux both processes stay in the version that runs, and Windows asks to close it first.

## 12. Phases

| Phase | Content |
|---|---|
| 0. Fauste Core | The shared audio crates, in their own repository |
| 1. A simple show, end to end | This document, §3–§10 |
| 2. Building a show | Trimming on the waveform, fades in and out, loops and leaving a loop on request, waits before and after, auto-continue and auto-follow, wait and group cues, free-fire panel for effects, files with more than two channels |
| 3. Safety of the show | Editing locked in Show (R35), check before the show (missing files, absent outputs, broken cues), portable project with its media, blocking of the computer's sleep, show report |
| 4. Release 1.0 | Long and load tests on real computers, packages for the three systems, guide, website |
| 5. Android | The show plays on the phone or tablet, through its output, as Fauste Player does |
| 6. Version 1.1 | MIDI, OSC, remote control over the local network, the Android app as a remote (choosing **Play here** or **Control another computer**), pre-listen, ducking |
| 7. The sound at sight | Waveforms wherever a cue is shown, trimming silences and matching levels on request, end warning, meters with scale and memory, level and tone of each output, files that change on the disk, pages of the panel, the languages of the family |
| 8. Running the list | [Its own design](2026-12-29-phase8-running-the-list-design.md), rules R82 to R113, R150, R151, U26 to U30, U40 and U41: repeating until GO, pausing, stopping the others, cues that are off, groups in order, times of the day, jumps, and fewer steps to prepare a show |
| 9. Projection | [Its own design](2026-12-29-phase9-projection-design.md), rules R114 to R127 and U31 to U33: pictures, videos and black on a projector, in a process of their own |
| 10. Messages | [Its own design](2026-12-29-phase10-messages-design.md), rules R128 to R136, U34 and U35: cues that send MIDI and OSC to other devices |
| 11. The shape of a sound | [Its own design](2026-12-29-phase11-shaping-design.md), rules R137 to R149 and U36 to U39: the list on paper, fades between outputs, the level drawn on the waveform, texts on the screen and several loops |
| Later | Timecode, lighting, plugins, a synchronised backup computer |

A remote that loses the network never repeats an old GO when it reconnects. This is fixed now because it shapes the messages of §3.2.

### Plans of Phase 11

1. The cue list on paper (R137, R138, U36).
2. Moving a sound (R139 to R142, U37).
3. The level drawn (R143, R144, U38).
4. Texts on the screen (R145, R146, U39).
5. Several loops (R147 to R149, U38).

### Plans of Phase 10

1. Messages to other devices, end to end.

### Plans of Phase 9

1. The projection, end to end.

### Plans of Phase 8

1. Cues that are off, jumps, duplicate, copy settings and find (R94 to R96, R107 to R113, U29, U30).
2. Repeat until GO, and stop the others (R82 to R87, R92, R93, U26).
3. Pause (R88 to R91, U27).
4. Groups in order (R97 to R100).
5. Times of the day (R101 to R106, U28).
6. Several cues at once (R150, R151, U40, U41).
7. Groups that are seen, levels that match by themselves, and the window of a cue (R152 to R164, U42 to U57).

### Plans of Phase 7

1. The analysis of the files, in Fauste Core (`fc-analysis`), its store in the window, and the waveforms (R71, R72, U20).
2. Trim silences and match levels (R73 to R75).
3. The end warning, the meters, the level and the tone of the outputs (R76, R77, U21, U22).
4. Files that change, the pages of the panel, dropping on it, its width (R78 to R81, U23, U24).
5. The interface in the languages of the family, the guide and its pictures.

### Plans of Phase 6

1. Ducking (§4.15).
2. Pre-listen: a cue in the headphones of the operator, never through an output of the show.
3. Control from outside by MIDI and OSC.
4. The remote over the local network, and Android as a remote.

### Plans of Phase 5

1. The layout for small screens, the shows that the application keeps, and the engine in the hands of a service (§3.4, U17 to U19).
2. The Android application: `fl-mobile`, the service, the choosing of files, its packages.

### Plans of Phase 4

1. The packages and the release (§11.1).
2. The guide and the website (§11).
3. The long run on a real computer and what version 1.0 asks for (§10).

### Plans of Phase 3

1. Editing locked in Show and the check before the show (§4.13, §4.14).
2. The show with its media (S7).
3. The computer awake and the report of the show (§9.1, §9.2).

### Plans of Phase 2

1. The part that plays: start, end, fades, loop and its leaving, and the page of the waveform (§4.9).
2. Waits and chains, and the kinds Wait and Group (§4.10).
3. The panel (§4.11).
4. Files with more than two channels (§4.12). Fauste Core gives the option to choose them.

### Plans of Phase 1

1. Repository, hooks, CI and `fl-model` with the rules of §4.
2. Engine: preloading, voices, mixer, device loss, and the measurement of §8.
3. Store and link; the two processes and their failures.
4. Interface.
5. Provoked failures, load, long run and documentation.
6. Rehearsal and Show, asked for by the maintainer after using the window (§4.8, U9–U13).

## 13. Risks

- **Starting the interface again from the engine** may be restricted by some systems or sandboxes. Plan 3 tests it on each one; if a system refuses, the operator starts it by hand (P3).
- **An interface crash caused by the graphics driver** may repeat at once. P3's limit stops the loop, and the sound goes on.
- **Memory** of preloaded audio on small computers: E4 limits it and the screen shows the consequence.
- **Android** may end any process, or give the sound no priority. N1 to N3 say what is left then; some makers go beyond the rules of the system, and only a rehearsal on that phone tells.
- **Measured latency** may miss the objective on some system: L4 finds it before the interface exists.

## 14. Decided by the designer, open to correction

The maintainer decided: two processes, named outputs without limit, behaviour on device loss, the phases, a broken or loading cue holding the standby (R7, R8), Android scope, the product-name rule and the shared core. These are proposals of this document:

- every default value;
- firing a sounding cue starts it again (R9);
- Escape and double Escape (U1);
- edits are saved by themselves, with backups, instead of a Save button (S3);
- an output with no patch uses the default device (R19);
- the cue that speaks lowers the others, instead of each music saying by whom it is lowered (R55);
- a scene is a title that is kept beside the cues, not a kind of cue, so nothing can fire it (R27).

## 15. Left to the builder

- The library for the local link, its message format, and how a frozen interface is detected.
- The internal structure of the mixer and the number of readers.
- The exact layout, within §7.
- The file extension of a show.
