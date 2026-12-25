### sw: machine-drafted, awaiting review by native speakers.
time-relative-now = sasa
time-in-seconds = { $count ->
    [one] baada ya sekunde { $count }
   *[other] baada ya sekunde { $count }
}
time-in-minutes = { $count ->
    [one] baada ya dakika { $count }
   *[other] baada ya dakika { $count }
}
time-in-hours = { $count ->
    [one] baada ya saa { $count }
   *[other] baada ya saa { $count }
}
time-in-days = { $count ->
    [one] baada ya siku { $count }
   *[other] baada ya siku { $count }
}
time-in-months = { $count ->
    [one] baada ya mwezi { $count }
   *[other] baada ya miezi { $count }
}
time-in-years = { $count ->
    [one] baada ya mwaka { $count }
   *[other] baada ya miaka { $count }
}
time-ago-seconds = { $count ->
    [one] sekunde { $count } iliyopita
   *[other] sekunde { $count } zilizopita
}
time-ago-minutes = { $count ->
    [one] dakika { $count } iliyopita
   *[other] dakika { $count } zilizopita
}
time-ago-hours = { $count ->
    [one] saa { $count } iliyopita
   *[other] saa { $count } zilizopita
}
time-ago-days = { $count ->
    [one] siku { $count } iliyopita
   *[other] siku { $count } zilizopita
}
time-ago-weeks = { $count ->
    [one] wiki { $count } iliyopita
   *[other] wiki { $count } zilizopita
}
time-ago-months = { $count ->
    [one] mwezi { $count } uliopita
   *[other] miezi { $count } iliyopita
}
time-ago-years = { $count ->
    [one] mwaka { $count } uliopita
   *[other] miaka { $count } iliyopita
}

time-date-at = { $date }, saa { $time }
time-date-at-zone = { $date }, saa { $time } { $zone }

time-picker-title = Wakati
time-picker-hint = Andika kwa Kiingereza: “tomorrow 5pm”, “next monday”, “dec 25” au “in 2 hours”
time-style-countdown = Hesabu ya kurudi nyuma
time-style-since = Muda uliopita tangu
time-style-time = Wakati
time-style-date = Tarehe
time-style-date-time = Tarehe na saa
time-suggest-countdown = Ifanye hesabu ya kurudi nyuma: { $when }
time-suggest-local = Onyesha kwa saa za kila mtu: { $when }
