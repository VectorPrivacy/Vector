### lv: machine-drafted, awaiting review by native speakers.

time-relative-now = tagad

time-in-seconds = { $count ->
    [zero] pēc { $count } sekundēm
    [one] pēc { $count } sekundes
   *[other] pēc { $count } sekundēm
}

time-in-minutes = { $count ->
    [zero] pēc { $count } minūtēm
    [one] pēc { $count } minūtes
   *[other] pēc { $count } minūtēm
}

time-in-hours = { $count ->
    [zero] pēc { $count } stundām
    [one] pēc { $count } stundas
   *[other] pēc { $count } stundām
}

time-in-days = { $count ->
    [zero] pēc { $count } dienām
    [one] pēc { $count } dienas
   *[other] pēc { $count } dienām
}

time-in-months = { $count ->
    [zero] pēc { $count } mēnešiem
    [one] pēc { $count } mēneša
   *[other] pēc { $count } mēnešiem
}

time-in-years = { $count ->
    [zero] pēc { $count } gadiem
    [one] pēc { $count } gada
   *[other] pēc { $count } gadiem
}

time-ago-seconds = { $count ->
    [zero] pirms { $count } sekundēm
    [one] pirms { $count } sekundes
   *[other] pirms { $count } sekundēm
}

time-ago-minutes = { $count ->
    [zero] pirms { $count } minūtēm
    [one] pirms { $count } minūtes
   *[other] pirms { $count } minūtēm
}

time-ago-hours = { $count ->
    [zero] pirms { $count } stundām
    [one] pirms { $count } stundas
   *[other] pirms { $count } stundām
}

time-ago-days = { $count ->
    [zero] pirms { $count } dienām
    [one] pirms { $count } dienas
   *[other] pirms { $count } dienām
}

time-ago-weeks = { $count ->
    [zero] pirms { $count } nedēļām
    [one] pirms { $count } nedēļas
   *[other] pirms { $count } nedēļām
}

time-ago-months = { $count ->
    [zero] pirms { $count } mēnešiem
    [one] pirms { $count } mēneša
   *[other] pirms { $count } mēnešiem
}

time-ago-years = { $count ->
    [zero] pirms { $count } gadiem
    [one] pirms { $count } gada
   *[other] pirms { $count } gadiem
}

time-date-at = { $date } plkst. { $time }

time-date-at-zone = { $date } plkst. { $time } { $zone }

time-picker-title = Laiks

time-picker-hint = Raksti angliski, piemēram, „tomorrow 5pm”, „next monday”, „dec 25” vai „in 2 hours”

time-style-countdown = Laika atskaite

time-style-since = Cik laika pagājis

time-style-time = Laiks

time-style-date = Datums

time-style-date-time = Datums un laiks

time-suggest-countdown = Pārvērst par laika atskaiti: { $when }

time-suggest-local = Rādīt katram savā laikā: { $when }
