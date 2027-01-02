### vi: machine-drafted, awaiting review by native speakers.
### Thời gian ghi trong tin nhắn, hiện theo múi giờ của người đọc.

## Còn bao lâu nữa

time-relative-now = bây giờ
time-in-seconds = { $count ->
   *[other] sau { $count } giây
}
time-in-minutes = { $count ->
   *[other] sau { $count } phút
}
time-in-hours = { $count ->
   *[other] sau { $count } giờ
}
time-in-days = { $count ->
   *[other] sau { $count } ngày
}
time-in-months = { $count ->
   *[other] sau { $count } tháng
}
time-in-years = { $count ->
   *[other] sau { $count } năm
}
time-ago-seconds = { $count ->
   *[other] { $count } giây trước
}
time-ago-minutes = { $count ->
   *[other] { $count } phút trước
}
time-ago-hours = { $count ->
   *[other] { $count } giờ trước
}
time-ago-days = { $count ->
   *[other] { $count } ngày trước
}
time-ago-weeks = { $count } tuần trước
time-ago-months = { $count ->
   *[other] { $count } tháng trước
}
time-ago-years = { $count ->
   *[other] { $count } năm trước
}

## Ngày giờ đầy đủ

time-date-at = { $time }, { $date }
time-date-at-zone = { $time } { $zone }, { $date }

## Bộ chọn giờ trong khung soạn

time-picker-title = Giờ
time-picker-hint = Thử “tomorrow 5pm”, “next monday”, “dec 25” hoặc “in 2 hours”
time-style-countdown = Đếm ngược
time-style-since = Thời gian đã trôi qua
time-style-time = Giờ
time-style-date = Ngày
time-style-date-time = Ngày và giờ
time-suggest-countdown = Đổi thành đếm ngược: { $when }
time-suggest-local = Hiện theo múi giờ của từng người: { $when }
