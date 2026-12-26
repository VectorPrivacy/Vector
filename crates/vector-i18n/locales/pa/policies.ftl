### pa: machine-drafted, awaiting review by native speakers.

policies-relaxed = ਨਰਮ
    .desc = ਇੱਕ ਮੈਸੇਜ ਵਿੱਚ ਦੋ ਗੱਲਾਂ ਮਿਲਣ 'ਤੇ ਹੀ ਚੱਲਦਾ ਹੈ, ਅਤੇ ਘੱਟ ਪੱਕਾ ਮੰਨਦਾ ਹੈ।

policies-balanced = ਸੰਤੁਲਿਤ
    .desc = ਇੱਕ ਗੱਲ ਮਿਲਣੀ ਕਾਫ਼ੀ ਹੈ, ਭਰੋਸਾ ਟੈਂਪਲੇਟ ਵਾਲਾ ਹੀ ਰਹਿੰਦਾ ਹੈ।

policies-strict = ਸਖ਼ਤ
    .desc = ਇੱਕ ਗੱਲ ਮਿਲਣੀ ਕਾਫ਼ੀ ਹੈ, ਅਤੇ ਵੱਧ ਪੱਕਾ ਮੰਨਦਾ ਹੈ।

policies-sensitivity = ਸਖ਼ਤੀ

policies-sensitivity-intro = ਸਖ਼ਤੀ ਤੈਅ ਕਰਦੀ ਹੈ ਕਿ ਨਿਯਮ ਕਿੰਨੀ ਛੇਤੀ ਲਾਗੂ ਹੋਵੇ, ਅਤੇ ਨਤੀਜਾ ਕਿੰਨਾ ਪੱਕਾ ਮੰਨਿਆ ਜਾਵੇ।

policies-sensitivity-relaxed = ਨਰਮ: ਇੱਕ ਮੈਸੇਜ ਵਿੱਚ ਦੋ ਗੱਲਾਂ ਮਿਲਣ, ਘੱਟ ਭਰੋਸਾ।

policies-sensitivity-balanced = ਸੰਤੁਲਿਤ: ਇੱਕ ਗੱਲ ਮਿਲੇ, ਟੈਂਪਲੇਟ ਵਾਲਾ ਭਰੋਸਾ।

policies-sensitivity-strict = ਸਖ਼ਤ: ਇੱਕ ਗੱਲ ਮਿਲੇ, ਵੱਧ ਭਰੋਸਾ।

policies-not-ready = ਇਹ ਨਿਯਮ ਹਾਲੇ ਤਿਆਰ ਨਹੀਂ ਹੈ।

policies-no-rules = ਪ੍ਰੀਵਿਊ ਤੋਂ ਪਹਿਲਾਂ ਘੱਟੋ-ਘੱਟ ਇੱਕ ਸ਼ਰਤ ਜੋੜੋ।

policies-no-domains = ਤੁਹਾਡੀ ਇੱਕ ਸ਼ਰਤ ਵਿੱਚ ਕੋਈ ਡੋਮੇਨ ਨਹੀਂ ਹੈ।

policies-no-words = ਤੁਹਾਡੀ ਇੱਕ ਸ਼ਰਤ ਵਿੱਚ ਕੋਈ ਸ਼ਬਦ ਨਹੀਂ ਹੈ।

policies-invalid = ਇਸ ਨਿਯਮ ਵਿੱਚ ਕੋਈ ਗੜਬੜ ਹੈ।

policies-save-failed = ਨਿਯਮ ਸੇਵ ਨਹੀਂ ਹੋ ਸਕਿਆ

policies-builtin = Vector ਦੇ ਡਿਫ਼ਾਲਟ

policies-builtin-running = ਰੇਡ 'ਤੇ ਨਜ਼ਰ · ਚੱਲ ਰਿਹਾ ਹੈ

policies-builtin-replaced = ਇਸਦੀ ਥਾਂ ਹੇਠਾਂ ਤੁਹਾਡਾ ਆਪਣਾ ਨਿਯਮ ਚੱਲਦਾ ਹੈ।

policies-inspect = ਸ਼ਰਤਾਂ ਦੇਖੋ

policies-active = { $count ->
    [one] { $count } ਸ਼ਰਤ · ਚਾਲੂ
   *[other] { $count } ਸ਼ਰਤਾਂ · ਚਾਲੂ
}

policies-paused = { $count ->
    [one] { $count } ਸ਼ਰਤ · ਰੋਕਿਆ ਹੋਇਆ
   *[other] { $count } ਸ਼ਰਤਾਂ · ਰੋਕਿਆ ਹੋਇਆ
}

policies-not-running = ਚੱਲ ਨਹੀਂ ਰਿਹਾ: { $reason }

policies-not-running-invalid = ਚੱਲ ਨਹੀਂ ਰਿਹਾ: ਨਿਯਮ ਵਿੱਚ ਗੜਬੜ ਹੈ

policies-templates = ਟੈਂਪਲੇਟ ਨਾਲ ਸ਼ੁਰੂ ਕਰੋ

policies-catches = ਇਹ ਫੜਦਾ ਹੈ: { $example }

policies-after-another = ਸਿਰਫ਼ ਕਿਸੇ ਹੋਰ ਸ਼ਰਤ ਦੇ ਲਾਗੂ ਹੋਣ ਤੋਂ ਬਾਅਦ

policies-no-channels = ਇਸ ਕਮਿਊਨਿਟੀ ਵਿੱਚ ਕੋਈ ਚੈਨਲ ਨਹੀਂ ਹੈ।

policies-loading-channels = ਚੈਨਲ ਲੋਡ ਹੋ ਰਹੇ ਹਨ…

policies-words-placeholder = ਹਰ ਲਾਈਨ ਵਿੱਚ ਇੱਕ ਸ਼ਬਦ

policies-spoiler-placeholder = ਸਪੌਇਲਰ ਫ਼ਿਲਟਰ

policies-preview-failed = ਤਿਆਰ ਨਹੀਂ: { $reason }

policies-preview-head = ਪਿਛਲੇ 7 ਦਿਨਾਂ ਵਿੱਚ ਇਹ ਨਿਯਮ { $count ->
    [one] <b>{ $count }</b> ਮੈਂਬਰ
   *[other] <b>{ $count }</b> ਮੈਂਬਰਾਂ
} ਨੂੰ ਸ਼ੱਕੀ ਦੱਸਦਾ ਅਤੇ { $cited ->
    [one] <b>{ $cited }</b> ਮੈਸੇਜ
   *[other] <b>{ $cited }</b> ਮੈਸੇਜਾਂ
} ਨੂੰ ਵਜ੍ਹਾ ਵਜੋਂ ਦਿਖਾਉਂਦਾ।

policies-preview-nothing = { $count ->
    [one] { $count } ਮੈਸੇਜ ਜਾਂਚਿਆ, ਪਰ ਇਹ ਸ਼ਰਤ ਕਿਤੇ ਲਾਗੂ ਨਹੀਂ ਹੋਈ। ਇਹ ਅਕਸਰ ਚੰਗੀ ਗੱਲ ਹੁੰਦੀ ਹੈ, ਪਰ ਇਸ ਤੋਂ ਇਹ ਪਤਾ ਨਹੀਂ ਲੱਗਦਾ ਕਿ ਸ਼ਰਤ ਕੰਮ ਕਰਦੀ ਹੈ ਜਾਂ ਨਹੀਂ। ਕੋਈ ਅਜਿਹਾ ਸ਼ਬਦ ਅਜ਼ਮਾਓ ਜੋ ਤੁਹਾਨੂੰ ਪਤਾ ਹੈ ਕਿ ਕਿਸੇ ਨੇ ਲਿਖਿਆ ਹੈ।
   *[other] { $count } ਮੈਸੇਜ ਜਾਂਚੇ, ਪਰ ਇਹ ਸ਼ਰਤ ਕਿਤੇ ਲਾਗੂ ਨਹੀਂ ਹੋਈ। ਇਹ ਅਕਸਰ ਚੰਗੀ ਗੱਲ ਹੁੰਦੀ ਹੈ, ਪਰ ਇਸ ਤੋਂ ਇਹ ਪਤਾ ਨਹੀਂ ਲੱਗਦਾ ਕਿ ਸ਼ਰਤ ਕੰਮ ਕਰਦੀ ਹੈ ਜਾਂ ਨਹੀਂ। ਕੋਈ ਅਜਿਹਾ ਸ਼ਬਦ ਅਜ਼ਮਾਓ ਜੋ ਤੁਹਾਨੂੰ ਪਤਾ ਹੈ ਕਿ ਕਿਸੇ ਨੇ ਲਿਖਿਆ ਹੈ।
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } ਮੈਸੇਜ)
   *[other] { $name } ({ $count } ਮੈਸੇਜ)
}

policies-shielded = { $count ->
    [one] ਇਹ ਸ਼ਰਤ { $count } ਭਰੋਸੇਮੰਦ ਮੈਂਬਰ 'ਤੇ ਵੀ ਲਾਗੂ ਹੋਈ, ਜੋ ਸਿਰਫ਼ ਆਪਣੇ ਭਰੋਸੇ ਕਰਕੇ ਬਚਿਆ: { $names }। ਜੇ ਇਹ ਸ਼ਰਤ ਰੇਡ ਕਰਨ ਵਾਲਿਆਂ ਲਈ ਹੈ, ਤਾਂ ਇਹ ਆਮ ਗੱਲਬਾਤ ਨੂੰ ਵੀ ਫੜ ਰਹੀ ਹੈ।
   *[other] ਇਹ ਸ਼ਰਤ { $count } ਭਰੋਸੇਮੰਦ ਮੈਂਬਰਾਂ 'ਤੇ ਵੀ ਲਾਗੂ ਹੋਈ, ਜੋ ਸਿਰਫ਼ ਆਪਣੇ ਭਰੋਸੇ ਕਰਕੇ ਬਚੇ: { $names }। ਜੇ ਇਹ ਸ਼ਰਤ ਰੇਡ ਕਰਨ ਵਾਲਿਆਂ ਲਈ ਹੈ, ਤਾਂ ਇਹ ਆਮ ਗੱਲਬਾਤ ਨੂੰ ਵੀ ਫੜ ਰਹੀ ਹੈ।
}

policies-unchecked = ਇੱਥੇ ਨਹੀਂ ਜਾਂਚੀਆਂ: { $rules }

policies-suspected = { $score } · ਸ਼ੱਕੀ

policies-provable = { $score } · ਪੱਕਾ ਸਬੂਤ

policies-checking = ਅਸਲ ਮੈਸੇਜ ਜਾਂਚੇ ਜਾ ਰਹੇ ਹਨ…

policies-preview = ਅਸਲ ਮੈਸੇਜਾਂ 'ਤੇ ਅਜ਼ਮਾਓ

policies-enable = ਇਹ ਨਿਯਮ ਚਾਲੂ ਕਰੋ

policies-preview-first = ਚਾਲੂ ਕਰਨ ਤੋਂ ਪਹਿਲਾਂ ਅਜ਼ਮਾਓ
