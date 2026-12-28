time-relative-now = сега
time-in-seconds = { $count ->
    [one] след { $count } секунда
   *[other] след { $count } секунди
}
time-in-minutes = { $count ->
    [one] след { $count } минута
   *[other] след { $count } минути
}
time-in-hours = { $count ->
    [one] след { $count } час
   *[other] след { $count } часа
}
time-in-days = { $count ->
    [one] след { $count } ден
   *[other] след { $count } дни
}
time-in-months = { $count ->
    [one] след { $count } месец
   *[other] след { $count } месеца
}
time-in-years = { $count ->
    [one] след { $count } година
   *[other] след { $count } години
}
time-ago-seconds = { $count ->
    [one] преди { $count } секунда
   *[other] преди { $count } секунди
}
time-ago-minutes = { $count ->
    [one] преди { $count } минута
   *[other] преди { $count } минути
}
time-ago-hours = { $count ->
    [one] преди { $count } час
   *[other] преди { $count } часа
}
time-ago-days = { $count ->
    [one] преди { $count } ден
   *[other] преди { $count } дни
}
time-ago-weeks = { $count ->
    [one] преди { $count } седмица
   *[other] преди { $count } седмици
}
time-ago-months = { $count ->
    [one] преди { $count } месец
   *[other] преди { $count } месеца
}
time-ago-years = { $count ->
    [one] преди { $count } година
   *[other] преди { $count } години
}

time-date-at = { $date } в { $time }
time-date-at-zone = { $date } в { $time } { $zone }

time-picker-title = Час
time-picker-hint = Опитай “tomorrow 5pm”, “next monday”, “dec 25” или “in 2 hours”
time-style-countdown = Обратно броене
time-style-since = Изминало време
time-style-time = Час
time-style-date = Дата
time-style-date-time = Дата и час
time-suggest-countdown = Направи го обратно броене: { $when }
time-suggest-local = Покажи в часа на всеки: { $when }
