### Mini Apps: the library, an app's details, and running one.

## Opening an app

miniapp-not-found = Not found
miniapp-gone = This app isn't on this device any more
miniapp-load-timeout = The Mini App took too long to load
miniapp-read-timeout = The Mini App took too long to read
miniapp-no-isolation = Network isolation unavailable for Mini Apps
miniapp-not-ready = The app isn't ready yet
miniapp-unsupported = Mini Apps can't open on this device yet
miniapp-no-cache = No cache folder
# $error is why.
miniapp-prepare-failed = Couldn't prepare the app: { $error }
miniapp-no-path = Empty file path
# $path is where Vector looked.
miniapp-file-missing = File not found: { $path }
miniapp-unknown-file = Unknown file
# The title of the window a Mini App plays media in, when the app gives none.
miniapp-player = Player

## Vector Web: each app runs in a frame over the page.

miniapp-web-no-worker = Mini Apps need a service worker, which this private browser doesn't allow
miniapp-web-ip-host = Mini Apps need Vector opened by a host name, not an IP address
# $name is the app's name.
miniapp-web-isolated = { $name } needs Chrome, Edge or another Chromium browser on a computer, or the Vector app
miniapp-web-exit = Exit Mini App
# Read aloud for the round Vector button over a running Mini App that opens the overlay.
miniapp-web-overlay = Open the overlay
# The small line on a message notice over a running Mini App: a tap opens the overlay on that chat.
miniapp-web-reply = Tap to reply
miniapp-web-old-browser = Your browser needs an update
miniapp-web-old-browser-hint = Mini Apps run in the latest Firefox, Chrome and Safari.
miniapp-web-failed = This Mini App couldn't start
miniapp-web-failed-hint = Close it and open it again.

## The Mini Apps panel

miniapp-remove-title = Remove App?
# <b> is bold. $name is the app's name.
miniapp-remove-text = Are you sure you want to remove <b>{ $name }</b> from your recent Mini Apps?
miniapp-back = Back
miniapp-no-recent = No recent Mini Apps
miniapp-none-found = No Mini Apps found
miniapp-none-found-hint = Try a different search, or check out the App Store!
miniapp-upload-failed = Upload Failed

## Launching an app from a chat: alone, or inviting the chat along. Games say Play, other
## apps say Open.

miniapp-launch-hint = Play here, or bring this chat along
miniapp-play-invite = Play & Invite
miniapp-play-alone = Play Alone
miniapp-open-invite = Open & Invite
miniapp-open-alone = Open Alone
# The name of a Mini App link that doesn't give one.
miniapp-unnamed = Mini App
miniapp-not-a-link = Not a Mini App URL
miniapp-store-not-ready = The App Store isn't ready yet
miniapp-listing-not-found = Listing not found
miniapp-too-large = This app is too large to install
miniapp-hash-mismatch = The download didn't match its listing, so it wasn't installed
miniapp-edit-account-changed = Account changed during the edit
miniapp-crashed = Mini App Crashed Unexpectedly
miniapp-closing = The app is closing

## Inviting the chat on screen to a game that's open, and the invite it sends.

# The controller beside the composer while a multiplayer game is open.
miniapp-game-invite-button = Invite to your game
# <b> marks the name. $name is the person, $app the game.
miniapp-game-invite-dm = Invite <b>{ $name }</b> to { $app }?
# <b> marks the channel. $channel is its name, $app the game.
miniapp-game-invite-channel = Invite <b>#{ $channel }</b> to { $app }?
# Several games are open; the buttons below name them. <b> marks the name. $name is who's invited.
miniapp-game-invite-which = Invite <b>{ $name }</b> to which game?
miniapp-game-invite = Invite
miniapp-game-not-now = Not now
miniapp-game-invite-failed = Couldn't send the invite
# A Steam game is running instead: the invite sends the player's Steam profile. <b> marks the name. $name is the person, $app the game. "Steam" is a brand name.
miniapp-steam-invite-dm = Invite <b>{ $name }</b> to { $app }?
# <b> marks the channel. $channel is its name, $app the game.
miniapp-steam-invite-channel = Invite <b>#{ $channel }</b> to { $app }?
# Under the Steam invite question.
miniapp-steam-invite-sub = Sends your Steam profile.
# The message the Steam invite sends. $app is the game, $link the player's Steam profile.
miniapp-steam-message = Join me in { $app } on Steam: { $link }
# A switch under the Steam invite: also show Join on Steam to everyone who sees your status. Keep it short: one line beside a switch.
miniapp-steam-show-join = Join on Steam on my status
# The invite in a chat. $app is the game's name.
miniapp-game-card-title = Play { $app }
miniapp-game-card-hint = You're invited to join this game
miniapp-game-join = Join
miniapp-game-joining = Joining...
miniapp-game-expired = This game has ended
# The app asked to open its game to anyone. $app is the game's name.
miniapp-public-title = Make { $app } public?
miniapp-public-text = Anyone who sees your profile can join and play, along with anyone they pass the invite to. It stays public until you close it; start a new game for a private one.
miniapp-public-confirm = Make Public
miniapp-public-failed = Couldn't make the game public
# A game asked for the Voice Chat permission. $app is the game's name.
miniapp-voice-title = Let { $app } use Voice Chat?
miniapp-voice-text = Talk with other players. You can mute or leave at any time.
miniapp-voice-text-public = Talk with other players. You can mute or leave at any time. You'll start muted.
miniapp-voice-confirm = Allow
# Sent as a DM to someone playing a private game you can't join yet. $app is the game's name.
miniapp-ask-to-join = Can I join your { $app } game? 🎮
# A toast after asking. $name is who was asked.
miniapp-asked-to-join = Asked { $name } to invite you
# A toast while Join Game fetches a friend's game this device hasn't downloaded yet. $app is the game's name.
miniapp-join-downloading = Downloading { $app }…

# Over a game anyone may join, where we arrived muted.
voice-nobody-hears-yet = Nobody can hear you yet
# $name is a player who started talking while we're muted.
voice-someone-talking = { $name }'s talking.
voice-unmute-question = Unmute?
# Follows a keyboard shortcut or controller buttons.
voice-to-unmute = to unmute
