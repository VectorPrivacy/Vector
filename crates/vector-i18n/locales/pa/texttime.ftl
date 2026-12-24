### pa: machine-drafted, awaiting review by native speakers.

time-relative-now = ਹੁਣੇ

time-in-seconds = { $count ->
    [one] { $count } ਸਕਿੰਟ ਵਿੱਚ
   *[other] { $count } ਸਕਿੰਟਾਂ ਵਿੱਚ
}

time-in-minutes = { $count ->
    [one] { $count } ਮਿੰਟ ਵਿੱਚ
   *[other] { $count } ਮਿੰਟਾਂ ਵਿੱਚ
}

time-in-hours = { $count ->
    [one] { $count } ਘੰਟੇ ਵਿੱਚ
   *[other] { $count } ਘੰਟਿਆਂ ਵਿੱਚ
}

time-in-days = { $count ->
    [one] { $count } ਦਿਨ ਵਿੱਚ
   *[other] { $count } ਦਿਨਾਂ ਵਿੱਚ
}

time-in-months = { $count ->
    [one] { $count } ਮਹੀਨੇ ਵਿੱਚ
   *[other] { $count } ਮਹੀਨਿਆਂ ਵਿੱਚ
}

time-in-years = { $count ->
    [one] { $count } ਸਾਲ ਵਿੱਚ
   *[other] { $count } ਸਾਲਾਂ ਵਿੱਚ
}

time-ago-seconds = { $count ->
    [one] { $count } ਸਕਿੰਟ ਪਹਿਲਾਂ
   *[other] { $count } ਸਕਿੰਟ ਪਹਿਲਾਂ
}

time-ago-minutes = { $count ->
    [one] { $count } ਮਿੰਟ ਪਹਿਲਾਂ
   *[other] { $count } ਮਿੰਟ ਪਹਿਲਾਂ
}

time-ago-hours = { $count ->
    [one] { $count } ਘੰਟਾ ਪਹਿਲਾਂ
   *[other] { $count } ਘੰਟੇ ਪਹਿਲਾਂ
}

time-ago-days = { $count ->
    [one] { $count } ਦਿਨ ਪਹਿਲਾਂ
   *[other] { $count } ਦਿਨ ਪਹਿਲਾਂ
}
time-ago-weeks = { $count ->
    [one] { $count } ਹਫ਼ਤਾ ਪਹਿਲਾਂ
   *[other] { $count } ਹਫ਼ਤੇ ਪਹਿਲਾਂ
}

time-ago-months = { $count ->
    [one] { $count } ਮਹੀਨਾ ਪਹਿਲਾਂ
   *[other] { $count } ਮਹੀਨੇ ਪਹਿਲਾਂ
}

time-ago-years = { $count ->
    [one] { $count } ਸਾਲ ਪਹਿਲਾਂ
   *[other] { $count } ਸਾਲ ਪਹਿਲਾਂ
}

time-date-at = { $date }, { $time }

time-date-at-zone = { $date }, { $time } { $zone }

time-picker-title = ਸਮਾਂ

time-picker-hint = “tomorrow 5pm”, “next monday”, “dec 25” ਜਾਂ “in 2 hours” ਲਿਖ ਕੇ ਦੇਖੋ

time-style-countdown = ਕਾਊਂਟਡਾਊਨ

time-style-since = ਕਿੰਨਾ ਸਮਾਂ ਹੋਇਆ

time-style-time = ਸਮਾਂ

time-style-date = ਤਾਰੀਖ਼

time-style-date-time = ਤਾਰੀਖ਼ ਅਤੇ ਸਮਾਂ

time-suggest-countdown = ਕਾਊਂਟਡਾਊਨ ਬਣਾਓ: { $when }

time-suggest-local = ਸਭ ਨੂੰ ਆਪਣੇ ਟਾਈਮ ਜ਼ੋਨ ਵਿੱਚ ਦਿਖਾਓ: { $when }
