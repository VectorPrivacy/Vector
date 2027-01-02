### et: machine-drafted, awaiting review by native speakers.

time-relative-now = praegu

time-in-seconds = { $count ->
    [one] { $count } sekundi pärast
   *[other] { $count } sekundi pärast
}

time-in-minutes = { $count ->
    [one] { $count } minuti pärast
   *[other] { $count } minuti pärast
}

time-in-hours = { $count ->
    [one] { $count } tunni pärast
   *[other] { $count } tunni pärast
}

time-in-days = { $count ->
    [one] { $count } päeva pärast
   *[other] { $count } päeva pärast
}

time-in-months = { $count ->
    [one] { $count } kuu pärast
   *[other] { $count } kuu pärast
}

time-in-years = { $count ->
    [one] { $count } aasta pärast
   *[other] { $count } aasta pärast
}

time-ago-seconds = { $count ->
    [one] { $count } sekund tagasi
   *[other] { $count } sekundit tagasi
}

time-ago-minutes = { $count ->
    [one] { $count } minut tagasi
   *[other] { $count } minutit tagasi
}

time-ago-hours = { $count ->
    [one] { $count } tund tagasi
   *[other] { $count } tundi tagasi
}

time-ago-days = { $count ->
    [one] { $count } päev tagasi
   *[other] { $count } päeva tagasi
}

time-ago-weeks = { $count ->
    [one] { $count } nädal tagasi
   *[other] { $count } nädalat tagasi
}

time-ago-months = { $count ->
    [one] { $count } kuu tagasi
   *[other] { $count } kuud tagasi
}

time-ago-years = { $count ->
    [one] { $count } aasta tagasi
   *[other] { $count } aastat tagasi
}

time-date-at = { $date } kell { $time }

time-date-at-zone = { $date } kell { $time } { $zone }

time-picker-title = Aeg

time-picker-hint = Kirjuta inglise keeles, nt „tomorrow 5pm“, „next monday“, „dec 25“ või „in 2 hours“

time-style-countdown = Mahaloendus

time-style-since = Möödunud aeg

time-style-time = Kellaaeg

time-style-date = Kuupäev

time-style-date-time = Kuupäev ja kellaaeg

time-suggest-countdown = Näita mahaloendusena: { $when }

time-suggest-local = Näita igaühele tema kohaliku aja järgi: { $when }
