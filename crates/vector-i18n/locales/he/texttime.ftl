time-relative-now = עכשיו
time-in-seconds = { $count ->
    [one] בעוד שנייה
    [two] בעוד שתי שניות
   *[other] בעוד { $count } שניות
}
time-in-minutes = { $count ->
    [one] בעוד דקה
    [two] בעוד שתי דקות
   *[other] בעוד { $count } דקות
}
time-in-hours = { $count ->
    [one] בעוד שעה
    [two] בעוד שעתיים
   *[other] בעוד { $count } שעות
}
time-in-days = { $count ->
    [one] בעוד יום
    [two] בעוד יומיים
   *[other] בעוד { $count } ימים
}
time-in-months = { $count ->
    [one] בעוד חודש
    [two] בעוד חודשיים
   *[other] בעוד { $count } חודשים
}
time-in-years = { $count ->
    [one] בעוד שנה
    [two] בעוד שנתיים
   *[other] בעוד { $count } שנים
}
time-ago-seconds = { $count ->
    [one] לפני שנייה
    [two] לפני שתי שניות
   *[other] לפני { $count } שניות
}
time-ago-minutes = { $count ->
    [one] לפני דקה
    [two] לפני שתי דקות
   *[other] לפני { $count } דקות
}
time-ago-hours = { $count ->
    [one] לפני שעה
    [two] לפני שעתיים
   *[other] לפני { $count } שעות
}
time-ago-days = { $count ->
    [one] לפני יום
    [two] לפני יומיים
   *[other] לפני { $count } ימים
}
time-ago-weeks = { $count ->
    [one] לפני שבוע
    [two] לפני שבועיים
   *[other] לפני { $count } שבועות
}
time-ago-months = { $count ->
    [one] לפני חודש
    [two] לפני חודשיים
   *[other] לפני { $count } חודשים
}
time-ago-years = { $count ->
    [one] לפני שנה
    [two] לפני שנתיים
   *[other] לפני { $count } שנים
}
time-date-at = { $date } בשעה { $time }
time-date-at-zone = { $date } בשעה { $time } { $zone }
time-picker-title = שעה
time-picker-hint = אפשר לנסות “tomorrow 5pm”, “next monday”, “dec 25” או “in 2 hours”
time-style-countdown = ספירה לאחור
time-style-since = זמן שחלף
time-style-time = שעה
time-style-date = תאריך
time-style-date-time = תאריך ושעה
time-suggest-countdown = להפוך לספירה לאחור: { $when }
time-suggest-local = הצגה בזמן של כל אחד: { $when }
