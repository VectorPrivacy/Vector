### tr: machine-drafted, awaiting review by native speakers.

time-relative-now = şimdi
time-in-seconds = { $count ->
    [one] { $count } saniye sonra
   *[other] { $count } saniye sonra
}
time-in-minutes = { $count ->
    [one] { $count } dakika sonra
   *[other] { $count } dakika sonra
}
time-in-hours = { $count ->
    [one] { $count } saat sonra
   *[other] { $count } saat sonra
}
time-in-days = { $count ->
    [one] { $count } gün sonra
   *[other] { $count } gün sonra
}
time-in-months = { $count ->
    [one] { $count } ay sonra
   *[other] { $count } ay sonra
}
time-in-years = { $count ->
    [one] { $count } yıl sonra
   *[other] { $count } yıl sonra
}
time-ago-seconds = { $count ->
    [one] { $count } saniye önce
   *[other] { $count } saniye önce
}
time-ago-minutes = { $count ->
    [one] { $count } dakika önce
   *[other] { $count } dakika önce
}
time-ago-hours = { $count ->
    [one] { $count } saat önce
   *[other] { $count } saat önce
}
time-ago-days = { $count ->
    [one] { $count } gün önce
   *[other] { $count } gün önce
}
time-ago-weeks = { $count ->
    [one] { $count } hafta önce
   *[other] { $count } hafta önce
}
time-ago-months = { $count ->
    [one] { $count } ay önce
   *[other] { $count } ay önce
}
time-ago-years = { $count ->
    [one] { $count } yıl önce
   *[other] { $count } yıl önce
}

## A full date and time

time-date-at = { $date } { $time }
time-date-at-zone = { $date } { $time } { $zone }

## The time picker in the composer

time-picker-title = Saat
time-picker-hint = Şunları dene: “tomorrow 5pm”, “next monday”, “dec 25” veya “in 2 hours”
time-style-countdown = Geri sayım
time-style-since = Üzerinden geçen süre
time-style-time = Saat
time-style-date = Tarih
time-style-date-time = Tarih ve saat
time-suggest-countdown = Geri sayım yap: { $when }
time-suggest-local = Herkese kendi saatinde göster: { $when }
