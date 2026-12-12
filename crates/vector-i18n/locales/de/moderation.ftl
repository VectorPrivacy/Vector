### de: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = Moderation
moderation-unnamed = Community
moderation-epoch = Epoche { $epoch }
moderation-close = Schließen
moderation-tab-members = Mitglieder
moderation-tab-policies = Richtlinien
moderation-search = Mitglieder suchen ...

## Lengths of time, written short: 5s, 3m, 2h, 4d, 1.5y

moderation-ago-unknown = unbekannt
moderation-ago-seconds = { $count } s
moderation-ago-minutes = { $count } min
moderation-ago-hours = { $count } Std.
moderation-ago-days = { $count } T
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } J

## The raid warning

moderation-raid = { $count ->
    [one] Raid: { $count } Konto markiert.
   *[other] Raid: { $count } Konten markiert.
}
moderation-raid-cohort = { $count } haben „{ $sample }“ gepostet.
moderation-raid-burst = { $count } sind innerhalb von { $span } beigetreten.
moderation-raid-unticked = Sie sind nicht angehakt, also werden sie entfernt.
moderation-publishing = Wird veröffentlicht. Lass dies geöffnet, bis es fertig ist.

## Counts across the top, shown in capitals

moderation-stat-members = Mitglieder
moderation-stat-trusted = Vertrauenswürdig
moderation-stat-staff = Team
moderation-stat-flagged = Markiert

## The member list

moderation-filter-all = Alle
moderation-filter-removing = Werden entfernt
moderation-filter-staying = Bleiben
moderation-kept-note = Standardmäßig bleiben alle. Entferne den Haken bei jemandem, um die Person bei der nächsten Rotation auszuschließen.
moderation-no-match = Keine passenden Mitglieder.
moderation-protected = Geschützt
moderation-badge-owner = Eigentümer
moderation-badge-you = Du
moderation-badge-staff = Team
moderation-badge-regular = Stammmitglied
moderation-badge-check = Prüfen
moderation-meta-here = seit <b>{ $age }</b> dabei
moderation-meta-age-unknown = Dauer unbekannt
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> Nachr.
   *[other] <b>{ $count }</b> Nachr.
}
moderation-meta-distinct = <b>{ $count }</b> verschiedene
moderation-meta-via = über { $label }

## The footer

moderation-staying = <b>{ $count }</b> bleiben
moderation-removing = <b>{ $count }</b> werden entfernt
moderation-banlist = Sperrliste { $count }/{ $max }
moderation-revoke = { $count ->
    [one] { $count } Einladung widerrufen
   *[other] { $count } Einladungen widerrufen
}
moderation-no-invites = Keine Einladungslinks
moderation-remove-rotate = { $count } entfernen & rotieren
moderation-rotate = Schlüssel rotieren
moderation-ban-rotate-count = { $count } sperren & rotieren
moderation-ban-rotate = Sperren & rotieren
moderation-banlist-full = { $room ->
    [one] Die Sperrliste fasst { $max }; nur { $room } Platz ist frei. Rotiere stattdessen: Das hat keine Obergrenze.
   *[other] Die Sperrliste fasst { $max }; nur { $room } Plätze sind frei. Rotiere stattdessen: Das hat keine Obergrenze.
}

## Confirming an action

moderation-revoke-title = Alle Einladungslinks widerrufen
moderation-revoke-text = { $count ->
    [one] Den öffentlichen Einladungslink außer Kraft setzen? Wer ihn hat, kann nicht mehr beitreten. Bestehende Mitglieder sind nicht betroffen.
   *[other] Alle { $count } öffentlichen Einladungslinks außer Kraft setzen? Wer einen davon hat, kann nicht mehr beitreten. Bestehende Mitglieder sind nicht betroffen.
}
moderation-remove-title = Mitglieder entfernen und rotieren
moderation-remove-text = { $count ->
    [one] { $count } Mitglied aus der Community entfernen und dann eine neue Epoche erzeugen, der nur die { $kept } verbleibenden folgen können. Die Person verschwindet aus der Mitgliederliste aller und verliert den Zugriff, ohne gesperrt zu sein.
   *[other] { $count } Mitglieder aus der Community entfernen und dann eine neue Epoche erzeugen, der nur die { $kept } verbleibenden folgen können. Sie verschwinden aus der Mitgliederliste aller und verlieren den Zugriff, ohne gesperrt zu sein.
}
moderation-remove-slow = Dabei wird pro Mitglied eine Entfernung veröffentlicht, daher dauert es bei { $count } eine Weile.
moderation-rotate-title = Schlüssel rotieren
moderation-rotate-text = Erzeuge eine neue Epoche für alle, die gerade in der Community sind. Nutze das, wenn ein Einladungslink durchgesickert ist, aber alle Mitglieder echt sind.
moderation-links-live = { $count ->
    [one] 1 Einladungslink ist noch aktiv. Wer ihn hat, kann direkt danach wieder beitreten. Widerrufe ihn zuerst.
   *[other] { $count } Einladungslinks sind noch aktiv. Wer einen davon hat, kann direkt danach wieder beitreten. Widerrufe sie zuerst.
}
moderation-ban-title = Sperren und rotieren
moderation-ban-text = { $count ->
    [one] { $count } Mitglied sperren und die Schlüssel ohne es rotieren. Es kommt auf die Sperrliste, verliert alle Rollen und kann erst nach Aufhebung der Sperre wieder beitreten.
   *[other] { $count } Mitglieder sperren und die Schlüssel ohne sie rotieren. Sie kommen auf die Sperrliste, verlieren alle Rollen und können erst nach Aufhebung der Sperre wieder beitreten.
}

## Progress and results

moderation-revoking = Einladungslinks werden widerrufen …
moderation-revoked = { $count ->
    [one] { $count } Einladungslink widerrufen
   *[other] { $count } Einladungslinks widerrufen
}
moderation-revoked-some = { $count } widerrufen, { $failed } fehlgeschlagen
moderation-revoke-failed = Widerrufen fehlgeschlagen
moderation-banning = { $count } werden gesperrt …
moderation-removing-progress = Entfernen { $done }/{ $total }
moderation-removing-percent = { $percent } % — lass dies geöffnet, bis es fertig ist.
moderation-rotating = Schlüssel werden rotiert …
moderation-banned = { $count } gesperrt und rotiert.
moderation-removed = { $count } entfernt und rotiert.
moderation-removed-refused = { $count } entfernt und rotiert. { $refused } abgelehnt.
moderation-rotated = Schlüssel rotiert.
moderation-ban-failed = Sperren fehlgeschlagen
moderation-ban-unrotated = Gesperrt, aber die Schlüssel wurden NICHT rotiert
moderation-ban-unrotated-text = { $count ->
    [one] Das { $count } Konto ist gesperrt und kann nicht posten. Es besitzt noch den aktuellen Schlüssel und kann LESEN, bis eine Rotation erfolgt. Schließe mit „Schlüssel rotieren“ ab.
   *[other] Die { $count } Konten sind gesperrt und können nicht posten. Sie besitzen noch den aktuellen Schlüssel und können LESEN, bis eine Rotation erfolgt. Schließe mit „Schlüssel rotieren“ ab.
}
moderation-remove-failed = Entfernen konnte nicht abgeschlossen werden
moderation-no-data = Keine Moderationsdaten.
