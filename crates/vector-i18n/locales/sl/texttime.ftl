### sl: machine-drafted, awaiting review by native speakers.

time-relative-now = zdaj

time-in-seconds = { $count ->
    [one] čez { $count } sekundo
    [two] čez { $count } sekundi
    [few] čez { $count } sekunde
   *[other] čez { $count } sekund
}

time-in-minutes = { $count ->
    [one] čez { $count } minuto
    [two] čez { $count } minuti
    [few] čez { $count } minute
   *[other] čez { $count } minut
}

time-in-hours = { $count ->
    [one] čez { $count } uro
    [two] čez { $count } uri
    [few] čez { $count } ure
   *[other] čez { $count } ur
}

time-in-days = { $count ->
    [one] čez { $count } dan
    [two] čez { $count } dneva
    [few] čez { $count } dni
   *[other] čez { $count } dni
}

time-in-months = { $count ->
    [one] čez { $count } mesec
    [two] čez { $count } meseca
    [few] čez { $count } mesece
   *[other] čez { $count } mesecev
}

time-in-years = { $count ->
    [one] čez { $count } leto
    [two] čez { $count } leti
    [few] čez { $count } leta
   *[other] čez { $count } let
}

time-ago-seconds = { $count ->
    [one] pred { $count } sekundo
    [two] pred { $count } sekundama
    [few] pred { $count } sekundami
   *[other] pred { $count } sekundami
}

time-ago-minutes = { $count ->
    [one] pred { $count } minuto
    [two] pred { $count } minutama
    [few] pred { $count } minutami
   *[other] pred { $count } minutami
}

time-ago-hours = { $count ->
    [one] pred { $count } uro
    [two] pred { $count } urama
    [few] pred { $count } urami
   *[other] pred { $count } urami
}

time-ago-days = { $count ->
    [one] pred { $count } dnem
    [two] pred { $count } dnevoma
    [few] pred { $count } dnevi
   *[other] pred { $count } dnevi
}

time-ago-weeks = { $count ->
    [one] pred { $count } tednom
    [two] pred { $count } tednoma
    [few] pred { $count } tedni
   *[other] pred { $count } tedni
}

time-ago-months = { $count ->
    [one] pred { $count } mesecem
    [two] pred { $count } mesecema
    [few] pred { $count } meseci
   *[other] pred { $count } meseci
}

time-ago-years = { $count ->
    [one] pred { $count } letom
    [two] pred { $count } letoma
    [few] pred { $count } leti
   *[other] pred { $count } leti
}

time-date-at = { $date } ob { $time }

time-date-at-zone = { $date } ob { $time } { $zone }

time-picker-title = Čas

time-picker-hint = Poskusi »tomorrow 5pm«, »next monday«, »dec 25« ali »in 2 hours«

time-style-countdown = Odštevanje

time-style-since = Pretečeni čas

time-style-time = Ura

time-style-date = Datum

time-style-date-time = Datum in ura

time-suggest-countdown = Spremeni v odštevanje: { $when }

time-suggest-local = Pokaži vsakemu v njegovem času: { $when }
