### ru: machine-drafted, awaiting review by native speakers.

## How far away a time is

time-relative-now = сейчас
time-in-seconds = { $count ->
    [one] через { $count } секунду
    [few] через { $count } секунды
    [many] через { $count } секунд
   *[other] через { $count } секунды
}
time-in-minutes = { $count ->
    [one] через { $count } минуту
    [few] через { $count } минуты
    [many] через { $count } минут
   *[other] через { $count } минуты
}
time-in-hours = { $count ->
    [one] через { $count } час
    [few] через { $count } часа
    [many] через { $count } часов
   *[other] через { $count } часа
}
time-in-days = { $count ->
    [one] через { $count } день
    [few] через { $count } дня
    [many] через { $count } дней
   *[other] через { $count } дня
}
time-in-months = { $count ->
    [one] через { $count } месяц
    [few] через { $count } месяца
    [many] через { $count } месяцев
   *[other] через { $count } месяца
}
time-in-years = { $count ->
    [one] через { $count } год
    [few] через { $count } года
    [many] через { $count } лет
   *[other] через { $count } года
}
time-ago-seconds = { $count ->
    [one] { $count } секунду назад
    [few] { $count } секунды назад
    [many] { $count } секунд назад
   *[other] { $count } секунды назад
}
time-ago-minutes = { $count ->
    [one] { $count } минуту назад
    [few] { $count } минуты назад
    [many] { $count } минут назад
   *[other] { $count } минуты назад
}
time-ago-hours = { $count ->
    [one] { $count } час назад
    [few] { $count } часа назад
    [many] { $count } часов назад
   *[other] { $count } часа назад
}
time-ago-days = { $count ->
    [one] { $count } день назад
    [few] { $count } дня назад
    [many] { $count } дней назад
   *[other] { $count } дня назад
}
time-ago-weeks = { $count ->
    [one] { $count } неделю назад
    [few] { $count } недели назад
    [many] { $count } недель назад
   *[other] { $count } недели назад
}
time-ago-months = { $count ->
    [one] { $count } месяц назад
    [few] { $count } месяца назад
    [many] { $count } месяцев назад
   *[other] { $count } месяца назад
}
time-ago-years = { $count ->
    [one] { $count } год назад
    [few] { $count } года назад
    [many] { $count } лет назад
   *[other] { $count } года назад
}

## A full date and time

time-date-at = { $date } в { $time }
time-date-at-zone = { $date } в { $time } { $zone }

## The time picker in the composer

time-picker-title = Время
time-picker-hint = Пишите по-английски: «tomorrow 5pm», «next monday», «dec 25» или «in 2 hours»
time-style-countdown = Обратный отсчёт
time-style-since = Сколько прошло
time-style-time = Время
time-style-date = Дата
time-style-date-time = Дата и время
time-suggest-countdown = Показать обратный отсчёт: { $when }
time-suggest-local = Показать каждому его местное время: { $when }
