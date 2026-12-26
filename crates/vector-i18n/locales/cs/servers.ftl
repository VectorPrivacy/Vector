### cs: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector tento server nedávno nemohl zastihnout. Nahrávání se směruje jinam, dokud neodpoví.

server-notice-maxed = Limit na tomto serveru je vyčerpán. Nahrávání se směruje jinam, dokud se neuvolní.

server-notice-no-access = Tento server nepřijímá nahrávání z tvého účtu.

server-notice-disabled = Vypnuto — nahrávání se sem nesměruje.

server-remove = Odebrat

server-add-failed = Server se nepodařilo přidat

server-disable = Vypnout

server-enable = Zapnout

server-latency = Latence

server-upload = Nahrávání

server-best = Nejlepší

server-unit-ms = ms

server-unit-mbits = Mbit/s

server-mbits = { $speed } Mbit/s

server-uploads = { $count ->
    [one] { $count } nahrání
    [few] { $count } nahrání
    [many] { $count } nahrání
   *[other] { $count } nahrání
}

server-speed-of-last = { $count ->
    [one] Rychlost tvého posledního nahrání
    [few] Rychlost tvých posledních { $count } nahrání
    [many] Rychlost tvých posledních { $count } nahrání
   *[other] Rychlost tvých posledních { $count } nahrání
}

server-meter-of = z { $size }

server-accepts-up-to = Přijímá soubory do { $size }.

server-no-access = Bez přístupu

server-member = Člen

server-your-plan = Tvůj tarif

server-per-file = na soubor

server-storage = Úložiště

server-files = { $count ->
    [one] { $count } soubor
    [few] { $count } soubory
    [many] { $count } souboru
   *[other] { $count } souborů
}

server-today = Dnes

server-resets = obnoví se v 00:00 UTC

server-caps-title = Co jsme zjistili

server-caps-blurb = Tento server neuvádí, co přijímá, takže se Vector učí při odesílání: největší soubor každého typu, který přijal, a typy, které odmítl. Nahrávání se automaticky směruje na nejvhodnější server.

server-caps-loading = Načítám…

server-caps-error = Údaje o schopnostech se nepodařilo načíst.

server-caps-none = Zatím žádné údaje o schopnostech. Vector se učí limity typů a velikostí souborů každého serveru při odesílání.

server-caps-accepts = Přijímá

server-caps-limited = Omezeno velikostí

server-caps-rejects = Odmítá

server-cap-encrypted = Šifrované
    .tip = Otestováno se šifrovanými daty chatu

server-cap-public = Veřejné
    .tip = Otestováno s veřejnými nahráními (avatar, banner atd.)

server-cap-max = max. { $size }

server-cap-rejects-from = odmítá ≥ { $size }

server-exists = Server už existuje

server-not-found = Server nenalezen

server-is-default = Výchozí server nelze přidat jako vlastní
