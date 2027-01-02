### ms: machine-drafted, awaiting review by native speakers.

time-relative-now = sekarang
time-in-seconds = { $count ->
   *[other] dalam { $count } saat
}
time-in-minutes = { $count ->
   *[other] dalam { $count } minit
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
   *[other] { $count } saat lalu
}
time-ago-minutes = { $count ->
   *[other] { $count } minit lalu
}
time-ago-hours = { $count ->
   *[other] { $count } jam lalu
}
time-ago-days = { $count ->
   *[other] { $count } hari lalu
}
time-ago-weeks = { $count ->
   *[other] { $count } minggu lalu
}
time-ago-months = { $count ->
   *[other] { $count } bulan lalu
}
time-ago-years = { $count ->
   *[other] { $count } tahun lalu
}

time-date-at = { $date } pada { $time }
time-date-at-zone = { $date } pada { $time } { $zone }

time-picker-title = Masa
time-picker-hint = Cuba “tomorrow 5pm”, “next monday”, “dec 25” atau “in 2 hours”
time-style-countdown = Kiraan detik
time-style-since = Masa sejak
time-style-time = Masa
time-style-date = Tarikh
time-style-date-time = Tarikh dan masa
time-suggest-countdown = Jadikan kiraan detik: { $when }
time-suggest-local = Tunjuk dalam masa semua orang: { $when }
