### pa: machine-drafted, awaiting review by native speakers.

command-text-arg = ਉਹ ਮੈਸੇਜ ਜਿਸਨੂੰ ਰੰਗ ਦੇਣਾ ਹੈ

command-message-arg = ਇਸ ਤੋਂ ਪਹਿਲਾਂ ਕੀ ਕਹਿਣਾ ਹੈ

command-rainbow = ਆਪਣਾ ਮੈਸੇਜ ਸਤਰੰਗੀ ਰੰਗਾਂ ਵਿੱਚ ਭੇਜੋ

command-gradient = ਆਪਣੇ ਮੈਸੇਜ ਦਾ ਰੰਗ ਇੱਕ ਤੋਂ ਦੂਜੇ ਵਿੱਚ ਬਦਲਦਾ ਜਾਵੇ

command-gradient-from = ਸ਼ੁਰੂਆਤੀ ਰੰਗ: ਨਾਮ ਜਾਂ #hex

command-gradient-to = ਆਖ਼ਰੀ ਰੰਗ: ਨਾਮ ਜਾਂ #hex

command-colour = ਆਪਣਾ ਮੈਸੇਜ ਇੱਕ ਰੰਗ ਵਿੱਚ ਭੇਜੋ

command-colour-arg = ਇਸਦਾ ਰੰਗ: ਨਾਮ ਜਾਂ #hex

command-time = ਸਮਾਂ, ਜੋ ਹਰ ਕਿਸੇ ਨੂੰ ਆਪਣੇ ਟਾਈਮ ਜ਼ੋਨ ਵਿੱਚ ਦਿਸੇ

command-time-arg = ਜਿਵੇਂ “friday 8pm” ਜਾਂ “in 2 hours”

command-face = ਆਪਣੇ ਮੈਸੇਜ ਵਿੱਚ { $face } ਜੋੜੋ

command-coinflip = ਸਿੱਕਾ ਉਛਾਲੋ: ਹੈੱਡ ਜਾਂ ਟੇਲ

command-coinflip-heads = 🪙 ਸਿੱਕਾ ਉਛਾਲਿਆ: **ਹੈੱਡ**

command-coinflip-tails = 🪙 ਸਿੱਕਾ ਉਛਾਲਿਆ: **ਟੇਲ**
command-translate = ਆਪਣੇ ਮੈਸੇਜ ਦਾ ਅਨੁਵਾਦ ਕਰੋ, ਫਿਰ ਭੇਜਣ ਤੋਂ ਪਹਿਲਾਂ ਉਸਨੂੰ ਸੋਧੋ
command-translate-language = ਭਾਸ਼ਾ ਜਾਂ ਉਸਦਾ ਕੋਡ, ਜਿਵੇਂ “ja” ਜਾਂ “German”
command-translate-text = ਕਿਸ ਦਾ ਅਨੁਵਾਦ ਕਰਨਾ ਹੈ
command-translate-unknown = /translate: Vector “{ $language }” ਵਿੱਚ ਅਨੁਵਾਦ ਨਹੀਂ ਕਰ ਸਕਦਾ

command-arg-too-long = "{ $name }" ਬਹੁਤ ਲੰਮਾ ਹੈ (ਵੱਧ ਤੋਂ ਵੱਧ 1024 ਅੱਖਰ)

command-arg-whole-number = "{ $name }" ਪੂਰਾ ਨੰਬਰ ਹੋਣਾ ਚਾਹੀਦਾ ਹੈ

command-arg-number = "{ $name }" ਕੋਈ ਨੰਬਰ ਹੋਣਾ ਚਾਹੀਦਾ ਹੈ

command-arg-bool = "{ $name }" true ਜਾਂ false ਹੋਣਾ ਚਾਹੀਦਾ ਹੈ

command-arg-user = "{ $name }" ਕੋਈ ਯੂਜ਼ਰ (npub) ਹੋਣਾ ਚਾਹੀਦਾ ਹੈ

command-arg-choice = "{ $name }" ਇਨ੍ਹਾਂ ਵਿੱਚੋਂ ਇੱਕ ਹੋਣਾ ਚਾਹੀਦਾ ਹੈ: { $choices }

command-arg-colour = "{ $name }" ਕਿਸੇ ਰੰਗ ਦਾ ਨਾਮ ਜਾਂ #hex ਹੋਣਾ ਚਾਹੀਦਾ ਹੈ

command-arg-missing = "{ $name }" ਦੇਣਾ ਜ਼ਰੂਰੀ ਹੈ

command-unclosed-quote = /{ $command } ਵਿੱਚ ਕੋਟ (") ਬੰਦ ਨਹੀਂ ਕੀਤਾ ਗਿਆ

command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] { $count } ਬੋਟ ਲੋਡ ਹੋ ਰਿਹਾ ਹੈ…
   *[other] { $count } ਬੋਟ ਲੋਡ ਹੋ ਰਹੇ ਹਨ…
}

command-finding-bots = ਬੋਟ ਲੱਭੇ ਜਾ ਰਹੇ ਹਨ…

command-recent = ਹਾਲ ਹੀ ਵਿੱਚ ਵਰਤੇ

command-checking-updates = ਅੱਪਡੇਟ ਦੇਖੇ ਜਾ ਰਹੇ ਹਨ

command-using = <b>{ $command }</b>, <bot>{ $bot }</bot> ਰਾਹੀਂ
