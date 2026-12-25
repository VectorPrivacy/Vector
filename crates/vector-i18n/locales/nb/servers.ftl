### nb: machine-drafted, awaiting review by native speakers.
server-notice-offline = Vector fikk nylig ikke kontakt med denne serveren. Opplastinger sendes andre steder til den svarer igjen.
server-notice-maxed = En kvote på denne serveren er brukt opp. Opplastinger sendes andre steder til det blir plass igjen.
server-notice-no-access = Denne serveren tar ikke imot opplastinger fra kontoen din.
server-notice-disabled = Slått av, så ingen opplastinger sendes hit.
server-remove = Fjern
server-add-failed = Kunne ikke legge til serveren
server-disable = Slå av
server-enable = Slå på
server-latency = Forsinkelse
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
    [one] Hastigheten på den siste opplastingen
   *[other] Hastigheten på de siste { $count } opplastingene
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
server-resets = nullstilles kl. 00.00 UTC
server-caps-title = Det vi har lært
server-caps-blurb = Denne serveren oppgir ikke hva den tar imot, så Vector lærer etter hvert som du sender: den største filen den har tatt imot av hver type, og typene den har avvist. Opplastinger sendes automatisk til serveren som passer best.
server-caps-loading = Laster …
server-caps-error = Kunne ikke laste det vi vet om serveren.
server-caps-none = Ingenting å vise ennå. Vector lærer hvilke filtyper og størrelser hver server godtar etter hvert som du sender filer.
server-caps-accepts = Tar imot
server-caps-limited = Begrenset størrelse
server-caps-rejects = Avviser
server-cap-encrypted = Kryptert
    .tip = Testet med krypterte chatdata
server-cap-public = Offentlig
    .tip = Testet med offentlige opplastinger (avatar, banner osv.)
server-cap-max = maks { $size }
server-cap-rejects-from = avviser ≥ { $size }

server-exists = Serveren finnes allerede
server-not-found = Fant ikke serveren
server-is-default = En standardserver kan ikke legges til som egen server
