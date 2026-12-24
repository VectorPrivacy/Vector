### ne: machine-drafted, awaiting review by native speakers.

time-relative-now = अहिले

time-in-seconds = { $count ->
    [one] { $count } सेकेन्डपछि
   *[other] { $count } सेकेन्डपछि
}

time-in-minutes = { $count ->
    [one] { $count } मिनेटपछि
   *[other] { $count } मिनेटपछि
}

time-in-hours = { $count ->
    [one] { $count } घण्टापछि
   *[other] { $count } घण्टापछि
}

time-in-days = { $count ->
    [one] { $count } दिनपछि
   *[other] { $count } दिनपछि
}

time-in-months = { $count ->
    [one] { $count } महिनापछि
   *[other] { $count } महिनापछि
}

time-in-years = { $count ->
    [one] { $count } वर्षपछि
   *[other] { $count } वर्षपछि
}

time-ago-seconds = { $count ->
    [one] { $count } सेकेन्डअघि
   *[other] { $count } सेकेन्डअघि
}

time-ago-minutes = { $count ->
    [one] { $count } मिनेटअघि
   *[other] { $count } मिनेटअघि
}

time-ago-hours = { $count ->
    [one] { $count } घण्टाअघि
   *[other] { $count } घण्टाअघि
}

time-ago-days = { $count ->
    [one] { $count } दिनअघि
   *[other] { $count } दिनअघि
}

time-ago-weeks = { $count ->
    [one] { $count } हप्ताअघि
   *[other] { $count } हप्ताअघि
}

time-ago-months = { $count ->
    [one] { $count } महिनाअघि
   *[other] { $count } महिनाअघि
}

time-ago-years = { $count ->
    [one] { $count } वर्षअघि
   *[other] { $count } वर्षअघि
}

time-date-at = { $date }, { $time }

time-date-at-zone = { $date }, { $time } { $zone }

time-picker-title = समय

time-picker-hint = “tomorrow 5pm”, “next monday”, “dec 25” वा “in 2 hours” लेखेर हेर्नुहोस्

time-style-countdown = काउन्टडाउन

time-style-since = बितेको समय

time-style-time = समय

time-style-date = मिति

time-style-date-time = मिति र समय

time-suggest-countdown = काउन्टडाउन बनाउनुहोस्: { $when }

time-suggest-local = सबैलाई आ-आफ्नै समयमा देखाउनुहोस्: { $when }
