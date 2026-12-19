server-notice-offline = Vector kunne ikke nå denne server for nylig. Uploads sendes andre steder hen, indtil den svarer igen.
server-notice-maxed = En kvote på denne server er brugt op. Uploads sendes andre steder hen, indtil der er plads igen.
server-notice-no-access = Denne server tager ikke imod uploads fra din konto.
server-notice-disabled = Deaktiveret — uploads sendes ikke hertil.
server-remove = Fjern
server-add-failed = Kunne ikke tilføje server
server-disable = Deaktivér
server-enable = Aktivér
server-latency = Latenstid
server-upload = Upload
server-best = Bedst
server-unit-ms = ms
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
    [one] { $count } upload
   *[other] { $count } uploads
}
server-speed-of-last = { $count ->
    [one] Hastighed på din seneste upload
   *[other] Hastighed på dine seneste { $count } uploads
}
server-meter-of = af { $size }
server-accepts-up-to = Accepterer filer op til { $size }.
server-no-access = Ingen adgang
server-member = Medlem
server-your-plan = Dit abonnement
server-per-file = pr. fil
server-storage = Lagerplads
server-files = { $count ->
    [one] { $count } fil
   *[other] { $count } filer
}
server-today = I dag
server-resets = nulstilles 00:00 UTC
server-caps-title = Det her har vi lært
server-caps-blurb = Denne server oplyser ikke, hvad den accepterer, så Vector lærer det, mens du sender: den største fil, den har taget imod af hver type, og de typer, den har afvist. Uploads sendes automatisk til den bedst egnede server.
server-caps-loading = Indlæser…
server-caps-error = Kunne ikke indlæse data om funktioner.
server-caps-none = Ingen data om funktioner endnu. Vector lærer hver servers filtyper og størrelsesgrænser, mens du sender filer.
server-caps-accepts = Accepterer
server-caps-limited = Størrelsesbegrænset
server-caps-rejects = Afviser
server-cap-encrypted = Krypteret
    .tip = Testet med krypterede chatdata
server-cap-public = Offentlig
    .tip = Testet med offentlige uploads (avatar, banner osv.)
server-cap-max = maks. { $size }
server-cap-rejects-from = afviser ≥ { $size }

server-exists = Serveren findes allerede
server-not-found = Serveren blev ikke fundet
server-is-default = Kan ikke tilføje en standardserver som brugerdefineret
