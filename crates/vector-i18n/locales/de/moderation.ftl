### de: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = Moderation
moderation-unnamed = Community
moderation-epoch = Epoche { $epoch }
moderation-close = Schließen
moderation-tab-members = Mitglieder
moderation-tab-policies = Richtlinien
moderation-search = Mitglieder suchen…

## Lengths of time, written short: 5s, 3m, 2h, 4d, 1.5y

moderation-ago-unknown = unbekannt
moderation-ago-seconds = { $count } s
moderation-ago-minutes = { $count } min
moderation-ago-hours = { $count } Std.
moderation-ago-days = { $count } T
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } J

## The raid warning

moderation-raid = { $count ->
    [one] Raid: { $count } auffälliges Konto.
   *[other] Raid: { $count } auffällige Konten.
}
moderation-raid-cohort = „{ $sample }“ kam von { $count } Konten.
moderation-raid-burst = { $count } sind innerhalb von { $span } beigetreten.
moderation-raid-unticked = Bei ihnen ist kein Haken gesetzt, sie werden also entfernt.
moderation-publishing = Wird veröffentlicht. Lass dieses Fenster offen, bis alles fertig ist.

## Counts across the top, shown in capitals

moderation-stat-members = Mitglieder
moderation-stat-trusted = Vertrauenswürdig
moderation-stat-staff = Team
moderation-stat-flagged = Auffällig

## The member list

moderation-filter-all = Alle
moderation-filter-removing = Wird entfernt
moderation-filter-staying = Bleibt
moderation-kept-note = Standardmäßig bleiben alle. Entferne den Haken bei allen, die bei der nächsten Schlüsselerneuerung rausfliegen sollen.
moderation-no-match = Keine passenden Mitglieder.
moderation-protected = Geschützt
moderation-badge-owner = Owner
moderation-badge-you = Du
moderation-badge-staff = Team
moderation-badge-regular = Stammmitglied
moderation-badge-check = Prüfen
moderation-meta-here = seit <b>{ $age }</b> dabei
moderation-meta-age-unknown = dabei seit: unbekannt
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> Nachr.
   *[other] <b>{ $count }</b> Nachr.
}
moderation-meta-distinct = <b>{ $count }</b> verschiedene
moderation-meta-via = über { $label }

## The footer

moderation-staying = <b>{ $count }</b> bleiben
moderation-removing = <b>{ $count }</b> fliegen raus
moderation-banlist = Bannliste { $count }/{ $max }
moderation-revoke = { $count ->
    [one] { $count } Einladung widerrufen
   *[other] { $count } Einladungen widerrufen
}
moderation-no-invites = Keine Einladungslinks
moderation-remove-rotate = { $count } entfernen, Schlüssel erneuern
moderation-rotate = Schlüssel erneuern
moderation-ban-rotate-count = { $count } bannen, Schlüssel erneuern
moderation-ban-rotate = Bannen, Schlüssel erneuern
moderation-banlist-full = { $room ->
    [one] Auf die Bannliste passen { $max }, nur noch { $room } Platz ist frei. Erneuere stattdessen die Schlüssel: Da gibt es keine Obergrenze.
   *[other] Auf die Bannliste passen { $max }, nur noch { $room } Plätze sind frei. Erneuere stattdessen die Schlüssel: Da gibt es keine Obergrenze.
}

## Confirming an action

moderation-revoke-title = Alle Einladungslinks widerrufen
moderation-revoke-text = { $count ->
    [one] Den öffentlichen Einladungslink widerrufen? Dann kann niemand mehr darüber beitreten. Wer schon Mitglied ist, merkt davon nichts.
   *[other] Alle { $count } öffentlichen Einladungslinks widerrufen? Dann kann niemand mehr darüber beitreten. Wer schon Mitglied ist, merkt davon nichts.
}
moderation-remove-title = Mitglieder entfernen und Schlüssel erneuern
moderation-remove-text = { $count ->
    [one] { $count } Mitglied fliegt aus der Community, dann gibt es neue Schlüssel nur für die übrigen { $kept }. Die Person verschwindet bei allen aus der Mitgliederliste und verliert den Zugriff, wird aber nicht gebannt.
   *[other] { $count } Mitglieder fliegen aus der Community, dann gibt es neue Schlüssel nur für die übrigen { $kept }. Sie verschwinden bei allen aus der Mitgliederliste und verlieren den Zugriff, werden aber nicht gebannt.
}
moderation-remove-slow = Jedes Mitglied wird einzeln entfernt, bei { $count } dauert das eine Weile.
moderation-rotate-title = Schlüssel erneuern
moderation-rotate-text = Alle, die gerade in der Community sind, bekommen neue Schlüssel. Nutze das, wenn ein Einladungslink in falsche Hände geraten ist, die Mitglieder aber alle echt sind.
moderation-links-live = { $count ->
    [one] 1 Einladungslink ist noch aktiv. Wer ihn hat, kann danach sofort wieder beitreten. Widerrufe ihn zuerst.
   *[other] { $count } Einladungslinks sind noch aktiv. Wer einen davon hat, kann danach sofort wieder beitreten. Widerrufe sie zuerst.
}
moderation-ban-title = Bannen und Schlüssel erneuern
moderation-ban-text = { $count ->
    [one] { $count } Mitglied bannen und die Schlüssel für alle anderen erneuern. Die Person kommt auf die Bannliste, verliert alle Rollen und kann erst wieder beitreten, wenn der Bann aufgehoben ist.
   *[other] { $count } Mitglieder bannen und die Schlüssel für alle anderen erneuern. Sie kommen auf die Bannliste, verlieren alle Rollen und können erst wieder beitreten, wenn der Bann aufgehoben ist.
}

## Progress and results

moderation-revoking = Einladungslinks werden widerrufen…
moderation-revoked = { $count ->
    [one] { $count } Einladungslink widerrufen
   *[other] { $count } Einladungslinks widerrufen
}
moderation-revoked-some = { $count } widerrufen, { $failed } fehlgeschlagen
moderation-revoke-failed = Widerrufen fehlgeschlagen
moderation-banning = { $count } werden gebannt…
moderation-removing-progress = Entfernt: { $done }/{ $total }
moderation-removing-percent = { $percent } % – lass dieses Fenster offen, bis alles fertig ist.
moderation-rotating = Schlüssel werden erneuert…
moderation-banned = { $count } gebannt, Schlüssel erneuert.
moderation-removed = { $count } entfernt, Schlüssel erneuert.
moderation-removed-refused = { $count } entfernt, Schlüssel erneuert. { $refused } abgelehnt.
moderation-rotated = Schlüssel erneuert.
moderation-ban-failed = Bannen fehlgeschlagen
moderation-ban-unrotated = Gebannt, aber die Schlüssel wurden NICHT erneuert
moderation-ban-unrotated-text = { $count ->
    [one] Das Konto ist gebannt und kann nichts mehr posten. Es hat aber noch den aktuellen Schlüssel und kann MITLESEN, bis die Schlüssel erneuert sind. Tippe dafür auf „Schlüssel erneuern“.
   *[other] Die { $count } Konten sind gebannt und können nichts mehr posten. Sie haben aber noch den aktuellen Schlüssel und können MITLESEN, bis die Schlüssel erneuert sind. Tippe dafür auf „Schlüssel erneuern“.
}
moderation-remove-failed = Das Entfernen konnte nicht abgeschlossen werden
moderation-no-data = Keine Moderationsdaten.
