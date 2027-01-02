### pa: machine-drafted, awaiting review by native speakers.

moderation-title = ਮੌਡਰੇਸ਼ਨ

moderation-unnamed = ਕਮਿਊਨਿਟੀ

moderation-epoch = ਕੀਜ਼ ਦਾ ਦੌਰ { $epoch }

moderation-close = ਬੰਦ ਕਰੋ

moderation-tab-members = ਮੈਂਬਰ

moderation-tab-policies = ਨਿਯਮ

moderation-search = ਮੈਂਬਰ ਖੋਜੋ...

moderation-ago-unknown = ਪਤਾ ਨਹੀਂ

moderation-ago-seconds = { $count } ਸਕਿੰ

moderation-ago-minutes = { $count } ਮਿੰ

moderation-ago-hours = { $count } ਘੰ

moderation-ago-days = { $count } ਦਿਨ

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } ਸਾਲ

moderation-raid = { $count ->
    [one] ਰੇਡ: { $count } ਸ਼ੱਕੀ ਖਾਤਾ।
   *[other] ਰੇਡ: { $count } ਸ਼ੱਕੀ ਖਾਤੇ।
}

moderation-raid-cohort = { $count } ਖਾਤਿਆਂ ਨੇ “{ $sample }” ਪੋਸਟ ਕੀਤਾ।

moderation-raid-burst = { $count } ਖਾਤੇ { $span } ਦੇ ਅੰਦਰ-ਅੰਦਰ ਸ਼ਾਮਲ ਹੋਏ।

moderation-raid-unticked = ਇਨ੍ਹਾਂ 'ਤੇ ਪਹਿਲਾਂ ਤੋਂ ਟਿੱਕ ਨਹੀਂ ਹੈ, ਯਾਨੀ ਇਹੀ ਹਟਾਏ ਜਾਣਗੇ।

moderation-publishing = ਬਦਲਾਅ ਭੇਜੇ ਜਾ ਰਹੇ ਹਨ। ਪੂਰਾ ਹੋਣ ਤੱਕ ਇਹ ਖੁੱਲ੍ਹਾ ਰੱਖੋ।

moderation-stat-members = ਮੈਂਬਰ

moderation-stat-trusted = ਭਰੋਸੇਮੰਦ

moderation-stat-staff = ਸਟਾਫ਼

moderation-stat-flagged = ਸ਼ੱਕੀ

moderation-filter-all = ਸਭ

moderation-filter-removing = ਹਟ ਰਹੇ

moderation-filter-staying = ਰਹਿ ਰਹੇ

moderation-kept-note = ਪਹਿਲਾਂ ਤੋਂ ਸਭ 'ਤੇ ਟਿੱਕ ਹੈ। ਜਿਸਨੂੰ ਅਗਲੀ ਵਾਰ ਕੀਜ਼ ਬਦਲਣ 'ਤੇ ਬਾਹਰ ਕਰਨਾ ਹੈ, ਉਸਦੀ ਟਿੱਕ ਹਟਾਓ।

moderation-no-match = ਕੋਈ ਮੈਂਬਰ ਨਹੀਂ ਮਿਲਿਆ।

moderation-protected = ਸੁਰੱਖਿਅਤ

moderation-badge-owner = ਮਾਲਕ

moderation-badge-you = ਤੁਸੀਂ

moderation-badge-staff = ਸਟਾਫ਼

moderation-badge-regular = ਪੱਕੇ ਮੈਂਬਰ

moderation-badge-check = ਜਾਂਚਣ ਯੋਗ

moderation-meta-here = <b>{ $age }</b> ਤੋਂ ਇੱਥੇ

moderation-meta-age-unknown = ਕਦੋਂ ਤੋਂ, ਪਤਾ ਨਹੀਂ

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> ਮੈਸੇਜ
   *[other] <b>{ $count }</b> ਮੈਸੇਜ
}

moderation-meta-distinct = <b>{ $count }</b> ਵੱਖ-ਵੱਖ

moderation-meta-via = { $label } ਰਾਹੀਂ

moderation-staying = <b>{ $count }</b> ਰਹਿ ਰਹੇ

moderation-removing = <b>{ $count }</b> ਹਟ ਰਹੇ

moderation-banlist = ਬੈਨ ਸੂਚੀ { $count }/{ $max }

moderation-revoke = { $count ->
    [one] { $count } ਸੱਦਾ ਰੱਦ ਕਰੋ
   *[other] { $count } ਸੱਦੇ ਰੱਦ ਕਰੋ
}

moderation-no-invites = ਕੋਈ ਸੱਦਾ ਲਿੰਕ ਨਹੀਂ

moderation-remove-rotate = { $count } ਹਟਾਓ ਅਤੇ ਕੀਜ਼ ਬਦਲੋ

moderation-rotate = ਕੀਜ਼ ਬਦਲੋ

moderation-ban-rotate-count = { $count } ਬੈਨ ਕਰੋ ਅਤੇ ਕੀਜ਼ ਬਦਲੋ

moderation-ban-rotate = ਬੈਨ ਕਰੋ ਅਤੇ ਕੀਜ਼ ਬਦਲੋ

moderation-banlist-full = { $room ->
    [one] ਬੈਨ ਸੂਚੀ ਵਿੱਚ { $max } ਤੱਕ ਲੋਕ ਆ ਸਕਦੇ ਹਨ; ਸਿਰਫ਼ { $room } ਥਾਂ ਖ਼ਾਲੀ ਹੈ। ਇਸਦੀ ਬਜਾਏ ਕੀਜ਼ ਬਦਲੋ: ਉਸਦੀ ਕੋਈ ਹੱਦ ਨਹੀਂ।
   *[other] ਬੈਨ ਸੂਚੀ ਵਿੱਚ { $max } ਤੱਕ ਲੋਕ ਆ ਸਕਦੇ ਹਨ; ਸਿਰਫ਼ { $room } ਥਾਵਾਂ ਖ਼ਾਲੀ ਹਨ। ਇਸਦੀ ਬਜਾਏ ਕੀਜ਼ ਬਦਲੋ: ਉਸਦੀ ਕੋਈ ਹੱਦ ਨਹੀਂ।
}

moderation-revoke-title = ਸਾਰੇ ਸੱਦਾ ਲਿੰਕ ਰੱਦ ਕਰੋ

moderation-revoke-text = { $count ->
    [one] ਜਨਤਕ ਸੱਦਾ ਲਿੰਕ ਬੰਦ ਕਰਨਾ ਹੈ? ਜਿਸ ਕੋਲ ਇਹ ਲਿੰਕ ਹੈ, ਉਹ ਇਸ ਨਾਲ ਸ਼ਾਮਲ ਨਹੀਂ ਹੋ ਸਕੇਗਾ। ਮੌਜੂਦਾ ਮੈਂਬਰਾਂ 'ਤੇ ਕੋਈ ਅਸਰ ਨਹੀਂ ਪਵੇਗਾ।
   *[other] ਸਾਰੇ { $count } ਜਨਤਕ ਸੱਦਾ ਲਿੰਕ ਬੰਦ ਕਰਨੇ ਹਨ? ਜਿਸ ਕੋਲ ਇਨ੍ਹਾਂ ਵਿੱਚੋਂ ਕੋਈ ਲਿੰਕ ਹੈ, ਉਹ ਉਸ ਨਾਲ ਸ਼ਾਮਲ ਨਹੀਂ ਹੋ ਸਕੇਗਾ। ਮੌਜੂਦਾ ਮੈਂਬਰਾਂ 'ਤੇ ਕੋਈ ਅਸਰ ਨਹੀਂ ਪਵੇਗਾ।
}

moderation-remove-title = ਮੈਂਬਰ ਹਟਾਓ ਅਤੇ ਕੀਜ਼ ਬਦਲੋ

moderation-remove-text = { $count ->
    [one] { $count } ਮੈਂਬਰ ਨੂੰ ਕਮਿਊਨਿਟੀ ਵਿੱਚੋਂ ਹਟਾਓ ਅਤੇ ਨਵੀਆਂ ਕੀਜ਼ ਬਣਾਓ, ਜੋ ਸਿਰਫ਼ ਬਾਕੀ { $kept } ਮੈਂਬਰਾਂ ਨੂੰ ਮਿਲਣਗੀਆਂ। ਹਟਾਇਆ ਗਿਆ ਮੈਂਬਰ ਕਿਸੇ ਦੀ ਵੀ ਮੈਂਬਰ ਸੂਚੀ ਵਿੱਚ ਨਹੀਂ ਦਿਸੇਗਾ ਅਤੇ ਉਸਦਾ ਐਕਸੈੱਸ ਖ਼ਤਮ ਹੋ ਜਾਵੇਗਾ, ਪਰ ਉਹ ਬੈਨ ਨਹੀਂ ਹੋਵੇਗਾ।
   *[other] { $count } ਮੈਂਬਰਾਂ ਨੂੰ ਕਮਿਊਨਿਟੀ ਵਿੱਚੋਂ ਹਟਾਓ ਅਤੇ ਨਵੀਆਂ ਕੀਜ਼ ਬਣਾਓ, ਜੋ ਸਿਰਫ਼ ਬਾਕੀ { $kept } ਮੈਂਬਰਾਂ ਨੂੰ ਮਿਲਣਗੀਆਂ। ਹਟਾਏ ਗਏ ਮੈਂਬਰ ਕਿਸੇ ਦੀ ਵੀ ਮੈਂਬਰ ਸੂਚੀ ਵਿੱਚ ਨਹੀਂ ਦਿਸਣਗੇ ਅਤੇ ਉਨ੍ਹਾਂ ਦਾ ਐਕਸੈੱਸ ਖ਼ਤਮ ਹੋ ਜਾਵੇਗਾ, ਪਰ ਉਹ ਬੈਨ ਨਹੀਂ ਹੋਣਗੇ।
}

moderation-remove-slow = ਹਰ ਮੈਂਬਰ ਨੂੰ ਇੱਕ-ਇੱਕ ਕਰਕੇ ਹਟਾਇਆ ਜਾਂਦਾ ਹੈ, ਇਸ ਲਈ { $count } ਮੈਂਬਰਾਂ ਵਿੱਚ ਕੁਝ ਸਮਾਂ ਲੱਗੇਗਾ।

moderation-rotate-title = ਕੀਜ਼ ਬਦਲੋ

moderation-rotate-text = ਕਮਿਊਨਿਟੀ ਦੇ ਸਾਰੇ ਮੌਜੂਦਾ ਮੈਂਬਰਾਂ ਲਈ ਨਵੀਆਂ ਕੀਜ਼ ਬਣਾਓ। ਇਹ ਉਦੋਂ ਵਰਤੋ ਜਦੋਂ ਸੱਦਾ ਲਿੰਕ ਲੀਕ ਹੋ ਗਿਆ ਹੋਵੇ, ਪਰ ਸਾਰੇ ਮੈਂਬਰ ਅਸਲੀ ਹੋਣ।

moderation-links-live = { $count ->
    [one] 1 ਸੱਦਾ ਲਿੰਕ ਹਾਲੇ ਚਾਲੂ ਹੈ। ਜਿਸ ਕੋਲ ਇਹ ਹੈ, ਉਹ ਇਸ ਤੋਂ ਤੁਰੰਤ ਬਾਅਦ ਫਿਰ ਸ਼ਾਮਲ ਹੋ ਸਕਦਾ ਹੈ। ਪਹਿਲਾਂ ਇਸਨੂੰ ਰੱਦ ਕਰੋ।
   *[other] { $count } ਸੱਦਾ ਲਿੰਕ ਹਾਲੇ ਚਾਲੂ ਹਨ। ਜਿਸ ਕੋਲ ਕੋਈ ਵੀ ਲਿੰਕ ਹੈ, ਉਹ ਇਸ ਤੋਂ ਤੁਰੰਤ ਬਾਅਦ ਫਿਰ ਸ਼ਾਮਲ ਹੋ ਸਕਦਾ ਹੈ। ਪਹਿਲਾਂ ਇਨ੍ਹਾਂ ਨੂੰ ਰੱਦ ਕਰੋ।
}

moderation-ban-title = ਬੈਨ ਕਰੋ ਅਤੇ ਕੀਜ਼ ਬਦਲੋ

moderation-ban-text = { $count ->
    [one] { $count } ਮੈਂਬਰ ਨੂੰ ਬੈਨ ਕਰੋ ਅਤੇ ਬਾਕੀਆਂ ਲਈ ਕੀਜ਼ ਬਦਲੋ। ਉਹ ਬੈਨ ਸੂਚੀ ਵਿੱਚ ਪੈ ਜਾਵੇਗਾ, ਉਸਦੇ ਸਾਰੇ ਰੋਲ ਹਟ ਜਾਣਗੇ, ਅਤੇ ਬੈਨ ਹਟਣ ਤੱਕ ਉਹ ਫਿਰ ਸ਼ਾਮਲ ਨਹੀਂ ਹੋ ਸਕੇਗਾ।
   *[other] { $count } ਮੈਂਬਰਾਂ ਨੂੰ ਬੈਨ ਕਰੋ ਅਤੇ ਬਾਕੀਆਂ ਲਈ ਕੀਜ਼ ਬਦਲੋ। ਉਹ ਬੈਨ ਸੂਚੀ ਵਿੱਚ ਪੈ ਜਾਣਗੇ, ਉਨ੍ਹਾਂ ਦੇ ਸਾਰੇ ਰੋਲ ਹਟ ਜਾਣਗੇ, ਅਤੇ ਬੈਨ ਹਟਣ ਤੱਕ ਉਹ ਫਿਰ ਸ਼ਾਮਲ ਨਹੀਂ ਹੋ ਸਕਣਗੇ।
}

moderation-revoking = ਸੱਦਾ ਲਿੰਕ ਰੱਦ ਕੀਤੇ ਜਾ ਰਹੇ ਹਨ…

moderation-revoked = { $count ->
    [one] { $count } ਸੱਦਾ ਲਿੰਕ ਰੱਦ ਹੋਇਆ
   *[other] { $count } ਸੱਦਾ ਲਿੰਕ ਰੱਦ ਹੋਏ
}

moderation-revoked-some = { $count } ਰੱਦ ਹੋਏ, { $failed } ਨਹੀਂ ਹੋ ਸਕੇ

moderation-revoke-failed = ਰੱਦ ਨਹੀਂ ਹੋ ਸਕਿਆ

moderation-banning = { $count } ਨੂੰ ਬੈਨ ਕੀਤਾ ਜਾ ਰਿਹਾ ਹੈ…

moderation-removing-progress = ਹਟਾਏ ਜਾ ਰਹੇ ਹਨ: { $done }/{ $total }

moderation-removing-percent = { $percent }%। ਪੂਰਾ ਹੋਣ ਤੱਕ ਇਹ ਖੁੱਲ੍ਹਾ ਰੱਖੋ।

moderation-rotating = ਕੀਜ਼ ਬਦਲੀਆਂ ਜਾ ਰਹੀਆਂ ਹਨ…

moderation-banned = { $count } ਨੂੰ ਬੈਨ ਕਰ ਦਿੱਤਾ ਅਤੇ ਕੀਜ਼ ਬਦਲ ਦਿੱਤੀਆਂ।

moderation-removed = { $count } ਨੂੰ ਹਟਾ ਦਿੱਤਾ ਅਤੇ ਕੀਜ਼ ਬਦਲ ਦਿੱਤੀਆਂ।

moderation-removed-refused = { $count } ਨੂੰ ਹਟਾ ਦਿੱਤਾ ਅਤੇ ਕੀਜ਼ ਬਦਲ ਦਿੱਤੀਆਂ। ਨਹੀਂ ਹਟਾਏ ਜਾ ਸਕੇ: { $refused }।

moderation-rotated = ਕੀਜ਼ ਬਦਲ ਗਈਆਂ।

moderation-ban-failed = ਬੈਨ ਨਹੀਂ ਹੋ ਸਕਿਆ

moderation-ban-unrotated = ਬੈਨ ਹੋ ਗਏ, ਪਰ ਕੀਜ਼ ਨਹੀਂ ਬਦਲੀਆਂ

moderation-ban-unrotated-text = { $count ->
    [one] { $count } ਖਾਤਾ ਬੈਨ ਹੈ ਅਤੇ ਪੋਸਟ ਨਹੀਂ ਕਰ ਸਕਦਾ। ਪਰ ਮੌਜੂਦਾ ਕੀ ਹਾਲੇ ਉਸ ਕੋਲ ਹੈ, ਇਸ ਲਈ ਕੀਜ਼ ਬਦਲਣ ਤੱਕ ਉਹ ਮੈਸੇਜ ਪੜ੍ਹ ਸਕਦਾ ਹੈ। ਕੰਮ ਪੂਰਾ ਕਰਨ ਲਈ "ਕੀਜ਼ ਬਦਲੋ" ਵਰਤੋ।
   *[other] { $count } ਖਾਤੇ ਬੈਨ ਹਨ ਅਤੇ ਪੋਸਟ ਨਹੀਂ ਕਰ ਸਕਦੇ। ਪਰ ਮੌਜੂਦਾ ਕੀ ਹਾਲੇ ਉਨ੍ਹਾਂ ਕੋਲ ਹੈ, ਇਸ ਲਈ ਕੀਜ਼ ਬਦਲਣ ਤੱਕ ਉਹ ਮੈਸੇਜ ਪੜ੍ਹ ਸਕਦੇ ਹਨ। ਕੰਮ ਪੂਰਾ ਕਰਨ ਲਈ "ਕੀਜ਼ ਬਦਲੋ" ਵਰਤੋ।
}

moderation-remove-failed = ਹਟਾਉਣ ਦਾ ਕੰਮ ਪੂਰਾ ਨਹੀਂ ਹੋ ਸਕਿਆ

moderation-no-data = ਕੋਈ ਮੌਡਰੇਸ਼ਨ ਡਾਟਾ ਨਹੀਂ।
