### de: machine-drafted, awaiting review by native speakers.

day-today = Heute
day-yesterday = Gestern

typing-dm = Schreibt...

typing-group = { $count ->
    [1] { $first } schreibt...
    [2] { $first } und { $second } schreiben...
    [3] { $first }, { $second } und { $third } schreiben...
   *[other] Mehrere schreiben...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> schreibt
    [2] <b>{ $first }</b> und <b>{ $second }</b> schreiben
    [3] <b>{ $first }</b>, <b>{ $second }</b> und <b>{ $third }</b> schreiben
   *[other] Mehrere schreiben
}

hidden-blocked = Blockierte Nachricht
hidden-unauthorized = Nicht berechtigter Absender
hidden-no-send = Dort gepostet, wo Senden nicht erlaubt ist
hidden-timed-out = Während einer Auszeit gesendet
hidden-blocked-run = { $count ->
    [one] { $count } blockierte Nachricht
   *[other] { $count } blockierte Nachrichten
}
hidden-hide = { $what } · Ausblenden

system-left = <b>{ $name }</b> hat den Chat verlassen
system-joined = <b>{ $name }</b> ist beigetreten
system-joined-via = <b>{ $name }</b> ist über { $link } beigetreten
system-removed = <b>{ $name }</b> wurde entfernt
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> hat das Hintergrundbild geändert
   *[other] <b>{ $name }</b> hat das Hintergrundbild { $count } Mal geändert
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> hat das Hintergrundbild entfernt
   *[other] <b>{ $name }</b> hat das Hintergrundbild { $count } Mal entfernt
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> hat die angehefteten Nachrichten geändert
   *[other] <b>{ $name }</b> hat die angehefteten Nachrichten { $count } Mal geändert
}
system-timer-set = <b>{ $name }</b> hat den Selbstzerstörungs-Timer auf { $duration } gestellt
system-timer-off = <b>{ $name }</b> hat den Selbstzerstörungs-Timer ausgeschaltet
system-via-tip = Einladungslink von { $name }

compose-lock-blocked = Entblocke, um Nachrichten zu senden
compose-lock-dissolved = Diese Community wurde aufgelöst.
compose-lock-no-permission = Du darfst in diesem Kanal keine Nachrichten senden
compose-lock-key-pending = Dein Schlüssel zum Posten hier ist unterwegs
compose-lock-timed-out = Du hast eine Auszeit bis { $until }

chat-end-blocked = Blockiert: Du erhältst keine neuen Nachrichten von dieser Person
chat-end-dissolved = Diese Community wurde vom Eigentümer aufgelöst.
chat-end-dissolved-named = { $name } wurde vom Eigentümer aufgelöst.

wallpaper-remove-title = Hintergrundbild entfernen?
wallpaper-remove-text = Dadurch wird das Hintergrundbild entfernt und das Standard-Design wiederhergestellt. Die Änderung wird mit deinem Kontakt und deinen anderen Geräten synchronisiert.
wallpaper-uploading = Wird hochgeladen…
wallpaper-uploading-percent = Wird hochgeladen… { $percent } %

block-user-title = Nutzer blockieren
block-user-text = Möchtest du diesen Nutzer wirklich blockieren? Du erhältst keine Direktnachrichten mehr von dieser Person.

chat-notify-failed = Benachrichtigungseinstellungen
chat-mute-failed = Stummschalten

unread-jump-syncing = Synchronisiere…
unread-jump-syncing-percent = Synchronisiere… { $percent } %
unread-jump-unreachable = Die erste ungelesene Nachricht konnte nicht erreicht werden.

emoji-unavailable-title = Emoji nicht verfügbar
emoji-unavailable-text = Dieses Emoji konnte nicht geladen werden (der Host ist möglicherweise offline oder die Datei wurde entfernt).
emoji-unavailable-why = Dieses Emoji konnte nicht geladen werden ({ $why }).

block-user-done = Nutzer blockiert
unblock-user-done = Nutzer entblockt
unblock-user-title = Nutzer entblocken
unblock-user-text = Möchtest du { $name } wirklich entblocken?
request-accept-failed = Annehmen fehlgeschlagen
wallpaper-remove-failed = Hintergrundbild nicht entfernt
wallpaper-processing = Bild wird verarbeitet...
wallpaper-bad-image = Dieses Bild konnte nicht verwendet werden
wallpaper-edit-mode = Der Bearbeitungsmodus ist aktiviert.
wallpaper-static-title = Nur statische Hintergrundbilder
wallpaper-static-text = Hintergrundbilder in Vector sind nicht animiert. Stattdessen haben wir das erste Bild deiner Datei verwendet.
wallpaper-hidden-title = Hintergrundbild
wallpaper-hidden-text = Dein Hintergrundbild ist festgelegt. Um es zu sehen, aktiviere <b>Einstellungen → Anzeige → Hintergrundbild</b>.
wallpaper-not-sent = Hintergrundbild nicht gesendet

chat-notes = Notizen
chat-notes-subtitle = Verschlüsselte Notizen an dich selbst
chat-call = Anrufen
chat-options = Chat-Optionen
chat-menu-self-destruct = Selbstzerstörungs-Timer
chat-menu-auto-translate = Automatisch übersetzen
chat-menu-edit-channel = Kanal bearbeiten
chat-menu-wallpaper-change = Hintergrundbild ändern
chat-menu-wallpaper-remove = Hintergrundbild entfernen

self-destruct-permanent = Dauerhaft
self-destruct-channel = Kanal-Timer ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } Jahr
   *[other] { $count } Jahre
}
self-destruct-weeks = { $count ->
    [one] { $count } Woche
   *[other] { $count } Wochen
}
self-destruct-days = { $count ->
    [one] { $count } Tag
   *[other] { $count } Tage
}
self-destruct-hours = { $count ->
    [one] { $count } Stunde
   *[other] { $count } Stunden
}
self-destruct-minutes = { $count ->
    [one] { $count } Minute
   *[other] { $count } Minuten
}
self-destruct-seconds = { $count ->
    [one] { $count } Sekunde
   *[other] { $count } Sekunden
}

chat-timeline = Nachrichten
day-divider = <b>{ $day }</b>, { $time }
history-loading = Ältere Nachrichten werden geladen…
history-failed = Ältere Nachrichten konnten nicht geladen werden
history-retry = Erneut versuchen
chat-unread-divider = Neu
chat-start-channel-title = Willkommen in #{ $name }
chat-start-channel = Dies ist der Anfang des Kanals.
chat-start-channel-alone = Dies ist der allererste Anfang des Kanals, sag Hallo! 👋
chat-start-limited = Dies ist der Anfang deines Verlaufs.
chat-start-notes = Dies ist der Anfang deiner Notizen.
chat-start-dm = Dies ist der Anfang deiner Unterhaltung.
unread-jump-lots = Sehr viel ungelesener Verlauf: weiter laden?
unread-jump-count = { NUMBER($count) }+ neue Nachrichten

request-title = Nachrichtenanfrage
request-load-pictures = Annehmen, um Medien und Profil zu laden
request-load = Annehmen, um Medien zu laden
request-block = Blockieren
request-accept = Annehmen
emoji-why-cancelled = Abgebrochen
emoji-why-not-found = Nicht gefunden
emoji-why-invalid = Ungültiges Bild
emoji-why-too-large = Bild zu groß
emoji-why-no-cache = Kein Cache-Verzeichnis
emoji-why-bad-url = Ungültige Emoji-URL
emoji-why-integrity = Das Bild hat die Integritätsprüfung nicht bestanden
wallpaper-blur = Unschärfe
wallpaper-brightness = Helligkeit

react-by-1 = Reaktion von { $a }
react-by-2 = Reaktion von { $a } und { $b }
react-by-3 = Reaktion von { $a }, { $b } und { $c }
react-by-more = { $count ->
    [one] Reaktion von { $a }, { $b }, { $c } und { $count } weiteren
   *[other] Reaktion von { $a }, { $b }, { $c } und { $count } weiteren
}
react-details = Rechtsklick für Details

jump-present = Zum Neuesten springen
jump-new = { $count ->
    [one] { $count } neue Nachricht
   *[other] { $count } neue Nachrichten
}
jump-new-many = 99+ neue Nachrichten
share-choose-chat = Wähle einen Chat zum Weiterleiten
