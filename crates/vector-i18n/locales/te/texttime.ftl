### te: machine-drafted, awaiting review by native speakers.

time-relative-now = ఇప్పుడు
time-in-seconds = { $count ->
    [one] { $count } సెకనులో
   *[other] { $count } సెకన్లలో
}
time-in-minutes = { $count ->
    [one] { $count } నిమిషంలో
   *[other] { $count } నిమిషాలలో
}
time-in-hours = { $count ->
    [one] { $count } గంటలో
   *[other] { $count } గంటలలో
}
time-in-days = { $count ->
    [one] { $count } రోజులో
   *[other] { $count } రోజులలో
}
time-in-months = { $count ->
    [one] { $count } నెలలో
   *[other] { $count } నెలల్లో
}
time-in-years = { $count ->
    [one] { $count } ఏడాదిలో
   *[other] { $count } ఏళ్లలో
}
time-ago-seconds = { $count ->
    [one] { $count } సెకను క్రితం
   *[other] { $count } సెకన్ల క్రితం
}
time-ago-minutes = { $count ->
    [one] { $count } నిమిషం క్రితం
   *[other] { $count } నిమిషాల క్రితం
}
time-ago-hours = { $count ->
    [one] { $count } గంట క్రితం
   *[other] { $count } గంటల క్రితం
}
time-ago-days = { $count ->
    [one] { $count } రోజు క్రితం
   *[other] { $count } రోజుల క్రితం
}
time-ago-weeks = { $count ->
    [one] { $count } వారం క్రితం
   *[other] { $count } వారాల క్రితం
}
time-ago-months = { $count ->
    [one] { $count } నెల క్రితం
   *[other] { $count } నెలల క్రితం
}
time-ago-years = { $count ->
    [one] { $count } ఏడాది క్రితం
   *[other] { $count } ఏళ్ల క్రితం
}

time-date-at = { $date }, { $time }
time-date-at-zone = { $date }, { $time } { $zone }

time-picker-title = సమయం
time-picker-hint = ఇంగ్లీష్‌లో టైప్ చేయండి: “tomorrow 5pm”, “next monday”, “dec 25” లేదా “in 2 hours”
time-style-countdown = కౌంట్‌డౌన్
time-style-since = ఎంతసేపైంది
time-style-time = సమయం
time-style-date = తేదీ
time-style-date-time = తేదీ, సమయం
time-suggest-countdown = కౌంట్‌డౌన్‌గా పంపండి: { $when }
time-suggest-local = అందరికీ వారి టైమ్‌లో చూపండి: { $when }
