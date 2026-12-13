server-notice-offline = Vector fikk nylig ikke kontakt med denne serveren. Opplastinger rutes andre steder til den svarer igjen.
server-notice-maxed = En kvote på denne serveren er brukt opp. Opplastinger rutes andre steder til den frigjøres.
server-notice-no-access = Denne serveren tar ikke imot opplastinger fra kontoen din.
server-notice-disabled = Deaktivert – opplastinger rutes ikke hit.
server-remove = Fjern
server-add-failed = Kunne ikke legge til serveren
server-disable = Deaktiver
server-enable = Aktiver
server-latency = Ventetid
server-upload = Opplasting
server-best = Best
server-unit-ms = ms
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
    [one] { $count } opplasting
   *[other] { $count } opplastinger
}
server-speed-of-last = { $count ->
    [one] Hastigheten på den siste opplastingen din
   *[other] Hastigheten på dine siste { $count } opplastinger
}
server-meter-of = av { $size }
server-accepts-up-to = Tar imot filer på opptil { $size }.
server-no-access = Ingen tilgang
server-member = Medlem
server-your-plan = Abonnementet ditt
server-per-file = per fil
server-storage = Lagring
server-files = { $count ->
    [one] { $count } fil
   *[other] { $count } filer
}
server-today = I dag
server-resets = nullstilles 00:00 UTC
server-caps-title = Det vi har lært
server-caps-blurb = Denne serveren oppgir ikke hva den tar imot, så Vector lærer etter hvert som du sender: den største filen den har tatt imot av hver type, og typene den har avvist. Opplastinger rutes automatisk til den best egnede serveren.
server-caps-loading = Laster …
server-caps-error = Kunne ikke laste kapabilitetsdata.
server-caps-none = Ingen kapabilitetsdata ennå. Vector lærer hver servers filtype- og størrelsesgrenser når du sender filer.
server-caps-accepts = Tar imot
server-caps-limited = Størrelsesbegrenset
server-caps-rejects = Avviser
server-cap-encrypted = Kryptert
    .tip = Testet med krypterte chatdata
server-cap-public = Offentlig
    .tip = Testet med offentlige opplastinger (avatar, banner osv.)
server-cap-max = maks { $size }
server-cap-rejects-from = avviser ≥ { $size }

server-exists = Serveren finnes allerede
server-not-found = Fant ikke serveren
server-is-default = Kan ikke legge til en standardserver som egendefinert
