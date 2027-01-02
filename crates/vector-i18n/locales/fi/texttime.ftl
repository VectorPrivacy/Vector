### fi: machine-drafted, awaiting review by native speakers.
### Viesteihin kirjoitetut ajat, näytetään kunkin lukijan omalla aikavyöhykkeellä.

## Kuinka kaukana aika on

time-relative-now = nyt
time-in-seconds = { $count ->
    [one] { $count } sekunnin päästä
   *[other] { $count } sekunnin päästä
}
time-in-minutes = { $count ->
    [one] { $count } minuutin päästä
   *[other] { $count } minuutin päästä
}
time-in-hours = { $count ->
    [one] { $count } tunnin päästä
   *[other] { $count } tunnin päästä
}
time-in-days = { $count ->
    [one] { $count } päivän päästä
   *[other] { $count } päivän päästä
}
time-in-months = { $count ->
    [one] { $count } kuukauden päästä
   *[other] { $count } kuukauden päästä
}
time-in-years = { $count ->
    [one] { $count } vuoden päästä
   *[other] { $count } vuoden päästä
}
time-ago-seconds = { $count ->
    [one] { $count } sekunti sitten
   *[other] { $count } sekuntia sitten
}
time-ago-minutes = { $count ->
    [one] { $count } minuutti sitten
   *[other] { $count } minuuttia sitten
}
time-ago-hours = { $count ->
    [one] { $count } tunti sitten
   *[other] { $count } tuntia sitten
}
time-ago-days = { $count ->
    [one] { $count } päivä sitten
   *[other] { $count } päivää sitten
}
time-ago-weeks = { $count ->
    [one] { $count } viikko sitten
   *[other] { $count } viikkoa sitten
}
time-ago-months = { $count ->
    [one] { $count } kuukausi sitten
   *[other] { $count } kuukautta sitten
}
time-ago-years = { $count ->
    [one] { $count } vuosi sitten
   *[other] { $count } vuotta sitten
}

## Täysi päivämäärä ja kellonaika

time-date-at = { $date } klo { $time }
time-date-at-zone = { $date } klo { $time } { $zone }

## Viestikentän aikavalitsin

time-picker-title = Aika
time-picker-hint = Kirjoita englanniksi, esim. ”tomorrow 5pm”, ”next monday”, ”dec 25” tai ”in 2 hours”
time-style-countdown = Lähtölaskenta
time-style-since = Kulunut aika
time-style-time = Aika
time-style-date = Päivämäärä
time-style-date-time = Päivämäärä ja aika
time-suggest-countdown = Muuta lähtölaskennaksi: { $when }
time-suggest-local = Näytä kaikille heidän omassa ajassaan: { $when }
