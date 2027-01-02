time-relative-now = teraz
time-in-seconds = { $count ->
    [one] o { $count } sekundu
    [few] o { $count } sekundy
    [many] o { $count } sekundy
   *[other] o { $count } sekúnd
}
time-in-minutes = { $count ->
    [one] o { $count } minútu
    [few] o { $count } minúty
    [many] o { $count } minúty
   *[other] o { $count } minút
}
time-in-hours = { $count ->
    [one] o { $count } hodinu
    [few] o { $count } hodiny
    [many] o { $count } hodiny
   *[other] o { $count } hodín
}
time-in-days = { $count ->
    [one] o { $count } deň
    [few] o { $count } dni
    [many] o { $count } dňa
   *[other] o { $count } dní
}
time-in-months = { $count ->
    [one] o { $count } mesiac
    [few] o { $count } mesiace
    [many] o { $count } mesiaca
   *[other] o { $count } mesiacov
}
time-in-years = { $count ->
    [one] o { $count } rok
    [few] o { $count } roky
    [many] o { $count } roka
   *[other] o { $count } rokov
}
time-ago-seconds = { $count ->
    [one] pred { $count } sekundou
    [few] pred { $count } sekundami
    [many] pred { $count } sekundy
   *[other] pred { $count } sekundami
}
time-ago-minutes = { $count ->
    [one] pred { $count } minútou
    [few] pred { $count } minútami
    [many] pred { $count } minúty
   *[other] pred { $count } minútami
}
time-ago-hours = { $count ->
    [one] pred { $count } hodinou
    [few] pred { $count } hodinami
    [many] pred { $count } hodiny
   *[other] pred { $count } hodinami
}
time-ago-days = { $count ->
    [one] pred { $count } dňom
    [few] pred { $count } dňami
    [many] pred { $count } dňa
   *[other] pred { $count } dňami
}
time-ago-weeks = { $count ->
    [one] pred { $count } týždňom
    [few] pred { $count } týždňami
    [many] pred { $count } týždňa
   *[other] pred { $count } týždňami
}
time-ago-months = { $count ->
    [one] pred { $count } mesiacom
    [few] pred { $count } mesiacmi
    [many] pred { $count } mesiaca
   *[other] pred { $count } mesiacmi
}
time-ago-years = { $count ->
    [one] pred { $count } rokom
    [few] pred { $count } rokmi
    [many] pred { $count } roka
   *[other] pred { $count } rokmi
}

time-date-at = { $date } o { $time }
time-date-at-zone = { $date } o { $time } { $zone }

time-picker-title = Čas
time-picker-hint = Skús “tomorrow 5pm”, “next monday”, “dec 25” alebo “in 2 hours”
time-style-countdown = Odpočítavanie
time-style-since = Čas od
time-style-time = Čas
time-style-date = Dátum
time-style-date-time = Dátum a čas
time-suggest-countdown = Zmeniť na odpočítavanie: { $when }
time-suggest-local = Zobraziť v čase každého: { $when }
