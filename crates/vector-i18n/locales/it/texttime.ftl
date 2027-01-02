### it: machine-drafted, awaiting review by native speakers.
time-relative-now = adesso
time-in-seconds = { $count ->
    [one] tra { $count } secondo
    [many] tra { $count } di secondi
   *[other] tra { $count } secondi
}
time-in-minutes = { $count ->
    [one] tra { $count } minuto
    [many] tra { $count } di minuti
   *[other] tra { $count } minuti
}
time-in-hours = { $count ->
    [one] tra { $count } ora
    [many] tra { $count } di ore
   *[other] tra { $count } ore
}
time-in-days = { $count ->
    [one] tra { $count } giorno
    [many] tra { $count } di giorni
   *[other] tra { $count } giorni
}
time-in-months = { $count ->
    [one] tra { $count } mese
    [many] tra { $count } di mesi
   *[other] tra { $count } mesi
}
time-in-years = { $count ->
    [one] tra { $count } anno
    [many] tra { $count } di anni
   *[other] tra { $count } anni
}
time-ago-seconds = { $count ->
    [one] { $count } secondo fa
    [many] { $count } di secondi fa
   *[other] { $count } secondi fa
}
time-ago-minutes = { $count ->
    [one] { $count } minuto fa
    [many] { $count } di minuti fa
   *[other] { $count } minuti fa
}
time-ago-hours = { $count ->
    [one] { $count } ora fa
    [many] { $count } di ore fa
   *[other] { $count } ore fa
}
time-ago-days = { $count ->
    [one] { $count } giorno fa
    [many] { $count } di giorni fa
   *[other] { $count } giorni fa
}
time-ago-weeks = { $count ->
    [one] { $count } settimana fa
   *[other] { $count } settimane fa
}
time-ago-months = { $count ->
    [one] { $count } mese fa
    [many] { $count } di mesi fa
   *[other] { $count } mesi fa
}
time-ago-years = { $count ->
    [one] { $count } anno fa
    [many] { $count } di anni fa
   *[other] { $count } anni fa
}
time-date-at = { $date } alle { $time }
time-date-at-zone = { $date } alle { $time } { $zone }
time-picker-title = Ora
time-picker-hint = Prova “tomorrow 5pm”, “next monday”, “dec 25” o “in 2 hours”
time-style-countdown = Conto alla rovescia
time-style-since = Tempo trascorso
time-style-time = Ora
time-style-date = Data
time-style-date-time = Data e ora
time-suggest-countdown = Trasforma in conto alla rovescia: { $when }
time-suggest-local = Mostra nell'ora di ciascuno: { $when }
