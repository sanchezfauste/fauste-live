# Phase 8: running the list — Design

- **Date:** 2026-12-29
- **Status:** Approved by the maintainer on 2026-12-29, and built
- **Extends:** the [design spec](2026-12-24-fauste-live-design.md). Its rules hold, except where this document says that one changes. The numbers of the rules go on from there.
- **Next:** video has its own design, after this one is built (§9).

## 1. Intent

An operator who prepares a show wants the list to do what the stage asks for: music that waits for an actor and gives way to the next one, music before the doors open, a cue that is not needed tonight, something that starts at a given time. Most of it can be put together today only with extra cues, or not at all.

**The principle, from the maintainer:** a function that is powerful is not refused because it could be misused. What was programmed on purpose may happen by itself, as long as the operator sees it coming and can stop it.

### Goals

- One GO ends a loop and brings in the next cue at the right moment.
- Pause and go on, for one cue or for everything.
- A change of music with one cue.
- A cue can be left out without losing it.
- Cues one after another, with crossfades, repeated.
- A cue at a time of the day, and a jump to another place of the list.
- Preparing a show takes fewer steps: duplicate, copy settings, find.

### Non-goals

Video, texts on a screen, sending MIDI or OSC, several loops in a cue, changes of speed, live inputs, scripts and external effects. The last two may come later, only in a process of their own, so that one that hangs never stops the sound.

### Anti-goals

- A cue that starts by itself without having been announced on the screen.
- A GO whose effect the operator cannot foresee from what the screen shows.
- One GO that fires two cues.

## 2. Approaches

**Repeat until GO**, the only part with more than one sensible way:

- **A. The cue that repeats says it.** It adds no row and is what an operator asks for in words. That GO is not heard at once, so the screen must say when the next cue enters. **Chosen by the maintainer.**
- **B. A separate cue leaves the loop and brings in the next.** Each GO has its row, and it works with other cues in between, at the cost of one more row for each loop.

The cue **Leave loop** (R38) stays as it is, for the cases that B covers.

The rest are rules of `fl-model`, as the current ones. The interface could not keep them: the show has to go on without it (P2).

## 3. Rules

### 3.1 Repeat until GO

- **R82** What comes after an audio cue (R42) may also be **at GO**: it repeats until GO, and then the next cue enters. It repeats its loop, for ever whatever its passes say, or all its part if it has none. A chain that reaches it ends there, and the standby is the cue that follows it.
- **R83** While it sounds and the standby is still the cue that follows it, GO lets the pass in progress end, and what comes after the loop, if there is something. The standby cue is fired when that ends. If the operator put another cue on standby, GO fires it at once, as always, and the loop goes on.
- **R84** From that GO until the cue enters, it stays on standby and the screen says how long is left. Another GO, after `go.min_interval_ms`, makes it enter now, and the one that repeated fades out in `go.early_fade_ms` (300). Either way it is fired once, and then the standby moves on.
- **R85** That GO follows R7 and R8: if the cue on standby is broken or loading, the loop goes on. Moving the standby after that GO cancels the entry, but not the end of the loop (R38). So does stopping the cue that repeated. A stop of everything and a panic cancel it too.
- **R86** On the same device, an audio cue without a wait enters on the sample that follows the last one of the loop. Its wait, if it has one, counts from there. Other kinds act as soon as the engine knows, some hundredths of a second later at most.
- **R87** Played from its row in Rehearsal it also repeats, and the GO that follows does the same, so that it can be rehearsed. **Leave loop** ends it and nothing enters. Fired by a group, or from the panel, it repeats until it is stopped or its loop is left.

### 3.2 Pause

- **R88** A cue that sounds can be paused, and goes on from the same place. Both have a short fade, `pause.fade_ms` (200), and work in both modes. Its fades and what follows its end wait with it. What counts from its start (**Continue**) does not.
- **R89** **Pause all** pauses everything that sounds and everything that waits. It does not lock GO: what is fired then sounds, and what was paused stays so. Only the operator resumes: one cue, or all.
- **R90** While something is paused, a notice that does not go away says so, with the button to go on. A paused cue lowers no others (R55). The stops and panic end it, in silence. A fade that reaches it sets its level at once, and ends it if it had to. Firing it again starts it from the beginning (R9).
- **R91** Nothing paused goes on by itself. After a failure of the engine it is as lost as what sounded (P6).

### 3.3 Stop the others

- **R92** An audio cue may stop, when it starts to sound, the cues of the list that sound, with a fade of a time of its own (2000 ms by default). The panel is not reached unless the cue says so. Nor are the cues that the same GO fired.
- **R93** They are stopped as in R31, so nothing follows them. If the cue cannot sound, it stops nothing. It leaves what waits as it is.

### 3.4 Cues that are off

- **R94** A cue can be turned off, and it stays in its place, dimmed and with a sign. GO and the standby pass over it, the panel does not fire it, and it is not prepared. Turning off the standby cue moves the standby to the next one.
- **R95** In a chain it does nothing, but its times count, so the others enter when they did: its wait and, after it, what its **Continue** or **Follow** says, as if it had ended at once. It is what R44 does with a broken cue, without a notice. In a group it is left out.
- **R96** It is an edit: undo takes it back, and Show refuses it (R51). The check names the cues that are off, never as failures, and does not look for faults in them.

### 3.5 Groups in order

- **R97** A group fires its cues **at once** (the default) or **in order**: each one when the one before ends. In order it may have a crossfade, and be repeated a number of times or until it is stopped.
- **R98** The crossfade is only between two audio cues, the second one without a wait. It is never longer than half of the shorter one, and there is none if the length of a file is not known.
- **R99** One that is broken is left out with a notice. A round in which nothing could sound or last ends the group, whatever its repetitions say. The check warns of a member that never ends, because the ones after it would never sound.
- **R100** In the strip of what sounds, a group in order can go to its next cue, with its crossfade, or be stopped. Stopping the member that sounds, also by R92, stops the group. What follows a group follows its last cue.

- **R152** The cues of a group that are right under it in the list are its **block**: they are seen inside it. What is put between two of them is of the group too, and they go in the order in which they are seen. A group can also hold cues that are elsewhere, as those of the panel, which stay where they are.
- **R153** A cue enters a group, or leaves it, as it is moved in the list, and with **Take out of the group**. A group moves, is copied and is deleted with its block when the operator asks for it. A jump (R110) or, in a group in order, another one in order (R97) is never put inside: it goes after the block.
- **R154** **Group** puts the cues that are selected in a new group, in the place of the first one. **Ungroup** deletes the group and leaves its cues in their rows; if it was inside another one, they are of that one. Each is one step of undo.
- **R155** If the standby is on a cue that is put in a group, it goes to the group, which is what GO fires then.

- **R158** A fade, a stop, a loop exit and the operator can act on a group: on all that it fired, and on what it has still to fire if the group is to end. A level is then that of each of its cues.
- **R159** A wait delays what comes after it, so a new one has **Follow** after it. The check names one with nothing after it, unless it is between two cues of a group in order.
- **R160** What sounds can be asked to be heard **once more**: at its end it goes on from the start of its part, on the next sample, and the mark goes away. It is the same sound: its level, its fades, its outputs and what comes after it go on, and a group in order does not cross it with the next one. It can be taken back until then. Not for one that stops, nor for one whose end is for the next GO (R83).
- **R161** **Bring its cues inside** puts in the block of a group those of its cues that are elsewhere in the list, in the order in which it fires them. Nothing does it by itself, because GO also fires them in their rows.

### 3.6 At a time of the day

- **R101** A cue of the list may have a time of the day, to the second, by the clock of the computer. It is fired then, with all that its chain fires, once a day and **only in Show**.
- **R102** If it is the standby cue, it is as a GO: the standby moves on, and a GO within `clock.guard_ms` (2000) is ignored and says so, because the operator was about to press it. If it is not, the standby stays where it is, unless it is on a cue that this one fires.
- **R103** Times are active from when the operator goes to Show. After a normal start, or the opening of a show, that is already in Show, they wait until the operator accepts them in a notice. After a failure they go on as they were, because the operator had accepted them.
- **R104** In Show, the next one is always seen, with its time and what is left. It can be cancelled for that day, and the cancelling taken back until its time.
- **R105** A cue that its time finds broken, that is not ready within `clock.late_ms` (5000), or that finds everything paused is not fired, and a notice says so. The same if the computer slept, the program was closed or the clock jumped over that time. It is never fired late.
- **R106** One that already was fired by GO that day, in Show, is not fired again by its time.

This changes R14 and the rule 6 of `CLAUDE.md`: nothing plays by itself after a start, a crash or the opening of a show, **except a cue at its time, which the operator accepted**.

### 3.7 Jumps

- **R107** A cue of the kind **Go to** has another cue of the list as its target. The standby never rests on it: when it would, it goes to the target. It fires nothing, and so needs no GO.
- **R108** A chain that reaches it ends there, and the standby goes to the target. After a cue that repeats until GO, the cue that enters is the target.
- **R109** One without a target, or a circle of jumps with nothing else in it, is passed over, and the check says so. If its target is off, the standby goes to the next cue after it that is on. The arrows that move the standby pass over a jump without following it, which is the way out of a part that repeats.
- **R110** It is not in groups or in the panel, and it has no waits and nothing after it.

### 3.8 Preparing a show

- **R111** **Duplicate** puts a copy after a cue, with the next number of its scene (R29), or after a button, without its key. The copy has no time of the day, so the same thing is never fired twice by mistake.
- **R112** The settings of a cue can be copied and pasted on another, or on all the cues of a scene, as one step of undo. The operator chooses which: level and outputs, fades, waits and what comes after, stop the others and lowering, colour. What a kind of cue does not have is ignored. Never its file, its part, its loop, its number, its name, its notes or its time.
- **R150** Several cues of the list can be moved, deleted, turned off or on, coloured, trimmed, matched and given the settings of another, always as one step of undo. Those that move go together, in the order that they had. If one of them sounds, none is deleted (R15).
- **R151** Copies of several go together after the last of them, each with the next number. What one of them acts on is the copy, if that was copied too.
- **R113** **Find** looks in the numbers, names, notes and file names of the list and the panel, without regard to case or accents. It selects what it finds and unfolds its scene. It never moves the standby and works in both modes.

## 4. What is seen

```
 #     CUE                            AFTER
 4   ▶ Waiting music      ↻ until GO   ┐
 5   ● Dance                           ┘ enters in 0:07 · GO: now
 6     Doorbell           ⊘ off
 7     Interval           ◷ 21:15:00
 8     Back to the start  ↪ 4
```

- **U26** After the GO of R83, GO itself says that it will bring the cue in now, and the standby shows the cue and the time left. No sign depends on colour alone (U5).
- **U27** **Pause all** is beside the stops and never takes their place. Its key is P, which can be changed. Each cue that sounds has its own pause in its row of the strip.
- **U28** The time of the day, what the cue stops and being off are in the details of the cue. The next time is in the strip, with what waits.
- **U29** The row of a jump, a fade, a stop or a loop exit says its target, and a press on that selects it.
- **U30** Ctrl+D duplicates and Ctrl+F finds (⌘ on macOS). Copying and pasting settings are in the menu of the cue and of the scene.
- **U40** Ctrl and a click (⌘ on macOS) adds a cue to what is selected or takes it out, Shift and a click selects all those between, and Ctrl+A all. **Select several**, in the menu of a row and in the bar of a small screen, does it with single presses. What a folded scene hides is not selected, so nothing unseen is deleted. The details say how many there are, with what can be done to all.
- **U41** A row says its loops with their passes before the cue sounds, and its notes as far as they fit, or a sign if they do not.
- **U43** A line at the left joins what a group holds. Its row has the sign of how it fires, all at once or one after another, with its passes. The details offer both as two choices. What is added while a group, or a cue of it, is selected goes in it.
- **U50** A new fade, stop or loop exit acts on the cue that is selected, of the list or of the panel. With none that sounds, a stop is of everything, and the others take the last one that sounds before it; a loop exit, the last one with a loop. It goes after the group of that cue, because inside it would act as the cue starts, and so does a wait if the group is not in order. Its name says on what it acts, and follows it while it was not changed by hand. The details of a chain say which cue comes next.
- **U51** The row of what sounds has three buttons with signs, always in the same places: once more, pause and stop. The one of once more stays pressed until it begins again, and meanwhile its end is not announced (U21).
- **U52** The menu of a cue adds right under it a fade, a stop or a wait of it, and its loop exit if it has a loop. It also makes a group with it, changes its colour and, while it sounds, stops it or repeats it once.
- **U56** A group folds, as a scene does (U7), with the arrow of its row or from its menu. Folded, it says how many cues it holds and whether one sounds; GO fires the same. What is put in it, found or on standby unfolds it. **Fold every scene and group** is in the menu of the show.

All of it is also in the layout for small screens (U17 to U19).

## 5. Outside control

Pause all and go on are two more orders for MIDI and OSC (`/fauste/pause`, `/fauste/resume`) and for another device, which can also pause one cue, take a group to its next one, and cancel a time. R61 to R70 hold. An order to pause that arrives late is discarded (R64).

## 6. Data

- The show file gets a new format number. Shows of earlier versions open as they are; an earlier version refuses a new show and says why, as today.
- New settings, each with a range: `go.early_fade_ms`, `pause.fade_ms`, `clock.guard_ms`, `clock.late_ms` and `interface.keys.pause`. A show that uses P for a button of the panel keeps it: then pause has no key until the operator chooses one, and a notice says so.
- The report has the pauses, the times that fired and those that did not, and whether a GO brought the next cue in early.

## 7. Testing

- One test for each rule, with its number, on the pure model, and all of them in the random sequences: no GO fires two cues, nothing sounds without a GO, a play, a press or an accepted time, and after a panic all is silent.
- The engine, sample by sample: the join of R86, the pause and its return, the crossfade of R98, and no allocation in the callback.
- Time is given by the test: midnight, a change of the hour in both directions, a sleep, a failure one second before a time.
- The eight simulated hours, with everything of this document in the show.
- The interface killed while a cue waits to enter, while all is paused and before a time.

## 8. Decided by the designer, open to correction

- What repeats plays what comes after its loop before the next cue enters (R83).
- A GO while something is paused does not resume it (R89).
- The times of a cue that is off still count (R95).
- Times of the day work only in Show and have no day of the week (R101).
- The standby goes through a jump without a GO (R107).
- Settings are pasted on a cue or on a scene; since 2026-12-30, at the request of the maintainer, also on several that are selected (R150). Those of the panel and the scenes are still changed one by one.
- The panel is not reached by a cue that stops the others, unless it says so (R92).
- Every default value.

## 9. Order

1. Cues that are off, jumps, duplicate, copy settings and find.
2. Repeat until GO, and stop the others.
3. Pause.
4. Groups in order.
5. Times of the day.

One release has them all. Video comes next, in its own design. What is agreed about it so far is one picture, video or black at a time, on one screen, in a process of its own, with the waits, chains and GO of any other cue. The rules above are written for any cue so that it can use them.

## 10. Left to the builder

- How the mixer is told to join two voices, and to hold one that is paused.
- How the clock of the computer is followed besides that of the show, which never jumps.
- The exact place of each control, within §4.
