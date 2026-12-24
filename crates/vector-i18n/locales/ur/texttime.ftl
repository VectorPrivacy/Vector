### ur: machine-drafted, awaiting review by native speakers.

time-relative-now = ابھی
time-in-seconds = { $count ->
    [one] { $count } سیکنڈ بعد
   *[other] { $count } سیکنڈ بعد
}
time-in-minutes = { $count ->
    [one] { $count } منٹ بعد
   *[other] { $count } منٹ بعد
}
time-in-hours = { $count ->
    [one] { $count } گھنٹے بعد
   *[other] { $count } گھنٹے بعد
}
time-in-days = { $count ->
    [one] { $count } دن بعد
   *[other] { $count } دن بعد
}
time-in-months = { $count ->
    [one] { $count } مہینے بعد
   *[other] { $count } مہینے بعد
}
time-in-years = { $count ->
    [one] { $count } سال بعد
   *[other] { $count } سال بعد
}
time-ago-seconds = { $count ->
    [one] { $count } سیکنڈ پہلے
   *[other] { $count } سیکنڈ پہلے
}
time-ago-minutes = { $count ->
    [one] { $count } منٹ پہلے
   *[other] { $count } منٹ پہلے
}
time-ago-hours = { $count ->
    [one] { $count } گھنٹہ پہلے
   *[other] { $count } گھنٹے پہلے
}
time-ago-days = { $count ->
    [one] { $count } دن پہلے
   *[other] { $count } دن پہلے
}
time-ago-weeks = { $count ->
    [one] { $count } ہفتہ پہلے
   *[other] { $count } ہفتے پہلے
}
time-ago-months = { $count ->
    [one] { $count } مہینہ پہلے
   *[other] { $count } مہینے پہلے
}
time-ago-years = { $count ->
    [one] { $count } سال پہلے
   *[other] { $count } سال پہلے
}

time-date-at = { $date }، { $time }
time-date-at-zone = { $date }، { $time } { $zone }

time-picker-title = وقت
time-picker-hint = انگریزی میں لکھیں، جیسے ”tomorrow 5pm“، ”next monday“، ”dec 25“ یا ”in 2 hours“
time-style-countdown = الٹی گنتی
time-style-since = کتنا وقت گزرا
time-style-time = وقت
time-style-date = تاریخ
time-style-date-time = تاریخ اور وقت
time-suggest-countdown = الٹی گنتی بنائیں: { $when }
time-suggest-local = ہر کسی کو اس کے وقت میں دکھائیں: { $when }
