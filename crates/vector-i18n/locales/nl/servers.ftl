### nl: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector kon deze server onlangs niet bereiken. Uploads gaan naar een andere server tot deze weer reageert.
server-notice-maxed = Je limiet op deze server is bereikt. Uploads gaan naar een andere server tot er weer ruimte is.
server-notice-no-access = Deze server accepteert geen uploads van je account.
server-notice-disabled = Uitgeschakeld, hier gaan geen uploads naartoe.
server-remove = Verwijderen
server-add-failed = Server toevoegen mislukt
server-disable = Uitschakelen
server-enable = Inschakelen
server-latency = Latentie
server-upload = Upload
server-best = Beste
server-unit-ms = ms
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
    [one] { $count } upload
   *[other] { $count } uploads
}
server-speed-of-last = { $count ->
    [one] Snelheid van je laatste upload
   *[other] Snelheid van je laatste { $count } uploads
}
server-meter-of = van { $size }
server-accepts-up-to = Accepteert bestanden tot { $size }.
server-no-access = Geen toegang
server-member = Lid
server-your-plan = Je abonnement
server-per-file = per bestand
server-storage = Opslag
server-files = { $count ->
    [one] { $count } bestand
   *[other] { $count } bestanden
}
server-today = Vandaag
server-resets = opnieuw om 00:00 UTC
server-caps-title = Wat we al weten
server-caps-blurb = Deze server laat niet weten wat hij accepteert. Vector leert dat al doende: het grootste bestand dat van elk type is geaccepteerd en de typen die zijn geweigerd. Uploads gaan automatisch naar de server die het best past.
server-caps-loading = Laden…
server-caps-error = Kan de gegevens van de server niet laden.
server-caps-none = Nog geen gegevens. Terwijl je bestanden verstuurt, leert Vector welke typen en groottes elke server accepteert.
server-caps-accepts = Accepteert
server-caps-limited = Beperkte grootte
server-caps-rejects = Weigert
server-cap-encrypted = Versleuteld
    .tip = Getest met versleutelde chatgegevens
server-cap-public = Openbaar
    .tip = Getest met openbare uploads (avatar, banner, enz.)
server-cap-max = max. { $size }
server-cap-rejects-from = weigert ≥ { $size }

## Why a media server couldn't be added or changed

server-exists = Server bestaat al
server-not-found = Server niet gevonden
server-is-default = Een standaardserver kun je niet als eigen server toevoegen
