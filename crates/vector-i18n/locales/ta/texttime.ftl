### ta: machine-drafted, awaiting review by native speakers.
time-relative-now = இப்போது
time-in-seconds = { $count ->
    [one] { $count } விநாடியில்
   *[other] { $count } விநாடிகளில்
}
time-in-minutes = { $count ->
    [one] { $count } நிமிடத்தில்
   *[other] { $count } நிமிடங்களில்
}
time-in-hours = { $count ->
    [one] { $count } மணிநேரத்தில்
   *[other] { $count } மணிநேரங்களில்
}
time-in-days = { $count ->
    [one] { $count } நாளில்
   *[other] { $count } நாட்களில்
}
time-in-months = { $count ->
    [one] { $count } மாதத்தில்
   *[other] { $count } மாதங்களில்
}
time-in-years = { $count ->
    [one] { $count } ஆண்டில்
   *[other] { $count } ஆண்டுகளில்
}
time-ago-seconds = { $count ->
    [one] { $count } விநாடிக்கு முன்
   *[other] { $count } விநாடிகளுக்கு முன்
}
time-ago-minutes = { $count ->
    [one] { $count } நிமிடத்துக்கு முன்
   *[other] { $count } நிமிடங்களுக்கு முன்
}
time-ago-hours = { $count ->
    [one] { $count } மணிநேரத்துக்கு முன்
   *[other] { $count } மணிநேரங்களுக்கு முன்
}
time-ago-days = { $count ->
    [one] { $count } நாளுக்கு முன்
   *[other] { $count } நாட்களுக்கு முன்
}
time-ago-months = { $count ->
    [one] { $count } மாதத்துக்கு முன்
   *[other] { $count } மாதங்களுக்கு முன்
}
time-ago-years = { $count ->
    [one] { $count } ஆண்டுக்கு முன்
   *[other] { $count } ஆண்டுகளுக்கு முன்
}
time-date-at = { $date } அன்று { $time }
time-date-at-zone = { $date } அன்று { $time } { $zone }
time-picker-title = நேரம்
time-picker-hint = “tomorrow 5pm”, “next monday”, “dec 25” அல்லது “in 2 hours” என முயலவும்
time-style-countdown = கவுண்ட்டவுன்
time-style-since = கடந்த நேரம்
time-style-time = நேரம்
time-style-date = தேதி
time-style-date-time = தேதியும் நேரமும்
time-suggest-countdown = கவுண்ட்டவுன் ஆக்கு: { $when }
time-suggest-local = அனைவரின் நேரத்திலும் காட்டு: { $when }
