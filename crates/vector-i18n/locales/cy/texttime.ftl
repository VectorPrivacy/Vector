### cy: machine-drafted, awaiting review by native speakers.

time-relative-now = ar hyn o bryd

time-in-seconds = ymhen { $count } eiliad

time-in-minutes = { $count ->
    [2] ymhen { $count } funud
   *[other] ymhen { $count } munud
}

time-in-hours = ymhen { $count } awr

time-in-days = { $count ->
    [2] ymhen { $count } ddiwrnod
   *[other] ymhen { $count } diwrnod
}

time-in-months = { $count ->
    [2] ymhen { $count } fis
   *[other] ymhen { $count } mis
}

time-in-years = { $count ->
    [1] ymhen { $count } flwyddyn
    [2] ymhen { $count } flynedd
    [3] ymhen { $count } blynedd
    [4] ymhen { $count } blynedd
    [6] ymhen { $count } blynedd
   *[other] ymhen { $count } mlynedd
}

time-ago-seconds = { $count } eiliad yn ôl

time-ago-minutes = { $count ->
    [2] { $count } funud yn ôl
   *[other] { $count } munud yn ôl
}

time-ago-hours = { $count } awr yn ôl

time-ago-days = { $count ->
    [2] { $count } ddiwrnod yn ôl
   *[other] { $count } diwrnod yn ôl
}

time-ago-weeks = { $count } wythnos yn ôl

time-ago-months = { $count ->
    [2] { $count } fis yn ôl
   *[other] { $count } mis yn ôl
}

time-ago-years = { $count ->
    [1] { $count } flwyddyn yn ôl
    [2] { $count } flynedd yn ôl
    [3] { $count } blynedd yn ôl
    [4] { $count } blynedd yn ôl
    [6] { $count } blynedd yn ôl
   *[other] { $count } mlynedd yn ôl
}

time-date-at = { $date } am { $time }

time-date-at-zone = { $date } am { $time } { $zone }

time-picker-title = Amser

time-picker-hint = Rhowch gynnig ar “tomorrow 5pm”, “next monday”, “dec 25” neu “in 2 hours”

time-style-countdown = Cyfri i lawr

time-style-since = Amser ers hynny

time-style-time = Amser

time-style-date = Dyddiad

time-style-date-time = Dyddiad ac amser

time-suggest-countdown = Cyfri i lawr at: { $when }

time-suggest-local = Dangos yn amser lleol pawb: { $when }
