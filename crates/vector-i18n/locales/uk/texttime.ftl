### uk: machine-drafted, awaiting review by native speakers.

time-relative-now = зараз
time-in-seconds = { $count ->
    [one] через { $count } секунду
    [few] через { $count } секунди
    [many] через { $count } секунд
   *[other] через { $count } секунди
}
time-in-minutes = { $count ->
    [one] через { $count } хвилину
    [few] через { $count } хвилини
    [many] через { $count } хвилин
   *[other] через { $count } хвилини
}
time-in-hours = { $count ->
    [one] через { $count } годину
    [few] через { $count } години
    [many] через { $count } годин
   *[other] через { $count } години
}
time-in-days = { $count ->
    [one] через { $count } день
    [few] через { $count } дні
    [many] через { $count } днів
   *[other] через { $count } дня
}
time-in-months = { $count ->
    [one] через { $count } місяць
    [few] через { $count } місяці
    [many] через { $count } місяців
   *[other] через { $count } місяця
}
time-in-years = { $count ->
    [one] через { $count } рік
    [few] через { $count } роки
    [many] через { $count } років
   *[other] через { $count } року
}
time-ago-seconds = { $count ->
    [one] { $count } секунду тому
    [few] { $count } секунди тому
    [many] { $count } секунд тому
   *[other] { $count } секунди тому
}
time-ago-minutes = { $count ->
    [one] { $count } хвилину тому
    [few] { $count } хвилини тому
    [many] { $count } хвилин тому
   *[other] { $count } хвилини тому
}
time-ago-hours = { $count ->
    [one] { $count } годину тому
    [few] { $count } години тому
    [many] { $count } годин тому
   *[other] { $count } години тому
}
time-ago-days = { $count ->
    [one] { $count } день тому
    [few] { $count } дні тому
    [many] { $count } днів тому
   *[other] { $count } дня тому
}
time-ago-weeks = { $count ->
    [one] { $count } тиждень тому
    [few] { $count } тижні тому
    [many] { $count } тижнів тому
   *[other] { $count } тижня тому
}
time-ago-months = { $count ->
    [one] { $count } місяць тому
    [few] { $count } місяці тому
    [many] { $count } місяців тому
   *[other] { $count } місяця тому
}
time-ago-years = { $count ->
    [one] { $count } рік тому
    [few] { $count } роки тому
    [many] { $count } років тому
   *[other] { $count } року тому
}

time-date-at = { $date } о { $time }
time-date-at-zone = { $date } о { $time } { $zone }

time-picker-title = Час
time-picker-hint = Спробуйте “tomorrow 5pm”, “next monday”, “dec 25” або “in 2 hours”
time-style-countdown = Зворотний відлік
time-style-since = Час відтоді
time-style-time = Час
time-style-date = Дата
time-style-date-time = Дата й час
time-suggest-countdown = Зробити зворотним відліком: { $when }
time-suggest-local = Показувати за часом кожного: { $when }
