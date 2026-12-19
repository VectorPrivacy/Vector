### te: machine-drafted, awaiting review by native speakers.

command-text-arg = రంగు వేయాల్సిన సందేశం
command-message-arg = దీనికి ముందు చెప్పాల్సినది
command-rainbow = మీ సందేశాన్ని ఇంద్రధనస్సు రంగుల్లో పంపండి
command-gradient = మీ సందేశాన్ని ఒక రంగు నుండి మరొక రంగుకు మార్చండి
command-gradient-from = మొదలయ్యే రంగు: పేరు లేదా #hex
command-gradient-to = ముగిసే రంగు: పేరు లేదా #hex
command-colour = మీ సందేశాన్ని ఒకే రంగులో పంపండి
command-colour-arg = దాని రంగు: పేరు లేదా #hex
command-time = అందరికీ వారి సొంత టైమ్ జోన్‌లో కనిపించే సమయం
command-time-arg = “friday 8pm” లేదా “in 2 hours” లాగా
command-face = మీ సందేశానికి { $face } జోడించండి
command-coinflip = నాణెం ఎగరేయండి: బొమ్మ లేదా బొరుసు
command-coinflip-heads = 🪙 నాణెం ఎగరేత: **బొమ్మ**
command-coinflip-tails = 🪙 నాణెం ఎగరేత: **బొరుసు**

command-arg-too-long = "{ $name }" చాలా పొడవుగా ఉంది (గరిష్టంగా 1024 అక్షరాలు)
command-arg-whole-number = "{ $name }" పూర్ణ సంఖ్య అయి ఉండాలి
command-arg-number = "{ $name }" సంఖ్య అయి ఉండాలి
command-arg-bool = "{ $name }" true లేదా false అయి ఉండాలి
command-arg-user = "{ $name }" ఒక యూజర్ (npub) అయి ఉండాలి
command-arg-choice = "{ $name }" వీటిలో ఒకటి అయి ఉండాలి: { $choices }
command-arg-colour = "{ $name }" రంగు పేరు లేదా #hex అయి ఉండాలి
command-arg-missing = అవసరమైన ఆర్గ్యుమెంట్ "{ $name }" లేదు
command-unclosed-quote = /{ $command }-లో కోట్ మూసివేయలేదు
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] { $count } బాట్ లోడ్ అవుతోంది…
   *[other] { $count } బాట్‌లు లోడ్ అవుతున్నాయి…
}
command-finding-bots = బాట్‌ల కోసం వెతుకుతోంది…
command-recent = ఇటీవల ఉపయోగించినవి
command-checking-updates = అప్‌డేట్‌ల కోసం చూస్తోంది
command-using = <bot>{ $bot }</bot>తో <b>{ $command }</b> ఉపయోగిస్తున్నారు
