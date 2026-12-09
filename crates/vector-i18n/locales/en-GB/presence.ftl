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
# Tooltips on the device icons after someone's status: the kinds of device they're online on.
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
# Above a song's card, which names the song: $service is the streaming service's brand name (Spotify, Apple Music…).
presence-listening-on = Listening on { $service }
# $channel is a voice channel's name.
presence-in-voice = In { $channel } voice
presence-in-a-voice = In a voice channel
# Beside Join on a game's Rich Presence card: opens the game's App Store page.
presence-view-game = View Game
# On a track's Rich Presence card when you hold the same file: jumps to the message it's in.
presence-show-track = Show Track
# On a song's Rich Presence card: opens the song on the streaming service. $service is its brand name (Spotify, Apple Music…).
presence-play-on = Play on { $service }
# A one-to-one call; never says with whom.
presence-in-a-call = In a call
# A game someone is playing has room for more: $count is how many play, $max how many can.
presence-party = { $count } of { $max }
presence-join = Join
presence-join-full = Full

## Blocking someone you share Communities with

presence-block-shared-title = Hide your status there too?
# $name is the person you blocked, $communities the Communities you share, comma separated.
presence-block-shared-text = { $name } is in { $communities }, where they can still see your status.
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
settings-toggle-presence-voice-contacts = Show Contacts when I'm in a Voice Channel
settings-toggle-presence-voice-communities = Show Communities when I'm in a Voice Channel
settings-toggle-presence-dmcall-contacts = Show Contacts when I'm in a DM call
settings-toggle-presence-dmcall-communities = Show Communities when I'm in a DM call
settings-toggle-presence-music-public = Share music publicly on Nostr
settings-toggle-presence-device = Show which device I'm on
settings-presence-audience = Who sees your status
settings-presence-audience-public = Contacts and Communities
settings-presence-audience-private = Contacts only
# The heading over the grid of what Contacts and Communities may see you doing.
settings-presence-doing = Show what I'm doing
settings-presence-contacts = Contacts
settings-presence-communities = Communities
settings-presence-playing = Playing
settings-presence-voice = Voice Channels
settings-presence-dmcall = DM calls
settings-presence-listening = Listening
settings-presence-listening-hint = Music apps only
# Under Playing in the status privacy grid.
settings-presence-playing-hint = Games and Mini Apps
# Under Voice Channels: the channel's name shows only to people who can open it.
settings-presence-voice-hint = Channel named only to its members
# Under DM calls: a one-to-one call shows as "In a call" and never says with whom.
settings-presence-dmcall-hint = Never says who with
settings-presence-dot-note = Your status dot always shows to them.
settings-help-presence = Who sees your status
settings-help-presence-text = Encrypted so only the people you choose can see it.
settings-help-presence-music = Public music
settings-help-presence-music-text = Other Nostr apps show what you're listening to, for anyone to see.
settings-help-presence-device = Your device
settings-help-presence-device-text = Shows people who can see your status whether you're on desktop, mobile or the web. Turn it off to keep that to yourself.

## A profile or Community's own status setting

presence-hide-from = Hide my status from them
presence-show-to = Show my status to them
presence-community = Your status here
presence-community-show = Visible
# Under Visible: they see your status and what you're doing.
presence-community-show-hint = Status and Activities
presence-community-dot = Status Only
# Under Status Only: your dot shows, what you're doing doesn't.
presence-community-dot-hint = Activities Hidden
presence-community-hide = Hidden
# Under Hidden: this Community sees you as offline.
presence-community-hide-hint = Appear offline here

## Errors from Vector's core

# A status change hit an unexpected error and was not made.
presence-failed = Couldn't change your status. Try again.

core-presence-syncing = Your status settings are still syncing. Try again in a moment.
