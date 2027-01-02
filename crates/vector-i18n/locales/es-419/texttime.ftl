### es-419: machine-drafted, awaiting review by native speakers.

time-relative-now = ahora
time-in-seconds = { $count ->
    [one] en { $count } segundo
    [many] en { $count } de segundos
   *[other] en { $count } segundos
}
time-in-minutes = { $count ->
    [one] en { $count } minuto
    [many] en { $count } de minutos
   *[other] en { $count } minutos
}
time-in-hours = { $count ->
    [one] en { $count } hora
    [many] en { $count } de horas
   *[other] en { $count } horas
}
time-in-days = { $count ->
    [one] en { $count } día
    [many] en { $count } de días
   *[other] en { $count } días
}
time-in-months = { $count ->
    [one] en { $count } mes
    [many] en { $count } de meses
   *[other] en { $count } meses
}
time-in-years = { $count ->
    [one] en { $count } año
    [many] en { $count } de años
   *[other] en { $count } años
}
time-ago-seconds = { $count ->
    [one] hace { $count } segundo
    [many] hace { $count } de segundos
   *[other] hace { $count } segundos
}
time-ago-minutes = { $count ->
    [one] hace { $count } minuto
    [many] hace { $count } de minutos
   *[other] hace { $count } minutos
}
time-ago-hours = { $count ->
    [one] hace { $count } hora
    [many] hace { $count } de horas
   *[other] hace { $count } horas
}
time-ago-days = { $count ->
    [one] hace { $count } día
    [many] hace { $count } de días
   *[other] hace { $count } días
}
time-ago-weeks = { $count ->
    [one] hace { $count } semana
   *[other] hace { $count } semanas
}
time-ago-months = { $count ->
    [one] hace { $count } mes
    [many] hace { $count } de meses
   *[other] hace { $count } meses
}
time-ago-years = { $count ->
    [one] hace { $count } año
    [many] hace { $count } de años
   *[other] hace { $count } años
}

time-date-at = { $date }, { $time }
time-date-at-zone = { $date }, { $time } { $zone }

time-picker-title = Hora
time-picker-hint = Prueba con “tomorrow 5pm”, “next monday”, “dec 25” o “in 2 hours”
time-style-countdown = Cuenta regresiva
time-style-since = Tiempo transcurrido
time-style-time = Hora
time-style-date = Fecha
time-style-date-time = Fecha y hora
time-suggest-countdown = Convertir en cuenta regresiva: { $when }
time-suggest-local = Mostrar en la hora de cada persona: { $when }
