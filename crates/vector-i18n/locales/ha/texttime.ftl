### ha: machine-drafted, awaiting review by native speakers.

time-relative-now = yanzu

time-in-seconds = { $count ->
    [one] nan da daƙiƙa { $count }
   *[other] nan da daƙiƙa { $count }
}

time-in-minutes = { $count ->
    [one] nan da minti { $count }
   *[other] nan da minti { $count }
}

time-in-hours = { $count ->
    [one] nan da awa { $count }
   *[other] nan da awa { $count }
}

time-in-days = { $count ->
    [one] nan da kwana { $count }
   *[other] nan da kwana { $count }
}

time-in-months = { $count ->
    [one] nan da wata { $count }
   *[other] nan da wata { $count }
}

time-in-years = { $count ->
    [one] nan da shekara { $count }
   *[other] nan da shekara { $count }
}

time-ago-seconds = { $count ->
    [one] daƙiƙa { $count } da ta wuce
   *[other] daƙiƙa { $count } da suka wuce
}

time-ago-minutes = { $count ->
    [one] minti { $count } da ya wuce
   *[other] minti { $count } da suka wuce
}

time-ago-hours = { $count ->
    [one] awa { $count } da ta wuce
   *[other] awa { $count } da suka wuce
}

time-ago-days = { $count ->
    [one] kwana { $count } da ya wuce
   *[other] kwana { $count } da suka wuce
}
time-ago-weeks = { $count ->
    [one] mako { $count } da ya wuce
   *[other] makonni { $count } da suka wuce
}

time-ago-months = { $count ->
    [one] wata { $count } da ya wuce
   *[other] wata { $count } da suka wuce
}

time-ago-years = { $count ->
    [one] shekara { $count } da ta wuce
   *[other] shekara { $count } da suka wuce
}

time-date-at = { $date } da ƙarfe { $time }

time-date-at-zone = { $date } da ƙarfe { $time } { $zone }

time-picker-title = Lokaci

time-picker-hint = Gwada “tomorrow 5pm”, “next monday”, “dec 25” ko “in 2 hours”

time-style-countdown = Ƙidaya

time-style-since = Lokacin da ya wuce

time-style-time = Lokaci

time-style-date = Rana

time-style-date-time = Rana da lokaci

time-suggest-countdown = Mai da shi ƙidayar lokaci: { $when }

time-suggest-local = Nuna a lokacin kowa: { $when }
