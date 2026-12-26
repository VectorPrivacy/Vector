### sv: machine-drafted, awaiting review by native speakers.

time-relative-now = nu

time-in-seconds = { $count ->
    [one] om { $count } sekund
   *[other] om { $count } sekunder
}

time-in-minutes = { $count ->
    [one] om { $count } minut
   *[other] om { $count } minuter
}

time-in-hours = { $count ->
    [one] om { $count } timme
   *[other] om { $count } timmar
}

time-in-days = { $count ->
    [one] om { $count } dag
   *[other] om { $count } dagar
}

time-in-months = { $count ->
    [one] om { $count } månad
   *[other] om { $count } månader
}

time-in-years = { $count ->
    [one] om { $count } år
   *[other] om { $count } år
}

time-ago-seconds = { $count ->
    [one] för { $count } sekund sedan
   *[other] för { $count } sekunder sedan
}

time-ago-minutes = { $count ->
    [one] för { $count } minut sedan
   *[other] för { $count } minuter sedan
}

time-ago-hours = { $count ->
    [one] för { $count } timme sedan
   *[other] för { $count } timmar sedan
}

time-ago-days = { $count ->
    [one] för { $count } dag sedan
   *[other] för { $count } dagar sedan
}
time-ago-weeks = { $count ->
    [one] för { $count } vecka sedan
   *[other] för { $count } veckor sedan
}

time-ago-months = { $count ->
    [one] för { $count } månad sedan
   *[other] för { $count } månader sedan
}

time-ago-years = { $count ->
    [one] för { $count } år sedan
   *[other] för { $count } år sedan
}

time-date-at = { $date } kl. { $time }

time-date-at-zone = { $date } kl. { $time } { $zone }

time-picker-title = Tid

time-picker-hint = Prova ”tomorrow 5pm”, ”next monday”, ”dec 25” eller ”in 2 hours”

time-style-countdown = Nedräkning

time-style-since = Tid sedan

time-style-time = Tid

time-style-date = Datum

time-style-date-time = Datum och tid

time-suggest-countdown = Gör till en nedräkning: { $when }

time-suggest-local = Visa i allas egen tid: { $when }
