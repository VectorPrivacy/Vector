### nl: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector kon deze server onlangs niet bereiken. Uploads worden elders heen gestuurd tot hij weer antwoordt.
server-notice-maxed = Een limiet op deze server is opgebruikt. Uploads worden elders heen gestuurd tot er weer ruimte is.
server-notice-no-access = Deze server accepteert geen uploads van je account.
server-notice-disabled = Uitgeschakeld — uploads worden hier niet heen gestuurd.
server-remove = Verwijderen
server-add-failed = Kon server niet toevoegen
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
server-resets = reset om 00:00 UTC
server-caps-title = Wat we hebben geleerd
server-caps-blurb = Deze server zegt niet wat hij accepteert, dus Vector leert terwijl je verstuurt: het grootste bestand dat hij van elk type heeft aangenomen en de typen die hij heeft geweigerd. Uploads worden automatisch naar de best passende server gestuurd.
server-caps-loading = Laden…
server-caps-error = Kon de gegevens over mogelijkheden niet laden.
server-caps-none = Nog geen gegevens over mogelijkheden. Vector leert de bestandstypen en groottelimieten van elke server terwijl je bestanden verstuurt.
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
server-is-default = Een standaardserver kan niet als eigen server worden toegevoegd
