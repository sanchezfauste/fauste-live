# Phase 10 — Messages to other devices

- **Date:** 2026-12-29
- **Status:** Approved by the maintainer on 2026-12-29, who asked to finish it without stopping. What was decided on their behalf is in §7
- **Related:** the [design spec](2026-12-24-fauste-live-design.md), whose rules stay in force; [running the list](2026-12-29-phase8-running-the-list-design.md), which left this for later

## 1. Why

The lights, the mixing desk and other programs change at the same moments as the sound. One GO must move them too, without a second press.

**What would make it a failure:** a device that is off or hangs delays the sound or a GO; a message goes to a device nobody chose; or it is not sent and nobody knows.

## 2. Goals and what stays out

- A cue that sends one MIDI or OSC message, in the same list, with the same GO, waits, chains, groups, panel and times of the day.
- The show names its destinations, and each computer says where they are, as with outputs.

Out: timecode, fades of values, answers from the other device, commands of the system, TCP, and sending from the phone.

## 3. Approaches

**Where the address is**

- *In each cue.* Another computer, or another port, means changing every cue.
- *In the show.* The same with a whole show at once, and it breaks the show of the first computer.
- *A name in the cue, its address in the computer (chosen).* What outputs do already. The check says which names have no address here.

**Who sends**

- *The director.* A driver that hangs would hold GO.
- *A process of its own.* It protects from a driver that crashes, but MIDI is already heard in the engine process with the same library, so it adds a part and removes no risk.
- *Threads of their own, behind a queue that never waits (chosen).* One for each destination, so that one that hangs does not hold the others.

## 4. Rules

- **R128** A cue of the kind **Message** sends one message to one destination, and ends at once for what follows it. A wait, a chain, a group, the panel and a time of the day treat it as any other.
- **R129** The message is a note on, a note off, a control change, a program change, one whole MIDI message written in hexadecimal, or an OSC address with its arguments.
- **R130** The cue has the name of its destination. What that name is, a MIDI output or an OSC address and port, is of each computer.
- **R131** A message that cannot be sent never holds GO, the chain or the sound. A notice and the report say which and why.
- **R132** One that could not leave within a second is discarded with a notice: late, it would change the scene at the wrong moment. Nothing is sent again after a failure of the engine.
- **R133** **STOP NOW** and **Fade and stop all** send nothing. They end what has not been fired yet, as always.
- **R134** Nothing is sent to this same application: its own MIDI ports are not offered or heard, and its own OSC port on this computer is refused.
- **R135** If the MIDI output of a destination is unplugged, a notice says so, and another when it returns. It is found again by its name.
- **R136** The check says which messages are not well written, have no destination here, or go to an output that is not connected.
- **U34** The details of the cue have its message, its destination, what is wrong with it, and, in Rehearsal, **Send now**, which does not touch the list.
- **U35** The destinations are in **Settings**, each with its name and its address. MIDI outputs are chosen from those that are connected.

## 5. How it works

- `fl-model`: `CueKind::Message`, `Message::midi()` and `osc_arguments()`, `Destination` in `ControlConfig`, and `MessageCue::way()`, which says where it goes or what is wrong. The check, the editor and the sender ask the same function.
- `fl-engine`: the director leaves the message in a bounded queue with `try_send`.
- `fl-control`: `outlet.rs` takes it from there. One thread shares out, one for each destination sends, and another looks for MIDI outputs, because asking the system may hang.

## 6. Tests

- Each rule in `fl-model`, with bad texts and numbers out of range.
- `outlet` with outputs that the test makes: one that hangs, one that disappears, one that returns with another number; and a real UDP datagram.
- A MIDI port of the system, by hand: `--ignored`.
- The real process: a GO arrives as a datagram.

**Not proved without real equipment:** a lighting desk, and MIDI on Windows and macOS.

## 7. Decided on behalf of the maintainer

1. An OSC destination is an IP address, not a name of the network: looking a name up may take seconds. The cost if wrong: writing the address.
2. A message that fails does not hold GO (R131), as a picture (R120).
3. The stops send nothing (R133). The cost if wrong: the operator adds a cue for it.
4. The phone does not send (§2): it has no settings for it, and its check says so.
