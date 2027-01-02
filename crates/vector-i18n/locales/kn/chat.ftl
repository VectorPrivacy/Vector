### kn: machine-drafted, awaiting review by native speakers.

day-today = ಇಂದು
day-yesterday = ನಿನ್ನೆ
typing-dm = ಟೈಪ್ ಮಾಡುತ್ತಿದ್ದಾರೆ...
typing-group = { $count ->
    [1] { $first } ಟೈಪ್ ಮಾಡುತ್ತಿದ್ದಾರೆ...
    [2] { $first } ಮತ್ತು { $second } ಟೈಪ್ ಮಾಡುತ್ತಿದ್ದಾರೆ...
    [3] { $first }, { $second }, ಮತ್ತು { $third } ಟೈಪ್ ಮಾಡುತ್ತಿದ್ದಾರೆ...
   *[other] ಹಲವರು ಟೈಪ್ ಮಾಡುತ್ತಿದ್ದಾರೆ...
}
typing-strip = { $count ->
    [1] <b>{ $first }</b> ಟೈಪ್ ಮಾಡುತ್ತಿದ್ದಾರೆ
    [2] <b>{ $first }</b> ಮತ್ತು <b>{ $second }</b> ಟೈಪ್ ಮಾಡುತ್ತಿದ್ದಾರೆ
    [3] <b>{ $first }</b>, <b>{ $second }</b> ಮತ್ತು <b>{ $third }</b> ಟೈಪ್ ಮಾಡುತ್ತಿದ್ದಾರೆ
   *[other] { $count } ಜನರು ಟೈಪ್ ಮಾಡುತ್ತಿದ್ದಾರೆ
}
doing-recording = <b>{ $name }</b> ಧ್ವನಿ ಸಂದೇಶ ರೆಕಾರ್ಡ್ ಮಾಡುತ್ತಿದ್ದಾರೆ
doing-recording-short = <b>{ $name }</b> ರೆಕಾರ್ಡ್ ಮಾಡುತ್ತಿದ್ದಾರೆ
doing-sending-file = <b>{ $name }</b> ಫೈಲ್ ಕಳುಹಿಸುತ್ತಿದ್ದಾರೆ
doing-sending-image = <b>{ $name }</b> ಚಿತ್ರ ಕಳುಹಿಸುತ್ತಿದ್ದಾರೆ
doing-sending-video = <b>{ $name }</b> ವೀಡಿಯೊ ಕಳುಹಿಸುತ್ತಿದ್ದಾರೆ
doing-sending-audio = <b>{ $name }</b> ಆಡಿಯೊ ಫೈಲ್ ಕಳುಹಿಸುತ್ತಿದ್ದಾರೆ
doing-sending-voice = <b>{ $name }</b> ಧ್ವನಿ ಸಂದೇಶ ಕಳುಹಿಸುತ್ತಿದ್ದಾರೆ
doing-and-others = { $said }, { $count ->
    [one] ಇನ್ನೂ { $count } ಜನ ಟೈಪ್ ಮಾಡುತ್ತಿದ್ದಾರೆ
   *[other] ಇನ್ನೂ { $count } ಜನ ಟೈಪ್ ಮಾಡುತ್ತಿದ್ದಾರೆ
}
doing-as-yapping = <b>{ $name }</b> ಹರಟೆ ಹೊಡೀತಿದ್ದಾರೆ
doing-as-scribing = <b>{ $name }</b> ಗೀಚುತ್ತಿದ್ದಾರೆ
doing-as-pondering = <b>{ $name }</b> ಚಿಂತಿಸುತ್ತಿದ್ದಾರೆ
doing-as-waffling = <b>{ $name }</b> ಪುರಾಣ ಹೇಳ್ತಿದ್ದಾರೆ
doing-as-spilling-tea = <b>{ $name }</b> ಗಾಸಿಪ್ ಬಿಡ್ತಿದ್ದಾರೆ
doing-as-ranting = <b>{ $name }</b> ಗೊಣಗುತ್ತಿದ್ದಾರೆ
doing-as-cooking = <b>{ $name }</b> ಮಸಾಲೆ ಅರೀತಿದ್ದಾರೆ
doing-as-scheming = <b>{ $name }</b> ಸ್ಕೆಚ್ ಹಾಕ್ತಿದ್ದಾರೆ
doing-as-strongly-debating = <b>{ $name }</b> ಜೋರು ವಾದದಲ್ಲಿ
doing-as-daydreaming = <b>{ $name }</b> ಹಗಲುಗನಸಲ್ಲಿ
doing-as-overthinking = <b>{ $name }</b> ಅತಿಯಾಗಿ ಯೋಚಿಸ್ತಿದ್ದಾರೆ
doing-as-typing-with-paws = <b>{ $name }</b> ಪಂಜದಲ್ಲಿ ಟೈಪಿಂಗ್
doing-words-typing = ಟೈಪಿಂಗ್
doing-words-yapping = ಹರಟೆ
doing-words-scribing = ಗೀಚುವುದು
doing-words-pondering = ಚಿಂತನೆ
doing-words-waffling = ಪುರಾಣ
doing-words-spilling-tea = ಗಾಸಿಪ್
doing-words-ranting = ಗೊಣಗಾಟ
doing-words-cooking = ಮಸಾಲೆ ಅರೆಯುವುದು
doing-words-scheming = ಸ್ಕೆಚ್ ಹಾಕುವುದು
doing-words-strongly-debating = ಜೋರು ವಾದ
doing-words-daydreaming = ಹಗಲುಗನಸು
doing-words-overthinking = ಅತಿ ಯೋಚನೆ
doing-words-typing-with-paws = ಪಂಜದಲ್ಲಿ ಟೈಪಿಂಗ್
doing-own-hint = ಸೇಡಿನ ಸ್ಕೆಚ್
doing-preview-recording = ಧ್ವನಿ ಸಂದೇಶ ರೆಕಾರ್ಡ್ ಆಗುತ್ತಿದೆ...
doing-preview-file = ಫೈಲ್ ಕಳುಹಿಸಲಾಗುತ್ತಿದೆ...
doing-preview-image = ಚಿತ್ರ ಕಳುಹಿಸಲಾಗುತ್ತಿದೆ...
doing-preview-video = ವೀಡಿಯೊ ಕಳುಹಿಸಲಾಗುತ್ತಿದೆ...
doing-preview-audio = ಆಡಿಯೊ ಫೈಲ್ ಕಳುಹಿಸಲಾಗುತ್ತಿದೆ...
doing-preview-voice = ಧ್ವನಿ ಸಂದೇಶ ಕಳುಹಿಸಲಾಗುತ್ತಿದೆ...
hidden-blocked = ನಿರ್ಬಂಧಿತ ಸಂದೇಶ
hidden-unauthorized = ಅನಧಿಕೃತ ಕಳುಹಿಸುವವರು
hidden-no-send = ಅವರು ಕಳುಹಿಸಲಾಗದ ಸ್ಥಳದಲ್ಲಿ ಪೋಸ್ಟ್ ಮಾಡಲಾಗಿದೆ
hidden-timed-out = ಟೈಮ್‌ಔಟ್‌ನಲ್ಲಿದ್ದಾಗ ಕಳುಹಿಸಲಾಗಿದೆ
hidden-blocked-run = { $count ->
    [one] { $count } ನಿರ್ಬಂಧಿತ ಸಂದೇಶ
   *[other] { $count } ನಿರ್ಬಂಧಿತ ಸಂದೇಶಗಳು
}
hidden-hide = { $what } · ಮರೆಮಾಡಿ
system-left = <b>{ $name }</b> ನಿರ್ಗಮಿಸಿದ್ದಾರೆ
system-joined = <b>{ $name }</b> ಸೇರಿದ್ದಾರೆ
system-joined-via = <b>{ $name }</b> ಸೇರಿದ್ದಾರೆ (ಆಹ್ವಾನ: { $link })
system-removed = <b>{ $name }</b> ಅವರನ್ನು ತೆಗೆದುಹಾಕಲಾಗಿದೆ
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> ವಾಲ್‌ಪೇಪರ್ ಬದಲಾಯಿಸಿದ್ದಾರೆ
   *[other] <b>{ $name }</b> ವಾಲ್‌ಪೇಪರ್ ಅನ್ನು { $count } ಬಾರಿ ಬದಲಾಯಿಸಿದ್ದಾರೆ
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> ವಾಲ್‌ಪೇಪರ್ ತೆಗೆದುಹಾಕಿದ್ದಾರೆ
   *[other] <b>{ $name }</b> ವಾಲ್‌ಪೇಪರ್ ಅನ್ನು { $count } ಬಾರಿ ತೆಗೆದುಹಾಕಿದ್ದಾರೆ
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> ಪಿನ್‌ಗಳನ್ನು ಬದಲಾಯಿಸಿದ್ದಾರೆ
   *[other] <b>{ $name }</b> ಪಿನ್‌ಗಳನ್ನು { $count } ಬಾರಿ ಬದಲಾಯಿಸಿದ್ದಾರೆ
}
system-hide-title = { $count ->
    [one] ಈ { $count } ಸಿಸ್ಟಮ್ ಸಂದೇಶವನ್ನು ಮರೆಮಾಡಬೇಕೇ?
   *[other] ಈ { $count } ಸಿಸ್ಟಮ್ ಸಂದೇಶಗಳನ್ನು ಮರೆಮಾಡಬೇಕೇ?
}
system-hide-text = { $count ->
    [one] ಈ ಸಿಸ್ಟಮ್ ಸಂದೇಶವನ್ನು ಸಮುದಾಯದ ಎಲ್ಲರಿಗೂ ಶಾಶ್ವತವಾಗಿ ಮರೆಮಾಡಿ. ಇದನ್ನು ರದ್ದುಗೊಳಿಸಲಾಗದು.
   *[other] ಈ ಸಿಸ್ಟಮ್ ಸಂದೇಶಗಳನ್ನು ಸಮುದಾಯದ ಎಲ್ಲರಿಗೂ ಶಾಶ್ವತವಾಗಿ ಮರೆಮಾಡಿ. ಇದನ್ನು ರದ್ದುಗೊಳಿಸಲಾಗದು.
}
system-timer-set = <b>{ $name }</b> ಸ್ವಯಂ-ನಾಶ ಟೈಮರ್ ಹೊಂದಿಸಿದ್ದಾರೆ: { $duration }
system-timer-off = <b>{ $name }</b> ಸ್ವಯಂ-ನಾಶ ಟೈಮರ್ ಆಫ್ ಮಾಡಿದ್ದಾರೆ
system-via-tip = ಆಹ್ವಾನ ಲಿಂಕ್ ರಚಿಸಿದವರು: { $name }
compose-lock-blocked = ಸಂದೇಶ ಕಳುಹಿಸಲು ನಿರ್ಬಂಧ ತೆಗೆಯಿರಿ
compose-lock-dissolved = ಈ ಸಮುದಾಯವನ್ನು ವಿಸರ್ಜಿಸಲಾಗಿದೆ.
compose-lock-no-permission = ಈ ಚಾನೆಲ್‌ನಲ್ಲಿ ನೀವು ಸಂದೇಶ ಕಳುಹಿಸಲಾಗುವುದಿಲ್ಲ
compose-lock-key-pending = ಇಲ್ಲಿ ಪೋಸ್ಟ್ ಮಾಡಲು ನಿಮ್ಮ ಕೀ ಬರುತ್ತಿದೆ
compose-lock-timed-out = ನೀವು ಟೈಮ್‌ಔಟ್‌ನಲ್ಲಿದ್ದೀರಿ (ಮುಕ್ತಾಯ: { $until })
chat-end-blocked = ನಿರ್ಬಂಧಿಸಲಾಗಿದೆ: ಅವರಿಂದ ಹೊಸ ಸಂದೇಶಗಳು ನಿಮಗೆ ಬರುವುದಿಲ್ಲ
chat-end-dissolved = ಈ ಸಮುದಾಯವನ್ನು ಮಾಲೀಕರು ವಿಸರ್ಜಿಸಿದ್ದಾರೆ.
chat-end-dissolved-named = ಮಾಲೀಕರು ವಿಸರ್ಜಿಸಿದ ಸಮುದಾಯ: { $name }.
wallpaper-remove-title = ವಾಲ್‌ಪೇಪರ್ ತೆಗೆದುಹಾಕಬೇಕೇ?
wallpaper-remove-text = ಇದು ವಾಲ್‌ಪೇಪರ್ ತೆಗೆದುಹಾಕಿ ಡೀಫಾಲ್ಟ್ ಥೀಮ್‌ಗೆ ಮರಳಿಸುತ್ತದೆ. ಈ ಬದಲಾವಣೆ ನಿಮ್ಮ ಸಂಪರ್ಕ ಮತ್ತು ನಿಮ್ಮ ಇತರ ಸಾಧನಗಳಿಗೆ ಸಿಂಕ್ ಆಗುತ್ತದೆ.
wallpaper-uploading = ಅಪ್‌ಲೋಡ್ ಆಗುತ್ತಿದೆ…
wallpaper-uploading-percent = ಅಪ್‌ಲೋಡ್ ಆಗುತ್ತಿದೆ… { $percent }%
block-user-title = ಬಳಕೆದಾರರನ್ನು ನಿರ್ಬಂಧಿಸಿ
block-user-text = ನೀವು ಖಂಡಿತವಾಗಿಯೂ ಈ ಬಳಕೆದಾರರನ್ನು ನಿರ್ಬಂಧಿಸಲು ಬಯಸುವಿರಾ? ಅವರಿಂದ ಇನ್ನು ನೇರ ಸಂದೇಶಗಳು ನಿಮಗೆ ಬರುವುದಿಲ್ಲ.
chat-notify-failed = ಅಧಿಸೂಚನೆ ಸೆಟ್ಟಿಂಗ್‌ಗಳು
chat-mute-failed = ಮ್ಯೂಟ್
unread-jump-syncing = ಸಿಂಕ್ ಆಗುತ್ತಿದೆ…
unread-jump-syncing-percent = ಸಿಂಕ್ ಆಗುತ್ತಿದೆ… { $percent }%
unread-jump-unreachable = ಓದದ ಮೊದಲ ಸಂದೇಶವನ್ನು ತಲುಪಲಾಗಲಿಲ್ಲ.
emoji-unavailable-title = ಎಮೋಜಿ ಲಭ್ಯವಿಲ್ಲ
emoji-unavailable-text = ಈ ಎಮೋಜಿ ಲೋಡ್ ಮಾಡಲಾಗಲಿಲ್ಲ (ಹೋಸ್ಟ್ ಆಫ್‌ಲೈನ್ ಇರಬಹುದು, ಅಥವಾ ಫೈಲ್ ತೆಗೆದುಹಾಕಲಾಗಿದೆ).
emoji-unavailable-why = ಈ ಎಮೋಜಿ ಲೋಡ್ ಮಾಡಲಾಗಲಿಲ್ಲ ({ $why }).
block-user-done = ಬಳಕೆದಾರರನ್ನು ನಿರ್ಬಂಧಿಸಲಾಗಿದೆ
unblock-user-done = ಬಳಕೆದಾರರ ನಿರ್ಬಂಧ ತೆಗೆಯಲಾಗಿದೆ
unblock-user-title = ಬಳಕೆದಾರರ ನಿರ್ಬಂಧ ತೆಗೆಯಿರಿ
unblock-user-text = ನೀವು ಖಂಡಿತವಾಗಿಯೂ ಇವರ ನಿರ್ಬಂಧ ತೆಗೆಯಲು ಬಯಸುವಿರಾ: { $name }?
request-accept-failed = ಸ್ವೀಕರಿಸಲು ವಿಫಲವಾಗಿದೆ
wallpaper-remove-failed = ವಾಲ್‌ಪೇಪರ್ ತೆಗೆದುಹಾಕಲಾಗಿಲ್ಲ
self-destruct-share-failed = ಸ್ವಯಂ-ನಾಶ ಟೈಮರ್ ಬದಲಾಗಲಿಲ್ಲ
self-destruct-unshared = { $name } ಅವರ ಇತ್ತೀಚಿನ ಸಂದೇಶಕ್ಕೆ ಅಳಿಸುವ ಸಮಯ ನಿಗದಿಯಾಗಿಲ್ಲ. ಅವರ ಆ್ಯಪ್ ಇನ್ನೂ ಟೈಮರ್ ಹಂಚಿಕೊಳ್ಳದಿರಬಹುದು.
wallpaper-processing = ಚಿತ್ರವನ್ನು ಸಂಸ್ಕರಿಸಲಾಗುತ್ತಿದೆ...
wallpaper-bad-image = ಆ ಚಿತ್ರವನ್ನು ಬಳಸಲಾಗಲಿಲ್ಲ
wallpaper-edit-mode = ಸಂಪಾದನೆ ಮೋಡ್ ಸಕ್ರಿಯವಾಗಿದೆ.
wallpaper-static-title = ಸ್ಥಿರ ವಾಲ್‌ಪೇಪರ್‌ಗಳು ಮಾತ್ರ
wallpaper-static-text = Vector ವಾಲ್‌ಪೇಪರ್‌ಗಳು ಅನಿಮೇಟ್ ಆಗುವುದಿಲ್ಲ. ಬದಲಿಗೆ ನಿಮ್ಮ ಚಿತ್ರದ ಮೊದಲ ಫ್ರೇಮ್ ಅನ್ನು ಬಳಸಿದ್ದೇವೆ.
wallpaper-hidden-title = ಹಿನ್ನೆಲೆ ವಾಲ್‌ಪೇಪರ್
wallpaper-hidden-text = ನಿಮ್ಮ ವಾಲ್‌ಪೇಪರ್ ಹೊಂದಿಸಲಾಗಿದೆ. ಅದನ್ನು ನೋಡಲು ದಯವಿಟ್ಟು <b>ಸೆಟ್ಟಿಂಗ್‌ಗಳು → ಪ್ರದರ್ಶನ → ಹಿನ್ನೆಲೆ ವಾಲ್‌ಪೇಪರ್</b> ಸಕ್ರಿಯಗೊಳಿಸಿ.
wallpaper-not-sent = ವಾಲ್‌ಪೇಪರ್ ಕಳುಹಿಸಲಾಗಿಲ್ಲ
chat-notes = ಟಿಪ್ಪಣಿಗಳು
chat-notes-subtitle = ನನಗಾಗಿ ಎನ್‌ಕ್ರಿಪ್ಟ್ ಮಾಡಿದ ಟಿಪ್ಪಣಿಗಳು
chat-call = ಕರೆ
chat-options = ಚಾಟ್ ಆಯ್ಕೆಗಳು
chat-menu-self-destruct = ಸ್ವಯಂ-ನಾಶ ಟೈಮರ್
chat-menu-auto-translate = ಸ್ವಯಂ ಅನುವಾದ
chat-menu-edit-channel = ಚಾನೆಲ್ ಸಂಪಾದಿಸಿ
chat-menu-wallpaper-change = ವಾಲ್‌ಪೇಪರ್ ಬದಲಿಸಿ
chat-menu-wallpaper-remove = ವಾಲ್‌ಪೇಪರ್ ತೆಗೆದುಹಾಕಿ
self-destruct-permanent = ಶಾಶ್ವತ
self-destruct-channel = ಚಾನೆಲ್ ಟೈಮರ್ ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } ವರ್ಷ
   *[other] { $count } ವರ್ಷಗಳು
}
self-destruct-weeks = { $count ->
    [one] { $count } ವಾರ
   *[other] { $count } ವಾರಗಳು
}
self-destruct-days = { $count ->
    [one] { $count } ದಿನ
   *[other] { $count } ದಿನಗಳು
}
self-destruct-hours = { $count ->
    [one] { $count } ಗಂಟೆ
   *[other] { $count } ಗಂಟೆಗಳು
}
self-destruct-minutes = { $count ->
    [one] { $count } ನಿಮಿಷ
   *[other] { $count } ನಿಮಿಷಗಳು
}
self-destruct-seconds = { $count ->
    [one] { $count } ಸೆಕೆಂಡ್
   *[other] { $count } ಸೆಕೆಂಡ್‌ಗಳು
}
chat-timeline = ಸಂದೇಶಗಳು
day-divider = <b>{ $day }</b>, { $time }
history-loading = ಹಳೆಯ ಸಂದೇಶಗಳನ್ನು ಲೋಡ್ ಮಾಡಲಾಗುತ್ತಿದೆ…
history-failed = ಹಳೆಯ ಸಂದೇಶಗಳನ್ನು ಲೋಡ್ ಮಾಡಲಾಗಲಿಲ್ಲ
history-retry = ಮತ್ತೆ ಪ್ರಯತ್ನಿಸಿ
chat-unread-divider = ಹೊಸದು
chat-start-channel-title = #{ $name } ಚಾನೆಲ್‌ಗೆ ಸ್ವಾಗತ
chat-start-channel = ಇದು ಚಾನೆಲ್‌ನ ಆರಂಭ.
chat-start-channel-alone = ಇದು ಚಾನೆಲ್‌ನ ತೀರಾ ಆರಂಭ, ನಮಸ್ಕಾರ ಹೇಳಿ! 👋
chat-start-limited = ಇದು ನಿಮ್ಮ ಇತಿಹಾಸದ ಆರಂಭ.
chat-start-notes = ಇದು ನಿಮ್ಮ ಟಿಪ್ಪಣಿಗಳ ಆರಂಭ.
chat-start-dm = ಇದು ನಿಮ್ಮ ಸಂಭಾಷಣೆಯ ಆರಂಭ.
unread-jump-lots = ಓದದ ಇತಿಹಾಸ ಬಹಳಷ್ಟಿದೆ: ಲೋಡ್ ಮಾಡುತ್ತಲೇ ಇರಬೇಕೇ?
unread-jump-count = { NUMBER($count) }+ ಹೊಸ ಸಂದೇಶಗಳು
request-title = ಸಂದೇಶ ವಿನಂತಿ
request-load-pictures = ಮೀಡಿಯಾ ಮತ್ತು ಪ್ರೊಫೈಲ್ ಲೋಡ್ ಮಾಡಲು ಸ್ವೀಕರಿಸಿ
request-load = ಮೀಡಿಯಾ ಲೋಡ್ ಮಾಡಲು ಸ್ವೀಕರಿಸಿ
request-block = ನಿರ್ಬಂಧಿಸಿ
request-accept = ಸ್ವೀಕರಿಸಿ
emoji-why-cancelled = ರದ್ದುಮಾಡಲಾಗಿದೆ
emoji-why-not-found = ಸಿಗಲಿಲ್ಲ
emoji-why-invalid = ಅಮಾನ್ಯ ಚಿತ್ರ
emoji-why-too-large = ಚಿತ್ರ ತುಂಬಾ ದೊಡ್ಡದಾಗಿದೆ
emoji-why-no-cache = ಕ್ಯಾಶ್ ಡೈರೆಕ್ಟರಿ ಇಲ್ಲ
emoji-why-bad-url = ಅಮಾನ್ಯ ಎಮೋಜಿ URL
emoji-why-integrity = ಚಿತ್ರವು ಸಮಗ್ರತೆ ಪರಿಶೀಲನೆಯಲ್ಲಿ ವಿಫಲವಾಯಿತು
wallpaper-blur = ಮಸುಕು
wallpaper-brightness = ಹೊಳಪು
react-by-1 = ಪ್ರತಿಕ್ರಿಯಿಸಿದವರು: { $a }
react-by-2 = ಪ್ರತಿಕ್ರಿಯಿಸಿದವರು: { $a } ಮತ್ತು { $b }
react-by-3 = ಪ್ರತಿಕ್ರಿಯಿಸಿದವರು: { $a }, { $b }, ಮತ್ತು { $c }
react-by-more = { $count ->
    [one] ಪ್ರತಿಕ್ರಿಯಿಸಿದವರು: { $a }, { $b }, { $c }, ಮತ್ತು ಇನ್ನೂ { $count } ಜನ
   *[other] ಪ್ರತಿಕ್ರಿಯಿಸಿದವರು: { $a }, { $b }, { $c }, ಮತ್ತು ಇನ್ನೂ { $count } ಜನ
}
react-details = ವಿವರಗಳಿಗಾಗಿ ರೈಟ್-ಕ್ಲಿಕ್ ಮಾಡಿ
jump-present = ಇತ್ತೀಚಿನದಕ್ಕೆ ಹೋಗಿ
jump-new = { $count ->
    [one] { $count } ಹೊಸ ಸಂದೇಶ
   *[other] { $count } ಹೊಸ ಸಂದೇಶಗಳು
}
jump-new-many = 99+ ಹೊಸ ಸಂದೇಶಗಳು
share-choose-chat = ಫಾರ್ವರ್ಡ್ ಮಾಡಲು ಚಾಟ್ ಆಯ್ಕೆಮಾಡಿ
