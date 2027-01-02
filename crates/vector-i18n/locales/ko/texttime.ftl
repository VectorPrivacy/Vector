### ko: machine-drafted, awaiting review by native speakers.

time-relative-now = 지금
time-in-seconds = { $count ->
   *[other] { $count }초 후
}
time-in-minutes = { $count ->
   *[other] { $count }분 후
}
time-in-hours = { $count ->
   *[other] { $count }시간 후
}
time-in-days = { $count ->
   *[other] { $count }일 후
}
time-in-months = { $count ->
   *[other] { $count }개월 후
}
time-in-years = { $count ->
   *[other] { $count }년 후
}
time-ago-seconds = { $count ->
   *[other] { $count }초 전
}
time-ago-minutes = { $count ->
   *[other] { $count }분 전
}
time-ago-hours = { $count ->
   *[other] { $count }시간 전
}
time-ago-days = { $count ->
   *[other] { $count }일 전
}
time-ago-weeks = { $count }주 전
time-ago-months = { $count ->
   *[other] { $count }개월 전
}
time-ago-years = { $count ->
   *[other] { $count }년 전
}

## A full date and time

time-date-at = { $date } { $time }
time-date-at-zone = { $date } { $time } { $zone }

## The time picker in the composer

time-picker-title = 시간
time-picker-hint = “tomorrow 5pm”, “next monday”, “dec 25”, “in 2 hours”처럼 영어로 입력해 보세요
time-style-countdown = 카운트다운
time-style-since = 경과 시간
time-style-time = 시간
time-style-date = 날짜
time-style-date-time = 날짜 및 시간
time-suggest-countdown = 카운트다운으로 보내기: { $when }
time-suggest-local = 보는 사람의 시간대로 표시: { $when }
