### pt-BR: machine-drafted, awaiting review by native speakers.
time-relative-now = agora
time-in-seconds = { $count ->
    [one] em { $count } segundo
   *[other] em { $count } segundos
}
time-in-minutes = { $count ->
    [one] em { $count } minuto
   *[other] em { $count } minutos
}
time-in-hours = { $count ->
    [one] em { $count } hora
   *[other] em { $count } horas
}
time-in-days = { $count ->
    [one] em { $count } dia
   *[other] em { $count } dias
}
time-in-months = { $count ->
    [one] em { $count } mês
   *[other] em { $count } meses
}
time-in-years = { $count ->
    [one] em { $count } ano
    [many] em { $count } de anos
   *[other] em { $count } anos
}
time-ago-seconds = { $count ->
    [one] há { $count } segundo
   *[other] há { $count } segundos
}
time-ago-minutes = { $count ->
    [one] há { $count } minuto
   *[other] há { $count } minutos
}
time-ago-hours = { $count ->
    [one] há { $count } hora
   *[other] há { $count } horas
}
time-ago-days = { $count ->
    [one] há { $count } dia
   *[other] há { $count } dias
}
time-ago-weeks = { $count ->
    [one] há { $count } semana
   *[other] há { $count } semanas
}
time-ago-months = { $count ->
    [one] há { $count } mês
   *[other] há { $count } meses
}
time-ago-years = { $count ->
    [one] há { $count } ano
    [many] há { $count } de anos
   *[other] há { $count } anos
}
time-date-at = { $date } às { $time }
time-date-at-zone = { $date } às { $time } { $zone }
time-picker-title = Hora
time-picker-hint = Tente “tomorrow 5pm”, “next monday”, “dec 25” ou “in 2 hours”
time-style-countdown = Contagem regressiva
time-style-since = Tempo decorrido
time-style-time = Hora
time-style-date = Data
time-style-date-time = Data e hora
time-suggest-countdown = Transformar em contagem regressiva: { $when }
time-suggest-local = Mostrar no horário de cada pessoa: { $when }
