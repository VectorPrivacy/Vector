## Live status: the coloured dot on an avatar, and the picker that sets your own

presence-online = Online
presence-idle = Away
presence-dnd = Do Not Disturb
presence-invisible = Invisible
presence-offline = Offline
# Under Do Not Disturb in the status picker.
presence-dnd-hint = Mutes notifications and calls
# Under Invisible in the status picker.
presence-invisible-hint = You'll appear offline
# The status picker's heading.
presence-status = Your status
# The devices someone is online on, listed after their status in their mini profile.
presence-device-desktop = Desktop
presence-device-mobile = Mobile
presence-device-web = Web

## What someone is doing, under their name

# $name is the game or Mini App's name.
presence-playing = Playing { $name }
# $title is a song's title.
presence-listening = Listening to { $title }
# $title is a song's title, $artist who made it.
presence-listening-by = Listening to { $title } by { $artist }
# $channel is a voice channel's name.
presence-in-voice = In { $channel } voice
presence-in-a-voice = In a voice channel
# A game someone is playing has room for more: $count is how many play, $max how many can.
presence-party = { $count } of { $max }
presence-join = Join
presence-join-full = Full

## Blocking someone you share Communities with

presence-block-shared-title = Hide your status there too?
# $name is the person you blocked, $communities the Communities you share, comma separated.
presence-block-shared-text = { $name } is in { $communities }. Anyone there can see your status, so they still could. Hide your status from those Communities too?
presence-block-shared-hide = Hide it there
presence-block-shared-keep = Keep showing it

## Settings, Privacy: Status and Activity

settings-section-presence = Status and Activity
    .keys = presence online away busy do not disturb invisible activity playing listening music game status dot
settings-toggle-presence-private = Private mode
settings-toggle-presence-playing-contacts = Show Contacts what I'm playing
settings-toggle-presence-playing-communities = Show Communities what I'm playing
settings-toggle-presence-listening-contacts = Show Contacts what I'm listening to
settings-toggle-presence-listening-communities = Show Communities what I'm listening to
settings-toggle-presence-voice-contacts = Show Contacts when I'm in voice
settings-toggle-presence-voice-communities = Show Communities when I'm in voice
settings-toggle-presence-music-public = Share music publicly on Nostr
settings-presence-audience = Who sees your status
settings-presence-audience-public = Contacts and Communities
settings-presence-audience-private = Contacts only
# The heading over the grid of what Contacts and Communities may see you doing.
settings-presence-doing = Show what I'm doing
settings-presence-contacts = Contacts
settings-presence-communities = Communities
settings-presence-playing = Playing
settings-presence-voice = In voice
settings-presence-listening = Listening
settings-presence-listening-hint = Music apps only
settings-presence-dot-note = Your Online, Away or Do Not Disturb dot always shows to whoever sees your status.
settings-presence-reset = Reset who can see my status
settings-presence-reset-button = Reset
settings-presence-reset-done = Everyone who could see your status has been cut off, and your Contacts and Communities granted again.
settings-help-presence = Your status
settings-help-presence-text = Your Contacts and the Communities you're in see whether you're Online, Away or Busy, and what you're doing. It's encrypted for them alone: relays can't tell it's yours. Choose Contacts only to keep it from Communities. Blocking someone hides it from them at once.
settings-help-presence-music = Listening
settings-help-presence-music-text = Vector reads what a music app is playing, such as Spotify or Apple Music. Browsers, video players and files you open never count. Off until you turn it on. Sharing publicly also tells other Nostr apps, which anyone can read.

## A profile or Community's own status setting

presence-hide-from = Hide my status from them
presence-show-to = Show my status to them
presence-community = Your status here
presence-community-show = Show
presence-community-dot = Status dot only
presence-community-hide = Hide

## Errors from Vector's core

core-presence-syncing = Your status settings are still syncing. Try again in a moment.
