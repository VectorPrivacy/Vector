### lt: machine-drafted, awaiting review by native speakers.

time-relative-now = dabar

time-in-seconds = { $count ->
    [one] po { $count } sekundės
    [few] po { $count } sekundžių
    [many] po { $count } sekundės
   *[other] po { $count } sekundžių
}

time-in-minutes = { $count ->
    [one] po { $count } minutės
    [few] po { $count } minučių
    [many] po { $count } minutės
   *[other] po { $count } minučių
}

time-in-hours = { $count ->
    [one] po { $count } valandos
    [few] po { $count } valandų
    [many] po { $count } valandos
   *[other] po { $count } valandų
}

time-in-days = { $count ->
    [one] po { $count } dienos
    [few] po { $count } dienų
    [many] po { $count } dienos
   *[other] po { $count } dienų
}

time-in-months = { $count ->
    [one] po { $count } mėnesio
    [few] po { $count } mėnesių
    [many] po { $count } mėnesio
   *[other] po { $count } mėnesių
}

time-in-years = { $count ->
    [one] po { $count } metų
    [few] po { $count } metų
    [many] po { $count } metų
   *[other] po { $count } metų
}

time-ago-seconds = { $count ->
    [one] prieš { $count } sekundę
    [few] prieš { $count } sekundes
    [many] prieš { $count } sekundės
   *[other] prieš { $count } sekundžių
}

time-ago-minutes = { $count ->
    [one] prieš { $count } minutę
    [few] prieš { $count } minutes
    [many] prieš { $count } minutės
   *[other] prieš { $count } minučių
}

time-ago-hours = { $count ->
    [one] prieš { $count } valandą
    [few] prieš { $count } valandas
    [many] prieš { $count } valandos
   *[other] prieš { $count } valandų
}

time-ago-days = { $count ->
    [one] prieš { $count } dieną
    [few] prieš { $count } dienas
    [many] prieš { $count } dienos
   *[other] prieš { $count } dienų
}

time-ago-weeks = { $count ->
    [one] prieš { $count } savaitę
    [few] prieš { $count } savaites
    [many] prieš { $count } savaitės
   *[other] prieš { $count } savaičių
}

time-ago-months = { $count ->
    [one] prieš { $count } mėnesį
    [few] prieš { $count } mėnesius
    [many] prieš { $count } mėnesio
   *[other] prieš { $count } mėnesių
}

time-ago-years = { $count ->
    [one] prieš { $count } metus
    [few] prieš { $count } metus
    [many] prieš { $count } metų
   *[other] prieš { $count } metų
}

time-date-at = { $date }, { $time }

time-date-at-zone = { $date }, { $time } { $zone }

time-picker-title = Laikas

time-picker-hint = Pabandyk „tomorrow 5pm“, „next monday“, „dec 25“ arba „in 2 hours“

time-style-countdown = Atgalinis skaičiavimas

time-style-since = Kiek laiko praėjo

time-style-time = Laikas

time-style-date = Data

time-style-date-time = Data ir laikas

time-suggest-countdown = Skaičiuoti likusį laiką: { $when }

time-suggest-local = Rodyti kiekvieno vietos laiku: { $when }
