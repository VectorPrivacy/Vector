### ro: machine-drafted, awaiting review by native speakers.

time-relative-now = acum

time-in-seconds = { $count ->
    [one] peste { $count } secundă
    [few] peste { $count } secunde
   *[other] peste { $count } de secunde
}

time-in-minutes = { $count ->
    [one] peste { $count } minut
    [few] peste { $count } minute
   *[other] peste { $count } de minute
}

time-in-hours = { $count ->
    [one] peste { $count } oră
    [few] peste { $count } ore
   *[other] peste { $count } de ore
}

time-in-days = { $count ->
    [one] peste { $count } zi
    [few] peste { $count } zile
   *[other] peste { $count } de zile
}

time-in-months = { $count ->
    [one] peste { $count } lună
    [few] peste { $count } luni
   *[other] peste { $count } de luni
}

time-in-years = { $count ->
    [one] peste { $count } an
    [few] peste { $count } ani
   *[other] peste { $count } de ani
}

time-ago-seconds = { $count ->
    [one] acum { $count } secundă
    [few] acum { $count } secunde
   *[other] acum { $count } de secunde
}

time-ago-minutes = { $count ->
    [one] acum { $count } minut
    [few] acum { $count } minute
   *[other] acum { $count } de minute
}

time-ago-hours = { $count ->
    [one] acum { $count } oră
    [few] acum { $count } ore
   *[other] acum { $count } de ore
}

time-ago-days = { $count ->
    [one] acum { $count } zi
    [few] acum { $count } zile
   *[other] acum { $count } de zile
}
time-ago-weeks = { $count ->
    [one] acum { $count } săptămână
    [few] acum { $count } săptămâni
   *[other] acum { $count } de săptămâni
}

time-ago-months = { $count ->
    [one] acum { $count } lună
    [few] acum { $count } luni
   *[other] acum { $count } de luni
}

time-ago-years = { $count ->
    [one] acum { $count } an
    [few] acum { $count } ani
   *[other] acum { $count } de ani
}

time-date-at = { $date } la { $time }

time-date-at-zone = { $date } la { $time } { $zone }

time-picker-title = Oră

time-picker-hint = Încearcă „tomorrow 5pm”, „next monday”, „dec 25” sau „in 2 hours”

time-style-countdown = Numărătoare inversă

time-style-since = Timp scurs

time-style-time = Oră

time-style-date = Dată

time-style-date-time = Dată și oră

time-suggest-countdown = Fă-o numărătoare inversă: { $when }

time-suggest-local = Arată în ora fiecăruia: { $when }
