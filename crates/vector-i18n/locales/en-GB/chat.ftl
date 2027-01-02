### Vector's British English, the only language built into the app. Every other language
### mirrors these files. A message whose English meaning changes gets a new id.

## Date dividers in the message timeline

day-today = Today
day-yesterday = Yesterday

## Typing

# The chat list's preview line while the other person in a DM is typing.
typing-dm = Typing...

# The chat list's preview line while people in a group are typing.
# $count is how many are typing; $first, $second and $third are the first three names
# (empty when there are fewer).
typing-group = { $count ->
    [1] { $first } is typing...
    [2] { $first } and { $second } are typing...
    [3] { $first }, { $second }, and { $third } are typing...
   *[other] Several people are typing...
}

# The strip above the composer naming who is typing in the open chat. <b> marks a name.
# $count is how many are typing; $first, $second and $third are the first three names
# (empty when there are fewer).
typing-strip = { $count ->
    [1] <b>{ $first }</b> is typing
    [2] <b>{ $first }</b> and <b>{ $second }</b> are typing
    [3] <b>{ $first }</b>, <b>{ $second }</b> and <b>{ $third }</b> are typing
   *[other] { $count } people are typing
}

# The same strip for one person doing something longer than typing. <b> marks their name, $name.
# The recording's length or the upload's percentage is drawn after it.
doing-recording = <b>{ $name }</b> is recording a voice message
# The same line where the full one doesn't fit; a red dot and a running time follow it.
doing-recording-short = <b>{ $name }</b> is recording
# $name is who is sending it.
doing-sending-file = <b>{ $name }</b> is sending a file
# $name is who is sending it.
doing-sending-image = <b>{ $name }</b> is sending a picture
# $name is who is sending it.
doing-sending-video = <b>{ $name }</b> is sending a video
# $name is who is sending it.
doing-sending-audio = <b>{ $name }</b> is sending an audio file
# $name is who is sending it.
doing-sending-voice = <b>{ $name }</b> is sending a voice message
# $said is one of the lines above, already whole; $count is how many more people are typing.
doing-and-others = { $said }, { $count ->
    [one] { $count } other typing
   *[other] { $count } others typing
}
# Playful sentences a person can pick to show in place of "$name is typing". Keep what follows the
# name short, 16 characters or so, and swap in a joke of your own where one doesn't carry over.
# $name is who is typing.
doing-as-yapping = <b>{ $name }</b> is yapping
# $name is who is typing.
doing-as-scribing = <b>{ $name }</b> is scribing
# $name is who is typing.
doing-as-pondering = <b>{ $name }</b> is pondering
# $name is who is typing.
doing-as-waffling = <b>{ $name }</b> is waffling
# $name is who is typing.
doing-as-spilling-tea = <b>{ $name }</b> is spilling tea
# $name is who is typing.
doing-as-ranting = <b>{ $name }</b> is ranting
# $name is who is typing.
doing-as-cooking = <b>{ $name }</b> is cooking
# $name is who is typing.
doing-as-scheming = <b>{ $name }</b> is scheming
# $name is who is typing.
doing-as-strongly-debating = <b>{ $name }</b> is strongly debating
# $name is who is typing.
doing-as-daydreaming = <b>{ $name }</b> is daydreaming
# $name is who is typing.
doing-as-overthinking = <b>{ $name }</b> is overthinking
# $name is who is typing.
doing-as-typing-with-paws = <b>{ $name }</b> is typing with paws
# The same choices without a name, as the setting lists them and as the chat list shows them.
doing-words-typing = typing
doing-words-yapping = yapping
doing-words-scribing = scribing
doing-words-pondering = pondering
doing-words-waffling = waffling
doing-words-spilling-tea = spilling tea
doing-words-ranting = ranting
doing-words-cooking = cooking
doing-words-scheming = scheming
doing-words-strongly-debating = strongly debating
doing-words-daydreaming = daydreaming
doing-words-overthinking = overthinking
doing-words-typing-with-paws = typing with paws
# An example in the empty field for writing your own such words, which follow your name.
doing-own-hint = plotting revenge
# The chat list's preview line while the other person in a DM records or sends something.
doing-preview-recording = Recording a voice message...
doing-preview-file = Sending a file...
doing-preview-image = Sending a picture...
doing-preview-video = Sending a video...
doing-preview-audio = Sending an audio file...
doing-preview-voice = Sending a voice message...

## Messages shown collapsed, on the button that reveals them

hidden-blocked = Blocked message
hidden-unauthorized = Unauthorized poster
hidden-no-send = Posted where they can't send
hidden-timed-out = Sent while timed out
# A run of collapsed messages in a row from one blocked person.
hidden-blocked-run = { $count ->
    [one] { $count } blocked message
   *[other] { $count } blocked messages
}
# On a revealed message, collapsing it again. $what is one of the labels above.
hidden-hide = { $what } · Hide

## Membership and chat events, as lines in the timeline

# <b> marks who did it; the line opens their profile.
system-left = <b>{ $name }</b> has left
# <b> marks who joined.
system-joined = <b>{ $name }</b> has joined
# $link is the label of the invite link they joined through.
system-joined-via = <b>{ $name }</b> has joined via { $link }
# <b> marks who was removed.
system-removed = <b>{ $name }</b> was removed
# The same event several times in a row shows as one line; $count is how many.
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> changed the wallpaper
   *[other] <b>{ $name }</b> changed the wallpaper { $count } times
}
# $count is how many times in a row.
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> removed the wallpaper
   *[other] <b>{ $name }</b> removed the wallpaper { $count } times
}
# $count is how many times in a row.
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> modified the Pins
   *[other] <b>{ $name }</b> modified the Pins { $count } times
}
# A moderator's confirm before hiding a system line ("X modified the Pins") for everyone. $count is how many lines a merged row holds.
system-hide-title = { $count ->
    [one] Hide this system message?
   *[other] Hide these { $count } system messages?
}
# $count is how many lines a merged row holds.
system-hide-text = { $count ->
    [one] Permanently hide this system message for everyone in the community. This can't be undone.
   *[other] Permanently hide these system messages for everyone in the community. This can't be undone.
}
# <b> marks who changed a channel's Self-Destruct Timer. $duration is the new timer, like "7 Days".
system-timer-set = <b>{ $name }</b> set the Self-Destruct Timer to { $duration }
# <b> marks who turned a channel's Self-Destruct Timer off.
system-timer-off = <b>{ $name }</b> turned off the Self-Destruct Timer
# Tooltip on the invite link's label in a join line. $name made the link.
system-via-tip = { $name }'s invite link

## Why the composer can't send, shown as its placeholder

compose-lock-blocked = Unblock to send messages
compose-lock-dissolved = This community has been dissolved.
compose-lock-no-permission = You can't send messages in this channel
compose-lock-key-pending = Your key to post here is on its way
# $until is a weekday and time, like "Tue 03:15 PM".
compose-lock-timed-out = You're timed out until { $until }

## What closes the timeline

chat-end-blocked = Blocked: you won't receive new messages from them
chat-end-dissolved = This community was dissolved by the owner.
# $name is the community's name.
chat-end-dissolved-named = { $name } was dissolved by the owner.

## A chat's wallpaper

wallpaper-remove-title = Remove wallpaper?
wallpaper-remove-text = This will remove the wallpaper and revert to the default theme. This change syncs to your contact and your other devices.
wallpaper-uploading = Uploading…
# $percent is how much has gone up, from 1 to 100.
wallpaper-uploading-percent = Uploading… { $percent }%

## Blocking someone from a chat

block-user-title = Block User
block-user-text = Are you sure you want to block this user? You will no longer receive DMs from them.

## Titles of the popup when a notification setting couldn't be saved

chat-notify-failed = Notification Settings
chat-mute-failed = Mute

## Jumping to the first unread message

unread-jump-syncing = Syncing…
# $percent is how much history has arrived, from 0 to 100.
unread-jump-syncing-percent = Syncing… { $percent }%
unread-jump-unreachable = Couldn't reach the first unread message.

## A custom emoji that didn't load, on clicking it

emoji-unavailable-title = Emoji unavailable
emoji-unavailable-text = This emoji couldn't be loaded (the host may be offline, or the file was removed).
# $why is the reason, as the loader gave it.
emoji-unavailable-why = This emoji couldn't be loaded ({ $why }).

## Blocking and unblocking: the toast once it's done

block-user-done = User Blocked
unblock-user-done = User Unblocked
unblock-user-title = Unblock User
# $name is who would be unblocked.
unblock-user-text = Are you sure you want to unblock { $name }?
request-accept-failed = Failed to accept
wallpaper-remove-failed = Wallpaper not removed
self-destruct-share-failed = Self-Destruct Timer not changed
# $name is the other person in the DM.
self-destruct-unshared = { $name }’s newest message isn’t set to disappear. Their app may not share the timer yet.
wallpaper-processing = Processing image...
wallpaper-bad-image = Couldn’t use that image
wallpaper-edit-mode = Edit Mode is enabled.
wallpaper-static-title = Static wallpapers only
wallpaper-static-text = Vector wallpapers don’t animate. We grabbed the first frame of your image to use instead.
wallpaper-hidden-title = Background Wallpaper
# <b> is bold. The path names the switch in Settings.
wallpaper-hidden-text = Your wallpaper is set. If you want to be able to see it, please enable <b>Settings → Display → Background Wallpaper</b>.
wallpaper-not-sent = Wallpaper not sent

## A chat's header

chat-notes = Notes
chat-notes-subtitle = Encrypted Notes to Self
chat-call = Call
chat-options = Chat Options
chat-menu-self-destruct = Self-Destruct Timer
chat-menu-auto-translate = Auto Translate
chat-menu-edit-channel = Edit Channel
chat-menu-wallpaper-change = Change Wallpaper
chat-menu-wallpaper-remove = Remove Wallpaper

## How long new messages last, in the Self-Destruct Timer menu

self-destruct-permanent = Permanent
# In a Community channel with its own timer: send with the channel's. $duration is how long, like "7 Days".
self-destruct-channel = Channel Timer ({ $duration })
# $count is how many years.
self-destruct-years = { $count ->
    [one] { $count } Year
   *[other] { $count } Years
}
# $count is how many weeks.
self-destruct-weeks = { $count ->
    [one] { $count } Week
   *[other] { $count } Weeks
}
# $count is how many days.
self-destruct-days = { $count ->
    [one] { $count } Day
   *[other] { $count } Days
}
# $count is how many hours.
self-destruct-hours = { $count ->
    [one] { $count } Hour
   *[other] { $count } Hours
}
# $count is how many minutes.
self-destruct-minutes = { $count ->
    [one] { $count } Minute
   *[other] { $count } Minutes
}
# $count is how many seconds.
self-destruct-seconds = { $count ->
    [one] { $count } Second
   *[other] { $count } Seconds
}

## The timeline

# Screen readers name the list of messages by this.
chat-timeline = Messages
# A date divider. <b> marks the day, like "Today" or "Mon, 3 Nov"; $time is a time of day.
day-divider = <b>{ $day }</b>, { $time }
history-loading = Loading older messages…
history-failed = Couldn't load older messages
history-retry = Retry
# The divider above the first unread message. Shown in capitals.
chat-unread-divider = New
# The top of a channel's history. $name is the channel's name.
chat-start-channel-title = Welcome to #{ $name }
chat-start-channel = This is the beginning of the channel.
chat-start-channel-alone = This is the very beginning of the channel, say hello! 👋
chat-start-limited = This is the beginning of your history.
chat-start-notes = This is the beginning of your notes.
chat-start-dm = This is the beginning of your conversation.
unread-jump-lots = Lots of unread history: keep loading?
# $count is how many new messages, at most 99.
unread-jump-count = { NUMBER($count) }+ new messages

## A message request, above the composer

request-title = Message request
request-load-pictures = Accept to load media & profile
request-load = Accept to load media
request-block = Block
request-accept = Accept
# Reasons a custom emoji didn't load, shown as $why above.
emoji-why-cancelled = Cancelled
emoji-why-not-found = Not found
emoji-why-invalid = Invalid image
emoji-why-too-large = Image too large
emoji-why-no-cache = No cache directory
emoji-why-bad-url = Invalid emoji URL
emoji-why-integrity = The image failed its integrity check
wallpaper-blur = Blur
wallpaper-brightness = Brightness

## Who reacted, on hovering a reaction

# $a is who reacted.
react-by-1 = reacted by { $a }
# $a and $b are who reacted.
react-by-2 = reacted by { $a } and { $b }
# $a, $b and $c are who reacted.
react-by-3 = reacted by { $a }, { $b }, and { $c }
# $a, $b and $c are the first three who reacted; $count is how many more did.
react-by-more = { $count ->
    [one] reacted by { $a }, { $b }, { $c }, and { $count } other
   *[other] reacted by { $a }, { $b }, { $c }, and { $count } others
}
react-details = Right-click for details

## The button back to the newest message

jump-present = Jump to present
# $count is how many new messages wait below, at most 99.
jump-new = { $count ->
    [one] { $count } new message
   *[other] { $count } new messages
}
jump-new-many = 99+ new messages
# A file or text shared from another app waits for the chat it goes to.
share-choose-chat = Choose a chat to forward to
