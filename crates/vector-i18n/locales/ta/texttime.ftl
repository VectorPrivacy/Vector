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
   *[other] { $count } மணிநேரத்தில்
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
    [one] { $count } வருடத்தில்
   *[other] { $count } வருடங்களில்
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
   *[other] { $count } மணிநேரத்துக்கு முன்
}
time-ago-days = { $count ->
    [one] { $count } நாளுக்கு முன்
   *[other] { $count } நாட்களுக்கு முன்
}
time-ago-weeks = { $count ->
    [one] { $count } வாரத்துக்கு முன்
   *[other] { $count } வாரங்களுக்கு முன்
}
time-ago-months = { $count ->
    [one] { $count } மாதத்துக்கு முன்
   *[other] { $count } மாதங்களுக்கு முன்
}
time-ago-years = { $count ->
    [one] { $count } வருடத்துக்கு முன்
   *[other] { $count } வருடங்களுக்கு முன்
}
time-date-at = { $date }, { $time }
time-date-at-zone = { $date }, { $time } { $zone }
time-picker-title = நேரம்
time-picker-hint = ஆங்கிலத்தில் “tomorrow 5pm”, “next monday”, “dec 25” அல்லது “in 2 hours” என்று டைப் செய்து பாருங்கள்
time-style-countdown = கவுண்ட்டவுன்
time-style-since = எவ்வளவு நேரம் ஆனது
time-style-time = நேரம்
time-style-date = தேதி
time-style-date-time = தேதியும் நேரமும்
time-suggest-countdown = கவுண்ட்டவுனாக மாற்று: { $when }
time-suggest-local = ஒவ்வொருவரின் ஊர் நேரத்திலும் காட்டு: { $when }
