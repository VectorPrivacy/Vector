### is: machine-drafted, awaiting review by native speakers.

time-relative-now = núna

time-in-seconds = { $count ->
    [one] eftir { $count } sekúndu
   *[other] eftir { $count } sekúndur
}

time-in-minutes = { $count ->
    [one] eftir { $count } mínútu
   *[other] eftir { $count } mínútur
}

time-in-hours = { $count ->
    [one] eftir { $count } klukkustund
   *[other] eftir { $count } klukkustundir
}

time-in-days = { $count ->
    [one] eftir { $count } dag
   *[other] eftir { $count } daga
}

time-in-months = { $count ->
    [one] eftir { $count } mánuð
   *[other] eftir { $count } mánuði
}

time-in-years = { $count ->
    [one] eftir { $count } ár
   *[other] eftir { $count } ár
}

time-ago-seconds = { $count ->
    [one] fyrir { $count } sekúndu
   *[other] fyrir { $count } sekúndum
}

time-ago-minutes = { $count ->
    [one] fyrir { $count } mínútu
   *[other] fyrir { $count } mínútum
}

time-ago-hours = { $count ->
    [one] fyrir { $count } klukkustund
   *[other] fyrir { $count } klukkustundum
}

time-ago-days = { $count ->
    [one] fyrir { $count } degi
   *[other] fyrir { $count } dögum
}

time-ago-weeks = { $count ->
    [one] fyrir { $count } viku
   *[other] fyrir { $count } vikum
}

time-ago-months = { $count ->
    [one] fyrir { $count } mánuði
   *[other] fyrir { $count } mánuðum
}

time-ago-years = { $count ->
    [one] fyrir { $count } ári
   *[other] fyrir { $count } árum
}

time-date-at = { $date } kl. { $time }

time-date-at-zone = { $date } kl. { $time } { $zone }

time-picker-title = Tími

time-picker-hint = Prófaðu „tomorrow 5pm“, „next monday“, „dec 25“ eða „in 2 hours“

time-style-countdown = Niðurtalning

time-style-since = Liðinn tími

time-style-time = Tími

time-style-date = Dagsetning

time-style-date-time = Dagsetning og tími

time-suggest-countdown = Breyta í niðurtalningu: { $when }

time-suggest-local = Sýna á staðartíma hvers og eins: { $when }
