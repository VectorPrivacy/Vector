### pa: machine-drafted, awaiting review by native speakers.

day-today = ਅੱਜ

day-yesterday = ਕੱਲ੍ਹ

typing-dm = ਟਾਈਪ ਕਰ ਰਹੇ ਹਨ...

typing-group = { $count ->
    [1] { $first } ਟਾਈਪ ਕਰ ਰਹੇ ਹਨ...
    [2] { $first } ਅਤੇ { $second } ਟਾਈਪ ਕਰ ਰਹੇ ਹਨ...
    [3] { $first }, { $second } ਅਤੇ { $third } ਟਾਈਪ ਕਰ ਰਹੇ ਹਨ...
   *[other] ਕਈ ਜਣੇ ਟਾਈਪ ਕਰ ਰਹੇ ਹਨ...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> ਟਾਈਪ ਕਰ ਰਹੇ ਹਨ
    [2] <b>{ $first }</b> ਅਤੇ <b>{ $second }</b> ਟਾਈਪ ਕਰ ਰਹੇ ਹਨ
    [3] <b>{ $first }</b>, <b>{ $second }</b> ਅਤੇ <b>{ $third }</b> ਟਾਈਪ ਕਰ ਰਹੇ ਹਨ
   *[other] { $count } ਜਣੇ ਟਾਈਪ ਕਰ ਰਹੇ ਹਨ
}
doing-recording = <b>{ $name }</b> ਵੌਇਸ ਮੈਸੇਜ ਰਿਕਾਰਡ ਕਰ ਰਹੇ ਹਨ
doing-recording-short = <b>{ $name }</b> ਰਿਕਾਰਡ ਕਰ ਰਹੇ ਹਨ
doing-sending-file = <b>{ $name }</b> ਫ਼ਾਈਲ ਭੇਜ ਰਹੇ ਹਨ
doing-sending-image = <b>{ $name }</b> ਤਸਵੀਰ ਭੇਜ ਰਹੇ ਹਨ
doing-sending-video = <b>{ $name }</b> ਵੀਡੀਓ ਭੇਜ ਰਹੇ ਹਨ
doing-sending-audio = <b>{ $name }</b> ਆਡੀਓ ਫ਼ਾਈਲ ਭੇਜ ਰਹੇ ਹਨ
doing-sending-voice = <b>{ $name }</b> ਵੌਇਸ ਮੈਸੇਜ ਭੇਜ ਰਹੇ ਹਨ
doing-and-others = { $said }, { $count ->
    [one] { $count } ਹੋਰ ਜਣਾ ਟਾਈਪ ਕਰ ਰਿਹਾ ਹੈ
   *[other] { $count } ਹੋਰ ਜਣੇ ਟਾਈਪ ਕਰ ਰਹੇ ਹਨ
}
doing-as-yapping = <b>{ $name }</b> ਗੱਪਾਂ ਮਾਰ ਰਹੇ ਹਨ
doing-as-scribing = <b>{ $name }</b> ਕਲਮ ਘਸਾ ਰਹੇ ਹਨ
doing-as-pondering = <b>{ $name }</b> ਸੋਚੀਂ ਡੁੱਬੇ ਹਨ
doing-as-waffling = <b>{ $name }</b> ਗੱਲਾਂ ਘੁਮਾ ਰਹੇ ਹਨ
doing-as-spilling-tea = <b>{ $name }</b> ਚੁਗਲੀਆਂ ਲਾ ਰਹੇ ਹਨ
doing-as-ranting = <b>{ $name }</b> ਭੜਾਸ ਕੱਢ ਰਹੇ ਹਨ
doing-as-cooking = <b>{ $name }</b> ਕੁਝ ਪਕਾ ਰਹੇ ਹਨ
doing-as-scheming = <b>{ $name }</b> ਜੁਗਤ ਘੜ ਰਹੇ ਹਨ
doing-as-strongly-debating = <b>{ $name }</b> ਬਹਿਸ 'ਚ ਡਟੇ ਹਨ
doing-as-daydreaming = <b>{ $name }</b> ਖ਼ਿਆਲੀਂ ਗੁਆਚੇ ਹਨ
doing-as-overthinking = <b>{ $name }</b> ਜ਼ਿਆਦਾ ਸੋਚ ਰਹੇ ਹਨ
doing-as-typing-with-paws = <b>{ $name }</b> ਪੰਜੇ ਚਲਾ ਰਹੇ ਹਨ
doing-words-typing = ਟਾਈਪਿੰਗ
doing-words-yapping = ਗੱਪਾਂ
doing-words-scribing = ਕਲਮ ਘਸਾਈ
doing-words-pondering = ਡੂੰਘੀ ਸੋਚ
doing-words-waffling = ਗੱਲਾਂ ਦਾ ਕੜਾਹ
doing-words-spilling-tea = ਚੁਗਲੀਆਂ
doing-words-ranting = ਭੜਾਸ
doing-words-cooking = ਕੁਝ ਪੱਕ ਰਿਹਾ ਹੈ
doing-words-scheming = ਜੁਗਤਬਾਜ਼ੀ
doing-words-strongly-debating = ਤਿੱਖੀ ਬਹਿਸ
doing-words-daydreaming = ਖ਼ਿਆਲੀ ਪੁਲਾਅ
doing-words-overthinking = ਜ਼ਿਆਦਾ ਸੋਚ
doing-words-typing-with-paws = ਪੰਜਿਆਂ ਨਾਲ ਟਾਈਪਿੰਗ
doing-own-hint = ਬਦਲੇ ਦੀ ਸਕੀਮ
doing-preview-recording = ਵੌਇਸ ਮੈਸੇਜ ਰਿਕਾਰਡ ਹੋ ਰਿਹਾ ਹੈ...
doing-preview-file = ਫ਼ਾਈਲ ਭੇਜੀ ਜਾ ਰਹੀ ਹੈ...
doing-preview-image = ਤਸਵੀਰ ਭੇਜੀ ਜਾ ਰਹੀ ਹੈ...
doing-preview-video = ਵੀਡੀਓ ਭੇਜੀ ਜਾ ਰਹੀ ਹੈ...
doing-preview-audio = ਆਡੀਓ ਫ਼ਾਈਲ ਭੇਜੀ ਜਾ ਰਹੀ ਹੈ...
doing-preview-voice = ਵੌਇਸ ਮੈਸੇਜ ਭੇਜਿਆ ਜਾ ਰਿਹਾ ਹੈ...

hidden-blocked = ਬਲੌਕ ਕੀਤੇ ਯੂਜ਼ਰ ਦਾ ਮੈਸੇਜ

hidden-unauthorized = ਪੋਸਟ ਕਰਨ ਦੀ ਇਜਾਜ਼ਤ ਨਹੀਂ ਸੀ

hidden-no-send = ਉਸ ਥਾਂ ਪੋਸਟ ਕੀਤਾ ਜਿੱਥੇ ਭੇਜਣ ਦੀ ਇਜਾਜ਼ਤ ਨਹੀਂ

hidden-timed-out = ਟਾਈਮਆਊਟ ਦੌਰਾਨ ਭੇਜਿਆ

hidden-blocked-run = { $count ->
    [one] ਬਲੌਕ ਕੀਤਾ { $count } ਮੈਸੇਜ
   *[other] ਬਲੌਕ ਕੀਤੇ { $count } ਮੈਸੇਜ
}

hidden-hide = { $what } · ਲੁਕਾਓ

system-left = <b>{ $name }</b> ਚਲੇ ਗਏ

system-joined = <b>{ $name }</b> ਸ਼ਾਮਲ ਹੋਏ

system-joined-via = <b>{ $name }</b> ਸ਼ਾਮਲ ਹੋਏ, { $link } ਰਾਹੀਂ

system-removed = <b>{ $name }</b> ਨੂੰ ਹਟਾਇਆ ਗਿਆ

system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> ਨੇ ਵਾਲਪੇਪਰ ਬਦਲਿਆ
   *[other] <b>{ $name }</b> ਨੇ ਵਾਲਪੇਪਰ { $count } ਵਾਰ ਬਦਲਿਆ
}

system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> ਨੇ ਵਾਲਪੇਪਰ ਹਟਾਇਆ
   *[other] <b>{ $name }</b> ਨੇ ਵਾਲਪੇਪਰ { $count } ਵਾਰ ਹਟਾਇਆ
}

system-pins-modified = { $count ->
    [one] <b>{ $name }</b> ਨੇ ਪਿੰਨ ਬਦਲੇ
   *[other] <b>{ $name }</b> ਨੇ ਪਿੰਨ { $count } ਵਾਰ ਬਦਲੇ
}
system-hide-title = { $count ->
    [one] ਇਹ ਸਿਸਟਮ ਮੈਸੇਜ ਲੁਕਾਉਣਾ ਹੈ?
   *[other] ਇਹ { $count } ਸਿਸਟਮ ਮੈਸੇਜ ਲੁਕਾਉਣੇ ਹਨ?
}
system-hide-text = { $count ->
    [one] ਇਹ ਸਿਸਟਮ ਮੈਸੇਜ ਕਮਿਊਨਿਟੀ ਵਿੱਚ ਸਾਰਿਆਂ ਲਈ ਹਮੇਸ਼ਾ ਵਾਸਤੇ ਲੁਕ ਜਾਵੇਗਾ। ਇਸਨੂੰ ਵਾਪਸ ਨਹੀਂ ਲਿਆਂਦਾ ਜਾ ਸਕਦਾ।
   *[other] ਇਹ ਸਿਸਟਮ ਮੈਸੇਜ ਕਮਿਊਨਿਟੀ ਵਿੱਚ ਸਾਰਿਆਂ ਲਈ ਹਮੇਸ਼ਾ ਵਾਸਤੇ ਲੁਕ ਜਾਣਗੇ। ਇਨ੍ਹਾਂ ਨੂੰ ਵਾਪਸ ਨਹੀਂ ਲਿਆਂਦਾ ਜਾ ਸਕਦਾ।
}

system-timer-set = <b>{ $name }</b> ਨੇ ਆਪਣੇ-ਆਪ ਮਿਟਣ ਦਾ ਟਾਈਮਰ { $duration } ਕੀਤਾ

system-timer-off = <b>{ $name }</b> ਨੇ ਆਪਣੇ-ਆਪ ਮਿਟਣ ਦਾ ਟਾਈਮਰ ਬੰਦ ਕੀਤਾ

system-via-tip = { $name } ਦਾ ਸੱਦਾ ਲਿੰਕ

compose-lock-blocked = ਮੈਸੇਜ ਭੇਜਣ ਲਈ ਅਣਬਲੌਕ ਕਰੋ

compose-lock-dissolved = ਇਹ ਕਮਿਊਨਿਟੀ ਬੰਦ ਕਰ ਦਿੱਤੀ ਗਈ ਹੈ।

compose-lock-no-permission = ਤੁਸੀਂ ਇਸ ਚੈਨਲ ਵਿੱਚ ਮੈਸੇਜ ਨਹੀਂ ਭੇਜ ਸਕਦੇ

compose-lock-key-pending = ਇੱਥੇ ਪੋਸਟ ਕਰਨ ਲਈ ਤੁਹਾਡੀ ਐਨਕ੍ਰਿਪਸ਼ਨ ਕੀ ਆ ਰਹੀ ਹੈ

compose-lock-timed-out = ਤੁਸੀਂ { $until } ਤੱਕ ਟਾਈਮਆਊਟ 'ਤੇ ਹੋ

chat-end-blocked = ਬਲੌਕ ਕੀਤਾ ਹੈ: ਤੁਹਾਨੂੰ ਇਨ੍ਹਾਂ ਦੇ ਨਵੇਂ ਮੈਸੇਜ ਨਹੀਂ ਮਿਲਣਗੇ

chat-end-dissolved = ਮਾਲਕ ਨੇ ਇਹ ਕਮਿਊਨਿਟੀ ਬੰਦ ਕਰ ਦਿੱਤੀ ਹੈ।

chat-end-dissolved-named = ਮਾਲਕ ਨੇ { $name } ਕਮਿਊਨਿਟੀ ਬੰਦ ਕਰ ਦਿੱਤੀ ਹੈ।

wallpaper-remove-title = ਵਾਲਪੇਪਰ ਹਟਾਉਣਾ ਹੈ?

wallpaper-remove-text = ਵਾਲਪੇਪਰ ਹਟ ਜਾਵੇਗਾ ਅਤੇ ਡਿਫ਼ਾਲਟ ਥੀਮ ਵਾਪਸ ਆ ਜਾਵੇਗੀ। ਇਹ ਬਦਲਾਅ ਤੁਹਾਡੇ ਸੰਪਰਕ ਅਤੇ ਤੁਹਾਡੇ ਬਾਕੀ ਡਿਵਾਈਸਾਂ 'ਤੇ ਵੀ ਹੋਵੇਗਾ।

wallpaper-uploading = ਅੱਪਲੋਡ ਹੋ ਰਿਹਾ ਹੈ…

wallpaper-uploading-percent = ਅੱਪਲੋਡ ਹੋ ਰਿਹਾ ਹੈ… { $percent }%

block-user-title = ਯੂਜ਼ਰ ਬਲੌਕ ਕਰੋ

block-user-text = ਕੀ ਤੁਸੀਂ ਸੱਚਮੁੱਚ ਇਸ ਯੂਜ਼ਰ ਨੂੰ ਬਲੌਕ ਕਰਨਾ ਚਾਹੁੰਦੇ ਹੋ? ਤੁਹਾਨੂੰ ਇਨ੍ਹਾਂ ਦੇ DM ਮਿਲਣੇ ਬੰਦ ਹੋ ਜਾਣਗੇ।

chat-notify-failed = ਸੂਚਨਾ ਸੈਟਿੰਗਾਂ

chat-mute-failed = ਮਿਊਟ

unread-jump-syncing = ਸਿੰਕ ਹੋ ਰਿਹਾ ਹੈ…

unread-jump-syncing-percent = ਸਿੰਕ ਹੋ ਰਿਹਾ ਹੈ… { $percent }%

unread-jump-unreachable = ਪਹਿਲਾ ਨਾ-ਪੜ੍ਹਿਆ ਮੈਸੇਜ ਨਹੀਂ ਮਿਲ ਸਕਿਆ।

emoji-unavailable-title = ਇਮੋਜੀ ਉਪਲਬਧ ਨਹੀਂ

emoji-unavailable-text = ਇਹ ਇਮੋਜੀ ਲੋਡ ਨਹੀਂ ਹੋ ਸਕਿਆ (ਹੋ ਸਕਦਾ ਹੈ ਸਰਵਰ ਆਫ਼ਲਾਈਨ ਹੋਵੇ ਜਾਂ ਫ਼ਾਈਲ ਹਟਾ ਦਿੱਤੀ ਗਈ ਹੋਵੇ)।

emoji-unavailable-why = ਇਹ ਇਮੋਜੀ ਲੋਡ ਨਹੀਂ ਹੋ ਸਕਿਆ ({ $why })।

block-user-done = ਯੂਜ਼ਰ ਬਲੌਕ ਹੋ ਗਿਆ

unblock-user-done = ਯੂਜ਼ਰ ਅਣਬਲੌਕ ਹੋ ਗਿਆ

unblock-user-title = ਯੂਜ਼ਰ ਅਣਬਲੌਕ ਕਰੋ

unblock-user-text = ਕੀ ਤੁਸੀਂ ਸੱਚਮੁੱਚ { $name } ਨੂੰ ਅਣਬਲੌਕ ਕਰਨਾ ਚਾਹੁੰਦੇ ਹੋ?

request-accept-failed = ਸਵੀਕਾਰ ਨਹੀਂ ਹੋ ਸਕਿਆ

wallpaper-remove-failed = ਵਾਲਪੇਪਰ ਨਹੀਂ ਹਟਿਆ
self-destruct-share-failed = ਆਪਣੇ-ਆਪ ਮਿਟਣ ਦਾ ਟਾਈਮਰ ਨਹੀਂ ਬਦਲਿਆ
self-destruct-unshared = { $name } ਦਾ ਸਭ ਤੋਂ ਨਵਾਂ ਮੈਸੇਜ ਆਪਣੇ-ਆਪ ਨਹੀਂ ਮਿਟੇਗਾ। ਸ਼ਾਇਦ ਉਨ੍ਹਾਂ ਦੀ ਐਪ ਵਿੱਚ ਹਾਲੇ ਇਹ ਟਾਈਮਰ ਨਹੀਂ ਹੈ।

wallpaper-processing = ਤਸਵੀਰ ਪ੍ਰੋਸੈਸ ਹੋ ਰਹੀ ਹੈ...

wallpaper-bad-image = ਉਹ ਤਸਵੀਰ ਵਰਤੀ ਨਹੀਂ ਜਾ ਸਕੀ

wallpaper-edit-mode = ਐਡਿਟ ਮੋਡ ਚਾਲੂ ਹੈ।

wallpaper-static-title = ਚੱਲਣ ਵਾਲੇ ਵਾਲਪੇਪਰ ਨਹੀਂ ਲੱਗਦੇ

wallpaper-static-text = Vector ਵਿੱਚ ਵਾਲਪੇਪਰ ਹਿਲਦੇ ਨਹੀਂ। ਇਸ ਲਈ ਅਸੀਂ ਤੁਹਾਡੀ ਤਸਵੀਰ ਦਾ ਪਹਿਲਾ ਫ਼੍ਰੇਮ ਲਗਾ ਦਿੱਤਾ ਹੈ।

wallpaper-hidden-title = ਬੈਕਗ੍ਰਾਊਂਡ ਵਾਲਪੇਪਰ

wallpaper-hidden-text = ਤੁਹਾਡਾ ਵਾਲਪੇਪਰ ਲੱਗ ਗਿਆ ਹੈ। ਇਸਨੂੰ ਦੇਖਣ ਲਈ <b>ਸੈਟਿੰਗਾਂ → ਡਿਸਪਲੇ → ਬੈਕਗ੍ਰਾਊਂਡ ਵਾਲਪੇਪਰ</b> ਚਾਲੂ ਕਰੋ।

wallpaper-not-sent = ਵਾਲਪੇਪਰ ਨਹੀਂ ਭੇਜਿਆ ਗਿਆ

chat-notes = ਨੋਟਸ

chat-notes-subtitle = ਆਪਣੇ ਲਈ ਐਨਕ੍ਰਿਪਟਡ ਨੋਟਸ

chat-call = ਕਾਲ

chat-options = ਚੈਟ ਵਿਕਲਪ

chat-menu-self-destruct = ਆਪਣੇ-ਆਪ ਮਿਟਣ ਦਾ ਟਾਈਮਰ

chat-menu-auto-translate = ਆਪਣੇ-ਆਪ ਅਨੁਵਾਦ

chat-menu-edit-channel = ਚੈਨਲ ਸੋਧੋ

chat-menu-wallpaper-change = ਵਾਲਪੇਪਰ ਬਦਲੋ

chat-menu-wallpaper-remove = ਵਾਲਪੇਪਰ ਹਟਾਓ

self-destruct-permanent = ਹਮੇਸ਼ਾ ਲਈ

self-destruct-channel = ਚੈਨਲ ਟਾਈਮਰ ({ $duration })

self-destruct-years = { $count ->
    [one] { $count } ਸਾਲ
   *[other] { $count } ਸਾਲ
}

self-destruct-weeks = { $count ->
    [one] { $count } ਹਫ਼ਤਾ
   *[other] { $count } ਹਫ਼ਤੇ
}

self-destruct-days = { $count ->
    [one] { $count } ਦਿਨ
   *[other] { $count } ਦਿਨ
}

self-destruct-hours = { $count ->
    [one] { $count } ਘੰਟਾ
   *[other] { $count } ਘੰਟੇ
}

self-destruct-minutes = { $count ->
    [one] { $count } ਮਿੰਟ
   *[other] { $count } ਮਿੰਟ
}

self-destruct-seconds = { $count ->
    [one] { $count } ਸਕਿੰਟ
   *[other] { $count } ਸਕਿੰਟ
}

chat-timeline = ਮੈਸੇਜ

day-divider = <b>{ $day }</b>, { $time }

history-loading = ਪੁਰਾਣੇ ਮੈਸੇਜ ਲੋਡ ਹੋ ਰਹੇ ਹਨ…

history-failed = ਪੁਰਾਣੇ ਮੈਸੇਜ ਲੋਡ ਨਹੀਂ ਹੋ ਸਕੇ

history-retry = ਦੁਬਾਰਾ ਕੋਸ਼ਿਸ਼ ਕਰੋ

chat-unread-divider = ਨਵੇਂ

chat-start-channel-title = #{ $name } ਵਿੱਚ ਜੀ ਆਇਆਂ ਨੂੰ

chat-start-channel = ਚੈਨਲ ਇੱਥੋਂ ਸ਼ੁਰੂ ਹੁੰਦਾ ਹੈ।

chat-start-channel-alone = ਚੈਨਲ ਇੱਥੋਂ ਹੀ ਸ਼ੁਰੂ ਹੁੰਦਾ ਹੈ, ਸਭ ਨੂੰ ਹੈਲੋ ਕਹੋ! 👋

chat-start-limited = ਤੁਹਾਡਾ ਇਤਿਹਾਸ ਇੱਥੋਂ ਸ਼ੁਰੂ ਹੁੰਦਾ ਹੈ।

chat-start-notes = ਤੁਹਾਡੇ ਨੋਟਸ ਇੱਥੋਂ ਸ਼ੁਰੂ ਹੁੰਦੇ ਹਨ।

chat-start-dm = ਤੁਹਾਡੀ ਗੱਲਬਾਤ ਇੱਥੋਂ ਸ਼ੁਰੂ ਹੁੰਦੀ ਹੈ।

unread-jump-lots = ਨਾ-ਪੜ੍ਹੇ ਮੈਸੇਜ ਬਹੁਤ ਹਨ: ਹੋਰ ਲੋਡ ਕਰਨੇ ਹਨ?

unread-jump-count = { NUMBER($count) }+ ਨਵੇਂ ਮੈਸੇਜ

request-title = ਮੈਸੇਜ ਬੇਨਤੀ

request-load-pictures = ਮੀਡੀਆ ਅਤੇ ਪ੍ਰੋਫ਼ਾਈਲ ਲੋਡ ਕਰਨ ਲਈ ਸਵੀਕਾਰ ਕਰੋ

request-load = ਮੀਡੀਆ ਲੋਡ ਕਰਨ ਲਈ ਸਵੀਕਾਰ ਕਰੋ

request-block = ਬਲੌਕ ਕਰੋ

request-accept = ਸਵੀਕਾਰ ਕਰੋ

emoji-why-cancelled = ਰੱਦ ਕੀਤਾ ਗਿਆ

emoji-why-not-found = ਨਹੀਂ ਮਿਲਿਆ

emoji-why-invalid = ਤਸਵੀਰ ਸਹੀ ਨਹੀਂ ਹੈ

emoji-why-too-large = ਤਸਵੀਰ ਬਹੁਤ ਵੱਡੀ ਹੈ

emoji-why-no-cache = ਕੈਸ਼ ਫ਼ੋਲਡਰ ਨਹੀਂ ਮਿਲਿਆ

emoji-why-bad-url = ਇਮੋਜੀ ਦਾ URL ਸਹੀ ਨਹੀਂ ਹੈ

emoji-why-integrity = ਤਸਵੀਰ ਖ਼ਰਾਬ ਜਾਂ ਬਦਲੀ ਹੋਈ ਲੱਗਦੀ ਹੈ, ਇਸ ਲਈ ਨਹੀਂ ਖੋਲ੍ਹੀ ਗਈ

wallpaper-blur = ਧੁੰਦਲਾਪਣ

wallpaper-brightness = ਚਮਕ

react-by-1 = { $a } ਨੇ ਰਿਐਕਸ਼ਨ ਦਿੱਤਾ

react-by-2 = { $a } ਅਤੇ { $b } ਨੇ ਰਿਐਕਸ਼ਨ ਦਿੱਤਾ

react-by-3 = { $a }, { $b } ਅਤੇ { $c } ਨੇ ਰਿਐਕਸ਼ਨ ਦਿੱਤਾ

react-by-more = { $count ->
    [one] { $a }, { $b }, { $c } ਅਤੇ { $count } ਹੋਰ ਨੇ ਰਿਐਕਸ਼ਨ ਦਿੱਤਾ
   *[other] { $a }, { $b }, { $c } ਅਤੇ { $count } ਹੋਰਾਂ ਨੇ ਰਿਐਕਸ਼ਨ ਦਿੱਤਾ
}

react-details = ਵੇਰਵੇ ਲਈ ਸੱਜਾ-ਕਲਿੱਕ ਕਰੋ

jump-present = ਤਾਜ਼ਾ ਮੈਸੇਜਾਂ 'ਤੇ ਜਾਓ

jump-new = { $count ->
    [one] { $count } ਨਵਾਂ ਮੈਸੇਜ
   *[other] { $count } ਨਵੇਂ ਮੈਸੇਜ
}

jump-new-many = 99+ ਨਵੇਂ ਮੈਸੇਜ

share-choose-chat = ਚੁਣੋ ਕਿ ਕਿਸ ਚੈਟ ਵਿੱਚ ਅੱਗੇ ਭੇਜਣਾ ਹੈ
