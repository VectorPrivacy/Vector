### de: machine-drafted, awaiting review by native speakers.

## Naming a new invite link

invite-label-title = Link benennen
invite-label-text = Optional. Mit einer Bezeichnung siehst du, über welchen Link Leute beitreten (z. B. „Reddit“, „Twitter“). Leer lassen zum Überspringen.
invite-label-create = Link erstellen
invite-label-placeholder = Bezeichnung (optional)

## Progress

invite-creating = Link wird erstellt ...
invite-revoking = Wird widerrufen …
invite-privatizing = Community wird privat gemacht
invite-privatized = Community ist jetzt privat
invite-privatize-failed = Privat machen fehlgeschlagen

## Making a community public or private through its links

invite-public-title = Community öffentlich machen?
invite-public-text = Mit einem Einladungslink wird diese Community <b>öffentlich</b>: Alle mit dem Link können beitreten. Du kannst sie wieder privat machen, indem du alle Links widerrufst.
invite-public-confirm = Öffentlich machen
invite-private-title = Community privat machen?
invite-private-text = Wenn du den letzten Einladungslink widerrufst, wird diese Community wieder <b>privat</b>. Das kann ein paar Sekunden dauern.
invite-private-confirm = Privat machen

## Inviting people directly

invite-sending = { $count ->
    [one] { $count } Person wird eingeladen …
   *[other] { $count } Personen werden eingeladen …
}
invite-sent = { $count ->
    [one] { $count } Person eingeladen!
   *[other] { $count } Personen eingeladen!
}
invite-partial = { $ok } eingeladen, { $failed } fehlgeschlagen.

## A community link's visibility tag. Shown in capitals.

invite-public = Öffentlich
invite-private = Privat

## The invite screen

invite-public-tip = Alle mit einem Link können beitreten
invite-private-tip = Nur auf Einladung — keine öffentlichen Links
invite-view-others = { $count ->
    [one] { $count } weitere Einladung ansehen
   *[other] { $count } weitere Einladungen ansehen
}
invite-member-links = { $count ->
    [one] { $name } hat { $count } aktiven Einladungslink
   *[other] { $name } hat { $count } aktive Einladungslinks
}
invite-none-yet = Noch keine aktiven Links. Erstelle einen, um Leute einzuladen.
invite-none-own = Du hast noch keine eigenen Links. Erstelle einen, um Leute einzuladen.
invite-links-title = Einladungslinks
invite-links-text = Alle mit einem Link können beitreten. Widerrufe alle Links, um wieder privat zu werden.
invite-link-unlabelled = Einladung · { $tail }
invite-link-joins = { $count ->
    [one] { $count } Mitglied über diesen Link beigetreten
   *[other] { $count } Mitglieder über diesen Link beigetreten
}
invite-copy-link = Link kopieren
invite-revoke-link = Link widerrufen
invite-creating-short = Wird erstellt …
invite-create-link = Einladungslink erstellen
invite-title = Zu { $name } einladen
invite-lead = Hol Leute in deine Community.
invite-direct-title = Direkteinladungen
invite-direct-text = Wähle Kontakte zum Einladen oder füge eine npub ein, um jemand Neues hinzuzufügen.
invite-send = { $count } einladen
invite-done = Fertig
