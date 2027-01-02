### jv: machine-drafted, awaiting review by native speakers.

time-relative-now = saiki

time-in-seconds = { $count ->
   *[other] { $count } detik maneh
}

time-in-minutes = { $count ->
   *[other] { $count } menit maneh
}

time-in-hours = { $count ->
   *[other] { $count } jam maneh
}

time-in-days = { $count ->
   *[other] { $count } dina maneh
}

time-in-months = { $count ->
   *[other] { $count } sasi maneh
}

time-in-years = { $count ->
   *[other] { $count } taun maneh
}

time-ago-seconds = { $count ->
   *[other] { $count } detik kepungkur
}

time-ago-minutes = { $count ->
   *[other] { $count } menit kepungkur
}

time-ago-hours = { $count ->
   *[other] { $count } jam kepungkur
}

time-ago-days = { $count ->
   *[other] { $count } dina kepungkur
}
time-ago-weeks = { $count ->
   *[other] { $count } minggu kepungkur
}

time-ago-months = { $count ->
   *[other] { $count } sasi kepungkur
}

time-ago-years = { $count ->
   *[other] { $count } taun kepungkur
}

time-date-at = { $date } jam { $time }

time-date-at-zone = { $date } jam { $time } { $zone }

time-picker-title = Wektu

time-picker-hint = Coba “tomorrow 5pm”, “next monday”, “dec 25” utawa “in 2 hours”

time-style-countdown = Itungan mundur

time-style-since = Wektu wiwit

time-style-time = Wektu

time-style-date = Tanggal

time-style-date-time = Tanggal lan wektu

time-suggest-countdown = Dadekna itungan mundur: { $when }

time-suggest-local = Tuduhake ing wektune saben wong: { $when }
