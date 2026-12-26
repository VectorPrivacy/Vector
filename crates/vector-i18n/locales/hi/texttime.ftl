### hi: machine-drafted, awaiting review by native speakers.

time-relative-now = अभी
time-in-seconds = { $count ->
    [one] { $count } सेकंड में
   *[other] { $count } सेकंड में
}
time-in-minutes = { $count ->
    [one] { $count } मिनट में
   *[other] { $count } मिनट में
}
time-in-hours = { $count ->
    [one] { $count } घंटे में
   *[other] { $count } घंटे में
}
time-in-days = { $count ->
    [one] { $count } दिन में
   *[other] { $count } दिन में
}
time-in-months = { $count ->
    [one] { $count } महीने में
   *[other] { $count } महीने में
}
time-in-years = { $count ->
    [one] { $count } साल में
   *[other] { $count } साल में
}
time-ago-seconds = { $count ->
    [one] { $count } सेकंड पहले
   *[other] { $count } सेकंड पहले
}
time-ago-minutes = { $count ->
    [one] { $count } मिनट पहले
   *[other] { $count } मिनट पहले
}
time-ago-hours = { $count ->
    [one] { $count } घंटे पहले
   *[other] { $count } घंटे पहले
}
time-ago-days = { $count ->
    [one] { $count } दिन पहले
   *[other] { $count } दिन पहले
}
time-ago-weeks = { $count ->
    [one] { $count } हफ़्ते पहले
   *[other] { $count } हफ़्ते पहले
}
time-ago-months = { $count ->
    [one] { $count } महीने पहले
   *[other] { $count } महीने पहले
}
time-ago-years = { $count ->
    [one] { $count } साल पहले
   *[other] { $count } साल पहले
}

## A full date and time

time-date-at = { $date }, { $time }
time-date-at-zone = { $date }, { $time } { $zone }

## The time picker in the composer

time-picker-title = समय
time-picker-hint = “tomorrow 5pm”, “next monday”, “dec 25” या “in 2 hours” लिखकर देखें
time-style-countdown = काउंटडाउन
time-style-since = कितना समय बीता
time-style-time = समय
time-style-date = तारीख
time-style-date-time = तारीख और समय
time-suggest-countdown = काउंटडाउन बनाएँ: { $when }
time-suggest-local = हर किसी को अपने समय में दिखाएँ: { $when }
