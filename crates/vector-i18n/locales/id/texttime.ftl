### id: machine-drafted, awaiting review by native speakers.

time-relative-now = sekarang
time-in-seconds = { $count ->
   *[other] dalam { $count } detik
}
time-in-minutes = { $count ->
   *[other] dalam { $count } menit
}
time-in-hours = { $count ->
   *[other] dalam { $count } jam
}
time-in-days = { $count ->
   *[other] dalam { $count } hari
}
time-in-months = { $count ->
   *[other] dalam { $count } bulan
}
time-in-years = { $count ->
   *[other] dalam { $count } tahun
}
time-ago-seconds = { $count ->
   *[other] { $count } detik lalu
}
time-ago-minutes = { $count ->
   *[other] { $count } menit lalu
}
time-ago-hours = { $count ->
   *[other] { $count } jam lalu
}
time-ago-days = { $count ->
   *[other] { $count } hari lalu
}
time-ago-months = { $count ->
   *[other] { $count } bulan lalu
}
time-ago-years = { $count ->
   *[other] { $count } tahun lalu
}
time-date-at = { $date } pukul { $time }
time-date-at-zone = { $date } pukul { $time } { $zone }
time-picker-title = Waktu
time-picker-hint = Coba “tomorrow 5pm”, “next monday”, “dec 25” atau “in 2 hours”
time-style-countdown = Hitung mundur
time-style-since = Waktu sejak
time-style-time = Waktu
time-style-date = Tanggal
time-style-date-time = Tanggal dan waktu
time-suggest-countdown = Jadikan hitung mundur: { $when }
time-suggest-local = Tampilkan dalam waktu masing-masing: { $when }
