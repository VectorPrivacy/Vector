### zh-Hant: machine-drafted, awaiting review by native speakers.

time-relative-now = 現在
time-in-seconds = { $count ->
   *[other] { $count } 秒後
}
time-in-minutes = { $count ->
   *[other] { $count } 分鐘後
}
time-in-hours = { $count ->
   *[other] { $count } 小時後
}
time-in-days = { $count ->
   *[other] { $count } 天後
}
time-in-months = { $count ->
   *[other] { $count } 個月後
}
time-in-years = { $count ->
   *[other] { $count } 年後
}
time-ago-seconds = { $count ->
   *[other] { $count } 秒前
}
time-ago-minutes = { $count ->
   *[other] { $count } 分鐘前
}
time-ago-hours = { $count ->
   *[other] { $count } 小時前
}
time-ago-days = { $count ->
   *[other] { $count } 天前
}
time-ago-weeks = { $count } 週前
time-ago-months = { $count ->
   *[other] { $count } 個月前
}
time-ago-years = { $count ->
   *[other] { $count } 年前
}

## A full date and time

time-date-at = { $date } { $time }
time-date-at-zone = { $date } { $time } { $zone }

## The time picker in the composer

time-picker-title = 時間
time-picker-hint = 試試「tomorrow 5pm」、「next monday」、「dec 25」或「in 2 hours」
time-style-countdown = 倒數計時
time-style-since = 已經過時間
time-style-time = 時間
time-style-date = 日期
time-style-date-time = 日期與時間
time-suggest-countdown = 改成倒數計時：{ $when }
time-suggest-local = 改成每個人的當地時間：{ $when }
