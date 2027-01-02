### Uploading files: progress, and why an upload was refused.

upload-cancelled = Upload Cancelled
# Opens the network routing settings from an upload error.
upload-open-routing = Open Routing
upload-compression-failed = Compression Failed
upload-no-server-title = No media server will take this file
# <b> is bold, <br> a line break. $size is the file's size, like "2.1 GB"; $reasons is each
# server's reason, already set out one per line.
upload-no-server-text = This file is <b>{ $size }</b>.{ $reasons }<br><br>Shrink the file, or add a server in Settings → Network.

## Why an upload was refused: popup titles

upload-no-server-accepted = No media server accepted the file
upload-servers-hint = Your media servers are in Settings → Network.
upload-net-i2p-only = I2P-Only is on
upload-net-other = Needs another network
upload-net-changed = The network changed
upload-net-missing = Network not in this build
upload-net-connecting = Not connected yet
upload-allowance = Upload allowance used up
upload-storage-full = Storage full
upload-too-large = File too large
upload-bad-type = File type not supported
upload-unknown-account = Media server doesn’t recognise your account
upload-clock = Check this device’s clock
upload-slow-down = Slow down a moment
upload-rejected = Media server rejected your account
upload-unreachable = Media server unreachable
upload-no-server = No media server configured
upload-failed = File send failed
upload-failed-text = Vector could not send this file. Check your connection and try again, or pick a different file.

## What a file transfer is doing, over its progress ring

file-stage-encrypting = Encrypting
file-stage-starting = Starting upload
file-stage-decrypting = Decrypting
file-stage-verifying = Verifying
file-stage-saving = Saving
# The file is on the server and the message is going out.
file-stage-sending = Sending
# $stage is one of the words above; $percent is from 0 to 99.
file-stage-stage-percent = { $stage } { $percent }%
# Under a slow upload's ring: how long it should still take. $seconds is from 10 to 55.
file-upload-left-seconds = About { $seconds } s left
# $minutes is from 1 to 59.
file-upload-left-minutes = About { $minutes } min left
# $hours is 1 or more, $minutes is from 0 to 59.
file-upload-left-hours = About { $hours } h { $minutes } min left
file-upload-left-moments = A few seconds left
# A slow upload that has stopped moving for the moment.
file-upload-stalled = Waiting for the connection
# How much of an upload has gone. $done and $total are sizes, like "1.2 GB".
file-upload-amount = { $done } of { $total }
