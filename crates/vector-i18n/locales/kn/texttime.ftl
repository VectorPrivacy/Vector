### kn: machine-drafted, awaiting review by native speakers.

time-relative-now = ಈಗ
time-in-seconds = { $count ->
    [one] { $count } ಸೆಕೆಂಡ್‌ನಲ್ಲಿ
   *[other] { $count } ಸೆಕೆಂಡ್‌ಗಳಲ್ಲಿ
}
time-in-minutes = { $count ->
    [one] { $count } ನಿಮಿಷದಲ್ಲಿ
   *[other] { $count } ನಿಮಿಷಗಳಲ್ಲಿ
}
time-in-hours = { $count ->
    [one] { $count } ಗಂಟೆಯಲ್ಲಿ
   *[other] { $count } ಗಂಟೆಗಳಲ್ಲಿ
}
time-in-days = { $count ->
    [one] { $count } ದಿನದಲ್ಲಿ
   *[other] { $count } ದಿನಗಳಲ್ಲಿ
}
time-in-months = { $count ->
    [one] { $count } ತಿಂಗಳಲ್ಲಿ
   *[other] { $count } ತಿಂಗಳುಗಳಲ್ಲಿ
}
time-in-years = { $count ->
    [one] { $count } ವರ್ಷದಲ್ಲಿ
   *[other] { $count } ವರ್ಷಗಳಲ್ಲಿ
}
time-ago-seconds = { $count ->
    [one] { $count } ಸೆಕೆಂಡ್ ಹಿಂದೆ
   *[other] { $count } ಸೆಕೆಂಡ್‌ಗಳ ಹಿಂದೆ
}
time-ago-minutes = { $count ->
    [one] { $count } ನಿಮಿಷದ ಹಿಂದೆ
   *[other] { $count } ನಿಮಿಷಗಳ ಹಿಂದೆ
}
time-ago-hours = { $count ->
    [one] { $count } ಗಂಟೆಯ ಹಿಂದೆ
   *[other] { $count } ಗಂಟೆಗಳ ಹಿಂದೆ
}
time-ago-days = { $count ->
    [one] { $count } ದಿನದ ಹಿಂದೆ
   *[other] { $count } ದಿನಗಳ ಹಿಂದೆ
}
time-ago-weeks = { $count ->
    [one] { $count } ವಾರದ ಹಿಂದೆ
   *[other] { $count } ವಾರಗಳ ಹಿಂದೆ
}
time-ago-months = { $count ->
    [one] { $count } ತಿಂಗಳ ಹಿಂದೆ
   *[other] { $count } ತಿಂಗಳುಗಳ ಹಿಂದೆ
}
time-ago-years = { $count ->
    [one] { $count } ವರ್ಷದ ಹಿಂದೆ
   *[other] { $count } ವರ್ಷಗಳ ಹಿಂದೆ
}
time-date-at = { $date }, { $time }
time-date-at-zone = { $date }, { $time } { $zone }
time-picker-title = ಸಮಯ
time-picker-hint = “tomorrow 5pm”, “next monday”, “dec 25” ಅಥವಾ “in 2 hours” ಪ್ರಯತ್ನಿಸಿ
time-style-countdown = ಕೌಂಟ್‌ಡೌನ್
time-style-since = ಕಳೆದ ಸಮಯ
time-style-time = ಸಮಯ
time-style-date = ದಿನಾಂಕ
time-style-date-time = ದಿನಾಂಕ ಮತ್ತು ಸಮಯ
time-suggest-countdown = ಕೌಂಟ್‌ಡೌನ್ ಆಗಿಸಿ: { $when }
time-suggest-local = ಎಲ್ಲರ ಸಮಯದಲ್ಲಿ ತೋರಿಸಿ: { $when }
