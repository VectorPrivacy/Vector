### hu: machine-drafted, awaiting review by native speakers.

time-relative-now = most

time-in-seconds = { $count ->
    [one] { $count } másodperc múlva
   *[other] { $count } másodperc múlva
}

time-in-minutes = { $count ->
    [one] { $count } perc múlva
   *[other] { $count } perc múlva
}

time-in-hours = { $count ->
    [one] { $count } óra múlva
   *[other] { $count } óra múlva
}

time-in-days = { $count ->
    [one] { $count } nap múlva
   *[other] { $count } nap múlva
}

time-in-months = { $count ->
    [one] { $count } hónap múlva
   *[other] { $count } hónap múlva
}

time-in-years = { $count ->
    [one] { $count } év múlva
   *[other] { $count } év múlva
}

time-ago-seconds = { $count ->
    [one] { $count } másodperce
   *[other] { $count } másodperce
}

time-ago-minutes = { $count ->
    [one] { $count } perce
   *[other] { $count } perce
}

time-ago-hours = { $count ->
    [one] { $count } órája
   *[other] { $count } órája
}

time-ago-days = { $count ->
    [one] { $count } napja
   *[other] { $count } napja
}
time-ago-weeks = { $count ->
    [one] { $count } hete
   *[other] { $count } hete
}

time-ago-months = { $count ->
    [one] { $count } hónapja
   *[other] { $count } hónapja
}

time-ago-years = { $count ->
    [one] { $count } éve
   *[other] { $count } éve
}

time-date-at = { $date }, { $time }

time-date-at-zone = { $date }, { $time } { $zone }

time-picker-title = Idő

time-picker-hint = Próbáld ki: „tomorrow 5pm”, „next monday”, „dec 25” vagy „in 2 hours”

time-style-countdown = Visszaszámlálás

time-style-since = Eltelt idő

time-style-time = Időpont

time-style-date = Dátum

time-style-date-time = Dátum és idő

time-suggest-countdown = Visszaszámlálás legyen: { $when }

time-suggest-local = Mindenkinek a saját idejében: { $when }
