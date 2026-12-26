### fr-CA: machine-drafted, awaiting review by native speakers.

time-relative-now = maintenant
time-in-seconds = { $count ->
    [one] dans { $count } seconde
   *[other] dans { $count } secondes
}
time-in-minutes = { $count ->
    [one] dans { $count } minute
   *[other] dans { $count } minutes
}
time-in-hours = { $count ->
    [one] dans { $count } heure
   *[other] dans { $count } heures
}
time-in-days = { $count ->
    [one] dans { $count } jour
   *[other] dans { $count } jours
}
time-in-months = { $count ->
    [one] dans { $count } mois
   *[other] dans { $count } mois
}
time-in-years = { $count ->
    [one] dans { $count } an
   *[other] dans { $count } ans
}
time-ago-seconds = { $count ->
    [one] il y a { $count } seconde
   *[other] il y a { $count } secondes
}
time-ago-minutes = { $count ->
    [one] il y a { $count } minute
   *[other] il y a { $count } minutes
}
time-ago-hours = { $count ->
    [one] il y a { $count } heure
   *[other] il y a { $count } heures
}
time-ago-days = { $count ->
    [one] il y a { $count } jour
   *[other] il y a { $count } jours
}
time-ago-weeks = { $count ->
    [one] il y a { $count } semaine
   *[other] il y a { $count } semaines
}
time-ago-months = { $count ->
    [one] il y a { $count } mois
   *[other] il y a { $count } mois
}
time-ago-years = { $count ->
    [one] il y a { $count } an
   *[other] il y a { $count } ans
}

time-date-at = { $date } à { $time }
time-date-at-zone = { $date } à { $time } { $zone }

time-picker-title = Heure
time-picker-hint = Essayez en anglais : « tomorrow 5pm », « next monday », « dec 25 » ou « in 2 hours »
time-style-countdown = Compte à rebours
time-style-since = Temps écoulé
time-style-time = Heure
time-style-date = Date
time-style-date-time = Date et heure
time-suggest-countdown = En faire un compte à rebours : { $when }
time-suggest-local = Afficher à l’heure de chacun : { $when }
