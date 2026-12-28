### pl: machine-drafted, awaiting review by native speakers.

time-relative-now = teraz
time-in-seconds = { $count ->
    [one] za { $count } sekundę
    [few] za { $count } sekundy
    [many] za { $count } sekund
   *[other] za { $count } sekundy
}
time-in-minutes = { $count ->
    [one] za { $count } minutę
    [few] za { $count } minuty
    [many] za { $count } minut
   *[other] za { $count } minuty
}
time-in-hours = { $count ->
    [one] za { $count } godzinę
    [few] za { $count } godziny
    [many] za { $count } godzin
   *[other] za { $count } godziny
}
time-in-days = { $count ->
    [one] za { $count } dzień
    [few] za { $count } dni
    [many] za { $count } dni
   *[other] za { $count } dnia
}
time-in-months = { $count ->
    [one] za { $count } miesiąc
    [few] za { $count } miesiące
    [many] za { $count } miesięcy
   *[other] za { $count } miesiąca
}
time-in-years = { $count ->
    [one] za { $count } rok
    [few] za { $count } lata
    [many] za { $count } lat
   *[other] za { $count } roku
}
time-ago-seconds = { $count ->
    [one] { $count } sekundę temu
    [few] { $count } sekundy temu
    [many] { $count } sekund temu
   *[other] { $count } sekundy temu
}
time-ago-minutes = { $count ->
    [one] { $count } minutę temu
    [few] { $count } minuty temu
    [many] { $count } minut temu
   *[other] { $count } minuty temu
}
time-ago-hours = { $count ->
    [one] { $count } godzinę temu
    [few] { $count } godziny temu
    [many] { $count } godzin temu
   *[other] { $count } godziny temu
}
time-ago-days = { $count ->
    [one] { $count } dzień temu
    [few] { $count } dni temu
    [many] { $count } dni temu
   *[other] { $count } dnia temu
}
time-ago-weeks = { $count ->
    [one] { $count } tydzień temu
    [few] { $count } tygodnie temu
    [many] { $count } tygodni temu
   *[other] { $count } tygodnia temu
}
time-ago-months = { $count ->
    [one] { $count } miesiąc temu
    [few] { $count } miesiące temu
    [many] { $count } miesięcy temu
   *[other] { $count } miesiąca temu
}
time-ago-years = { $count ->
    [one] { $count } rok temu
    [few] { $count } lata temu
    [many] { $count } lat temu
   *[other] { $count } roku temu
}

time-date-at = { $date } o { $time }
time-date-at-zone = { $date } o { $time } { $zone }

time-picker-title = Czas
time-picker-hint = Spróbuj „tomorrow 5pm”, „next monday”, „dec 25” lub „in 2 hours”
time-style-countdown = Odliczanie
time-style-since = Czas od
time-style-time = Czas
time-style-date = Data
time-style-date-time = Data i godzina
time-suggest-countdown = Zamień na odliczanie: { $when }
time-suggest-local = Pokaż w czasie każdego: { $when }
