### te: machine-drafted, awaiting review by native speakers.

command-text-arg = రంగు వేయాల్సిన మెసేజ్
command-message-arg = దీనికి ముందు చెప్పాల్సినది
command-rainbow = మీ మెసేజ్‌ను ఇంద్రధనస్సు రంగుల్లో పంపండి
command-gradient = మీ మెసేజ్‌ను ఒక రంగు నుండి మరో రంగుకు మారేలా పంపండి
command-gradient-from = మొదలయ్యే రంగు: పేరు లేదా #hex
command-gradient-to = ముగిసే రంగు: పేరు లేదా #hex
command-colour = మీ మెసేజ్‌ను ఒకే రంగులో పంపండి
command-colour-arg = దాని రంగు: పేరు లేదా #hex
command-time = అందరికీ వారి టైమ్ జోన్‌లో కనిపించే సమయం
command-time-arg = ఇంగ్లీష్‌లో రాయండి, ఉదా. “friday 8pm” లేదా “in 2 hours”
command-face = మీ మెసేజ్‌కు { $face } జోడించండి
command-coinflip = నాణెం ఎగరేయండి: బొమ్మ లేదా బొరుసు
command-coinflip-heads = 🪙 నాణెం ఎగరేశారు: **బొమ్మ**
command-coinflip-tails = 🪙 నాణెం ఎగరేశారు: **బొరుసు**
command-translate = మీ మెసేజ్‌ను అనువదించి, పంపే ముందు ఎడిట్ చేసుకోండి
command-translate-language = భాష పేరు లేదా కోడ్, “ja” లేదా “German” లాగా
command-translate-text = ఏం అనువదించాలి
command-translate-unknown = /translate: Vector “{ $language }”లోకి అనువదించలేదు

command-arg-too-long = “{ $name }” చాలా పొడవుంది (1024 అక్షరాలు దాటకూడదు)
command-arg-whole-number = “{ $name }” పూర్తి సంఖ్య అయి ఉండాలి
command-arg-number = “{ $name }” సంఖ్య అయి ఉండాలి
command-arg-bool = “{ $name }” true లేదా false అయి ఉండాలి
command-arg-user = “{ $name }” ఒక యూజర్ (npub) అయి ఉండాలి
command-arg-choice = “{ $name }” వీటిలో ఒకటి అయి ఉండాలి: { $choices }
command-arg-colour = “{ $name }” రంగు పేరు లేదా #hex అయి ఉండాలి
command-arg-missing = “{ $name }” ఇవ్వలేదు, అది తప్పనిసరి
command-unclosed-quote = /{ $command }లో కోట్ మూసేయలేదు
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] { $count } బాట్ లోడ్ అవుతోంది…
   *[other] { $count } బాట్‌లు లోడ్ అవుతున్నాయి…
}
command-finding-bots = బాట్‌ల కోసం వెతుకుతోంది…
command-recent = ఈమధ్య వాడినవి
command-checking-updates = అప్‌డేట్‌ల కోసం చూస్తోంది
command-using = <bot>{ $bot }</bot>తో <b>{ $command }</b> వాడుతున్నారు
