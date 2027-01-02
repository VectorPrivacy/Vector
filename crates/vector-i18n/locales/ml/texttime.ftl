### ml: machine-drafted, awaiting review by native speakers.

time-relative-now = ഇപ്പോൾ
time-in-seconds = { $count ->
    [one] { $count } സെക്കൻഡിനുള്ളിൽ
   *[other] { $count } സെക്കൻഡിനുള്ളിൽ
}
time-in-minutes = { $count ->
    [one] { $count } മിനിറ്റിനുള്ളിൽ
   *[other] { $count } മിനിറ്റിനുള്ളിൽ
}
time-in-hours = { $count ->
    [one] { $count } മണിക്കൂറിനുള്ളിൽ
   *[other] { $count } മണിക്കൂറിനുള്ളിൽ
}
time-in-days = { $count ->
    [one] { $count } ദിവസത്തിനുള്ളിൽ
   *[other] { $count } ദിവസത്തിനുള്ളിൽ
}
time-in-months = { $count ->
    [one] { $count } മാസത്തിനുള്ളിൽ
   *[other] { $count } മാസത്തിനുള്ളിൽ
}
time-in-years = { $count ->
    [one] { $count } വർഷത്തിനുള്ളിൽ
   *[other] { $count } വർഷത്തിനുള്ളിൽ
}
time-ago-seconds = { $count ->
    [one] { $count } സെക്കൻഡ് മുമ്പ്
   *[other] { $count } സെക്കൻഡ് മുമ്പ്
}
time-ago-minutes = { $count ->
    [one] { $count } മിനിറ്റ് മുമ്പ്
   *[other] { $count } മിനിറ്റ് മുമ്പ്
}
time-ago-hours = { $count ->
    [one] { $count } മണിക്കൂർ മുമ്പ്
   *[other] { $count } മണിക്കൂർ മുമ്പ്
}
time-ago-days = { $count ->
    [one] { $count } ദിവസം മുമ്പ്
   *[other] { $count } ദിവസം മുമ്പ്
}
time-ago-weeks = { $count ->
    [one] { $count } ആഴ്ച മുമ്പ്
   *[other] { $count } ആഴ്ച മുമ്പ്
}
time-ago-months = { $count ->
    [one] { $count } മാസം മുമ്പ്
   *[other] { $count } മാസം മുമ്പ്
}
time-ago-years = { $count ->
    [one] { $count } വർഷം മുമ്പ്
   *[other] { $count } വർഷം മുമ്പ്
}
time-date-at = { $date }, { $time }
time-date-at-zone = { $date }, { $time } { $zone }
time-picker-title = സമയം
time-picker-hint = “tomorrow 5pm”, “next monday”, “dec 25” അല്ലെങ്കിൽ “in 2 hours” ശ്രമിക്കുക
time-style-countdown = കൗണ്ട്ഡൗൺ
time-style-since = കഴിഞ്ഞ സമയം
time-style-time = സമയം
time-style-date = തീയതി
time-style-date-time = തീയതിയും സമയവും
time-suggest-countdown = കൗണ്ട്ഡൗൺ ആക്കുക: { $when }
time-suggest-local = എല്ലാവരുടെയും സമയത്തിൽ കാണിക്കുക: { $when }
