### Hores escrites en els missatges, mostrades a la zona de cada lector.

## A quanta distància és una hora

time-relative-now = ara
time-in-seconds = { $count ->
    [one] d’aquí a { $count } segon
   *[other] d’aquí a { $count } segons
}
time-in-minutes = { $count ->
    [one] d’aquí a { $count } minut
   *[other] d’aquí a { $count } minuts
}
time-in-hours = { $count ->
    [one] d’aquí a { $count } hora
   *[other] d’aquí a { $count } hores
}
time-in-days = { $count ->
    [one] d’aquí a { $count } dia
   *[other] d’aquí a { $count } dies
}
time-in-months = { $count ->
    [one] d’aquí a { $count } mes
   *[other] d’aquí a { $count } mesos
}
time-in-years = { $count ->
    [one] d’aquí a { $count } any
   *[other] d’aquí a { $count } anys
}
time-ago-seconds = { $count ->
    [one] fa { $count } segon
   *[other] fa { $count } segons
}
time-ago-minutes = { $count ->
    [one] fa { $count } minut
   *[other] fa { $count } minuts
}
time-ago-hours = { $count ->
    [one] fa { $count } hora
   *[other] fa { $count } hores
}
time-ago-days = { $count ->
    [one] fa { $count } dia
   *[other] fa { $count } dies
}
time-ago-weeks = { $count ->
    [one] fa { $count } setmana
   *[other] fa { $count } setmanes
}
time-ago-months = { $count ->
    [one] fa { $count } mes
   *[other] fa { $count } mesos
}
time-ago-years = { $count ->
    [one] fa { $count } any
   *[other] fa { $count } anys
}

## Una data i hora completes

time-date-at = { $date } a les { $time }
time-date-at-zone = { $date } a les { $time } { $zone }

## El selector d’hora del compositor

time-picker-title = Hora
time-picker-hint = Prova «tomorrow 5pm», «next monday», «dec 25» o «in 2 hours»
time-style-countdown = Compte enrere
time-style-since = Temps transcorregut
time-style-time = Hora
time-style-date = Data
time-style-date-time = Data i hora
time-suggest-countdown = Fes-ne un compte enrere: { $when }
time-suggest-local = Mostra-ho a l’hora de cadascú: { $when }
