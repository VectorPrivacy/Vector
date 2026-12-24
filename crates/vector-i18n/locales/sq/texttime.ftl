### sq: machine-drafted, awaiting review by native speakers.

time-relative-now = tani

time-in-seconds = { $count ->
    [one] pas { $count } sekonde
   *[other] pas { $count } sekondash
}

time-in-minutes = { $count ->
    [one] pas { $count } minute
   *[other] pas { $count } minutash
}

time-in-hours = { $count ->
    [one] pas { $count } ore
   *[other] pas { $count } orësh
}

time-in-days = { $count ->
    [one] pas { $count } dite
   *[other] pas { $count } ditësh
}

time-in-months = { $count ->
    [one] pas { $count } muaji
   *[other] pas { $count } muajsh
}

time-in-years = { $count ->
    [one] pas { $count } viti
   *[other] pas { $count } vjetësh
}

time-ago-seconds = { $count ->
    [one] { $count } sekondë më parë
   *[other] { $count } sekonda më parë
}

time-ago-minutes = { $count ->
    [one] { $count } minutë më parë
   *[other] { $count } minuta më parë
}

time-ago-hours = { $count ->
    [one] { $count } orë më parë
   *[other] { $count } orë më parë
}

time-ago-days = { $count ->
    [one] { $count } ditë më parë
   *[other] { $count } ditë më parë
}

time-ago-weeks = { $count ->
    [one] { $count } javë më parë
   *[other] { $count } javë më parë
}

time-ago-months = { $count ->
    [one] { $count } muaj më parë
   *[other] { $count } muaj më parë
}

time-ago-years = { $count ->
    [one] { $count } vit më parë
   *[other] { $count } vjet më parë
}

time-date-at = { $date }, në orën { $time }

time-date-at-zone = { $date }, në orën { $time } { $zone }

time-picker-title = Koha

time-picker-hint = Provo në anglisht “tomorrow 5pm”, “next monday”, “dec 25” ose “in 2 hours”

time-style-countdown = Numërim mbrapsht

time-style-since = Koha që nga

time-style-time = Ora

time-style-date = Data

time-style-date-time = Data dhe ora

time-suggest-countdown = Bëje numërim mbrapsht: { $when }

time-suggest-local = Shfaq në orën e secilit: { $when }
