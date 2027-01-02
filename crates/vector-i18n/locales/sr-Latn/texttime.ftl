### sr-Latn: machine-drafted, awaiting review by native speakers.

time-relative-now = sada

time-in-seconds = { $count ->
    [one] za { $count } sekundu
    [few] za { $count } sekunde
   *[other] za { $count } sekundi
}

time-in-minutes = { $count ->
    [one] za { $count } minut
    [few] za { $count } minuta
   *[other] za { $count } minuta
}

time-in-hours = { $count ->
    [one] za { $count } sat
    [few] za { $count } sata
   *[other] za { $count } sati
}

time-in-days = { $count ->
    [one] za { $count } dan
    [few] za { $count } dana
   *[other] za { $count } dana
}

time-in-months = { $count ->
    [one] za { $count } mesec
    [few] za { $count } meseca
   *[other] za { $count } meseci
}

time-in-years = { $count ->
    [one] za { $count } godinu
    [few] za { $count } godine
   *[other] za { $count } godina
}

time-ago-seconds = { $count ->
    [one] pre { $count } sekundu
    [few] pre { $count } sekunde
   *[other] pre { $count } sekundi
}

time-ago-minutes = { $count ->
    [one] pre { $count } minut
    [few] pre { $count } minuta
   *[other] pre { $count } minuta
}

time-ago-hours = { $count ->
    [one] pre { $count } sat
    [few] pre { $count } sata
   *[other] pre { $count } sati
}

time-ago-days = { $count ->
    [one] pre { $count } dan
    [few] pre { $count } dana
   *[other] pre { $count } dana
}

time-ago-weeks = { $count ->
    [one] pre { $count } nedelju
    [few] pre { $count } nedelje
   *[other] pre { $count } nedelja
}

time-ago-months = { $count ->
    [one] pre { $count } mesec
    [few] pre { $count } meseca
   *[other] pre { $count } meseci
}

time-ago-years = { $count ->
    [one] pre { $count } godinu
    [few] pre { $count } godine
   *[other] pre { $count } godina
}

time-date-at = { $date } u { $time }

time-date-at-zone = { $date } u { $time } { $zone }

time-picker-title = Vreme

time-picker-hint = Probaj „tomorrow 5pm”, „next monday”, „dec 25” ili „in 2 hours”

time-style-countdown = Odbrojavanje

time-style-since = Proteklo vreme

time-style-time = Vreme

time-style-date = Datum

time-style-date-time = Datum i vreme

time-suggest-countdown = Pretvori u odbrojavanje: { $when }

time-suggest-local = Prikaži svakome po njegovom vremenu: { $when }
