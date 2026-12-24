### eo: machine-drafted, awaiting review by native speakers.

time-relative-now = nun

time-in-seconds = { $count ->
    [one] post { $count } sekundo
   *[other] post { $count } sekundoj
}

time-in-minutes = { $count ->
    [one] post { $count } minuto
   *[other] post { $count } minutoj
}

time-in-hours = { $count ->
    [one] post { $count } horo
   *[other] post { $count } horoj
}

time-in-days = { $count ->
    [one] post { $count } tago
   *[other] post { $count } tagoj
}

time-in-months = { $count ->
    [one] post { $count } monato
   *[other] post { $count } monatoj
}

time-in-years = { $count ->
    [one] post { $count } jaro
   *[other] post { $count } jaroj
}

time-ago-seconds = { $count ->
    [one] antaŭ { $count } sekundo
   *[other] antaŭ { $count } sekundoj
}

time-ago-minutes = { $count ->
    [one] antaŭ { $count } minuto
   *[other] antaŭ { $count } minutoj
}

time-ago-hours = { $count ->
    [one] antaŭ { $count } horo
   *[other] antaŭ { $count } horoj
}

time-ago-days = { $count ->
    [one] antaŭ { $count } tago
   *[other] antaŭ { $count } tagoj
}

time-ago-weeks = { $count ->
    [one] antaŭ { $count } semajno
   *[other] antaŭ { $count } semajnoj
}

time-ago-months = { $count ->
    [one] antaŭ { $count } monato
   *[other] antaŭ { $count } monatoj
}

time-ago-years = { $count ->
    [one] antaŭ { $count } jaro
   *[other] antaŭ { $count } jaroj
}

time-date-at = { $date }, { $time }

time-date-at-zone = { $date }, { $time } { $zone }

time-picker-title = Horo

time-picker-hint = Provu “tomorrow 5pm”, “next monday”, “dec 25” aŭ “in 2 hours”

time-style-countdown = Retronombrado

time-style-since = Pasinta tempo

time-style-time = Horo

time-style-date = Dato

time-style-date-time = Dato kaj horo

time-suggest-countdown = Montri kiel retronombradon: { $when }

time-suggest-local = Montri laŭ la horzono de ĉiu: { $when }
