### pa: machine-drafted, awaiting review by native speakers.

day-today = ਅੱਜ

day-yesterday = ਕੱਲ੍ਹ

typing-dm = ਟਾਈਪ ਕਰ ਰਿਹਾ ਹੈ...

typing-group = { $count ->
    [1] { $first } ਟਾਈਪ ਕਰ ਰਿਹਾ ਹੈ...
    [2] { $first } ਅਤੇ { $second } ਟਾਈਪ ਕਰ ਰਹੇ ਹਨ...
    [3] { $first }, { $second } ਅਤੇ { $third } ਟਾਈਪ ਕਰ ਰਹੇ ਹਨ...
   *[other] ਕਈ ਲੋਕ ਟਾਈਪ ਕਰ ਰਹੇ ਹਨ...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> ਟਾਈਪ ਕਰ ਰਿਹਾ ਹੈ
    [2] <b>{ $first }</b> ਅਤੇ <b>{ $second }</b> ਟਾਈਪ ਕਰ ਰਹੇ ਹਨ
    [3] <b>{ $first }</b>, <b>{ $second }</b> ਅਤੇ <b>{ $third }</b> ਟਾਈਪ ਕਰ ਰਹੇ ਹਨ
   *[other] ਕਈ ਲੋਕ ਟਾਈਪ ਕਰ ਰਹੇ ਹਨ
}

hidden-blocked = ਬਲੌਕ ਕੀਤਾ ਸੁਨੇਹਾ

hidden-unauthorized = ਅਣਅਧਿਕਾਰਤ ਪੋਸਟਰ

hidden-no-send = ਉੱਥੇ ਪੋਸਟ ਕੀਤਾ ਜਿੱਥੇ ਉਹ ਭੇਜ ਨਹੀਂ ਸਕਦੇ

hidden-timed-out = ਟਾਈਮਆਊਟ ਦੌਰਾਨ ਭੇਜਿਆ

hidden-blocked-run = { $count ->
    [one] { $count } ਬਲੌਕ ਕੀਤਾ ਸੁਨੇਹਾ
   *[other] { $count } ਬਲੌਕ ਕੀਤੇ ਸੁਨੇਹੇ
}

hidden-hide = { $what } · ਲੁਕਾਓ

system-left = <b>{ $name }</b> ਨੇ ਛੱਡ ਦਿੱਤਾ

system-joined = <b>{ $name }</b> ਸ਼ਾਮਲ ਹੋਇਆ

system-joined-via = <b>{ $name }</b> { $link } ਰਾਹੀਂ ਸ਼ਾਮਲ ਹੋਇਆ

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

system-timer-set = <b>{ $name }</b> ਨੇ ਸਵੈ-ਮਿਟਾਉਣ ਟਾਈਮਰ { $duration } ਉੱਤੇ ਸੈੱਟ ਕੀਤਾ

system-timer-off = <b>{ $name }</b> ਨੇ ਸਵੈ-ਮਿਟਾਉਣ ਟਾਈਮਰ ਬੰਦ ਕੀਤਾ

system-via-tip = { $name } ਦਾ ਸੱਦਾ ਲਿੰਕ

compose-lock-blocked = ਸੁਨੇਹੇ ਭੇਜਣ ਲਈ ਅਣਬਲੌਕ ਕਰੋ

compose-lock-dissolved = ਇਹ ਕਮਿਊਨਿਟੀ ਭੰਗ ਕਰ ਦਿੱਤੀ ਗਈ ਹੈ।

compose-lock-no-permission = ਤੁਸੀਂ ਇਸ ਚੈਨਲ ਵਿੱਚ ਸੁਨੇਹੇ ਨਹੀਂ ਭੇਜ ਸਕਦੇ

compose-lock-key-pending = ਇੱਥੇ ਪੋਸਟ ਕਰਨ ਦੀ ਤੁਹਾਡੀ ਕੁੰਜੀ ਰਾਹ ਵਿੱਚ ਹੈ

compose-lock-timed-out = ਤੁਸੀਂ { $until } ਤੱਕ ਟਾਈਮਆਊਟ ਵਿੱਚ ਹੋ

chat-end-blocked = ਬਲੌਕ ਕੀਤਾ: ਤੁਹਾਨੂੰ ਉਨ੍ਹਾਂ ਤੋਂ ਨਵੇਂ ਸੁਨੇਹੇ ਨਹੀਂ ਮਿਲਣਗੇ

chat-end-dissolved = ਇਹ ਕਮਿਊਨਿਟੀ ਮਾਲਕ ਨੇ ਭੰਗ ਕਰ ਦਿੱਤੀ।

chat-end-dissolved-named = { $name } ਮਾਲਕ ਨੇ ਭੰਗ ਕਰ ਦਿੱਤੀ।

wallpaper-remove-title = ਵਾਲਪੇਪਰ ਹਟਾਉਣਾ ਹੈ?

wallpaper-remove-text = ਇਹ ਵਾਲਪੇਪਰ ਹਟਾ ਕੇ ਡਿਫ਼ਾਲਟ ਥੀਮ ਉੱਤੇ ਵਾਪਸ ਲੈ ਜਾਵੇਗਾ। ਇਹ ਬਦਲਾਅ ਤੁਹਾਡੇ ਸੰਪਰਕ ਅਤੇ ਤੁਹਾਡੇ ਹੋਰ ਡਿਵਾਈਸਾਂ ਨਾਲ ਸਿੰਕ ਹੁੰਦਾ ਹੈ।

wallpaper-uploading = ਅੱਪਲੋਡ ਹੋ ਰਿਹਾ ਹੈ…

wallpaper-uploading-percent = ਅੱਪਲੋਡ ਹੋ ਰਿਹਾ ਹੈ… { $percent }%

block-user-title = ਯੂਜ਼ਰ ਬਲੌਕ ਕਰੋ

block-user-text = ਕੀ ਤੁਸੀਂ ਸੱਚਮੁੱਚ ਇਸ ਯੂਜ਼ਰ ਨੂੰ ਬਲੌਕ ਕਰਨਾ ਚਾਹੁੰਦੇ ਹੋ? ਤੁਹਾਨੂੰ ਉਨ੍ਹਾਂ ਤੋਂ ਹੁਣ DM ਨਹੀਂ ਮਿਲਣਗੇ।

chat-notify-failed = ਸੂਚਨਾ ਸੈਟਿੰਗਾਂ

chat-mute-failed = ਮਿਊਟ

unread-jump-syncing = ਸਿੰਕ ਹੋ ਰਿਹਾ ਹੈ…

unread-jump-syncing-percent = ਸਿੰਕ ਹੋ ਰਿਹਾ ਹੈ… { $percent }%

unread-jump-unreachable = ਪਹਿਲੇ ਅਣਪੜ੍ਹੇ ਸੁਨੇਹੇ ਤੱਕ ਪਹੁੰਚ ਨਹੀਂ ਹੋ ਸਕੀ।

emoji-unavailable-title = ਇਮੋਜੀ ਉਪਲਬਧ ਨਹੀਂ

emoji-unavailable-text = ਇਹ ਇਮੋਜੀ ਲੋਡ ਨਹੀਂ ਹੋ ਸਕੀ (ਹੋਸਟ ਆਫ਼ਲਾਈਨ ਹੋ ਸਕਦਾ ਹੈ, ਜਾਂ ਫ਼ਾਈਲ ਹਟਾ ਦਿੱਤੀ ਗਈ ਸੀ)।

emoji-unavailable-why = ਇਹ ਇਮੋਜੀ ਲੋਡ ਨਹੀਂ ਹੋ ਸਕੀ ({ $why })।

block-user-done = ਯੂਜ਼ਰ ਬਲੌਕ ਹੋ ਗਿਆ

unblock-user-done = ਯੂਜ਼ਰ ਅਣਬਲੌਕ ਹੋ ਗਿਆ

unblock-user-title = ਯੂਜ਼ਰ ਅਣਬਲੌਕ ਕਰੋ

unblock-user-text = ਕੀ ਤੁਸੀਂ ਸੱਚਮੁੱਚ { $name } ਨੂੰ ਅਣਬਲੌਕ ਕਰਨਾ ਚਾਹੁੰਦੇ ਹੋ?

request-accept-failed = ਸਵੀਕਾਰ ਕਰਨ ਵਿੱਚ ਫ਼ੇਲ੍ਹ

wallpaper-remove-failed = ਵਾਲਪੇਪਰ ਹਟਾਇਆ ਨਹੀਂ ਗਿਆ

wallpaper-processing = ਤਸਵੀਰ ਪ੍ਰੋਸੈਸ ਹੋ ਰਹੀ ਹੈ...

wallpaper-bad-image = ਉਹ ਤਸਵੀਰ ਵਰਤੀ ਨਹੀਂ ਜਾ ਸਕੀ

wallpaper-edit-mode = ਸੋਧ ਮੋਡ ਚਾਲੂ ਹੈ।

wallpaper-static-title = ਸਿਰਫ਼ ਸਥਿਰ ਵਾਲਪੇਪਰ

wallpaper-static-text = Vector ਵਾਲਪੇਪਰ ਐਨੀਮੇਟ ਨਹੀਂ ਹੁੰਦੇ। ਅਸੀਂ ਇਸਦੀ ਥਾਂ ਤੁਹਾਡੀ ਤਸਵੀਰ ਦਾ ਪਹਿਲਾ ਫ਼੍ਰੇਮ ਲਿਆ।

wallpaper-hidden-title = ਬੈਕਗ੍ਰਾਊਂਡ ਵਾਲਪੇਪਰ

wallpaper-hidden-text = ਤੁਹਾਡਾ ਵਾਲਪੇਪਰ ਸੈੱਟ ਹੈ। ਜੇ ਤੁਸੀਂ ਇਸਨੂੰ ਦੇਖਣਾ ਚਾਹੁੰਦੇ ਹੋ, ਤਾਂ ਕਿਰਪਾ ਕਰਕੇ <b>ਸੈਟਿੰਗਾਂ → ਡਿਸਪਲੇ → ਬੈਕਗ੍ਰਾਊਂਡ ਵਾਲਪੇਪਰ</b> ਚਾਲੂ ਕਰੋ।

wallpaper-not-sent = ਵਾਲਪੇਪਰ ਭੇਜਿਆ ਨਹੀਂ ਗਿਆ

chat-notes = ਨੋਟਸ

chat-notes-subtitle = ਆਪਣੇ ਲਈ ਐਨਕ੍ਰਿਪਟਡ ਨੋਟਸ

chat-call = ਕਾਲ

chat-options = ਚੈਟ ਵਿਕਲਪ

chat-menu-self-destruct = ਸਵੈ-ਮਿਟਾਉਣ ਟਾਈਮਰ

chat-menu-auto-translate = ਆਟੋ ਅਨੁਵਾਦ

chat-menu-edit-channel = ਚੈਨਲ ਸੋਧੋ

chat-menu-wallpaper-change = ਵਾਲਪੇਪਰ ਬਦਲੋ

chat-menu-wallpaper-remove = ਵਾਲਪੇਪਰ ਹਟਾਓ

self-destruct-permanent = ਪੱਕਾ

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

chat-timeline = ਸੁਨੇਹੇ

day-divider = <b>{ $day }</b>, { $time }

history-loading = ਪੁਰਾਣੇ ਸੁਨੇਹੇ ਲੋਡ ਹੋ ਰਹੇ ਹਨ…

history-failed = ਪੁਰਾਣੇ ਸੁਨੇਹੇ ਲੋਡ ਨਹੀਂ ਹੋ ਸਕੇ

history-retry = ਦੁਬਾਰਾ ਕੋਸ਼ਿਸ਼ ਕਰੋ

chat-unread-divider = ਨਵੇਂ

chat-start-channel-title = #{ $name } ਵਿੱਚ ਜੀ ਆਇਆਂ ਨੂੰ

chat-start-channel = ਇਹ ਚੈਨਲ ਦੀ ਸ਼ੁਰੂਆਤ ਹੈ।

chat-start-channel-alone = ਇਹ ਚੈਨਲ ਦੀ ਬਿਲਕੁਲ ਸ਼ੁਰੂਆਤ ਹੈ, ਹੈਲੋ ਕਹੋ! 👋

chat-start-limited = ਇਹ ਤੁਹਾਡੇ ਇਤਿਹਾਸ ਦੀ ਸ਼ੁਰੂਆਤ ਹੈ।

chat-start-notes = ਇਹ ਤੁਹਾਡੇ ਨੋਟਸ ਦੀ ਸ਼ੁਰੂਆਤ ਹੈ।

chat-start-dm = ਇਹ ਤੁਹਾਡੀ ਗੱਲਬਾਤ ਦੀ ਸ਼ੁਰੂਆਤ ਹੈ।

unread-jump-lots = ਬਹੁਤ ਸਾਰਾ ਅਣਪੜ੍ਹਿਆ ਇਤਿਹਾਸ: ਲੋਡ ਕਰਦੇ ਰਹਿਣਾ ਹੈ?

unread-jump-count = { NUMBER($count) }+ ਨਵੇਂ ਸੁਨੇਹੇ

request-title = ਸੁਨੇਹਾ ਬੇਨਤੀ

request-load-pictures = ਮੀਡੀਆ ਅਤੇ ਪ੍ਰੋਫ਼ਾਈਲ ਲੋਡ ਕਰਨ ਲਈ ਸਵੀਕਾਰ ਕਰੋ

request-load = ਮੀਡੀਆ ਲੋਡ ਕਰਨ ਲਈ ਸਵੀਕਾਰ ਕਰੋ

request-block = ਬਲੌਕ ਕਰੋ

request-accept = ਸਵੀਕਾਰ ਕਰੋ

emoji-why-cancelled = ਰੱਦ ਕੀਤਾ

emoji-why-not-found = ਨਹੀਂ ਮਿਲਿਆ

emoji-why-invalid = ਅਵੈਧ ਤਸਵੀਰ

emoji-why-too-large = ਤਸਵੀਰ ਬਹੁਤ ਵੱਡੀ ਹੈ

emoji-why-no-cache = ਕੋਈ ਕੈਸ਼ ਡਾਇਰੈਕਟਰੀ ਨਹੀਂ

emoji-why-bad-url = ਅਵੈਧ ਇਮੋਜੀ URL

emoji-why-integrity = ਤਸਵੀਰ ਆਪਣੀ ਇਕਸਾਰਤਾ ਜਾਂਚ ਵਿੱਚ ਫ਼ੇਲ੍ਹ ਹੋਈ

wallpaper-blur = ਧੁੰਦਲਾਪਣ

wallpaper-brightness = ਚਮਕ

react-by-1 = { $a } ਨੇ ਪ੍ਰਤੀਕਿਰਿਆ ਦਿੱਤੀ

react-by-2 = { $a } ਅਤੇ { $b } ਨੇ ਪ੍ਰਤੀਕਿਰਿਆ ਦਿੱਤੀ

react-by-3 = { $a }, { $b } ਅਤੇ { $c } ਨੇ ਪ੍ਰਤੀਕਿਰਿਆ ਦਿੱਤੀ

react-by-more = { $count ->
    [one] { $a }, { $b }, { $c } ਅਤੇ { $count } ਹੋਰ ਨੇ ਪ੍ਰਤੀਕਿਰਿਆ ਦਿੱਤੀ
   *[other] { $a }, { $b }, { $c } ਅਤੇ { $count } ਹੋਰਾਂ ਨੇ ਪ੍ਰਤੀਕਿਰਿਆ ਦਿੱਤੀ
}

react-details = ਵੇਰਵਿਆਂ ਲਈ ਸੱਜਾ-ਕਲਿੱਕ ਕਰੋ

jump-present = ਹੁਣ ਉੱਤੇ ਜਾਓ

jump-new = { $count ->
    [one] { $count } ਨਵਾਂ ਸੁਨੇਹਾ
   *[other] { $count } ਨਵੇਂ ਸੁਨੇਹੇ
}

jump-new-many = 99+ ਨਵੇਂ ਸੁਨੇਹੇ

share-choose-chat = ਅੱਗੇ ਭੇਜਣ ਲਈ ਚੈਟ ਚੁਣੋ
