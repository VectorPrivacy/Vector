### A 1:1 call: its window and pill, the controls, and the connection panel.

## What the call is doing, under the other person's name

call-calling = Calling…
call-incoming = Incoming call
call-incoming-video = Incoming video call
call-connecting = Connecting…
call-peer-away = Waiting for them to come back…
call-reconnecting = Reconnecting…
# While the other person is muted. $status is the call's status or its running clock.
call-status-muted = { $status } · muted

## Why a call ended

call-ended = Call ended
call-ended-declined = Declined
call-ended-busy = Busy
call-ended-no-answer = No answer
call-ended-missed = Missed call
call-ended-connect-failed = Could not connect
call-ended-disconnected = Connection lost
call-ended-audio-failed = Microphone unavailable
call-ended-send-failed = Could not reach the relays
call-ended-elsewhere = Answered on another device

## Controls

call-mic-off = Microphone access is off
call-mic-denied-muted = You're muted: Vector doesn't have access to your microphone.
call-no-video = They cannot receive video from this device
call-camera-failed = Could not open the camera
call-screen-failed = Could not share the screen
call-not-in-call = Not in a call

## Asking for the microphone, where the system refused it. Each text names where the system
## keeps the setting, as that system words it.

call-mic-access-title = Microphone Access
call-mic-access-text-macos = Vector doesn't have access to your microphone. Allow it in System Settings → Privacy & Security → Microphone, then try again.
call-mic-access-text-windows = Vector doesn't have access to your microphone. Allow it in Settings → Privacy → Microphone, then try again.
call-mic-access-text-other = Vector doesn't have access to your microphone. Allow it in your device's app settings, then try again.
call-mic-open-settings = Open Settings
call-mute = Mute microphone
call-unmute = Unmute microphone
call-hang-up = Hang up
# Where a phone plays the call; each tap moves it to the next.
call-sound-earpiece = Sound: Phone
call-sound-headset = Sound: Headset
call-sound-speaker = Sound: Speaker
call-sound-bluetooth = Sound: Bluetooth
call-route-unavailable = That isn't available right now
call-accept = Accept
call-decline = Decline
call-open-channel = Open the channel
call-their-volume = Their volume

## How good the connection is

call-quality-excellent = Excellent
call-quality-good = Good
call-quality-fair = Fair
call-quality-poor = Poor
# Tooltip on a red dot by someone's picture over a game.
call-weak-connection = Connection is slow or losing packets

## The connection panel. Section headings are shown in capitals.

call-your-voice = Your voice
call-processing = Voice processing
call-auto-gain = Automatic gain
call-echo-cancel = Echo cancellation
call-noise-suppress = Noise suppression
call-connection = Connection
call-quality = Quality
call-measuring = Measuring…
call-delay = Delay
# A round trip. $ms is whole milliseconds.
call-delay-ms = { $ms } ms
call-via-relay = via relay
call-direct = direct
call-lost = Lost audio
    .tip = Moments the speaker had to fill in because the audio was late or missing
call-lost-none = none
call-lost-under-one = under 1%
call-bitrate = Bitrate
    .tip = How much data your voice uses. It rises on a clean connection and drops when packets are being lost
# $kbps is whole kilobits a second.
call-bitrate-kbps = { $kbps } kbit/s
call-bitrate-lowered = lowered, the network is dropping packets
call-bitrate-full = full quality

## The connection graph and the moment under the pointer

# Before the graph has its first points.
call-graph-measuring = Measuring the connection…
# The delay line's key. $ms is the graph's top, in whole milliseconds.
call-graph-delay = delay, up to { $ms } ms
call-graph-lost = lost audio
call-graph-now = now
# How long ago a moment on the graph was. $seconds is a whole number.
call-graph-ago = { $seconds }s ago
call-graph-lost-none = nothing lost
call-graph-lost-under-one = under 1% lost
# $percent is the share of audio lost at that moment.
call-graph-lost-percent = { $percent }% lost

## Cameras and screens

call-camera-off = Turn the camera off
call-camera-on = Turn the camera on
call-screen-stop = Stop sharing the screen
call-screen-share = Share the screen
call-waiting-camera = Waiting for their camera…
call-waiting-screen = Waiting for their screen…
call-fill-window = Fill the window
call-fill-with-camera = Fill the window with their camera
# $name is the other person's name.
call-sharing-screen = { $name } is sharing a screen
call-their-camera-off = Their camera is off
call-restore = Back to the call window (Esc)
call-back = Back to the call window
# Swaps which of their pictures fills the window.
call-swap = Swap

## The panel's picture blocks. Headings are shown in capitals.

call-camera-quality = Camera quality
call-screen-quality = Screenshare quality
# What a picture of ours is sending. $size is its width×height, like 1280×720.
call-video-stats = { $size } · { $fps } fps · { $kbps } kbit/s
# What one of their pictures arrives as. $size is its width×height, like 1280×720.
call-video-size = { $size } · { $fps } fps
# The quality the call picks for itself as the connection changes.
call-adaptive = Adaptive
call-rung-low = Low
call-rung-medium = Medium
call-rung-high = High
call-rung-best = Best
call-rung-ultra = Ultra
# The shared window, and a button to pick another.
call-window = Window
call-window-change = Change…
# Whether the shared window's sound goes with it.
call-sound = Sound
call-sound-sharing = Sharing
call-share-window-audio = Share window audio
call-share-system-audio = Share system audio
call-sound-not-shared = Not shared
call-sound-permission = System permission required
call-sound-unavailable = Not offered by this window
call-their-camera = Their camera
call-their-screen = Their screen

## Choosing what to share

call-share-unavailable = Screen sharing is not available on this system
# On Linux. PipeWire and xdg-desktop-portal are names of programs.
call-share-needs-portal = Screen sharing on this desktop needs PipeWire and xdg-desktop-portal
# On Linux, before the desktop shows its own dialog of screens and windows.
call-share-desktop-asks = Your desktop will ask which screen or window to share.
call-share-entire-screen = Entire screen
# $number counts the screens from 1.
call-share-screen = Screen { $number }
# $title is the window's title; $app is the app it belongs to.
call-share-window = { $title } — { $app }
call-share-screen-gone = The screen is gone
call-share-window-closed = The window was closed
call-share-pixel-format = This screen's pixel format isn't supported
call-in-progress = A call is in progress

## The camera

call-camera-blocked = Camera access is blocked in your system privacy settings
call-camera-silent = The camera never answered
call-camera-open-failed = Could not open the camera
call-share-looking = Looking for screens and windows…
call-share-screens = Screens
call-share-windows = Windows
call-share-something-else = Share something else
call-share-button = Share

## The stream quality sheet: how much of our screen and camera to send.

call-stream-quality = Stream quality
call-stream-screen = Screen
call-stream-camera = Camera
call-stream-sharp = Sharp text
call-stream-smooth = Smooth motion
# The size of a picture sent at the screen's own resolution.
call-stream-full-size = Full size
# What a quality level sends. $size is like 1440p or "Full size", $fps frames a second, $rate megabits a second.
call-stream-spec = { $size } · { $fps } fps · { $rate } Mbps
# What is going out now, on the button that opens the sheet. $size is like 1440p or "Full size".
call-stream-chip = { $size } · { $fps } fps
call-stream-auto-note = Follows your connection
# How much of our upload the viewers take. $count is how many watch, $rate is megabits a second.
call-stream-watching = Watching: { $count } · about { $rate } Mbps of your upload
call-stream-copies = Everyone watching gets their own copy, so more viewers use more of your upload.
# A relay holds the chosen quality back. $rate is megabits a second.
call-stream-relay = Through a relay, so held at { $rate } Mbps to keep voices clear.
