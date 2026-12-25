### mk: machine-drafted, awaiting review by native speakers.

time-relative-now = сега

time-in-seconds = { $count ->
    [one] за { $count } секунда
   *[other] за { $count } секунди
}

time-in-minutes = { $count ->
    [one] за { $count } минута
   *[other] за { $count } минути
}

time-in-hours = { $count ->
    [one] за { $count } час
   *[other] за { $count } часа
}

time-in-days = { $count ->
    [one] за { $count } ден
   *[other] за { $count } дена
}

time-in-months = { $count ->
    [one] за { $count } месец
   *[other] за { $count } месеци
}

time-in-years = { $count ->
    [one] за { $count } година
   *[other] за { $count } години
}

time-ago-seconds = { $count ->
    [one] пред { $count } секунда
   *[other] пред { $count } секунди
}

time-ago-minutes = { $count ->
    [one] пред { $count } минута
   *[other] пред { $count } минути
}

time-ago-hours = { $count ->
    [one] пред { $count } час
   *[other] пред { $count } часа
}

time-ago-days = { $count ->
    [one] пред { $count } ден
   *[other] пред { $count } дена
}

time-ago-weeks = { $count ->
    [one] пред { $count } недела
   *[other] пред { $count } недели
}

time-ago-months = { $count ->
    [one] пред { $count } месец
   *[other] пред { $count } месеци
}

time-ago-years = { $count ->
    [one] пред { $count } година
   *[other] пред { $count } години
}

time-date-at = { $date } во { $time }

time-date-at-zone = { $date } во { $time } { $zone }

time-picker-title = Време

time-picker-hint = Пробај „tomorrow 5pm“, „next monday“, „dec 25“ или „in 2 hours“

time-style-countdown = Одбројување

time-style-since = Изминато време

time-style-time = Час

time-style-date = Датум

time-style-date-time = Датум и час

time-suggest-countdown = Претвори во одбројување: { $when }

time-suggest-local = Прикажи според времето на секого: { $when }
