# Fauste Live, English (United States). It is the source of the other languages.

show-unnamed = Unnamed show
scene-unnamed = New scene

## The bar
menu-show = Show: { $name }
menu-new = New show
menu-open = Open…
menu-save-as = Save as…
menu-undo = Undo
menu-redo = Redo
menu-renumber = Renumber the whole show
menu-find = Find…
find-hint = Number, name, notes or file
find-count = { $n } found
find-next = Next one found
find-previous = Previous one found
find-close = Close the search
menu-fold = Fold every scene and group
menu-unfold = Unfold every scene and group
menu-about = About Fauste Live
menu-close = Close
bar-menu = Menu
row-edit = Edit
row-leave = Leave the selection
bar-add = Add
bar-outputs = Outputs
bar-mixer = Mixer
bar-panel = Panel
bar-settings = Settings
saved-at = Saved { $time }
saved-failed = Not saved
page-back = Back to the list
mode-rehearsal = Rehearsal
mode-show = Show
mode-rehearsal-name = Rehearsal mode
mode-show-name = Show mode
mode-rehearsal-hint = Any cue can be played from its row, and moved with a click on its progress
mode-show-hint = Only GO and the panel start a sound

## The controls
standby = STANDBY
standby-enters = ENTERS IN { $time }
standby-broken = STANDBY, CANNOT SOUND
standby-empty = Add the first audio file
standby-end = End of the list
go-too-soon = Ignored: too soon
go-loading = Loading…
go-ends-pass = When this pass ends
go-enters-now = Bring it in now
fade-stop = Fade and stop all
panic = STOP NOW
panic-key = { $key } twice
pause-all = Pause all
resume-all = Resume
key-space = Space
key-escape = Escape

## The list
column-number = No.
column-cue = CUE
column-kind = KIND
column-before = BEFORE
column-time = DURATION
column-after = AFTER
column-target = OUTPUT
list-empty-touch = Add audio files with the + button
list-empty = Add audio files with the button, or drop them here
kind-audio = audio
kind-fade = fade
kind-stop = stop
kind-leave = loop exit
kind-wait = wait
kind-group = group
kind-go-to = go to
kind-video = video
kind-picture = picture
kind-black = black
kind-text = text
kind-message = message
kind-scene = scene
time-cut = cut
target-all = everything
target-missing = missing cue
target-no-output = no output
row-standby = on standby
row-sounding = sounding
row-shown = on the screen
row-paused = paused
row-folded = folded
row-broken = cannot sound
row-off = turned off
row-clears = stops the others
row-until-left = until it is left
row-loops = { $n ->
    [one] a loop
   *[other] { $n } loops
}
row-at-go = repeats until GO
row-at = at { $time }
row-waits = waits { $time }
row-play = Play { $cue }
row-stop = Stop { $cue } from its details
row-loading = Loading { $cue }, do not play it
row-in-group = in the group { $group }
scene-cues = { $n ->
    [one] { $n } cue
   *[other] { $n } cues
}

## Adding
add-audio = Audio files…
add-seen = Pictures and videos…
add-fade = Fade
add-stop = Stop
add-leave = Loop exit
add-wait = Wait
add-fade-below = Add a fade of it below
add-stop-below = Add a stop of it below
add-leave-below = Add its loop exit below
add-wait-below = Add a wait below
add-group = Group
add-go-to = Go to
add-black = Black screen
add-text = Text on the screen
add-message = Message to another device
wait-named = Wait
group-named = Group
go-to-named = Go to { $cue }
leave-named = { $cue }: leave the loop
add-scene = Scene
add-scene-inside = Scene inside this one
fade-named = Fade out { $cue }
stop-named = Silence
black-named = Black
text-named = Text
message-named = Message

## The details
editor-cue = Cue
editor-scene = Scene
editor-close = Close the details
field-number = Number
field-name = Name
field-notes = Notes
field-colour = Colour
field-off = Turned off
field-off-more = It keeps its place, and nothing fires it. In a chain its times still count.
field-file = File
field-picture = Project its picture
field-fit = On the screen
fit-whole = All of it, with black around
fit-fill = It covers the screen and loses its edges
field-text = What it says
text-size = Height of the letters, in % of the screen
text-place = Where on the screen
place-top = At the top
place-middle = In the middle
place-bottom = At the bottom
text-note = On black, in place of what was on the screen. If it does not fit, it is made smaller.
field-seen-fade = Fade of the picture
field-message = What is sent
message-osc = OSC
message-note-on = MIDI: note on
message-note-off = MIDI: note off
message-controller = MIDI: control change
message-program = MIDI: program change
message-bytes = MIDI: in hexadecimal
field-address = OSC address
field-arguments = Arguments
field-arguments-more = Parted by spaces: 1 is a whole number, 0.5 one with a point, and "Scene 1" a text.
field-bytes = The whole message, such as F0 7F 01 02 01 01 31 F7
field-channel = Channel
field-note = Note
field-velocity = Velocity
field-controller = Controller
field-value = Value
field-program = Program
field-destination = Destination
destination-none = None
destinations-open = Destinations…
message-now = Send now
message-now-more = To try it. The list stays where it is
fault-malformed = the message is not well written
fault-unknown = this computer has no destination with that name for it
fault-unreachable = its MIDI output is not connected, or its address is not valid
fault-itself = it goes to this same application, which would control itself
field-at-end = At its end stays
end-black = Black
end-stay = Its last image
field-level = Level
field-sends = Outputs
send-level = Level into { $output }
send-balance = Balance into { $output }
field-channels = Choose the channels of the file
channels-ignored = Some of these channels are not in the file. With none left, it is played whole, in stereo.
field-duck = Lower the others while it sounds
duck-level = How much
duck-down = Time to go down
duck-up = Time to return
field-clears = Stop the others when it starts
clears-panel = Those of the panel too
field-target = Acts on
field-to-level = Down or up to
fade-level = Change the level of the cue
fade-sends = Outputs that change
fade-nothing = It changes nothing: choose the level of the cue or an output.
field-duration = Duration
field-curve = Curve
field-stop-target = Stop it at the end
field-fade = Fade time (0 cuts)
file-change = Change the file…
part-open = Configure…
leave-note = The pass that is sounding ends, and the cue goes on to what follows the loop.
leave-no-loop = That cue has no loop to leave.
field-go-to = Goes to
go-to-note = The standby goes there by itself, without a GO, and nothing sounds. To go past it, move the standby with the arrows.
field-chain = Before and after
field-wait = Wait before it
field-then = After it
field-after = Time until the next one
then-nothing = Nothing: it waits for GO
then-continue = Continue: the next one, counting from its start
then-follow = Follow: the next one, counting from its end
then-at-go = At GO: it repeats until GO, and then the next one enters
then-next = Then it fires { $cue }.
then-none = There is no cue after it to fire.
then-in-group = Its group decides what is fired after it.
at-go-note = Its last loop repeats, or all of it if it has none. GO lets the pass end and what comes after it sound, with each loop left once. A second GO brings the next one in at once.
field-at = Fire it at a time of the day
at-hours = Hours
at-minutes = Minutes
at-seconds = Seconds
at-note = Once a day, by the clock of this computer, and only in Show. The strip below shows the next one, where it can be cancelled.
field-group = Cues of the group
group-how = How GO fires them
group-at-once = All at once
group-empty = It is empty. Add a cue here, or drag it in the list between those of the group.
group-make = Group
group-undo = Ungroup
group-remove-all = Delete the group with its cues
group-out = Take out of the group
group-bring = Bring its cues inside
group-fold = Fold the group
group-unfold = Unfold the group
group-elsewhere = Some of its cues are elsewhere in the list: GO fires them with the group, and again in their rows.
group-add = Add a cue to the group
group-remove = Remove { $cue } from the group
group-note = GO fires all of them at once, each with its own wait. GO does not fire them again on its way down the list.
group-in-order = One after another
group-crossfade = Crossfade
group-forever = Repeat until it is stopped
group-times = Times
group-earlier = Move { $cue } up in the group
group-note-order = GO fires the first one, and each of the others enters when the one before ends. The crossfade is only between two audio cues, the second one without a wait.
file-broken = It cannot sound:
curve-linear = Linear
curve-equal-power = Equal power
colour-none = No colour
colour-red = Red
colour-orange = Orange
colour-yellow = Yellow
colour-green = Green
colour-teal = Teal
colour-blue = Blue
colour-violet = Violet
colour-pink = Pink
colour-grey = Grey
cue-to-standby = Put on standby
cue-remove = Delete
cue-duplicate = Duplicate
cue-turn-off = Turn off
cue-turn-on = Turn on
cue-mark = Select several
field-settings = Settings for other cues
settings-copy = Copy its settings
settings-none = Copy the settings of a cue, and here you can paste them on all of these.
settings-of = Paste those of { $cue }:
move-up = Move up
move-down = Move down
scene-in = Put inside the one before
scene-out = Take out
scene-renumber = Renumber what it holds
scene-remove = Delete the title only
scene-remove-all = Delete it with all its cues

## The part of a file
part-title = { $cue }
window-close = Close the window
tab-part = Part, fades and loops
tab-outputs = Level and outputs
tab-picture = Picture
tab-others = What it does to the others
part-wave = Waveform
part-reading = Reading the waveform…
part-start = Start
part-end = End
part-fade-in = Fade in
part-fade-out = Fade out
part-to-end = Up to the end of the file
loops-title = Loops
loops-help = They are heard in order, and none goes over another. Leaving one goes on to the next.
loop-add = Add a loop
loop-remove = Remove loop { $n }
loop-start = Start of loop { $n }
loop-end = End of loop { $n }
loop-forever = Until it is left
loop-times = Passes of loop { $n }
points-title = Level over the sound
points-help = Double-click the waveform to add a point, and drag it. The level only goes down from that of the cue. What you change is heard the next time it is fired.
point-add = Add a point
point-at = Point { $n }
point-level = Level of point { $n }
point-remove = Remove point { $n }
part-fit = See it whole
part-play = Play
part-invalid = Some of these values cannot be played and are ignored: check that the start is before the end, and that each loop is between both, over no other one, and not shorter than 0.05 s.
part-help = Drag the marks, or type the times. The wheel brings it near. What sounds already does not change until it is fired again. In rehearsal, a click takes the cue that sounds there.

## The panel
panel-title = Panel
panel-stop = Stop the panel
panel-toggle = Show or hide the panel
panel-close = Close the panel
panel-add = Add to the panel
panel-empty = Cues that are fired at any moment, with a button or a key. GO never reaches them. Add the first one with +.
panel-fire = Fire { $cue }
panel-edit = Details of { $cue }
panel-details = Details…
panel-earlier = Move before
panel-later = Move after
field-button = Button
field-key = Key
key-none = None
key-remove = Remove the key
field-again = If it is pressed while it sounds
again-restart = It starts again
again-stop = It stops, with a fade
again-over = Another one sounds over it

## What sounds
sounding-none = NOTHING IS SOUNDING
sounding-unknown = WHAT SOUNDS THERE IS NOT KNOWN
sounding = SOUNDING: { $n }
voice-stop = Stop
screen-black = Black
screen-black-more = Leave the screen in black
voice-stop-cue = Stop { $cue }
voice-cut-cue = Cut { $cue }
group-next = Next cue of { $cue }
voice-pause-cue = Pause { $cue }
voice-resume-cue = Resume { $cue }
voice-repeat = Repeat once
voice-repeat-off = Do not repeat
voice-repeat-cue = Repeat { $cue } once when it ends
voice-repeat-off-cue = { $cue } will be repeated once: do not repeat it
voice-leave = Leave loop
voice-leave-cue = Leave the loop of { $cue }
voice-last = Last pass
voice-position = Position of { $cue }
waiting = WAITING: { $n }
timer-waits = Starts by itself in
timer-loading = Loading, it starts when it is ready
timer-cancel = Cancel
timer-cancel-cue = Cancel { $cue }
time-cancelled = not today ({ $time })
time-restore = Restore
time-cancel-cue = Cancel the time of { $cue } for today
time-restore-cue = Restore the time of { $cue }
output-lost = no sound
output-muted = muted

## Notices
no-notices = No notices
notices-all = { $n ->
    [one] See it
   *[other] See { $n }
}
notices-more = { $n ->
    [one] { $n } more notice
   *[other] { $n } more notices
}
notice-close = Close the notice
outputs-on = { $outputs } on “{ $device }”
output-unassigned = { $output } (not assigned)
link-starting = Starting…
link-lost = The sound engine ended and another one is starting
link-lost-more = What was sounding has stopped. The show opens again where it was, and nothing plays by itself.
link-back = The sound engine ended and another one started
link-failed = The sound engine does not start
device-lost = “{ $device }” is not there
device-lost-more = Without sound: { $outputs }. The show goes on and the sound returns with the device.
device-back = “{ $device }” is back
standby-is-broken = Cue { $cue } cannot sound
standby-is-broken-more = GO does nothing while it is on standby.
cues-broken = { $n ->
    [one] { $n } cue of the list cannot sound
   *[other] { $n } cues of the list cannot sound
}
cue-loading = Cue { $cue } is loading
cue-loading-more = It sounds as soon as it is ready.
paused = Paused: { $cues }
paused-more = Nothing goes on by itself, and GO does not resume it.
pause-key-taken = { $key } is of a button of the panel, so Pause all has no key
pause-key-taken-more = Choose another key in Settings.
save-failed = The show is not being saved in { $path }
save-failed-copy = There is a copy in { $copy }
end-of-list = The list has ended: there is no cue on standby
nothing-sounding = Cue { $cue } did nothing: its target is not sounding
left-out = Cue { $cue } cannot be played and was left out
at-its-time = Cue { $cue } was fired by its time
just-fired = That GO was ignored: the clock had just fired cue { $cue }
time-missed = Cue { $cue } was not fired at its time
time-missed-more = It was not ready, everything was paused, or the clock passed over it. GO still fires it.
times-wait = The times of the day of this show are not active
times-wait-more = It was opened in Show. Until you activate them, the clock fires nothing.
times-accept = Activate the times
too-many-voices = Cue { $cue } did not start: too many are sounding
cue-sounding = Cue { $cue } is sounding and cannot be changed like that
last-output = A show needs at least one output
no-realtime = The system gives no priority to the sound
no-realtime-more = It may be cut if the computer is very busy.
not-opened = { $path } was not opened
not-opened-newer = It was made by a newer version of Fauste Live.
from-backup = The show was damaged, and an earlier version was opened
from-backup-more = Check the last changes.
repaired = Some values of the show were wrong and were corrected
still-sounding = Stop the sound to open another show
action-skip = Go to the next one  { $key }
action-find-file = Find the file…
action-retry = Try again
action-send-elsewhere = Send to another output
devices-none = There is no other device

## Outputs
outputs-title = Show and outputs
field-show-name = Name of the show
show-no-place = Kept in the folder of the application. “Save as…” gives it a place.
outputs-text = Each output of the show leaves through the channels that you choose. The choice stays on this computer, so in another place the show only needs its outputs to be assigned.
output-add = Add an output
output-named = Output { $n }
output-remove = Delete
output-delay = The device adds about { $ms } ms to each GO
output-delay-much = A sound card with a cable, through its direct or exclusive entry if there is one, answers sooner.
field-output-name = Name of the output
field-layout = Channels
layout-mono = Mono
layout-stereo = Stereo
field-device = Device
device-system = Output of the system
device-default = Not assigned: device of the system
devices-refresh = Look for devices again
devices-drift = There are outputs on several devices. Each one has its own clock: two long sounds can drift apart. What must stay together should use a single device.
channel = Channel
channel-left = Left
channel-right = Right

## Settings
settings-title = Settings
settings-general = General
settings-meters = Meters and warnings
set-language = Language
language-system = That of the system
settings-keys = Keys
settings-keys-more = Press a key of the list to change it.
key-go = GO
key-stop = Fade and stop all (twice: stop now)
key-next = Next cue on standby
key-previous = Previous cue on standby
key-pause = Pause all, or resume
key-press = Press a key…
settings-show = GO and times
set-go-interval = Ignore a second GO within
set-stop-fade = Fade of the stops
set-pause-fade = Fade of the pause
set-early-fade = Fade of what repeats when a second GO brings in the next cue
set-clock-guard = How long GO is ignored after the clock fired the standby cue
set-clock-late = How late the clock may fire a cue that is not ready
set-undo = Steps that can be undone
settings-files = Files
set-preload = Cues that are kept ready
set-panel = Cues of the panel kept ready
set-memory = Memory for them
set-backups = Earlier versions of the show to keep
settings-sound = Sound
settings-sound-more = It takes effect the next time that the application starts.
set-rate = Sample rate
set-buffer = Buffer, in samples

## About
about-version = Version { $version }
about-licence = Free software under the GNU General Public License, version 3 or later.
about-warranty = It comes with no warranty of any kind, and you use it at your own risk.
about-ai = The program, its documentation and its translations are made with substantial help from AI tools.
about-family = THE FAUSTE FAMILY
about-notices = LEGAL NOTICES
about-libraries = Libraries of other authors

## Closing
closing-title = Something is sounding
closing-text = Closing stops the sound.
closing-cancel = Cancel
closing-stop = Stop and close

## The check
bar-check = Check
check-title = Check before the show
check-good = Everything is ready
check-look = { $n ->
    [one] Nothing would fail, and { $n } thing is to be looked at
   *[other] Nothing would fail, and { $n } things are to be looked at
}
check-fails = { $n ->
    [one] { $n } thing would fail in this show
   *[other] { $n } things would fail in this show
}
check-fails-more = The show goes on without them
check-to-look = TO BE LOOKED AT
check-read = Read every file to its end
check-read-help = It finds damage that the start of a file does not show. It may take some minutes
check-read-done = { $n ->
    [one] { $n } file was read
   *[other] { $n } files were read
}
check-reading = Reading: { $done } of { $total }
check-stop = Stop reading
check-lost = its device is not there
check-unassigned = not assigned, it goes to the default device
check-muted = muted in the mixer of this computer
check-broken = its file is missing or cannot be read
check-damaged = its file is damaged
check-short = its file is cut: it ends at { $secs } and should reach { $says }
check-no-target = it acts on a cue that is not there
check-empty-group = the group has nothing to fire
check-blocked = some cue of the group would never sound: one before it never ends, or it is a group in order
check-no-output = it has no output
check-channels = some of its channels are not in the file and are ignored
check-part = some moments of its part do not fit in the file and are ignored
check-outside = its file is not in the folder of the show
check-circle = it leads back to itself, so it is passed over
check-off = it is turned off
check-idle = nothing comes after it, so it delays nothing
check-no-screen = There are pictures or videos, and no screen to project them on
check-no-video = There are videos, and FFmpeg, which reads them, is not on this computer
action-check = See them
locked = The show is locked. Change to Rehearsal to edit it

## The show with its media
menu-save-portable = Save with its media…
menu-sheet = Save the cue list…
sheet-page = Page to print
sheet-table = Table (CSV)
sheet-chain = BEFORE AND AFTER
portable-title = Save with its media
portable-progress = Copy
portable-going = The show and its media are copied to a new folder. The show that is open does not change, and you can go on working
portable-stop = Stop the copy
portable-done = The show is in { $folder }
portable-done-more = That folder works on any computer. The show that is open is still the one before
portable-missing = { $n ->
    [one] { $n } file could not be copied:
   *[other] { $n } files could not be copied:
}
portable-stopped = The copy was stopped, and nothing of it is left
portable-failed = The copy could not be made

## The report of the show
menu-reports = Reports of the shows
report-time = Time
report-what = What
report-number = No.
report-cue = Cue
report-more = Detail
report-show-starts = Show mode starts
report-show-ends = Show mode ends
report-standby = Put on standby
report-next = Next on standby
report-previous = Previous on standby
report-stop-cue = Stop of one cue
report-press = Button of the panel
report-leave = Exit from the loop
report-repeat = Repeat once
report-repeat-off = Repeat taken back
report-next-in = To the next cue of the group
report-pause-cue = Paused
report-resume-cue = Resumed
report-starts = Starts
report-fades = Fades
report-stops = Stops
report-ends = Ends
report-shows = On the screen
report-sends = Message sent out
report-dark = The screen is black
report-not-seen = Not seen on the screen
report-not-sent = Message not sent
report-projection-back = The projection is back
report-enters = Will enter at the end of the pass
report-enters-now = Brought in before the end of the pass
report-broken = Cannot sound
report-loading = Still loading: it starts when it is ready
report-at-time = Fired by its time
report-missed = Not fired at its time
report-just-fired = GO ignored: the clock had just fired it
report-cancel-time = Its time was cancelled for today
report-restore-time = Its time was restored
report-no-target = Did nothing: its target is not sounding
report-too-many = Did not start: too many are sounding
report-lost = Device lost
report-back = Device back
report-file = Its file failed
refused = What you chose cannot be used
shows-title = Shows
shows-bring = Bring a show…
shows-bring-more = Choose the folder that “Save with its media” made on another computer. It is copied here, whole.
shows-open = Open
shows-open-show = Open { $show }
shows-open-now = open now
shows-delete = Delete
shows-delete-show = Delete { $show }
shows-delete-sure = The show and its audio files are deleted for ever.
sound-taken = Another application took the sound of the device
sound-taken-more = The show goes on, but both may be heard
may-sleep = The computer may go to sleep by itself
may-sleep-more = The system does not let the application prevent it. Turn off the sleep in its settings.

listen-stop = Stop
listen-more = Listen in the headphones
listen-stop-long = Stop listening in the headphones
listen-on = in your headphones
listen-title = Your headphones
listen-text = To listen to a cue without the audience hearing it. Choose a device, or channels of one, that no output of the show uses. They are for every show on this computer.
listen-no-device = None
listen-none = Choose the headphones in Outputs to listen to a cue
listen-shared = The show uses the channels of the headphones: choose others in Outputs
listen-lost = The headphones are not connected

settings-control = Control from outside
control-midi = Listen to MIDI controllers: pedals, pads, keyboards
control-inputs = Listening to { $names }
control-no-input = No MIDI input is connected
control-nothing = Nothing
control-press = Press it on the controller…
control-move = Move it from the bottom to the top…
control-forget = Forget the control of { $name }
control-panel = Panel { $place } { $name }
control-level = Level of { $place } { $name }
control-mute = Mute of { $place } { $name }
trigger-note = Note { $number }, channel { $channel }
trigger-controller = Controller { $number }, channel { $channel }
trigger-program = Program { $number }, channel { $channel }
control-osc = Listen to OSC from other programs
control-osc-more = /fauste/go, /fauste/stop, /fauste/panic, /fauste/black, /fauste/next, /fauste/previous, /fauste/panel/1, and /fauste/standby with the number of a cue.
control-port = UDP port
control-network = Also from other devices on the network
control-network-more = Anybody on this network can fire the show. Use one that only you control.
settings-destinations = Messages to other devices
settings-destinations-more = Where the message cues go from this computer: lights, a mixing desk, another program. The show only has their names.
destination-add-osc = Add an OSC destination
destination-add-midi = Add a MIDI destination
destination-named = Destination { $n }
destination-name = Name of the destination
destination-host = IP address
destination-bad-host = It is not an IP address, such as 192.168.1.20
destination-port = MIDI output
destination-remove = Remove
destination-remove-named = Remove the destination { $name }
input-lost = The controller { $name } is disconnected
input-lost-more = Its buttons do nothing. The keys and the mouse still work.
input-back = The controller { $name } is connected again
osc-refused = OSC cannot be heard:
not-seen = { $cue } is not seen on the screen
not-sent = { $cue } is not sent to { $to }
not-sent-late = it could not leave in time, and late it would do harm
destination-lost = The destination { $name } is disconnected
destination-lost-more = Its messages are not sent. The sound goes on.
destination-back = The destination { $name } is connected again
projection-lost = The screen of the projection is not there
projection-lost-more = Check its cable. The picture returns by itself with it. The sound goes on.
projection-fallen = The projection fails again and again
projection-fallen-more = It is not started again. The sound goes on. To try again, change where it is projected in the settings.

menu-remote = Control another computer…
settings-remote = Control from another device
remote-on = Let a phone or another computer control this show
remote-on-more = On the other device, in the menu: “Control another computer”. Both must be on the same network.
remote-address = Address
remote-others = It is also at { $addresses }
remote-code = Code
remote-renew = New code
remote-port = TCP port
remote-no-network = This computer is on no network
remote-nobody = No device is connected
remote-devices = Connected: { $names }
remote-refused = Other devices cannot enter:
remote-title = Control another computer
remote-how = On the other computer, open Settings and turn on “Control from another device”. Type here what it shows.
remote-connect = Connect
remote-sounds = Something sounds here. Stop it first.
remote-waits = Looking for it…
remote-bad-address = That is not an address.
remote-no-answer = Nobody answers there. Check the address, that both are on the same network, and the firewall of the computer.
remote-bad-code = The code is not that one.
remote-full = It has as many devices as it takes.
remote-version = It has version { $version }. Both need the same one.
remote-controls = Controlling { $name }
remote-play-here = Play here
remote-lost = No connection with the other computer
remote-lost-more = Its show goes on. What you press now is not done, not even later.
device-entered = { $name } controls this show
device-left = { $name } no longer controls this show
too-late = Your order arrived too late and was not done
too-late-more = The network is slow. Look at the list before you press again.

## Trim silences and match levels
menu-trim = Trim the silences of all
menu-match = Match the levels of all
scene-sound = Its sounds
trim-cue = Trim silences
trim-cue-more = The start and the end go to where the file sounds
trim-done = { $n ->
    [0] There were no silences to trim
    [one] One cue was trimmed. Undo takes it back
   *[other] { $n } cues were trimmed. Undo takes them back
}
match-cue = Match level
match-cue-more = The level goes to where it is as loud as the others
match-going = Measuring how loud they are: { $done } of { $total }
match-stop = Stop
match-done = { $n ->
    [0] The levels were right already
    [one] The level of one cue changed. Undo takes it back
   *[other] The levels of { $n } cues changed. Undo takes them back
}
propose-left = { $n ->
    [one] One could not be measured
   *[other] { $n } could not be measured
}
set-loudness = Matched level, below full scale (LUFS)
set-peak = Its peaks stay this far below full scale
set-match-new = Match the level of the audios that are added
set-silence = What is this far below full scale is silence
set-margin = Silence that is left at each side
settings-analysis = Trimming and matching

## The end of a cue, the meters and the tone
voice-ending = about to end
meter-highest = Highest peak of { $output }: { $level } dB. Press to clear it
meter-over = { $output } went over full scale: { $level } dB. Press to clear it
output-level = Level on this computer
mixer-text = These levels are of this computer, over those of every cue. They are not in the show.
mixer-level = Level of { $output }
mixer-mute = Mute
mixer-mute-output = Mute { $output }
tone-try = Try it
tone-try-output = Try { $output } with a tone
tone-stop = Stop the tone
tone-stop-output = Stop the tone of { $output }
tone-more = A tone sounds in this output, on the left and then on the right. Only in rehearsal
settings-levels = Level and outputs
settings-projection = Projection
set-projection = Pictures and videos are seen on
place-none = No screen
place-window = A window, to rehearse
place-this = this window is there
place-gone = not connected
set-seen-height = Most height of a video, in lines
projection-no-video = To see videos, install FFmpeg on this computer. Pictures do not need it.
settings-fades = Fades
settings-times = Wait before it and what comes after
settings-others = What it does to the others
settings-colour = Colour
settings-paste = Paste
set-end-warning = Warn before a cue ends (0: never)
set-peak-hold = A meter holds its peak for
set-tone-level = Tone that tries an output, below full scale
set-tone-length = How long it sounds on each side

## The pages of the panel
page-named = Page { $n }
page-new = New page
page-of = Page of the panel: { $page }
page-sounding = Page of the panel: { $page }, sounding
page-rename = Rename the page
page-remove = Delete the page and its buttons
key-page-next = Next page of the panel
key-page-previous = Previous page of the panel
page-name = Name of the page
field-page = Page
panel-border = Width of the panel
