# The show model (`fl-model`)

`fl-model` holds the show and every rule of spec §4. It does no I/O, starts no
thread and never reads the clock: the caller passes the time.

```rust
let mut live = Live::new(show, standby);
let actions = live.apply(Command::Go { repeat: false }, now, &config);
let actions = live.on_event(Event::MediaReady(cue), now, &config);
```

A `Command` is what the operator does, an `Event` what the engine reports, and
an `Action` what the engine must do. A `Notice` is an action too: what the
operator must see.

## GO

| Standby cue | GO |
|---|---|
| Ready | Fires, and the standby moves on |
| Loading | It waits (`waiting()`), and fires when `MediaReady` arrives. Further GOs only repeat the notice |
| Broken | Nothing but a notice. The cue stays |
| None left | A notice |

- The interval of R5 counts from the moment a cue fires. A cue that had to
  load fires late, just when an operator who heard nothing may press again.
- Another standby, **Fade stop all**, **Panic**, or a change of its file
  abandon a waiting cue. It needs a new GO.
- With `engine.max_voices` voices, GO gives a notice and the cue stays.
- An audio cue is `Loading` until the engine reports on it.

## Chains

`chain::Chains` keeps account of what a GO left to be done (spec §4.10). Each
entry is a cue that waits, "the next one after this cue at this moment", or a
cue whose end matters: that of a voice, a moment, or that of the last cue of a
group. Entries know the GO they come from, so a stop cue can spare its own
chain.

- `Live::tick` does what is due. `apply` and `on_event` call it at the end, so
  a chain without times happens in one call. `next_due` says when to call again.
- Which cue comes next is looked up when its moment comes: edits are followed.
- A voice that is stopped takes its entry with it, so nothing follows it. One
  that ends (`VoiceEnded`) hands it on.
- `timers()` is what the operator sees; `coming()`, all that may be needed.
- `Show::following` and `Show::after_chain` pass over what a group fires.

## Repeat until GO

A voice of a cue with `Then::AtGo` has `holds` when the GO that comes is for it (R83). That GO
answers with `LeaveLoop` and, for an audio cue without a wait, `Join`: a voice that waits for
the end of the other one. `Live::entering` says who enters, and `VoiceEnded` fires it, or
another GO does before. Whatever stops the first voice or moves the standby answers with
`Unjoin`.

## Groups in order

`Chains` has a `Round` for each group in order that is going. When nothing that it fired is
left, a `Turn` fires its next cue, begins again or ends it. A round that took no time ends the
group (R99). The model does not know how long a file is: `crosses` says what a voice crosses
with, and the engine sends `Event::Crosses` when it is that near its end (R98).

A group in order holds no other, so a show file cannot make one that never lets go. `fires`
gives what a group fires by itself, and `members`, all that is under it.

## The blocks of the groups

`group.rs` says which rows are seen inside a group (R152): those right under it that are its
members. Nothing of it is saved. Moving, copying and deleting go by whole blocks, and `put`
and `take` keep the members in the order that is seen (R153). `Edit::MatchNew` is applied out of
the steps of undo, and also to them (R157).

## The screen

`screen.rs` says what is projected (R114): the cue, the voice that it follows if it is a
video, how long it takes to come in, and a serial number that changes with it.
`Live::screen()` is a state and not an order, so whoever knows the last one knows all. It
follows the voices: a video that ends or stops takes its picture with it (R117, R118). A
picture is not a voice, and ends at once for what follows it (R115).

## Pause

`Voice::paused` keeps a voice out of the ducking and of the next GO. The entries of `Chains`
say since when they wait: going on makes them as late as that (R89).

## Times of the day

`clock::Times` is told what the clock says (`Live::clock`), so a test can move it at will. It
fires what is between two looks, up to `clock.late_ms` late, and notes what became of each cue
in each day. `kept_times` goes to the session, and `with_times` takes it back after a failure
(R103).

## The locked show and the check

In Show, `Live` refuses edits, undo and redo with `Notice::Locked` (R51). The
interface also switches them off, but the rule is here, so that nothing else can
break it. The engine process refuses to open another show.

`check` takes the show, the patch and what is known from outside (`Seen`: broken
files, lengths, lost outputs, the folder of the show) and returns a list of
`Problem`, those that would fail first (R52). It is called when any of that
changes, not on every frame.

## The panel

`Show::panel` holds buttons: a cue, its key and what another press does (spec
§4.11). `Show::cue` and `all_cues` find those of the list and those of the
panel; `position` and the rows, only those of the list, so neither GO nor the
standby can reach the others.

`Command::Press` leaves the cue to be done at once through the chains, so a wait
or a file that is loading are the same as anywhere else. With `Again::Over` a
cue may have several voices: whatever names the cue reaches all of them.

## Rehearsal and show

`Live::mode` is one of the two modes of spec §4.8. `Command::Play` does what a
cue says, as GO does, and leaves the standby and the interval of R5 alone. A
cue that is not loaded waits in `asked()`, apart from the one that a GO waits
for: if both are the same, it sounds once and the standby moves on.
`Command::Seek` answers with an action that keeps the voice. In Show both
answer with nothing, whatever the interface sends.

## Voices

The model keeps the voices it started, with the level each one has or fades
to, until `VoiceEnded` or a panic.

- A voice with a stop in progress (`stops_at`) never comes back: fades and
  level changes do not reach it. Another stop applies only if it ends sooner.
- A fade moves the level, some outputs or both (R139): `Fade` and `Route`. `Voice::sends` has
  where each output is or goes, and `SetLevels` after an edit changes only those that the edit
  touched (R142).
- A fade cue that stops its target at the end is a fade, not a stop: another
  fade can replace it before it ends (R10).

## Editing

Every edit, undo and redo goes through `Live::replace`. It takes the whole new
show, refuses it if a sounding cue would disappear or play another file (R15),
and sends `SetLevels` for the voices whose cue changed its level or sends. A
change of the sends alone keeps the level that a fade left, and its fade.

Undo keeps whole shows. Cues are shared (`Arc`), so a step costs one pointer
per cue. Ids are never used twice, not even after an undo.

When the standby cue is deleted, the next one that is left takes its place, or
the last of the list. In a show that had no cues, the first one added goes on
standby.

## Scenes

`Show::scenes` is kept beside `Show::cues`. Each `Scene` says how many cues
come before it (`at`) and its level (`depth`). GO, the standby and the engine
only know the cues, so no rule of the show can meet a scene.

`Show::rows` joins both lists in the order that the operator sees. The indexes
of `Edit` count rows, because only a row says on which side of a title a cue
falls. After every edit the levels are made whole: none skips one.

`Show::next_cue_number` and `Show::next_scene_number` are the offers of R29.

## Outputs and patch

`Layout::matrix` gives the gains of the left and right sides into each channel
of an output. `Patch` maps outputs to the channels of a device of this
computer, and is stored apart from the show. An output with no route plays on
the default device. `Patch::send_elsewhere` moves the outputs of a lost device
to another one; nothing else does. `Desk` is the law of the faders, on the screen and in the
controllers.

## Tests

`tests/it` has at least one test per rule, with its number. `invariants.rs`
runs random commands and events and checks that only a GO, or a play in Rehearsal, makes a sound, that
one GO fires one cue at most, that nothing is left after a panic, and that the
standby and the voices always belong to the show.
