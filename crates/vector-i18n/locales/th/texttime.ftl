### th: machine-drafted, awaiting review by native speakers.
time-relative-now = ตอนนี้
time-in-seconds = { $count ->
   *[other] ใน { $count } วินาที
}
time-in-minutes = { $count ->
   *[other] ใน { $count } นาที
}
time-in-hours = { $count ->
   *[other] ใน { $count } ชั่วโมง
}
time-in-days = { $count ->
   *[other] ใน { $count } วัน
}
time-in-months = { $count ->
   *[other] ใน { $count } เดือน
}
time-in-years = { $count ->
   *[other] ใน { $count } ปี
}
time-ago-seconds = { $count ->
   *[other] { $count } วินาทีที่แล้ว
}
time-ago-minutes = { $count ->
   *[other] { $count } นาทีที่แล้ว
}
time-ago-hours = { $count ->
   *[other] { $count } ชั่วโมงที่แล้ว
}
time-ago-days = { $count ->
   *[other] { $count } วันที่แล้ว
}
time-ago-weeks = { $count ->
   *[other] { $count } สัปดาห์ที่แล้ว
}
time-ago-months = { $count ->
   *[other] { $count } เดือนที่แล้ว
}
time-ago-years = { $count ->
   *[other] { $count } ปีที่แล้ว
}
time-date-at = { $date } เวลา { $time }
time-date-at-zone = { $date } เวลา { $time } { $zone }
time-picker-title = เวลา
time-picker-hint = ลองพิมพ์ “tomorrow 5pm”, “next monday”, “dec 25” หรือ “in 2 hours”
time-style-countdown = นับถอยหลัง
time-style-since = เวลาที่ผ่านมา
time-style-time = เวลา
time-style-date = วันที่
time-style-date-time = วันที่และเวลา
time-suggest-countdown = ทำเป็นการนับถอยหลัง: { $when }
time-suggest-local = แสดงตามเวลาของแต่ละคน: { $when }
