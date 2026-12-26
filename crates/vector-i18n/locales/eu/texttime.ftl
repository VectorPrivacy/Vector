### eu: machine-drafted, awaiting review by native speakers.

time-relative-now = orain

time-in-seconds = { $count ->
    [one] segundo bat barru
   *[other] { $count } segundo barru
}

time-in-minutes = { $count ->
    [one] minutu bat barru
   *[other] { $count } minutu barru
}

time-in-hours = { $count ->
    [one] ordubete barru
   *[other] { $count } ordu barru
}

time-in-days = { $count ->
    [one] egun bat barru
   *[other] { $count } egun barru
}

time-in-months = { $count ->
    [one] hilabete barru
   *[other] { $count } hilabete barru
}

time-in-years = { $count ->
    [one] urtebete barru
   *[other] { $count } urte barru
}

time-ago-seconds = { $count ->
    [one] duela segundo bat
   *[other] duela { $count } segundo
}

time-ago-minutes = { $count ->
    [one] duela minutu bat
   *[other] duela { $count } minutu
}

time-ago-hours = { $count ->
    [one] duela ordubete
   *[other] duela { $count } ordu
}

time-ago-days = { $count ->
    [one] duela egun bat
   *[other] duela { $count } egun
}

time-ago-weeks = { $count ->
    [one] duela astebete
   *[other] duela { $count } aste
}

time-ago-months = { $count ->
    [one] duela hilabete
   *[other] duela { $count } hilabete
}

time-ago-years = { $count ->
    [one] duela urtebete
   *[other] duela { $count } urte
}

time-date-at = { $date }, { $time }

time-date-at-zone = { $date }, { $time } ({ $zone })

time-picker-title = Ordua

time-picker-hint = Probatu hauek: “tomorrow 5pm”, “next monday”, “dec 25” edo “in 2 hours”

time-style-countdown = Atzerako kontaketa

time-style-since = Igarotako denbora

time-style-time = Ordua

time-style-date = Data

time-style-date-time = Data eta ordua

time-suggest-countdown = Bihurtu atzerako kontaketa: { $when }

time-suggest-local = Erakutsi bakoitzaren orduan: { $when }
