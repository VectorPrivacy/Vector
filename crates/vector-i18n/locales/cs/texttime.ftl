### cs: machine-drafted, awaiting review by native speakers.

time-relative-now = právě teď

time-in-seconds = { $count ->
    [one] za { $count } sekundu
    [few] za { $count } sekundy
    [many] za { $count } sekundy
   *[other] za { $count } sekund
}

time-in-minutes = { $count ->
    [one] za { $count } minutu
    [few] za { $count } minuty
    [many] za { $count } minuty
   *[other] za { $count } minut
}

time-in-hours = { $count ->
    [one] za { $count } hodinu
    [few] za { $count } hodiny
    [many] za { $count } hodiny
   *[other] za { $count } hodin
}

time-in-days = { $count ->
    [one] za { $count } den
    [few] za { $count } dny
    [many] za { $count } dne
   *[other] za { $count } dnů
}

time-in-months = { $count ->
    [one] za { $count } měsíc
    [few] za { $count } měsíce
    [many] za { $count } měsíce
   *[other] za { $count } měsíců
}

time-in-years = { $count ->
    [one] za { $count } rok
    [few] za { $count } roky
    [many] za { $count } roku
   *[other] za { $count } let
}

time-ago-seconds = { $count ->
    [one] před { $count } sekundou
    [few] před { $count } sekundami
    [many] před { $count } sekundy
   *[other] před { $count } sekundami
}

time-ago-minutes = { $count ->
    [one] před { $count } minutou
    [few] před { $count } minutami
    [many] před { $count } minuty
   *[other] před { $count } minutami
}

time-ago-hours = { $count ->
    [one] před { $count } hodinou
    [few] před { $count } hodinami
    [many] před { $count } hodiny
   *[other] před { $count } hodinami
}

time-ago-days = { $count ->
    [one] před { $count } dnem
    [few] před { $count } dny
    [many] před { $count } dne
   *[other] před { $count } dny
}
time-ago-weeks = { $count ->
    [one] před { $count } týdnem
    [few] před { $count } týdny
    [many] před { $count } týdne
   *[other] před { $count } týdny
}

time-ago-months = { $count ->
    [one] před { $count } měsícem
    [few] před { $count } měsíci
    [many] před { $count } měsíce
   *[other] před { $count } měsíci
}

time-ago-years = { $count ->
    [one] před { $count } rokem
    [few] před { $count } lety
    [many] před { $count } roku
   *[other] před { $count } lety
}

time-date-at = { $date } v { $time }

time-date-at-zone = { $date } v { $time } { $zone }

time-picker-title = Čas

time-picker-hint = Zkus „tomorrow 5pm“, „next monday“, „dec 25“ nebo „in 2 hours“

time-style-countdown = Odpočet

time-style-since = Uplynulý čas

time-style-time = Čas

time-style-date = Datum

time-style-date-time = Datum a čas

time-suggest-countdown = Udělat odpočet: { $when }

time-suggest-local = Zobrazit v čase každého: { $when }
