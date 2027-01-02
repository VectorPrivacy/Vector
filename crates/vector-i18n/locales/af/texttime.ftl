### af: machine-drafted, awaiting review by native speakers.

time-relative-now = nou

time-in-seconds = { $count ->
    [one] oor { $count } sekonde
   *[other] oor { $count } sekondes
}

time-in-minutes = { $count ->
    [one] oor { $count } minuut
   *[other] oor { $count } minute
}

time-in-hours = { $count ->
    [one] oor { $count } uur
   *[other] oor { $count } uur
}

time-in-days = { $count ->
    [one] oor { $count } dag
   *[other] oor { $count } dae
}

time-in-months = { $count ->
    [one] oor { $count } maand
   *[other] oor { $count } maande
}

time-in-years = { $count ->
    [one] oor { $count } jaar
   *[other] oor { $count } jaar
}

time-ago-seconds = { $count ->
    [one] { $count } sekonde gelede
   *[other] { $count } sekondes gelede
}

time-ago-minutes = { $count ->
    [one] { $count } minuut gelede
   *[other] { $count } minute gelede
}

time-ago-hours = { $count ->
    [one] { $count } uur gelede
   *[other] { $count } uur gelede
}

time-ago-days = { $count ->
    [one] { $count } dag gelede
   *[other] { $count } dae gelede
}

time-ago-weeks = { $count ->
    [one] { $count } week gelede
   *[other] { $count } weke gelede
}

time-ago-months = { $count ->
    [one] { $count } maand gelede
   *[other] { $count } maande gelede
}

time-ago-years = { $count ->
    [one] { $count } jaar gelede
   *[other] { $count } jaar gelede
}

time-date-at = { $date } om { $time }

time-date-at-zone = { $date } om { $time } { $zone }

time-picker-title = Tyd

time-picker-hint = Probeer “tomorrow 5pm”, “next monday”, “dec 25” of “in 2 hours”

time-style-countdown = Aftelling

time-style-since = Tyd sedert

time-style-time = Tyd

time-style-date = Datum

time-style-date-time = Datum en tyd

time-suggest-countdown = Maak dit ’n aftelling: { $when }

time-suggest-local = Wys in elkeen se eie tyd: { $when }
