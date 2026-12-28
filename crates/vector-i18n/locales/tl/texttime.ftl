### tl: machine-drafted, awaiting review by native speakers.

time-relative-now = ngayon
time-in-seconds = { $count ->
    [one] sa loob ng { $count } segundo
   *[other] sa loob ng { $count } segundo
}
time-in-minutes = { $count ->
    [one] sa loob ng { $count } minuto
   *[other] sa loob ng { $count } minuto
}
time-in-hours = { $count ->
    [one] sa loob ng { $count } oras
   *[other] sa loob ng { $count } oras
}
time-in-days = { $count ->
    [one] sa loob ng { $count } araw
   *[other] sa loob ng { $count } araw
}
time-in-months = { $count ->
    [one] sa loob ng { $count } buwan
   *[other] sa loob ng { $count } buwan
}
time-in-years = { $count ->
    [one] sa loob ng { $count } taon
   *[other] sa loob ng { $count } taon
}
time-ago-seconds = { $count ->
    [one] { $count } segundo ang nakalipas
   *[other] { $count } segundo ang nakalipas
}
time-ago-minutes = { $count ->
    [one] { $count } minuto ang nakalipas
   *[other] { $count } minuto ang nakalipas
}
time-ago-hours = { $count ->
    [one] { $count } oras ang nakalipas
   *[other] { $count } oras ang nakalipas
}
time-ago-days = { $count ->
    [one] { $count } araw ang nakalipas
   *[other] { $count } araw ang nakalipas
}
time-ago-weeks = { $count ->
    [one] { $count } linggo ang nakalipas
   *[other] { $count } linggo ang nakalipas
}
time-ago-months = { $count ->
    [one] { $count } buwan ang nakalipas
   *[other] { $count } buwan ang nakalipas
}
time-ago-years = { $count ->
    [one] { $count } taon ang nakalipas
   *[other] { $count } taon ang nakalipas
}

time-date-at = { $date } ng { $time }
time-date-at-zone = { $date } ng { $time } { $zone }

time-picker-title = Oras
time-picker-hint = Subukan ang “tomorrow 5pm”, “next monday”, “dec 25” o “in 2 hours”
time-style-countdown = Countdown
time-style-since = Oras mula noon
time-style-time = Oras
time-style-date = Petsa
time-style-date-time = Petsa at oras
time-suggest-countdown = Gawing countdown: { $when }
time-suggest-local = Ipakita sa oras ng bawat isa: { $when }
