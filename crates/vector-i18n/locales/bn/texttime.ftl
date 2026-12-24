### bn: machine-drafted, awaiting review by native speakers.
time-relative-now = এখন
time-in-seconds = { $count ->
    [one] { $count } সেকেন্ড পরে
   *[other] { $count } সেকেন্ড পরে
}
time-in-minutes = { $count ->
    [one] { $count } মিনিট পরে
   *[other] { $count } মিনিট পরে
}
time-in-hours = { $count ->
    [one] { $count } ঘণ্টা পরে
   *[other] { $count } ঘণ্টা পরে
}
time-in-days = { $count ->
    [one] { $count } দিন পরে
   *[other] { $count } দিন পরে
}
time-in-months = { $count ->
    [one] { $count } মাস পরে
   *[other] { $count } মাস পরে
}
time-in-years = { $count ->
    [one] { $count } বছর পরে
   *[other] { $count } বছর পরে
}
time-ago-seconds = { $count ->
    [one] { $count } সেকেন্ড আগে
   *[other] { $count } সেকেন্ড আগে
}
time-ago-minutes = { $count ->
    [one] { $count } মিনিট আগে
   *[other] { $count } মিনিট আগে
}
time-ago-hours = { $count ->
    [one] { $count } ঘণ্টা আগে
   *[other] { $count } ঘণ্টা আগে
}
time-ago-days = { $count ->
    [one] { $count } দিন আগে
   *[other] { $count } দিন আগে
}
time-ago-weeks = { $count ->
    [one] { $count } সপ্তাহ আগে
   *[other] { $count } সপ্তাহ আগে
}
time-ago-months = { $count ->
    [one] { $count } মাস আগে
   *[other] { $count } মাস আগে
}
time-ago-years = { $count ->
    [one] { $count } বছর আগে
   *[other] { $count } বছর আগে
}
time-date-at = { $date }, { $time }
time-date-at-zone = { $date }, { $time } { $zone }
time-picker-title = সময়
time-picker-hint = লিখে দেখুন “tomorrow 5pm”, “next monday”, “dec 25” বা “in 2 hours”
time-style-countdown = কাউন্টডাউন
time-style-since = কতক্ষণ আগে
time-style-time = সময়
time-style-date = তারিখ
time-style-date-time = তারিখ ও সময়
time-suggest-countdown = কাউন্টডাউন করুন: { $when }
time-suggest-local = যার যার সময়ে দেখান: { $when }
