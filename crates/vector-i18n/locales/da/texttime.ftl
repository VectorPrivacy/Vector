time-relative-now = nu
time-in-seconds = { $count ->
    [one] om { $count } sekund
   *[other] om { $count } sekunder
}
time-in-minutes = { $count ->
    [one] om { $count } minut
   *[other] om { $count } minutter
}
time-in-hours = { $count ->
    [one] om { $count } time
   *[other] om { $count } timer
}
time-in-days = { $count ->
    [one] om { $count } dag
   *[other] om { $count } dage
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
    [one] { $count } sekund siden
   *[other] { $count } sekunder siden
}
time-ago-minutes = { $count ->
    [one] { $count } minut siden
   *[other] { $count } minutter siden
}
time-ago-hours = { $count ->
    [one] { $count } time siden
   *[other] { $count } timer siden
}
time-ago-days = { $count ->
    [one] { $count } dag siden
   *[other] { $count } dage siden
}
time-ago-months = { $count ->
    [one] { $count } måned siden
   *[other] { $count } måneder siden
}
time-ago-years = { $count ->
    [one] { $count } år siden
   *[other] { $count } år siden
}

time-date-at = { $date } kl. { $time }
time-date-at-zone = { $date } kl. { $time } { $zone }

time-picker-title = Tid
time-picker-hint = Prøv “tomorrow 5pm”, “next monday”, “dec 25” eller “in 2 hours”
time-style-countdown = Nedtælling
time-style-since = Tid siden
time-style-time = Tid
time-style-date = Dato
time-style-date-time = Dato og tid
time-suggest-countdown = Gør det til en nedtælling: { $when }
time-suggest-local = Vis i alles tid: { $when }
