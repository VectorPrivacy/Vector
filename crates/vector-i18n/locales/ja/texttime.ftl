### ja: machine-drafted, awaiting review by native speakers.
time-relative-now = 今
time-in-seconds = { $count ->
   *[other] { $count }秒後
}
time-in-minutes = { $count ->
   *[other] { $count }分後
}
time-in-hours = { $count ->
   *[other] { $count }時間後
}
time-in-days = { $count ->
   *[other] { $count }日後
}
time-in-months = { $count ->
   *[other] { $count }か月後
}
time-in-years = { $count ->
   *[other] { $count }年後
}
time-ago-seconds = { $count ->
   *[other] { $count }秒前
}
time-ago-minutes = { $count ->
   *[other] { $count }分前
}
time-ago-hours = { $count ->
   *[other] { $count }時間前
}
time-ago-days = { $count ->
   *[other] { $count }日前
}
time-ago-months = { $count ->
   *[other] { $count }か月前
}
time-ago-years = { $count ->
   *[other] { $count }年前
}
time-date-at = { $date } { $time }
time-date-at-zone = { $date } { $time } { $zone }
time-picker-title = 時刻
time-picker-hint = 「tomorrow 5pm」「next monday」「dec 25」「in 2 hours」のように入力してみてください
time-style-countdown = カウントダウン
time-style-since = 経過時間
time-style-time = 時刻
time-style-date = 日付
time-style-date-time = 日付と時刻
time-suggest-countdown = カウントダウンにする：{ $when }
time-suggest-local = 全員の現地時間で表示：{ $when }
