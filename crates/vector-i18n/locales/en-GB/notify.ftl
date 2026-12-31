### Desktop notifications.

# The title when the sender's name isn't known yet.
notify-new-message = New Message
# A community poster whose name isn't known yet.
notify-someone = Someone
# The text of a push whose sender this account can't vouch for.
notify-you-have-a-new-message = You have a new message
# Under a chat, after replying from its notification. $text is the reply.
notify-reply-failed = Not sent: { $text }
# The same, when the account needs unlocking first.
notify-reply-locked = Not sent. Open Vector to reply: { $text }
# The same, when the send is taking a long time.
notify-reply-slow = Still sending: { $text }
# Vector Web, once signed in: asks before the browser's own permission prompt.
notify-web-offer-text = Vector can let you know when messages arrive while it is in the background.<br><br>You can change this later in Settings.
# The button that goes on to the browser's permission prompt.
notify-web-allow = Allow

## The notification menu of a chat, channel or community

notify-settings = Notification Settings
notify-unavailable = Notification settings unavailable
notify-level-all = All messages
notify-level-mentions = Mentions
notify-level-nothing = Nothing
# A channel following its community. $level is one of the three levels above.
notify-use-default = Use Community Default ({ $level })
# Whether @everyone pings, or pings of your Roles, come through.
notify-everyone-allow = Allow
notify-everyone-suppress = Suppress
# Beside Allow when the app turns @everyone off everywhere.
notify-everyone-off = off in App Settings
# Above Allow and Suppress: whether a message to one of your Roles in this Community, like
# "@Moderators", comes through.
notify-role-mentions = Role Mentions
notify-mute = Mute
notify-muted = Muted
notify-unmute = Unmute
notify-muted-by-community = Muted by the community
# Beside Muted. $time is when it ends, like "18:30" or "Tue 18:30".
notify-muted-until = until { $time }
# $count is how many minutes.
notify-mute-minutes = { $count ->
    [one] For { $count } minute
   *[other] For { $count } minutes
}
# $count is how many hours.
notify-mute-hours = { $count ->
    [one] For { $count } hour
   *[other] For { $count } hours
}
notify-mute-forever = Until I turn it back on
