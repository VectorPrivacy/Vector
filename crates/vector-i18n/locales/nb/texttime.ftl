### nb: machine-drafted, awaiting review by native speakers.
time-relative-now = nå
time-in-seconds = { $count ->
    [one] om { $count } sekund
   *[other] om { $count } sekunder
}
time-in-minutes = { $count ->
    [one] om { $count } minutt
   *[other] om { $count } minutter
}
time-in-hours = { $count ->
    [one] om { $count } time
   *[other] om { $count } timer
}
time-in-days = { $count ->
    [one] om { $count } dag
   *[other] om { $count } dager
}
time-in-months = { $count ->
    [one] om { $count } måned
   *[other] om { $count } måneder
}
time-in-years = { $count ->
    [one] om { $count } år
   *[other] om { $count } år
}
time-ago-seconds = { $count ->
    [one] for { $count } sekund siden
   *[other] for { $count } sekunder siden
}
time-ago-minutes = { $count ->
    [one] for { $count } minutt siden
   *[other] for { $count } minutter siden
}
time-ago-hours = { $count ->
    [one] for { $count } time siden
   *[other] for { $count } timer siden
}
time-ago-days = { $count ->
    [one] for { $count } dag siden
   *[other] for { $count } dager siden
}
time-ago-weeks = { $count ->
    [one] for { $count } uke siden
   *[other] for { $count } uker siden
}
time-ago-months = { $count ->
    [one] for { $count } måned siden
   *[other] for { $count } måneder siden
}
time-ago-years = { $count ->
    [one] for { $count } år siden
   *[other] for { $count } år siden
}

time-date-at = { $date } kl. { $time }
time-date-at-zone = { $date } kl. { $time } { $zone }

time-picker-title = Tid
time-picker-hint = Prøv «tomorrow 5pm», «next monday», «dec 25» eller «in 2 hours»
time-style-countdown = Nedtelling
time-style-since = Tid siden
time-style-time = Tid
time-style-date = Dato
time-style-date-time = Dato og tid
time-suggest-countdown = Gjør det til en nedtelling: { $when }
time-suggest-local = Vis i alles tidssone: { $when }
