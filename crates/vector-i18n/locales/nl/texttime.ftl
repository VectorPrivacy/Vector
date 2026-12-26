### nl: machine-drafted, awaiting review by native speakers.

## How far away a time is

time-relative-now = nu
time-in-seconds = { $count ->
    [one] over { $count } seconde
   *[other] over { $count } seconden
}
time-in-minutes = { $count ->
    [one] over { $count } minuut
   *[other] over { $count } minuten
}
time-in-hours = { $count ->
    [one] over { $count } uur
   *[other] over { $count } uur
}
time-in-days = { $count ->
    [one] over { $count } dag
   *[other] over { $count } dagen
}
time-in-months = { $count ->
    [one] over { $count } maand
   *[other] over { $count } maanden
}
time-in-years = { $count ->
    [one] over { $count } jaar
   *[other] over { $count } jaar
}
time-ago-seconds = { $count ->
    [one] { $count } seconde geleden
   *[other] { $count } seconden geleden
}
time-ago-minutes = { $count ->
    [one] { $count } minuut geleden
   *[other] { $count } minuten geleden
}
time-ago-hours = { $count ->
    [one] { $count } uur geleden
   *[other] { $count } uur geleden
}
time-ago-days = { $count ->
    [one] { $count } dag geleden
   *[other] { $count } dagen geleden
}
time-ago-weeks = { $count ->
    [one] { $count } week geleden
   *[other] { $count } weken geleden
}
time-ago-months = { $count ->
    [one] { $count } maand geleden
   *[other] { $count } maanden geleden
}
time-ago-years = { $count ->
    [one] { $count } jaar geleden
   *[other] { $count } jaar geleden
}

## A full date and time

time-date-at = { $date } om { $time }
time-date-at-zone = { $date } om { $time } { $zone }

## The time picker in the composer

time-picker-title = Tijd
time-picker-hint = Probeer ‘tomorrow 5pm’, ‘next monday’, ‘dec 25’ of ‘in 2 hours’
time-style-countdown = Aftellen
time-style-since = Tijd sinds
time-style-time = Tijd
time-style-date = Datum
time-style-date-time = Datum en tijd
time-suggest-countdown = Aftellen maken: { $when }
time-suggest-local = Tonen in ieders eigen tijd: { $when }
