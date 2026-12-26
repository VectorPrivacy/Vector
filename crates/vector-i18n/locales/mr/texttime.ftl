### mr: machine-drafted, awaiting review by native speakers.

time-relative-now = आता
time-in-seconds = { $count ->
    [one] { $count } सेकंदात
   *[other] { $count } सेकंदांत
}
time-in-minutes = { $count ->
    [one] { $count } मिनिटात
   *[other] { $count } मिनिटांत
}
time-in-hours = { $count ->
    [one] { $count } तासात
   *[other] { $count } तासांत
}
time-in-days = { $count ->
    [one] { $count } दिवसात
   *[other] { $count } दिवसांत
}
time-in-months = { $count ->
    [one] { $count } महिन्यात
   *[other] { $count } महिन्यांत
}
time-in-years = { $count ->
    [one] { $count } वर्षात
   *[other] { $count } वर्षांत
}
time-ago-seconds = { $count ->
    [one] { $count } सेकंदापूर्वी
   *[other] { $count } सेकंदांपूर्वी
}
time-ago-minutes = { $count ->
    [one] { $count } मिनिटापूर्वी
   *[other] { $count } मिनिटांपूर्वी
}
time-ago-hours = { $count ->
    [one] { $count } तासापूर्वी
   *[other] { $count } तासांपूर्वी
}
time-ago-days = { $count ->
    [one] { $count } दिवसापूर्वी
   *[other] { $count } दिवसांपूर्वी
}
time-ago-weeks = { $count ->
    [one] { $count } आठवड्यापूर्वी
   *[other] { $count } आठवड्यांपूर्वी
}
time-ago-months = { $count ->
    [one] { $count } महिन्यापूर्वी
   *[other] { $count } महिन्यांपूर्वी
}
time-ago-years = { $count ->
    [one] { $count } वर्षापूर्वी
   *[other] { $count } वर्षांपूर्वी
}

time-date-at = { $date } रोजी { $time }
time-date-at-zone = { $date } रोजी { $time } { $zone }

time-picker-title = वेळ
time-picker-hint = “tomorrow 5pm”, “next monday”, “dec 25” किंवा “in 2 hours” असे लिहून पाहा
time-style-countdown = काउंटडाउन
time-style-since = किती वेळ झाला
time-style-time = वेळ
time-style-date = तारीख
time-style-date-time = तारीख आणि वेळ
time-suggest-countdown = काउंटडाउन करा: { $when }
time-suggest-local = प्रत्येकाच्या स्थानिक वेळेत दाखवा: { $when }
