### el: machine-drafted, awaiting review by native speakers.

time-relative-now = τώρα

time-in-seconds = { $count ->
    [one] σε { $count } δευτερόλεπτο
   *[other] σε { $count } δευτερόλεπτα
}

time-in-minutes = { $count ->
    [one] σε { $count } λεπτό
   *[other] σε { $count } λεπτά
}

time-in-hours = { $count ->
    [one] σε { $count } ώρα
   *[other] σε { $count } ώρες
}

time-in-days = { $count ->
    [one] σε { $count } μέρα
   *[other] σε { $count } μέρες
}

time-in-months = { $count ->
    [one] σε { $count } μήνα
   *[other] σε { $count } μήνες
}

time-in-years = { $count ->
    [one] σε { $count } χρόνο
   *[other] σε { $count } χρόνια
}

time-ago-seconds = { $count ->
    [one] πριν από { $count } δευτερόλεπτο
   *[other] πριν από { $count } δευτερόλεπτα
}

time-ago-minutes = { $count ->
    [one] πριν από { $count } λεπτό
   *[other] πριν από { $count } λεπτά
}

time-ago-hours = { $count ->
    [one] πριν από { $count } ώρα
   *[other] πριν από { $count } ώρες
}

time-ago-days = { $count ->
    [one] πριν από { $count } μέρα
   *[other] πριν από { $count } μέρες
}
time-ago-weeks = { $count ->
    [one] πριν από { $count } εβδομάδα
   *[other] πριν από { $count } εβδομάδες
}

time-ago-months = { $count ->
    [one] πριν από { $count } μήνα
   *[other] πριν από { $count } μήνες
}

time-ago-years = { $count ->
    [one] πριν από { $count } χρόνο
   *[other] πριν από { $count } χρόνια
}

time-date-at = { $date } στις { $time }

time-date-at-zone = { $date } στις { $time } { $zone }

time-picker-title = Ώρα

time-picker-hint = Δοκίμασε «tomorrow 5pm», «next monday», «dec 25» ή «in 2 hours»

time-style-countdown = Αντίστροφη μέτρηση

time-style-since = Πόσος χρόνος πέρασε

time-style-time = Ώρα

time-style-date = Ημερομηνία

time-style-date-time = Ημερομηνία και ώρα

time-suggest-countdown = Ως αντίστροφη μέτρηση: { $when }

time-suggest-local = Στην ώρα του καθενός: { $when }
