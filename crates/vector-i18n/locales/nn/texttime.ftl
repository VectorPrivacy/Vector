### nn: machine-drafted, awaiting review by native speakers.

time-relative-now = no

time-in-seconds = { $count ->
    [one] om { $count } sekund
   *[other] om { $count } sekund
}

time-in-minutes = { $count ->
    [one] om { $count } minutt
   *[other] om { $count } minutt
}

time-in-hours = { $count ->
    [one] om { $count } time
   *[other] om { $count } timar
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
    [one] for { $count } sekund sidan
   *[other] for { $count } sekund sidan
}

time-ago-minutes = { $count ->
    [one] for { $count } minutt sidan
   *[other] for { $count } minutt sidan
}

time-ago-hours = { $count ->
    [one] for { $count } time sidan
   *[other] for { $count } timar sidan
}

time-ago-days = { $count ->
    [one] for { $count } dag sidan
   *[other] for { $count } dagar sidan
}

time-ago-weeks = { $count ->
    [one] for { $count } veke sidan
   *[other] for { $count } veker sidan
}

time-ago-months = { $count ->
    [one] for { $count } månad sidan
   *[other] for { $count } månader sidan
}

time-ago-years = { $count ->
    [one] for { $count } år sidan
   *[other] for { $count } år sidan
}

time-date-at = { $date } kl. { $time }

time-date-at-zone = { $date } kl. { $time } { $zone }

time-picker-title = Tid

time-picker-hint = Prøv «tomorrow 5pm», «next monday», «dec 25» eller «in 2 hours»

time-style-countdown = Nedteljing

time-style-since = Tid sidan

time-style-time = Klokkeslett

time-style-date = Dato

time-style-date-time = Dato og klokkeslett

time-suggest-countdown = Gjer det til ei nedteljing: { $when }

time-suggest-local = Vis tida der kvar og ein er: { $when }
