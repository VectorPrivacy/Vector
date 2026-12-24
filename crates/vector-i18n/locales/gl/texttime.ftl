### gl: machine-drafted, awaiting review by native speakers.

time-relative-now = agora

time-in-seconds = { $count ->
    [one] dentro de { $count } segundo
   *[other] dentro de { $count } segundos
}

time-in-minutes = { $count ->
    [one] dentro de { $count } minuto
   *[other] dentro de { $count } minutos
}

time-in-hours = { $count ->
    [one] dentro de { $count } hora
   *[other] dentro de { $count } horas
}

time-in-days = { $count ->
    [one] dentro de { $count } día
   *[other] dentro de { $count } días
}

time-in-months = { $count ->
    [one] dentro de { $count } mes
   *[other] dentro de { $count } meses
}

time-in-years = { $count ->
    [one] dentro de { $count } ano
   *[other] dentro de { $count } anos
}

time-ago-seconds = { $count ->
    [one] hai { $count } segundo
   *[other] hai { $count } segundos
}

time-ago-minutes = { $count ->
    [one] hai { $count } minuto
   *[other] hai { $count } minutos
}

time-ago-hours = { $count ->
    [one] hai { $count } hora
   *[other] hai { $count } horas
}

time-ago-days = { $count ->
    [one] hai { $count } día
   *[other] hai { $count } días
}

time-ago-weeks = { $count ->
    [one] hai { $count } semana
   *[other] hai { $count } semanas
}

time-ago-months = { $count ->
    [one] hai { $count } mes
   *[other] hai { $count } meses
}

time-ago-years = { $count ->
    [one] hai { $count } ano
   *[other] hai { $count } anos
}

time-date-at = { $date }, { $time }

time-date-at-zone = { $date }, { $time } { $zone }

time-picker-title = Hora

time-picker-hint = Proba con «tomorrow 5pm», «next monday», «dec 25» ou «in 2 hours»

time-style-countdown = Conta atrás

time-style-since = Tempo transcorrido

time-style-time = Hora

time-style-date = Data

time-style-date-time = Data e hora

time-suggest-countdown = Converter en conta atrás: { $when }

time-suggest-local = Mostrar na hora de cada quen: { $when }
