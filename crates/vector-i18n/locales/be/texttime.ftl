### be: machine-drafted, awaiting review by native speakers.

time-relative-now = цяпер

time-in-seconds = { $count ->
    [one] праз { $count } секунду
    [few] праз { $count } секунды
    [many] праз { $count } секунд
   *[other] праз { $count } секунды
}

time-in-minutes = { $count ->
    [one] праз { $count } хвіліну
    [few] праз { $count } хвіліны
    [many] праз { $count } хвілін
   *[other] праз { $count } хвіліны
}

time-in-hours = { $count ->
    [one] праз { $count } гадзіну
    [few] праз { $count } гадзіны
    [many] праз { $count } гадзін
   *[other] праз { $count } гадзіны
}

time-in-days = { $count ->
    [one] праз { $count } дзень
    [few] праз { $count } дні
    [many] праз { $count } дзён
   *[other] праз { $count } дня
}

time-in-months = { $count ->
    [one] праз { $count } месяц
    [few] праз { $count } месяцы
    [many] праз { $count } месяцаў
   *[other] праз { $count } месяца
}

time-in-years = { $count ->
    [one] праз { $count } год
    [few] праз { $count } гады
    [many] праз { $count } гадоў
   *[other] праз { $count } года
}

time-ago-seconds = { $count ->
    [one] { $count } секунду таму
    [few] { $count } секунды таму
    [many] { $count } секунд таму
   *[other] { $count } секунды таму
}

time-ago-minutes = { $count ->
    [one] { $count } хвіліну таму
    [few] { $count } хвіліны таму
    [many] { $count } хвілін таму
   *[other] { $count } хвіліны таму
}

time-ago-hours = { $count ->
    [one] { $count } гадзіну таму
    [few] { $count } гадзіны таму
    [many] { $count } гадзін таму
   *[other] { $count } гадзіны таму
}

time-ago-days = { $count ->
    [one] { $count } дзень таму
    [few] { $count } дні таму
    [many] { $count } дзён таму
   *[other] { $count } дня таму
}

time-ago-weeks = { $count ->
    [one] { $count } тыдзень таму
    [few] { $count } тыдні таму
    [many] { $count } тыдняў таму
   *[other] { $count } тыдня таму
}

time-ago-months = { $count ->
    [one] { $count } месяц таму
    [few] { $count } месяцы таму
    [many] { $count } месяцаў таму
   *[other] { $count } месяца таму
}

time-ago-years = { $count ->
    [one] { $count } год таму
    [few] { $count } гады таму
    [many] { $count } гадоў таму
   *[other] { $count } года таму
}

time-date-at = { $date }, { $time }

time-date-at-zone = { $date }, { $time } { $zone }

time-picker-title = Час

time-picker-hint = Паспрабуйце «tomorrow 5pm», «next monday», «dec 25» або «in 2 hours»

time-style-countdown = Зваротны адлік

time-style-since = Колькі часу прайшло

time-style-time = Час

time-style-date = Дата

time-style-date-time = Дата і час

time-suggest-countdown = Уставіць зваротны адлік: { $when }

time-suggest-local = Паказаць кожнаму ў мясцовым часе: { $when }
