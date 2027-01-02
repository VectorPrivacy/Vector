### az: machine-drafted, awaiting review by native speakers.

time-relative-now = indi

time-in-seconds = { $count ->
    [one] { $count } saniyə sonra
   *[other] { $count } saniyə sonra
}

time-in-minutes = { $count ->
    [one] { $count } dəqiqə sonra
   *[other] { $count } dəqiqə sonra
}

time-in-hours = { $count ->
    [one] { $count } saat sonra
   *[other] { $count } saat sonra
}

time-in-days = { $count ->
    [one] { $count } gün sonra
   *[other] { $count } gün sonra
}

time-in-months = { $count ->
    [one] { $count } ay sonra
   *[other] { $count } ay sonra
}

time-in-years = { $count ->
    [one] { $count } il sonra
   *[other] { $count } il sonra
}

time-ago-seconds = { $count ->
    [one] { $count } saniyə əvvəl
   *[other] { $count } saniyə əvvəl
}

time-ago-minutes = { $count ->
    [one] { $count } dəqiqə əvvəl
   *[other] { $count } dəqiqə əvvəl
}

time-ago-hours = { $count ->
    [one] { $count } saat əvvəl
   *[other] { $count } saat əvvəl
}

time-ago-days = { $count ->
    [one] { $count } gün əvvəl
   *[other] { $count } gün əvvəl
}

time-ago-weeks = { $count ->
    [one] { $count } həftə əvvəl
   *[other] { $count } həftə əvvəl
}

time-ago-months = { $count ->
    [one] { $count } ay əvvəl
   *[other] { $count } ay əvvəl
}

time-ago-years = { $count ->
    [one] { $count } il əvvəl
   *[other] { $count } il əvvəl
}

time-date-at = { $date }, { $time }

time-date-at-zone = { $date }, { $time } { $zone }

time-picker-title = Vaxt

time-picker-hint = “tomorrow 5pm”, “next monday”, “dec 25” və ya “in 2 hours” yazıb yoxlayın

time-style-countdown = Geri sayım

time-style-since = Keçən vaxt

time-style-time = Saat

time-style-date = Tarix

time-style-date-time = Tarix və saat

time-suggest-countdown = Geri sayım kimi göndər: { $when }

time-suggest-local = Hər kəsə öz vaxtı ilə göstər: { $when }
