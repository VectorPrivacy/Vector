### A message's right-click menu, and what its rows ask before they act.

## Menu rows

msg-retry = Retry send
msg-delete = Delete
# Delete, for a message whose signing key isn't on this device: it can't be fully removed.
msg-delete-limited = Delete (limited)
# A community moderator's delete: the message is hidden for everyone.
msg-hide = Hide
msg-cancel-upload = Cancel upload
msg-react = React
msg-reply = Reply
msg-pin = Pin
msg-unpin = Unpin
msg-edit = Edit
# A message's text: msg-copy-text when the message also has files, else msg-copy.
msg-copy = Copy
msg-copy-text = Copy Text
# An attachment's own copy and save (a file only in the app's encrypted store), named by its
# type in capitals: "Copy PNG", "Save PDF".
# The -file forms are for a type with no short name.
msg-copy-kind = Copy { $kind }
msg-copy-file = Copy File
# $kind: the file's type in capitals, as for msg-copy-kind.
msg-save-kind = Save { $kind }
msg-save-file = Save File
# Dimmed beside a second copy row that keeps the message's formatting marks.
msg-copy-markdown = (markdown)
msg-reveal = Reveal in folder
# A phone's file items: hand the file to another app through the share sheet.
msg-share = Share
msg-mark-unread = Mark as Unread
msg-copy-link = Copy Link

## Toasts

msg-link-copied = Copied Message Link
msg-file-copied = Copied file to clipboard
msg-file-copied-private = Copied file: paste it anywhere in Vector

## Confirmations. <br> is a line break and <b> is bold.

msg-delete-title = Delete this message?
msg-delete-text = Are you sure you want to delete this message?
msg-delete-limited-title = Limited Delete
# The message has a file attached.
msg-delete-limited-file = This message can't be fully removed from relays because the signing key isn't on this device (sent from another device, or predates deletion support).<br><br>We can still:<br><b>Delete the attached file</b> from the storage server.<br><b>Notify other Vector users</b> to drop the message.<br><br>Continue?
msg-delete-limited-text = This message can't be fully removed from relays because the signing key isn't on this device (sent from another device, or predates deletion support).<br><br>We can still <b>notify other Vector users</b> to drop the message from their copy.<br><br>Continue?
msg-hide-title = Hide this message?
msg-hide-text = Permanently hide this message for everyone in the community. This can't be undone.
msg-hide-failed = Hide Failed
msg-react-failed = Reaction Failed
msg-delete-failed = Delete Failed
msg-edit-failed = Edit Failed
msg-retry-impossible = Cannot retry
msg-retry-file-missing = This file is no longer on this device. Attach it again to send it.
msg-react-denied = You can't react in this channel
# $error is why, as the relay or app gave it.
msg-react-not-sent = Reaction not sent: { $error }
# $error is why, as the relay or app gave it.
msg-not-sent = Not sent: { $error }
msg-accept-to-download = Accept the request to download files
msg-save-failed = Save Failed
# $folder: where a phone put the saved file, as its file manager names it (Download/Vector)
msg-saved-to = Saved to { $folder }
msg-file-gone = This file isn't on this device any more
# Android only lets an app install packages once the user trusts it as a source in Settings.
msg-apk-allow-source = Android needs your permission first: switch on "Allow from this source", then tap the file again
# Jumping to a message, by link or from Pins, that can't be reached.
msg-jump-unshown = That message can't be shown
msg-jump-not-local = That message isn't in your local history

## The toolbar over a hovered message: each is its button's tooltip, alongside msg-retry,
## msg-cancel-upload, msg-reply and msg-edit above

# $why is why the send failed.
msg-bar-retry-why = Retry send. { $why }
msg-bar-delete-failed = Delete failed message
msg-bar-react = Add reaction
msg-bar-delete = Delete message
# The signing key isn't on this device, so only part of it can be deleted.
msg-bar-delete-limited = Delete message (limited)
msg-bar-hide = Hide message

## The timer on a message that will disappear

# $left is a countdown, like "2h 5m".
msg-dissolves-in = Message dissolves in { $left }
msg-dissolving = Dissolving...

## A community invite link, shown as a card

# Shown in capitals.
invite-card-title = Community Invite
invite-card-unavailable = Invite Unavailable
invite-card-unavailable-text = This invite could not be loaded — it may be revoked or expired.
# Opens a community you're already in.
invite-card-open = Open
invite-card-join = Join

## A reply's one-line preview of a message that is only a rule or a code block

preview-divider = Divider
preview-codeblock = Codeblock
# $name is the code's language, like "Rust".
preview-codeblock-named = { $name } Codeblock
msg-react-not-yours = Cannot revoke a reaction that isn't yours

## A message's edit history

edit-history-title = Edit history
edit-history-original = Original
edit-history-edited = Edited

## Copying a file to the clipboard

clip-file-gone = This file isn't on this device any more
clip-private-marker = A file copied in Vector (Private Clipboard is on)
# $error is why.
clip-prepare-failed = Couldn't prepare the file: { $error }
clip-no-cache = No cache folder
clip-rejected = Pasteboard rejected the file references
# $error is why.
clip-open-failed = Failed to open clipboard: { $error }
# $error is why.
clip-write-failed = Clipboard write failed: { $error }
clip-unsupported = Copying files to the clipboard isn't supported on this platform yet

## Tooltips on a message's small markers

msg-edited-tip = Click to view edit history
msg-emoji-missing-tip = Emoji unavailable (tap for details)
