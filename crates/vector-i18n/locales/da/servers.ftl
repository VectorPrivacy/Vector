### da: machine-drafted, awaiting review by native speakers.
server-notice-offline = Vector har for nylig ikke kunnet nå denne server. Uploads sendes til andre servere, indtil den svarer igen.
server-notice-maxed = En kvote på denne server er brugt op. Uploads sendes til andre servere, indtil der er plads igen.
server-notice-no-access = Denne server tager ikke imod uploads fra din konto.
server-notice-disabled = Slået fra – der sendes ikke uploads hertil.
server-remove = Fjern
server-add-failed = Kunne ikke tilføje server
server-disable = Deaktivér
server-enable = Aktivér
server-latency = Svartid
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
server-caps-title = Det har vi lært
server-caps-blurb = Serveren oplyser ikke, hvad den tager imod, så Vector lærer det, efterhånden som du sender: den største fil af hver type, den har taget imod, og de typer, den har afvist. Uploads sendes automatisk til den server, der passer bedst.
server-caps-loading = Indlæser…
server-caps-error = Kunne ikke hente, hvad serveren tager imod.
server-caps-none = Vi ved ikke noget om serveren endnu. Vector lærer hver servers grænser for filtyper og størrelse, efterhånden som du sender filer.
server-caps-accepts = Tager imod
server-caps-limited = Begrænset størrelse
server-caps-rejects = Afviser
server-cap-encrypted = Krypteret
    .tip = Testet med krypterede chatdata
server-cap-public = Offentlig
    .tip = Testet med offentlige uploads (avatar, banner osv.)
server-cap-max = maks. { $size }
server-cap-rejects-from = afviser ≥ { $size }

server-exists = Serveren findes allerede
server-not-found = Serveren blev ikke fundet
server-is-default = En standardserver kan ikke tilføjes som din egen
