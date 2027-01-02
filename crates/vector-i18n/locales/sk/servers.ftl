server-notice-offline = Vector sa k tomuto serveru nedávno nedokázal pripojiť. Nahrávania sa smerujú inam, kým znova neodpovie.
server-notice-maxed = Limit na tomto serveri je vyčerpaný. Nahrávania sa smerujú inam, kým sa neuvoľní.
server-notice-no-access = Tento server neprijíma nahrávania z tvojho účtu.
server-notice-disabled = Vypnuté — nahrávania sa sem nesmerujú.
server-remove = Odstrániť
server-add-failed = Server sa nepodarilo pridať
server-disable = Vypnúť
server-enable = Zapnúť
server-latency = Latencia
server-upload = Nahrávanie
server-best = Najlepšie
server-unit-ms = ms
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
    [one] { $count } nahratie
    [few] { $count } nahratia
    [many] { $count } nahratia
   *[other] { $count } nahratí
}
server-speed-of-last = { $count ->
    [one] Rýchlosť tvojho posledného nahrávania
    [few] Rýchlosť tvojich posledných { $count } nahrávaní
    [many] Rýchlosť tvojich posledných { $count } nahrávaní
   *[other] Rýchlosť tvojich posledných { $count } nahrávaní
}
server-meter-of = z { $size }
server-accepts-up-to = Prijíma súbory do { $size }.
server-no-access = Bez prístupu
server-member = Člen
server-your-plan = Tvoj plán
server-per-file = na súbor
server-storage = Úložisko
server-files = { $count ->
    [one] { $count } súbor
    [few] { $count } súbory
    [many] { $count } súboru
   *[other] { $count } súborov
}
server-today = Dnes
server-resets = obnoví sa o 00:00 UTC
server-caps-title = Čo sme sa naučili
server-caps-blurb = Tento server neuvádza, čo prijíma, takže sa Vector učí pri odosielaní: najväčší súbor, ktorý prijal pre každý typ, a typy, ktoré odmietol. Nahrávania sa automaticky smerujú na najvhodnejší server.
server-caps-loading = Načítavam…
server-caps-error = Údaje o schopnostiach sa nepodarilo načítať.
server-caps-none = Zatiaľ žiadne údaje o schopnostiach. Vector sa učí limity typov a veľkostí súborov každého servera, keď odosielaš súbory.
server-caps-accepts = Prijíma
server-caps-limited = Obmedzená veľkosť
server-caps-rejects = Odmieta
server-cap-encrypted = Šifrované
    .tip = Otestované so šifrovanými dátami chatu
server-cap-public = Verejné
    .tip = Otestované s verejnými nahrávaniami (avatar, banner atď.)
server-cap-max = max. { $size }
server-cap-rejects-from = odmieta ≥ { $size }
server-exists = Server už existuje
server-not-found = Server sa nenašiel
server-is-default = Predvolený server sa nedá pridať ako vlastný
