### et: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector ei ole viimasel ajal selle serveriga ühendust saanud. Seni, kuni server jälle vastab, laaditakse failid üles mujale.

server-notice-maxed = Selle serveri limiit on täis. Seni, kuni ruumi vabaneb, laaditakse failid üles mujale.

server-notice-no-access = See server ei võta sinu kontolt faile vastu.

server-notice-disabled = Väljas – siia faile ei laadita.

server-remove = Eemalda

server-add-failed = Serverit ei õnnestunud lisada

server-disable = Lülita välja

server-enable = Lülita sisse

server-latency = Viiteaeg

server-upload = Üleslaadimine

server-best = Parim

server-unit-ms = ms

server-unit-mbits = Mbit/s

server-mbits = { $speed } Mbit/s

server-uploads = { $count ->
    [one] { $count } üleslaadimine
   *[other] { $count } üleslaadimist
}

server-speed-of-last = { $count ->
    [one] Viimase üleslaadimise kiirus
   *[other] Viimase { $count } üleslaadimise kiirus
}

server-meter-of = / { $size }

server-accepts-up-to = Võtab vastu kuni { $size } suuruseid faile.

server-no-access = Ligipääs puudub

server-member = Liige

server-your-plan = Sinu pakett

server-per-file = faili kohta

server-storage = Salvestusruum

server-files = { $count ->
    [one] { $count } fail
   *[other] { $count } faili
}

server-today = Täna

server-resets = nullitakse kell 00:00 UTC

server-caps-title = Mida oleme teada saanud

server-caps-blurb = See server ei ütle, mida ta vastu võtab, seega õpib Vector failide saatmise käigus: jätab iga failitüübi puhul meelde suurima vastu võetud faili ja need tüübid, millest server on keeldunud. Failid laaditakse automaatselt üles kõige sobivamasse serverisse.

server-caps-loading = Laadimine…

server-caps-error = Serveri võimaluste andmeid ei õnnestunud laadida.

server-caps-none = Andmeid veel pole. Vector saab iga serveri failitüübi- ja suurusepiirangud teada siis, kui faile saadad.

server-caps-accepts = Võtab vastu

server-caps-limited = Piiratud suurusega

server-caps-rejects = Ei võta vastu

server-cap-encrypted = Krüptitud
    .tip = Proovitud krüptitud vestlusandmetega

server-cap-public = Avalik
    .tip = Proovitud avalike üleslaadimistega (profiilipilt, päisepilt jne)

server-cap-max = kuni { $size }

server-cap-rejects-from = alates { $size } ei võta vastu

server-exists = See server on juba lisatud

server-not-found = Serverit ei leitud

server-is-default = Vaikeserverit ei saa enda serverina lisada
