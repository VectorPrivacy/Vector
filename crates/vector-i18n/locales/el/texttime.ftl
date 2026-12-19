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
    [one] σε { $count } ημέρα
   *[other] σε { $count } ημέρες
}

time-in-months = { $count ->
    [one] σε { $count } μήνα
   *[other] σε { $count } μήνες
}

time-in-years = { $count ->
    [one] σε { $count } έτος
   *[other] σε { $count } έτη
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
    [one] πριν από { $count } ημέρα
   *[other] πριν από { $count } ημέρες
}

time-ago-months = { $count ->
    [one] πριν από { $count } μήνα
   *[other] πριν από { $count } μήνες
}

time-ago-years = { $count ->
    [one] πριν από { $count } έτος
   *[other] πριν από { $count } έτη
}

time-date-at = { $date } στις { $time }

time-date-at-zone = { $date } στις { $time } { $zone }

time-picker-title = Ώρα

time-picker-hint = Δοκιμάστε “tomorrow 5pm”, “next monday”, “dec 25” ή “in 2 hours”

time-style-countdown = Αντίστροφη μέτρηση

time-style-since = Χρόνος από τότε

time-style-time = Ώρα

time-style-date = Ημερομηνία

time-style-date-time = Ημερομηνία και ώρα

time-suggest-countdown = Κάντε το αντίστροφη μέτρηση: { $when }

time-suggest-local = Εμφάνιση στην ώρα του καθενός: { $when }
