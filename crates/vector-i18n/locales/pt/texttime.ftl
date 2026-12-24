### pt: machine-drafted, awaiting review by native speakers.

time-relative-now = agora
time-in-seconds = { $count ->
    [0] dentro de { $count } segundos
    [one] dentro de { $count } segundo
    [many] dentro de { $count } de segundos
   *[other] dentro de { $count } segundos
}
time-in-minutes = { $count ->
    [0] dentro de { $count } minutos
    [one] dentro de { $count } minuto
    [many] dentro de { $count } de minutos
   *[other] dentro de { $count } minutos
}
time-in-hours = { $count ->
    [0] dentro de { $count } horas
    [one] dentro de { $count } hora
    [many] dentro de { $count } de horas
   *[other] dentro de { $count } horas
}
time-in-days = { $count ->
    [0] dentro de { $count } dias
    [one] dentro de { $count } dia
    [many] dentro de { $count } de dias
   *[other] dentro de { $count } dias
}
time-in-months = { $count ->
    [0] dentro de { $count } meses
    [one] dentro de { $count } mês
    [many] dentro de { $count } de meses
   *[other] dentro de { $count } meses
}
time-in-years = { $count ->
    [0] dentro de { $count } anos
    [one] dentro de { $count } ano
    [many] dentro de { $count } de anos
   *[other] dentro de { $count } anos
}
time-ago-seconds = { $count ->
    [0] há { $count } segundos
    [one] há { $count } segundo
    [many] há { $count } de segundos
   *[other] há { $count } segundos
}
time-ago-minutes = { $count ->
    [0] há { $count } minutos
    [one] há { $count } minuto
    [many] há { $count } de minutos
   *[other] há { $count } minutos
}
time-ago-hours = { $count ->
    [0] há { $count } horas
    [one] há { $count } hora
    [many] há { $count } de horas
   *[other] há { $count } horas
}
time-ago-days = { $count ->
    [0] há { $count } dias
    [one] há { $count } dia
    [many] há { $count } de dias
   *[other] há { $count } dias
}
time-ago-weeks = { $count ->
    [one] há { $count } semana
   *[other] há { $count } semanas
}
time-ago-months = { $count ->
    [0] há { $count } meses
    [one] há { $count } mês
    [many] há { $count } de meses
   *[other] há { $count } meses
}
time-ago-years = { $count ->
    [0] há { $count } anos
    [one] há { $count } ano
    [many] há { $count } de anos
   *[other] há { $count } anos
}
time-date-at = { $date } às { $time }
time-date-at-zone = { $date } às { $time } { $zone }
time-picker-title = Hora
time-picker-hint = Experimente “tomorrow 5pm”, “next monday”, “dec 25” ou “in 2 hours”
time-style-countdown = Contagem decrescente
time-style-since = Tempo decorrido
time-style-time = Hora
time-style-date = Data
time-style-date-time = Data e hora
time-suggest-countdown = Tornar uma contagem decrescente: { $when }
time-suggest-local = Mostrar na hora de cada um: { $when }
