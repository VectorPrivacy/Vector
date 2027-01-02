### gu: machine-drafted, awaiting review by native speakers.
time-relative-now = હમણાં
time-in-seconds = { $count ->
    [one] { $count } સેકન્ડમાં
   *[other] { $count } સેકન્ડમાં
}
time-in-minutes = { $count ->
    [one] { $count } મિનિટમાં
   *[other] { $count } મિનિટમાં
}
time-in-hours = { $count ->
    [one] { $count } કલાકમાં
   *[other] { $count } કલાકમાં
}
time-in-days = { $count ->
    [one] { $count } દિવસમાં
   *[other] { $count } દિવસમાં
}
time-in-months = { $count ->
    [one] { $count } મહિનામાં
   *[other] { $count } મહિનામાં
}
time-in-years = { $count ->
    [one] { $count } વર્ષમાં
   *[other] { $count } વર્ષમાં
}
time-ago-seconds = { $count ->
    [one] { $count } સેકન્ડ પહેલાં
   *[other] { $count } સેકન્ડ પહેલાં
}
time-ago-minutes = { $count ->
    [one] { $count } મિનિટ પહેલાં
   *[other] { $count } મિનિટ પહેલાં
}
time-ago-hours = { $count ->
    [one] { $count } કલાક પહેલાં
   *[other] { $count } કલાક પહેલાં
}
time-ago-days = { $count ->
    [one] { $count } દિવસ પહેલાં
   *[other] { $count } દિવસ પહેલાં
}
time-ago-weeks = { $count ->
    [one] { $count } અઠવાડિયા પહેલાં
   *[other] { $count } અઠવાડિયાં પહેલાં
}
time-ago-months = { $count ->
    [one] { $count } મહિના પહેલાં
   *[other] { $count } મહિના પહેલાં
}
time-ago-years = { $count ->
    [one] { $count } વર્ષ પહેલાં
   *[other] { $count } વર્ષ પહેલાં
}
time-date-at = { $date }, { $time } વાગ્યે
time-date-at-zone = { $date }, { $time } { $zone } વાગ્યે
time-picker-title = સમય
time-picker-hint = “tomorrow 5pm”, “next monday”, “dec 25” કે “in 2 hours” અજમાવો
time-style-countdown = કાઉન્ટડાઉન
time-style-since = કેટલો સમય થયો
time-style-time = સમય
time-style-date = તારીખ
time-style-date-time = તારીખ અને સમય
time-suggest-countdown = કાઉન્ટડાઉન બનાવો: { $when }
time-suggest-local = દરેકને પોતાના સમય પ્રમાણે બતાવો: { $when }
