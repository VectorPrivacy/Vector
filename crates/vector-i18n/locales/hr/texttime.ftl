### Vremena upisana u poruke, prikazana u vremenskoj zoni svakog čitatelja.

## Koliko je vrijeme daleko

time-relative-now = sada
time-in-seconds = { $count ->
    [one] za { $count } sekundu
    [few] za { $count } sekunde
   *[other] za { $count } sekundi
}
time-in-minutes = { $count ->
    [one] za { $count } minutu
    [few] za { $count } minute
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
    [one] za { $count } mjesec
    [few] za { $count } mjeseca
   *[other] za { $count } mjeseci
}
time-in-years = { $count ->
    [one] za { $count } godinu
    [few] za { $count } godine
   *[other] za { $count } godina
}
time-ago-seconds = { $count ->
    [one] prije { $count } sekundu
    [few] prije { $count } sekunde
   *[other] prije { $count } sekundi
}
time-ago-minutes = { $count ->
    [one] prije { $count } minutu
    [few] prije { $count } minute
   *[other] prije { $count } minuta
}
time-ago-hours = { $count ->
    [one] prije { $count } sat
    [few] prije { $count } sata
   *[other] prije { $count } sati
}
time-ago-days = { $count ->
    [one] prije { $count } dan
    [few] prije { $count } dana
   *[other] prije { $count } dana
}
time-ago-weeks = { $count ->
    [one] prije { $count } tjedan
    [few] prije { $count } tjedna
   *[other] prije { $count } tjedana
}
time-ago-months = { $count ->
    [one] prije { $count } mjesec
    [few] prije { $count } mjeseca
   *[other] prije { $count } mjeseci
}
time-ago-years = { $count ->
    [one] prije { $count } godinu
    [few] prije { $count } godine
   *[other] prije { $count } godina
}

## Puni datum i vrijeme

time-date-at = { $date } u { $time }
time-date-at-zone = { $date } u { $time } { $zone }

## Odabir vremena u polju za pisanje poruke

time-picker-title = Vrijeme
time-picker-hint = Pokušaj „tomorrow 5pm”, „next monday”, „dec 25” ili „in 2 hours”
time-style-countdown = Odbrojavanje
time-style-since = Proteklo vrijeme
time-style-time = Vrijeme
time-style-date = Datum
time-style-date-time = Datum i vrijeme
time-suggest-countdown = Pretvori u odbrojavanje: { $when }
time-suggest-local = Prikaži u vremenu svakoga: { $when }
