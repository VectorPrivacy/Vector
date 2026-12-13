### pa: machine-drafted, awaiting review by native speakers.

moderation-title = ਮੌਡਰੇਸ਼ਨ

moderation-unnamed = ਕਮਿਊਨਿਟੀ

moderation-epoch = ਏਪੋਕ { $epoch }

moderation-close = ਬੰਦ ਕਰੋ

moderation-tab-members = ਮੈਂਬਰ

moderation-tab-policies = ਨੀਤੀਆਂ

moderation-search = ਮੈਂਬਰ ਖੋਜੋ...

moderation-ago-unknown = ਅਣਜਾਣ

moderation-ago-seconds = { $count } ਸ

moderation-ago-minutes = { $count } ਮਿ

moderation-ago-hours = { $count } ਘੰ

moderation-ago-days = { $count } ਦਿ

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } ਸਾ

moderation-raid = { $count ->
    [one] ਰੇਡ: { $count } ਖਾਤੇ ਉੱਤੇ ਨਿਸ਼ਾਨ ਲੱਗਿਆ।
   *[other] ਰੇਡ: { $count } ਖਾਤਿਆਂ ਉੱਤੇ ਨਿਸ਼ਾਨ ਲੱਗਿਆ।
}

moderation-raid-cohort = { $count } ਨੇ “{ $sample }” ਪੋਸਟ ਕੀਤਾ।

moderation-raid-burst = { $count } ਇੱਕ ਦੂਜੇ ਦੇ { $span } ਅੰਦਰ ਸ਼ਾਮਲ ਹੋਏ।

moderation-raid-unticked = ਇਹ ਬਿਨਾਂ ਨਿਸ਼ਾਨ ਤੋਂ ਸ਼ੁਰੂ ਹੁੰਦੇ ਹਨ, ਇਸ ਲਈ ਇਹੀ ਹਟਾਏ ਜਾ ਰਹੇ ਹਨ।

moderation-publishing = ਪ੍ਰਕਾਸ਼ਿਤ ਹੋ ਰਿਹਾ ਹੈ। ਪੂਰਾ ਹੋਣ ਤੱਕ ਇਹ ਖੁੱਲ੍ਹਾ ਰੱਖੋ।

moderation-stat-members = ਮੈਂਬਰ

moderation-stat-trusted = ਭਰੋਸੇਯੋਗ

moderation-stat-staff = ਸਟਾਫ਼

moderation-stat-flagged = ਨਿਸ਼ਾਨਬੱਧ

moderation-filter-all = ਸਭ

moderation-filter-removing = ਹਟਾਏ ਜਾ ਰਹੇ

moderation-filter-staying = ਰਹਿ ਰਹੇ

moderation-kept-note = ਡਿਫ਼ਾਲਟ ਰੂਪ ਵਿੱਚ ਸਭ ਰੱਖੇ ਜਾਂਦੇ ਹਨ। ਅਗਲੀ ਰੋਟੇਸ਼ਨ ਉੱਤੇ ਕਿਸੇ ਨੂੰ ਕੱਟਣ ਲਈ ਉਸਦਾ ਨਿਸ਼ਾਨ ਹਟਾਓ।

moderation-no-match = ਕੋਈ ਮੈਂਬਰ ਮੇਲ ਨਹੀਂ ਖਾਂਦਾ।

moderation-protected = ਸੁਰੱਖਿਅਤ

moderation-badge-owner = ਮਾਲਕ

moderation-badge-you = ਤੁਸੀਂ

moderation-badge-staff = ਸਟਾਫ਼

moderation-badge-regular = ਨਿਯਮਿਤ

moderation-badge-check = ਜਾਂਚੋ

moderation-meta-here = ਇੱਥੇ <b>{ $age }</b>

moderation-meta-age-unknown = ਉਮਰ ਅਣਜਾਣ

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> ਸੁਨੇਹਾ
   *[other] <b>{ $count }</b> ਸੁਨੇਹੇ
}

moderation-meta-distinct = <b>{ $count }</b> ਵੱਖਰੇ

moderation-meta-via = { $label } ਰਾਹੀਂ

moderation-staying = <b>{ $count }</b> ਰਹਿ ਰਹੇ

moderation-removing = <b>{ $count }</b> ਹਟਾਏ ਜਾ ਰਹੇ

moderation-banlist = ਪਾਬੰਦੀ ਸੂਚੀ { $count }/{ $max }

moderation-revoke = { $count ->
    [one] { $count } ਸੱਦਾ ਰੱਦ ਕਰੋ
   *[other] { $count } ਸੱਦੇ ਰੱਦ ਕਰੋ
}

moderation-no-invites = ਕੋਈ ਸੱਦਾ ਲਿੰਕ ਨਹੀਂ

moderation-remove-rotate = { $count } ਹਟਾਓ ਅਤੇ ਰੋਟੇਟ ਕਰੋ

moderation-rotate = ਕੁੰਜੀਆਂ ਰੋਟੇਟ ਕਰੋ

moderation-ban-rotate-count = { $count } ਉੱਤੇ ਪਾਬੰਦੀ ਅਤੇ ਰੋਟੇਟ

moderation-ban-rotate = ਪਾਬੰਦੀ ਅਤੇ ਰੋਟੇਟ

moderation-banlist-full = { $room ->
    [one] ਪਾਬੰਦੀ ਸੂਚੀ ਵਿੱਚ { $max } ਆ ਸਕਦੇ ਹਨ; ਸਿਰਫ਼ { $room } ਥਾਂ ਖਾਲੀ ਹੈ। ਇਸਦੀ ਥਾਂ ਰੋਟੇਟ ਕਰੋ: ਇਸਦੀ ਕੋਈ ਹੱਦ ਨਹੀਂ।
   *[other] ਪਾਬੰਦੀ ਸੂਚੀ ਵਿੱਚ { $max } ਆ ਸਕਦੇ ਹਨ; ਸਿਰਫ਼ { $room } ਥਾਂਵਾਂ ਖਾਲੀ ਹਨ। ਇਸਦੀ ਥਾਂ ਰੋਟੇਟ ਕਰੋ: ਇਸਦੀ ਕੋਈ ਹੱਦ ਨਹੀਂ।
}

moderation-revoke-title = ਹਰ ਸੱਦਾ ਲਿੰਕ ਰੱਦ ਕਰੋ

moderation-revoke-text = { $count ->
    [one] ਜਨਤਕ ਸੱਦਾ ਲਿੰਕ ਬੰਦ ਕਰਨਾ ਹੈ? ਜਿਸ ਕੋਲ ਵੀ ਇਹ ਹੈ ਉਹ ਹੁਣ ਸ਼ਾਮਲ ਨਹੀਂ ਹੋ ਸਕੇਗਾ। ਮੌਜੂਦਾ ਮੈਂਬਰਾਂ ਉੱਤੇ ਕੋਈ ਅਸਰ ਨਹੀਂ।
   *[other] ਸਾਰੇ { $count } ਜਨਤਕ ਸੱਦਾ ਲਿੰਕ ਬੰਦ ਕਰਨੇ ਹਨ? ਜਿਸ ਕੋਲ ਵੀ ਕੋਈ ਹੈ ਉਹ ਹੁਣ ਸ਼ਾਮਲ ਨਹੀਂ ਹੋ ਸਕੇਗਾ। ਮੌਜੂਦਾ ਮੈਂਬਰਾਂ ਉੱਤੇ ਕੋਈ ਅਸਰ ਨਹੀਂ।
}

moderation-remove-title = ਮੈਂਬਰ ਹਟਾਓ ਅਤੇ ਰੋਟੇਟ ਕਰੋ

moderation-remove-text = { $count ->
    [one] { $count } ਮੈਂਬਰ ਨੂੰ ਕਮਿਊਨਿਟੀ ਤੋਂ ਹਟਾਓ, ਫਿਰ ਨਵਾਂ ਏਪੋਕ ਬਣਾਓ ਜਿਸਦਾ ਪਾਲਣ ਸਿਰਫ਼ ਬਾਕੀ { $kept } ਕਰ ਸਕਦੇ ਹਨ। ਉਹ ਸਭ ਦੀ ਮੈਂਬਰ ਸੂਚੀ ਤੋਂ ਹਟ ਜਾਂਦੇ ਹਨ ਅਤੇ ਪਹੁੰਚ ਗੁਆ ਦਿੰਦੇ ਹਨ, ਬਿਨਾਂ ਪਾਬੰਦੀ ਦੇ।
   *[other] { $count } ਮੈਂਬਰਾਂ ਨੂੰ ਕਮਿਊਨਿਟੀ ਤੋਂ ਹਟਾਓ, ਫਿਰ ਨਵਾਂ ਏਪੋਕ ਬਣਾਓ ਜਿਸਦਾ ਪਾਲਣ ਸਿਰਫ਼ ਬਾਕੀ { $kept } ਕਰ ਸਕਦੇ ਹਨ। ਉਹ ਸਭ ਦੀ ਮੈਂਬਰ ਸੂਚੀ ਤੋਂ ਹਟ ਜਾਂਦੇ ਹਨ ਅਤੇ ਪਹੁੰਚ ਗੁਆ ਦਿੰਦੇ ਹਨ, ਬਿਨਾਂ ਪਾਬੰਦੀ ਦੇ।
}

moderation-remove-slow = ਇਹ ਹਰ ਮੈਂਬਰ ਲਈ ਇੱਕ ਹਟਾਉਣਾ ਪ੍ਰਕਾਸ਼ਿਤ ਕਰਦਾ ਹੈ, ਇਸ ਲਈ { $count } ਨੂੰ ਕੁਝ ਸਮਾਂ ਲੱਗੇਗਾ।

moderation-rotate-title = ਕੁੰਜੀਆਂ ਰੋਟੇਟ ਕਰੋ

moderation-rotate-text = ਇਸ ਵੇਲੇ ਕਮਿਊਨਿਟੀ ਵਿੱਚ ਮੌਜੂਦ ਸਭ ਲਈ ਨਵਾਂ ਏਪੋਕ ਬਣਾਓ। ਇਹ ਉਦੋਂ ਵਰਤੋ ਜਦੋਂ ਸੱਦਾ ਲਿੰਕ ਲੀਕ ਹੋ ਗਿਆ ਹੋਵੇ ਪਰ ਮੈਂਬਰ ਸਾਰੇ ਅਸਲੀ ਹੋਣ।

moderation-links-live = { $count ->
    [one] 1 ਸੱਦਾ ਲਿੰਕ ਹਾਲੇ ਵੀ ਚਾਲੂ ਹੈ। ਜਿਸ ਕੋਲ ਵੀ ਹੈ ਉਹ ਇਸ ਤੋਂ ਤੁਰੰਤ ਬਾਅਦ ਦੁਬਾਰਾ ਸ਼ਾਮਲ ਹੋ ਸਕਦਾ ਹੈ। ਪਹਿਲਾਂ ਇਸਨੂੰ ਰੱਦ ਕਰੋ।
   *[other] { $count } ਸੱਦਾ ਲਿੰਕ ਹਾਲੇ ਵੀ ਚਾਲੂ ਹਨ। ਜਿਸ ਕੋਲ ਵੀ ਕੋਈ ਹੈ ਉਹ ਇਸ ਤੋਂ ਤੁਰੰਤ ਬਾਅਦ ਦੁਬਾਰਾ ਸ਼ਾਮਲ ਹੋ ਸਕਦਾ ਹੈ। ਪਹਿਲਾਂ ਉਨ੍ਹਾਂ ਨੂੰ ਰੱਦ ਕਰੋ।
}

moderation-ban-title = ਪਾਬੰਦੀ ਅਤੇ ਰੋਟੇਟ

moderation-ban-text = { $count ->
    [one] { $count } ਮੈਂਬਰ ਉੱਤੇ ਪਾਬੰਦੀ ਲਗਾਓ ਅਤੇ ਉਸਦੇ ਆਲੇ-ਦੁਆਲੇ ਕੁੰਜੀਆਂ ਰੋਟੇਟ ਕਰੋ। ਉਹ ਪਾਬੰਦੀ ਸੂਚੀ ਵਿੱਚ ਜੋੜਿਆ ਜਾਂਦਾ ਹੈ, ਹਰ ਭੂਮਿਕਾ ਤੋਂ ਵਾਂਝਾ ਹੁੰਦਾ ਹੈ, ਅਤੇ ਪਾਬੰਦੀ ਹਟਣ ਤੱਕ ਦੁਬਾਰਾ ਸ਼ਾਮਲ ਨਹੀਂ ਹੋ ਸਕਦਾ।
   *[other] { $count } ਮੈਂਬਰਾਂ ਉੱਤੇ ਪਾਬੰਦੀ ਲਗਾਓ ਅਤੇ ਉਨ੍ਹਾਂ ਦੇ ਆਲੇ-ਦੁਆਲੇ ਕੁੰਜੀਆਂ ਰੋਟੇਟ ਕਰੋ। ਉਹ ਪਾਬੰਦੀ ਸੂਚੀ ਵਿੱਚ ਜੋੜੇ ਜਾਂਦੇ ਹਨ, ਹਰ ਭੂਮਿਕਾ ਤੋਂ ਵਾਂਝੇ ਹੁੰਦੇ ਹਨ, ਅਤੇ ਪਾਬੰਦੀ ਹਟਣ ਤੱਕ ਦੁਬਾਰਾ ਸ਼ਾਮਲ ਨਹੀਂ ਹੋ ਸਕਦੇ।
}

moderation-revoking = ਸੱਦਾ ਲਿੰਕ ਰੱਦ ਹੋ ਰਹੇ ਹਨ…

moderation-revoked = { $count ->
    [one] { $count } ਸੱਦਾ ਲਿੰਕ ਰੱਦ ਹੋਇਆ
   *[other] { $count } ਸੱਦਾ ਲਿੰਕ ਰੱਦ ਹੋਏ
}

moderation-revoked-some = { $count } ਰੱਦ ਹੋਏ, { $failed } ਫ਼ੇਲ੍ਹ ਹੋਏ

moderation-revoke-failed = ਰੱਦ ਨਹੀਂ ਹੋ ਸਕਿਆ

moderation-banning = { $count } ਉੱਤੇ ਪਾਬੰਦੀ ਲੱਗ ਰਹੀ ਹੈ…

moderation-removing-progress = { $done }/{ $total } ਹਟਾਏ ਜਾ ਰਹੇ ਹਨ

moderation-removing-percent = { $percent }% — ਪੂਰਾ ਹੋਣ ਤੱਕ ਇਹ ਖੁੱਲ੍ਹਾ ਰੱਖੋ।

moderation-rotating = ਕੁੰਜੀਆਂ ਰੋਟੇਟ ਹੋ ਰਹੀਆਂ ਹਨ…

moderation-banned = { $count } ਉੱਤੇ ਪਾਬੰਦੀ ਲੱਗੀ ਅਤੇ ਰੋਟੇਟ ਹੋਈ।

moderation-removed = { $count } ਹਟਾਏ ਅਤੇ ਰੋਟੇਟ ਹੋਏ।

moderation-removed-refused = { $count } ਹਟਾਏ ਅਤੇ ਰੋਟੇਟ ਹੋਏ। { $refused } ਨੇ ਇਨਕਾਰ ਕੀਤਾ।

moderation-rotated = ਕੁੰਜੀਆਂ ਰੋਟੇਟ ਹੋ ਗਈਆਂ।

moderation-ban-failed = ਪਾਬੰਦੀ ਨਹੀਂ ਲੱਗ ਸਕੀ

moderation-ban-unrotated = ਪਾਬੰਦੀ ਲੱਗੀ, ਪਰ ਕੁੰਜੀਆਂ ਰੋਟੇਟ ਨਹੀਂ ਹੋਈਆਂ

moderation-ban-unrotated-text = { $count ->
    [one] { $count } ਖਾਤੇ ਉੱਤੇ ਪਾਬੰਦੀ ਹੈ ਅਤੇ ਉਹ ਪੋਸਟ ਨਹੀਂ ਕਰ ਸਕਦਾ। ਉਸ ਕੋਲ ਹਾਲੇ ਵੀ ਮੌਜੂਦਾ ਕੁੰਜੀ ਹੈ ਅਤੇ ਰੋਟੇਸ਼ਨ ਹੋਣ ਤੱਕ ਉਹ ਪੜ੍ਹ ਸਕਦਾ ਹੈ। ਪੂਰਾ ਕਰਨ ਲਈ ਕੁੰਜੀਆਂ ਰੋਟੇਟ ਕਰੋ ਵਰਤੋ।
   *[other] { $count } ਖਾਤਿਆਂ ਉੱਤੇ ਪਾਬੰਦੀ ਹੈ ਅਤੇ ਉਹ ਪੋਸਟ ਨਹੀਂ ਕਰ ਸਕਦੇ। ਉਨ੍ਹਾਂ ਕੋਲ ਹਾਲੇ ਵੀ ਮੌਜੂਦਾ ਕੁੰਜੀ ਹੈ ਅਤੇ ਰੋਟੇਸ਼ਨ ਹੋਣ ਤੱਕ ਉਹ ਪੜ੍ਹ ਸਕਦੇ ਹਨ। ਪੂਰਾ ਕਰਨ ਲਈ ਕੁੰਜੀਆਂ ਰੋਟੇਟ ਕਰੋ ਵਰਤੋ।
}

moderation-remove-failed = ਹਟਾਉਣਾ ਪੂਰਾ ਨਹੀਂ ਹੋ ਸਕਿਆ

moderation-no-data = ਕੋਈ ਮੌਡਰੇਸ਼ਨ ਡਾਟਾ ਨਹੀਂ।
