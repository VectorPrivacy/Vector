### de: machine-drafted, awaiting review by native speakers.

time-relative-now = jetzt
time-in-seconds = { $count ->
    [one] in { $count } Sekunde
   *[other] in { $count } Sekunden
}
time-in-minutes = { $count ->
    [one] in { $count } Minute
   *[other] in { $count } Minuten
}
time-in-hours = { $count ->
    [one] in { $count } Stunde
   *[other] in { $count } Stunden
}
time-in-days = { $count ->
    [one] in { $count } Tag
   *[other] in { $count } Tagen
}
time-in-months = { $count ->
    [one] in { $count } Monat
   *[other] in { $count } Monaten
}
time-in-years = { $count ->
    [one] in { $count } Jahr
   *[other] in { $count } Jahren
}
time-ago-seconds = { $count ->
    [one] vor { $count } Sekunde
   *[other] vor { $count } Sekunden
}
time-ago-minutes = { $count ->
    [one] vor { $count } Minute
   *[other] vor { $count } Minuten
}
time-ago-hours = { $count ->
    [one] vor { $count } Stunde
   *[other] vor { $count } Stunden
}
time-ago-days = { $count ->
    [one] vor { $count } Tag
   *[other] vor { $count } Tagen
}
time-ago-weeks = { $count ->
    [one] vor { $count } Woche
   *[other] vor { $count } Wochen
}
time-ago-months = { $count ->
    [one] vor { $count } Monat
   *[other] vor { $count } Monaten
}
time-ago-years = { $count ->
    [one] vor { $count } Jahr
   *[other] vor { $count } Jahren
}
time-date-at = { $date } um { $time }
time-date-at-zone = { $date } um { $time } { $zone }
time-picker-title = Zeit
time-picker-hint = Probiere „tomorrow 5pm“, „next monday“, „dec 25“ oder „in 2 hours“
time-style-countdown = Countdown
time-style-since = Vergangene Zeit
time-style-time = Zeit
time-style-date = Datum
time-style-date-time = Datum und Uhrzeit
time-suggest-countdown = Als Countdown anzeigen: { $when }
time-suggest-local = Allen in ihrer Zeitzone anzeigen: { $when }
