### de: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector konnte diesen Server zuletzt nicht erreichen. Uploads laufen anderweitig, bis er wieder antwortet.
server-notice-maxed = Ein Kontingent auf diesem Server ist aufgebraucht. Uploads laufen anderweitig, bis wieder Platz ist.
server-notice-no-access = Dieser Server nimmt keine Uploads von deinem Konto an.
server-notice-disabled = Deaktiviert — Uploads werden nicht hierhin geleitet.
server-remove = Entfernen
server-add-failed = Server konnte nicht hinzugefügt werden
server-disable = Deaktivieren
server-enable = Aktivieren
server-latency = Latenz
server-upload = Upload
server-best = Beste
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
server-accepts-up-to = Akzeptiert Dateien bis { $size }.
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
server-resets = Zurücksetzung um 00:00 UTC
server-caps-title = Was wir gelernt haben
server-caps-blurb = Dieser Server gibt nicht an, was er akzeptiert. Vector lernt es beim Senden: die größte angenommene Datei je Typ und die abgelehnten Typen. Uploads werden automatisch an den bestgeeigneten Server geleitet.
server-caps-loading = Wird geladen …
server-caps-error = Fähigkeitsdaten konnten nicht geladen werden.
server-caps-none = Noch keine Fähigkeitsdaten. Vector lernt die Dateityp- und Größenlimits jedes Servers, während du Dateien sendest.
server-caps-accepts = Akzeptiert
server-caps-limited = Größenbegrenzt
server-caps-rejects = Lehnt ab
server-cap-encrypted = Verschlüsselt
    .tip = Mit verschlüsselten Chat-Daten getestet
server-cap-public = Öffentlich
    .tip = Mit öffentlichen Uploads getestet (Avatar, Banner usw.)
server-cap-max = max. { $size }
server-cap-rejects-from = lehnt ab ≥ { $size }

## Why a media server couldn't be added or changed

server-exists = Server existiert bereits
server-not-found = Server nicht gefunden
server-is-default = Ein Standardserver kann nicht als benutzerdefinierter hinzugefügt werden
