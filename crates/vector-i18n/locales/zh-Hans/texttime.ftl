### zh-Hans: machine-drafted, awaiting review by native speakers.
time-relative-now = 现在
time-in-seconds = { $count ->
   *[other] { $count } 秒后
}
time-in-minutes = { $count ->
   *[other] { $count } 分钟后
}
time-in-hours = { $count ->
   *[other] { $count } 小时后
}
time-in-days = { $count ->
   *[other] { $count } 天后
}
time-in-months = { $count ->
   *[other] { $count } 个月后
}
time-in-years = { $count ->
   *[other] { $count } 年后
}
time-ago-seconds = { $count ->
   *[other] { $count } 秒前
}
time-ago-minutes = { $count ->
   *[other] { $count } 分钟前
}
time-ago-hours = { $count ->
   *[other] { $count } 小时前
}
time-ago-days = { $count ->
   *[other] { $count } 天前
}
time-ago-months = { $count ->
   *[other] { $count } 个月前
}
time-ago-years = { $count ->
   *[other] { $count } 年前
}
time-date-at = { $date } { $time }
time-date-at-zone = { $date } { $time } { $zone }
time-picker-title = 时间
time-picker-hint = 试试“明天下午5点”、“下周一”、“12月25日”或“2小时后”
time-style-countdown = 倒计时
time-style-since = 已过去的时间
time-style-time = 时间
time-style-date = 日期
time-style-date-time = 日期和时间
time-suggest-countdown = 改为倒计时：{ $when }
time-suggest-local = 按每个人的本地时间显示：{ $when }
