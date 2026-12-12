### ur: machine-drafted, awaiting review by native speakers.

time-relative-now = ابھی
time-in-seconds = { $count ->
    [one] { $count } سیکنڈ میں
   *[other] { $count } سیکنڈ میں
}
time-in-minutes = { $count ->
    [one] { $count } منٹ میں
   *[other] { $count } منٹ میں
}
time-in-hours = { $count ->
    [one] { $count } گھنٹے میں
   *[other] { $count } گھنٹے میں
}
time-in-days = { $count ->
    [one] { $count } دن میں
   *[other] { $count } دن میں
}
time-in-months = { $count ->
    [one] { $count } مہینے میں
   *[other] { $count } مہینے میں
}
time-in-years = { $count ->
    [one] { $count } سال میں
   *[other] { $count } سال میں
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
time-ago-months = { $count ->
    [one] { $count } مہینہ پہلے
   *[other] { $count } مہینے پہلے
}
time-ago-years = { $count ->
    [one] { $count } سال پہلے
   *[other] { $count } سال پہلے
}

time-date-at = { $date } کو { $time } بجے
time-date-at-zone = { $date } کو { $time } { $zone } بجے

time-picker-title = وقت
time-picker-hint = “tomorrow 5pm”، “next monday”، “dec 25” یا “in 2 hours” آزمائیں
time-style-countdown = الٹی گنتی
time-style-since = گزرا ہوا وقت
time-style-time = وقت
time-style-date = تاریخ
time-style-date-time = تاریخ اور وقت
time-suggest-countdown = اسے الٹی گنتی بنائیں: { $when }
time-suggest-local = سب کے وقت میں دکھائیں: { $when }
