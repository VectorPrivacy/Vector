### The audio player in messages, and albums of songs.

audio-not-found = Audio file not found
audio-video-not-found = Video file not found

audio-play = Play
audio-pause = Pause
audio-previous = Previous
audio-next = Next
# The progress bar, for screen readers.
audio-seek = Seek
audio-lyrics = Lyrics
audio-lyrics-hide = Hide lyrics
audio-cover-art = View cover art

## An album

# $count is how many songs and $minutes how long they last, in whole minutes.
audio-album-stats = { $count ->
    [one] { $count } song · { $minutes } min
   *[other] { $count } songs · { $minutes } min
}
# $count is how many songs.
audio-album-songs = { $count ->
    [one] { $count } song
   *[other] { $count } songs
}
audio-shuffle = Shuffle
audio-repeat = Repeat
audio-repeat-one = Repeat one
audio-repeat-all = Repeat all
# $count is how many songs the album has.
audio-show-all = Show all { $count } songs
audio-show-fewer = Show fewer

## A video's controls

video-speed = Playback speed
video-mute = Mute
video-unmute = Unmute
video-volume = Volume
video-full-screen = Full screen
video-exit-full-screen = Exit full screen
# Opens a picture or video in a separate window of its own.
media-pop-out = Pop out
# Shown over a video while it plays in a separate window.
video-popped-out = Playing in its own window

## Turning a voice message into text

# The first transcription fetches the files it needs. Shown under the voice message as they arrive.
transcript-setup = Getting ready to transcribe
# Those are here, and the recording is being listened to.
transcript-listening = Listening for the language…
# $language is what is spoken in the recording, or the name of a speech model.
transcript-getting-language = Getting { $language }
# Under the two lines about fetching, before how many megabytes of it are in.
transcript-once = One-time download
transcript-writing = Writing it down…
# Under the lines about listening and writing: nothing leaves this device.
transcript-on-device = All on your device
transcript-fetch-failed = The download didn't finish
transcript-fetch-failed-why = Check your connection
# $error is why.
transcript-error = Error: { $error }
transcript-language = Language Detected:
transcript-none = No transcription available
video-sound-stopped = The sound stopped loading
viewer-scroll-zoom = Scroll to zoom
viewer-pinch-zoom = Pinch to zoom

## Captions over a video

# The button that turns captions on or off, and the heading of their settings.
captions-toggle = Captions
captions-settings = Caption settings
captions-translate = Translate
captions-translate-off = Off
captions-spoken = Spoken language
captions-auto = Auto-detect
# $language is the language heard in the video.
captions-auto-heard = Auto-detect ({ $language })
captions-size = Size
captions-size-small = Small
captions-size-medium = Medium
captions-size-large = Large
captions-size-huge = Huge
captions-background = Background
captions-bg-clear = None
captions-bg-shaded = Shaded
captions-bg-solid = Solid
captions-back = Back
# Shown over the video while the first captions are being made.
# Shown over the video while the speech model downloads. $percent is from 0 to 100.
captions-model = Getting the speech model... { $percent }%
captions-fetching = Getting the translation...
captions-unavailable = Captions are not available for this video
captions-slow = Captions can't keep up on this device
captions-retry = Try captions again
captions-sounds = Sound effects
