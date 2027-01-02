### sr: machine-drafted, awaiting review by native speakers.

time-relative-now = сада

time-in-seconds = { $count ->
    [one] за { $count } секунду
    [few] за { $count } секунде
   *[other] за { $count } секунди
}

time-in-minutes = { $count ->
    [one] за { $count } минут
    [few] за { $count } минута
   *[other] за { $count } минута
}

time-in-hours = { $count ->
    [one] за { $count } сат
    [few] за { $count } сата
   *[other] за { $count } сати
}

time-in-days = { $count ->
    [one] за { $count } дан
    [few] за { $count } дана
   *[other] за { $count } дана
}

time-in-months = { $count ->
    [one] за { $count } месец
    [few] за { $count } месеца
   *[other] за { $count } месеци
}

time-in-years = { $count ->
    [one] за { $count } годину
    [few] за { $count } године
   *[other] за { $count } година
}

time-ago-seconds = { $count ->
    [one] пре { $count } секунду
    [few] пре { $count } секунде
   *[other] пре { $count } секунди
}

time-ago-minutes = { $count ->
    [one] пре { $count } минут
    [few] пре { $count } минута
   *[other] пре { $count } минута
}

time-ago-hours = { $count ->
    [one] пре { $count } сат
    [few] пре { $count } сата
   *[other] пре { $count } сати
}

time-ago-days = { $count ->
    [one] пре { $count } дан
    [few] пре { $count } дана
   *[other] пре { $count } дана
}

time-ago-weeks = { $count ->
    [one] пре { $count } недељу
    [few] пре { $count } недеље
   *[other] пре { $count } недеља
}

time-ago-months = { $count ->
    [one] пре { $count } месец
    [few] пре { $count } месеца
   *[other] пре { $count } месеци
}

time-ago-years = { $count ->
    [one] пре { $count } годину
    [few] пре { $count } године
   *[other] пре { $count } година
}

time-date-at = { $date } у { $time }

time-date-at-zone = { $date } у { $time } { $zone }

time-picker-title = Време

time-picker-hint = Пробај „tomorrow 5pm”, „next monday”, „dec 25” или „in 2 hours”

time-style-countdown = Одбројавање

time-style-since = Протекло време

time-style-time = Време

time-style-date = Датум

time-style-date-time = Датум и време

time-suggest-countdown = Претвори у одбројавање: { $when }

time-suggest-local = Прикажи свакоме по његовом времену: { $when }
