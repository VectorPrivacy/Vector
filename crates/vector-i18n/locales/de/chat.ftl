### de: machine-drafted, awaiting review by native speakers.

day-today = Heute
day-yesterday = Gestern

typing-dm = Schreibt…

typing-group = { $count ->
    [1] { $first } schreibt…
    [2] { $first } und { $second } schreiben…
    [3] { $first }, { $second } und { $third } schreiben…
   *[other] Mehrere schreiben…
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> schreibt
    [2] <b>{ $first }</b> und <b>{ $second }</b> schreiben
    [3] <b>{ $first }</b>, <b>{ $second }</b> und <b>{ $third }</b> schreiben
   *[other] { $count } Personen schreiben
}
doing-recording = <b>{ $name }</b> nimmt eine Sprachnachricht auf
doing-recording-short = <b>{ $name }</b> nimmt auf
doing-sending-file = <b>{ $name }</b> sendet eine Datei
doing-sending-image = <b>{ $name }</b> sendet ein Bild
doing-sending-video = <b>{ $name }</b> sendet ein Video
doing-sending-audio = <b>{ $name }</b> sendet eine Audiodatei
doing-sending-voice = <b>{ $name }</b> sendet eine Sprachnachricht
doing-and-others = { $said }, { $count ->
    [one] { $count } weitere Person schreibt
   *[other] { $count } weitere schreiben
}
doing-as-yapping = <b>{ $name }</b> quasselt
doing-as-scribing = <b>{ $name }</b> kritzelt
doing-as-pondering = <b>{ $name }</b> grübelt
doing-as-waffling = <b>{ $name }</b> schwafelt
doing-as-spilling-tea = <b>{ $name }</b> packt aus
doing-as-ranting = <b>{ $name }</b> motzt
doing-as-cooking = <b>{ $name }</b> kocht was aus
doing-as-scheming = <b>{ $name }</b> heckt was aus
doing-as-strongly-debating = <b>{ $name }</b> streitet wild
doing-as-daydreaming = <b>{ $name }</b> träumt
doing-as-overthinking = <b>{ $name }</b> zerdenkt alles
doing-as-typing-with-paws = <b>{ $name }</b> tippt mit Pfoten
doing-words-typing = schreibt
doing-words-yapping = quasselt
doing-words-scribing = kritzelt
doing-words-pondering = grübelt
doing-words-waffling = schwafelt
doing-words-spilling-tea = packt aus
doing-words-ranting = motzt
doing-words-cooking = kocht was aus
doing-words-scheming = heckt was aus
doing-words-strongly-debating = streitet wild
doing-words-daydreaming = träumt
doing-words-overthinking = zerdenkt alles
doing-words-typing-with-paws = tippt mit Pfoten
doing-own-hint = plant Rache
doing-preview-recording = Nimmt eine Sprachnachricht auf…
doing-preview-file = Sendet eine Datei…
doing-preview-image = Sendet ein Bild…
doing-preview-video = Sendet ein Video…
doing-preview-audio = Sendet eine Audiodatei…
doing-preview-voice = Sendet eine Sprachnachricht…

hidden-blocked = Blockierte Nachricht
hidden-unauthorized = Unbefugt gesendet
hidden-no-send = Ohne Schreibrecht gesendet
hidden-timed-out = Während eines Timeouts gesendet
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
system-hide-title = { $count ->
    [one] Diese Systemnachricht ausblenden?
   *[other] Diese { $count } Systemnachrichten ausblenden?
}
system-hide-text = { $count ->
    [one] Diese Systemnachricht wird für alle in der Community dauerhaft ausgeblendet. Das kann nicht rückgängig gemacht werden.
   *[other] Diese Systemnachrichten werden für alle in der Community dauerhaft ausgeblendet. Das kann nicht rückgängig gemacht werden.
}
system-timer-set = <b>{ $name }</b> hat den Selbstzerstörungs-Timer auf { $duration } gestellt
system-timer-off = <b>{ $name }</b> hat den Selbstzerstörungs-Timer ausgeschaltet
system-via-tip = Einladungslink von { $name }

compose-lock-blocked = Hebe die Blockierung auf, um Nachrichten zu senden
compose-lock-dissolved = Diese Community wurde aufgelöst.
compose-lock-no-permission = Du darfst in diesem Kanal keine Nachrichten senden
compose-lock-key-pending = Dein Schlüssel zum Schreiben ist noch unterwegs
compose-lock-timed-out = Du bist bis { $until } im Timeout

chat-end-blocked = Blockiert: Du bekommst keine neuen Nachrichten von dieser Person
chat-end-dissolved = Der Owner hat diese Community aufgelöst.
chat-end-dissolved-named = Der Owner hat { $name } aufgelöst.

wallpaper-remove-title = Hintergrundbild entfernen?
wallpaper-remove-text = Das Hintergrundbild wird entfernt und du siehst wieder das Standard-Design. Die Änderung gilt auch für deinen Kontakt und auf deinen anderen Geräten.
wallpaper-uploading = Wird hochgeladen…
wallpaper-uploading-percent = Wird hochgeladen… { $percent } %

block-user-title = Person blockieren
block-user-text = Möchtest du diese Person wirklich blockieren? Du bekommst dann keine Direktnachrichten mehr von ihr.

chat-notify-failed = Benachrichtigungseinstellungen
chat-mute-failed = Stummschalten

unread-jump-syncing = Wird synchronisiert…
unread-jump-syncing-percent = Wird synchronisiert… { $percent } %
unread-jump-unreachable = Die erste ungelesene Nachricht konnte nicht geladen werden.

emoji-unavailable-title = Emoji nicht verfügbar
emoji-unavailable-text = Dieses Emoji konnte nicht geladen werden (vielleicht ist der Server offline oder die Datei wurde entfernt).
emoji-unavailable-why = Dieses Emoji konnte nicht geladen werden ({ $why }).

block-user-done = Person blockiert
unblock-user-done = Blockierung aufgehoben
unblock-user-title = Blockierung aufheben
unblock-user-text = Möchtest du die Blockierung von { $name } wirklich aufheben?
request-accept-failed = Annehmen fehlgeschlagen
wallpaper-remove-failed = Hintergrundbild nicht entfernt
self-destruct-share-failed = Selbstzerstörungs-Timer nicht geändert
self-destruct-unshared = Die neueste Nachricht von { $name } verschwindet nicht von selbst. Vielleicht gibt die App der Person den Timer noch nicht weiter.
wallpaper-processing = Bild wird verarbeitet…
wallpaper-bad-image = Dieses Bild konnte nicht verwendet werden
wallpaper-edit-mode = Bearbeitungsmodus ist aktiv.
wallpaper-static-title = Nur statische Hintergrundbilder
wallpaper-static-text = Hintergrundbilder sind in Vector nicht animiert. Wir haben stattdessen das erste Einzelbild genommen.
wallpaper-hidden-title = Hintergrundbild
wallpaper-hidden-text = Dein Hintergrundbild ist eingestellt. Damit du es siehst, aktiviere <b>Einstellungen → Anzeige → Hintergrundbild</b>.
wallpaper-not-sent = Hintergrundbild nicht gesendet

chat-notes = Notizen
chat-notes-subtitle = Verschlüsselte Notizen an dich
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
chat-start-channel = Hier beginnt der Kanal.
chat-start-channel-alone = Hier fängt dieser Kanal gerade erst an, sag Hallo! 👋
chat-start-limited = Hier beginnt dein Verlauf.
chat-start-notes = Hier beginnen deine Notizen.
chat-start-dm = Hier beginnt eure Unterhaltung.
unread-jump-lots = Ziemlich viel Ungelesenes: weiter laden?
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
emoji-why-integrity = Das Bild hat die Echtheitsprüfung nicht bestanden
wallpaper-blur = Unschärfe
wallpaper-brightness = Helligkeit

react-by-1 = Reaktion von { $a }
react-by-2 = Reaktion von { $a } und { $b }
react-by-3 = Reaktion von { $a }, { $b } und { $c }
react-by-more = { $count ->
    [one] Reaktion von { $a }, { $b }, { $c } und einer weiteren Person
   *[other] Reaktion von { $a }, { $b }, { $c } und { $count } weiteren
}
react-details = Rechtsklick für Details

jump-present = Zu den neuesten Nachrichten
jump-new = { $count ->
    [one] { $count } neue Nachricht
   *[other] { $count } neue Nachrichten
}
jump-new-many = 99+ neue Nachrichten
share-choose-chat = Chat zum Weiterleiten wählen
