### de: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector konnte diesen Server zuletzt nicht erreichen. Uploads gehen woandershin, bis er wieder antwortet.
server-notice-maxed = Ein Kontingent auf diesem Server ist aufgebraucht. Uploads gehen woandershin, bis wieder etwas frei ist.
server-notice-no-access = Dieser Server nimmt von deinem Konto keine Uploads an.
server-notice-disabled = Deaktiviert – hierhin gehen keine Uploads.
server-remove = Entfernen
server-add-failed = Server konnte nicht hinzugefügt werden
server-disable = Deaktivieren
server-enable = Aktivieren
server-latency = Latenz
server-upload = Upload
server-best = Sehr hoch
server-unit-ms = ms
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
    [one] { $count } Upload
   *[other] { $count } Uploads
}
server-speed-of-last = { $count ->
    [one] Geschwindigkeit deines letzten Uploads
   *[other] Geschwindigkeit deiner letzten { $count } Uploads
}
server-meter-of = von { $size }
server-accepts-up-to = Nimmt Dateien bis { $size } an.
server-no-access = Kein Zugriff
server-member = Mitglied
server-your-plan = Dein Tarif
server-per-file = pro Datei
server-storage = Speicher
server-files = { $count ->
    [one] { $count } Datei
   *[other] { $count } Dateien
}
server-today = Heute
server-resets = beginnt um 00:00 UTC neu
server-caps-title = Bisherige Erfahrungen
server-caps-blurb = Dieser Server sagt nicht, was er annimmt. Vector lernt es deshalb beim Senden: die größte angenommene Datei jedes Typs und die Typen, die er abgelehnt hat. Uploads gehen automatisch an den Server, der am besten passt.
server-caps-loading = Wird geladen…
server-caps-error = Die Angaben zum Server konnten nicht geladen werden.
server-caps-none = Noch nichts bekannt. Welche Dateitypen und Größen ein Server annimmt, lernt Vector, während du Dateien sendest.
server-caps-accepts = Nimmt an
server-caps-limited = Bis zu einer Größe
server-caps-rejects = Lehnt ab
server-cap-encrypted = Verschlüsselt
    .tip = Mit verschlüsselten Chat-Daten getestet
server-cap-public = Öffentlich
    .tip = Mit öffentlichen Uploads getestet (Avatar, Banner usw.)
server-cap-max = max. { $size }
server-cap-rejects-from = lehnt ab { $size } ab

## Why a media server couldn't be added or changed

server-exists = Diesen Server gibt es schon
server-not-found = Server nicht gefunden
server-is-default = Ein Standardserver lässt sich nicht als eigener hinzufügen
