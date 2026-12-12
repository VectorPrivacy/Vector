### fa: machine-drafted, awaiting review by native speakers.

time-relative-now = اکنون
time-in-seconds = { $count ->
    [one] { $count } ثانیه دیگر
   *[other] { $count } ثانیه دیگر
}
time-in-minutes = { $count ->
    [one] { $count } دقیقه دیگر
   *[other] { $count } دقیقه دیگر
}
time-in-hours = { $count ->
    [one] { $count } ساعت دیگر
   *[other] { $count } ساعت دیگر
}
time-in-days = { $count ->
    [one] { $count } روز دیگر
   *[other] { $count } روز دیگر
}
time-in-months = { $count ->
    [one] { $count } ماه دیگر
   *[other] { $count } ماه دیگر
}
time-in-years = { $count ->
    [one] { $count } سال دیگر
   *[other] { $count } سال دیگر
}
time-ago-seconds = { $count ->
    [one] { $count } ثانیه پیش
   *[other] { $count } ثانیه پیش
}
time-ago-minutes = { $count ->
    [one] { $count } دقیقه پیش
   *[other] { $count } دقیقه پیش
}
time-ago-hours = { $count ->
    [one] { $count } ساعت پیش
   *[other] { $count } ساعت پیش
}
time-ago-days = { $count ->
    [one] { $count } روز پیش
   *[other] { $count } روز پیش
}
time-ago-months = { $count ->
    [one] { $count } ماه پیش
   *[other] { $count } ماه پیش
}
time-ago-years = { $count ->
    [one] { $count } سال پیش
   *[other] { $count } سال پیش
}

time-date-at = { $date } ساعت { $time }
time-date-at-zone = { $date } ساعت { $time } { $zone }

time-picker-title = زمان
time-picker-hint = “tomorrow 5pm”، “next monday”، “dec 25” یا “in 2 hours” را امتحان کنید
time-style-countdown = شمارش معکوس
time-style-since = زمان سپری‌شده
time-style-time = زمان
time-style-date = تاریخ
time-style-date-time = تاریخ و زمان
time-suggest-countdown = تبدیل به شمارش معکوس: { $when }
time-suggest-local = نمایش به وقت هر کس: { $when }
