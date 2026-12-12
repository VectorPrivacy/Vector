### de: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = Übersicht
community-settings-page-relays = Relays
community-settings-page-roles = Rollen
community-settings-page-bans = Sperren
community-settings-page-audit = Audit-Protokoll

## Sections inside the pages

community-settings-section-identity = Symbol & Name
    .keys = symbol icon avatar logo bild name titel umbenennen picture image title rename
community-settings-section-banner = Banner
    .keys = banner titelbild kopfbild hintergrund bild cover header art background picture image
community-settings-section-description = Beschreibung
    .keys = beschreibung über info zusammenfassung description about bio summary
community-settings-section-system-messages = Systemnachrichten
    .keys = systemnachrichten beitreten verlassen willkommen kanal system messages join leave joined left welcome channel
community-settings-section-landing-channel = Startkanal
    .keys = startkanal landing erster start neue mitglieder regeln willkommen verifizieren captcha onboarding channel first new members rules welcome verify
community-settings-section-relay-list = Hosting-Relays
    .keys = relays server hosting netzwerk nostr servers network
community-settings-section-voice-relays = Sprach-Relays
    .keys = sprach relays voice iroh anrufe audio calls
community-settings-section-ban-list = Gesperrte Mitglieder
    .keys = sperren gesperrt sperre aufheben blockiert entfernt bans banned unban blocked removed
community-settings-section-audit-list = Audit-Protokoll
    .keys = audit protokoll verlauf änderungen aktionen wer wann log history changes actions who when record

## Checking a relay address as it's added

community-settings-relay-invalid = Das ist keine Relay-Adresse.
community-settings-relay-scheme = Verwende wss:// oder ws:// für eine .onion- oder .i2p-Adresse.
community-settings-relay-listed = Dieses Relay ist bereits aufgeführt.
community-settings-voice-relay-scheme = Ein Sprach-Relay ist eine https://-Adresse.
community-settings-voice-relays-max = { $count ->
    [one] Höchstens { $count } Sprach-Relay.
   *[other] Höchstens { $count } Sprach-Relays.
}

## Overview

community-settings-new = Neu
community-settings-add-banner = Banner hinzufügen
community-settings-no-banner = Kein Banner
community-settings-change-icon = Symbol ändern
community-settings-change-banner = Banner ändern
community-settings-remove = Entfernen
community-settings-remove-banner = Banner entfernen
community-settings-name = Community-Name
community-settings-icon-hint = Das Symbol erscheint in der Seitenleiste und neben jeder Einladung. Quadratische Bilder werden am besten zugeschnitten.
community-settings-description-hint = Worum es in dieser Community geht
community-settings-system-messages = Beitritts- und Austrittsnachrichten
community-settings-system-messages-hint = In einem privaten Kanal sehen sie nur Mitglieder, die ihn lesen können.
community-settings-landing = Wo neue Mitglieder starten
community-settings-landing-hint = Er öffnet sich nach dem Beitritt zuerst, bis ein anderer Kanal gewählt wird.
community-settings-landing-first = Erster Kanal, den sie lesen können
community-settings-system-messages-off = Aus

## Relays

community-settings-auth-tip = Was AUTH bedeutet
community-settings-add = Hinzufügen
community-settings-no-relays = Für diese Community sind keine Relays hinterlegt.
community-settings-iroh-relays = Nutzt die öffentlichen iroh-Relays von n0.
community-settings-learn-more = Mehr erfahren
community-settings-relays-lede = Jede Nachricht, jeder Kanal und jede Mitgliederliste dieser Community liegt Ende-zu-Ende-verschlüsselt auf diesen Relays.
community-settings-relays-hint = Ein neues Relay wird geprüft und erhält den gesamten Verlauf der Community, bevor jemand umzieht. Die alten Relays sagen den Mitgliedern, wohin alle gegangen sind.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Sprachkanäle verbinden sich Ende-zu-Ende-verschlüsselt über diese Relays. Jedes Relay sieht, von wo sich Anrufende verbinden.

## Bans

community-settings-no-matches = Keine Treffer.
community-settings-no-bans = Niemand ist aus dieser Community gesperrt.
community-settings-select-all = Alle auswählen ({ $count })
community-settings-deselect-all = Alle abwählen ({ $count })
community-settings-select-matches = Treffer auswählen ({ $count })
community-settings-deselect-matches = Treffer abwählen ({ $count })
community-settings-bans-lede = Ein gesperrtes Mitglied ist in dieser gesamten Community verstummt und kann erst nach Aufhebung der Sperre wieder beitreten.
community-settings-bans-count = { $count } von { $max }
community-settings-unban-all = Alle entsperren
community-settings-unban = { $count } entsperren
community-settings-unbanning = { $count } werden entsperrt ...
community-settings-selected = { $count ->
    [one] { $count } Mitglied ausgewählt
   *[other] { $count } Mitglieder ausgewählt
}
community-settings-clear = Leeren

## Audit Log

community-settings-audit-reading = Verlauf dieser Community wird gelesen …
community-settings-audit-empty = Hier ist noch nichts passiert.
community-settings-show-more = Mehr anzeigen
community-settings-audit-compacted = Ein Teil des Verlaufs vor einer Schlüsselrotation, die dieses Gerät nicht miterlebt hat, kann nicht gelesen werden.
community-settings-sync-report = Sync-Bericht
community-settings-refresh = Aktualisieren
community-settings-audit-lede = Jede Änderung an dieser Community, signiert von der Person, die sie vorgenommen hat.

## The save bar

community-settings-saving-progress = Speichern { $percent } %
community-settings-saving = Wird gespeichert ...
community-settings-save-before-closing = Speichere oder verwirf deine Änderungen vor dem Schließen
community-settings-unsaved = Du hast ungespeicherte Änderungen
community-settings-reset = Zurücksetzen
community-settings-save = Änderungen speichern

community-settings-unnamed = Community

## Sync Report, an Advanced-mode diagnostic.

community-settings-report-reading = Control Plane wird gelesen …
community-settings-report-flagged = Einen Blick wert
community-settings-report-full = Vollständiger Bericht
community-settings-report-lede = Wie dieses Gerät die Community liest. Nur Versionen und kurze IDs, unbedenklich zum Teilen.
community-settings-report-close = Schließen
community-settings-report-copy = Bericht kopieren

## Leaving or deleting a community

community-settings-not-deleted = Nicht gelöscht
community-settings-not-deleted-text = Der Name stimmte nicht überein, daher wurde nichts geändert.
community-settings-delete-failed = Löschen fehlgeschlagen
community-settings-leave-failed = Verlassen fehlgeschlagen

## Relays

community-settings-auth-title = Dieses Relay nutzt AUTH
community-settings-auth-text = AUTH-Relays verlangen von jeder App eine Anmeldung mit ihrem Nostr-Schlüssel. Vector meldet sich als du an, sodass das Relay deine npub bei jeder Verbindung mit dieser Community verknüpfen kann. Ohne AUTH sieht das Relay diese Community nur über die anonymen Schlüssel von Concord.

    Für schnellere Verbindungen und mehr Privatsphäre nutze Relays ohne AUTH.
community-settings-relays-max = Höchstens { $max } Relays.
community-settings-relays-checking = Neue Relays werden geprüft
community-settings-relay-refused = Dieses Relay kann die Community nicht hosten
community-settings-relay-cant-hold = { $relay } kann diese Community nicht aufnehmen.
community-settings-move-title = Bevor diese Community umzieht
community-settings-move-text = { $cautions }<br><br>Trotzdem umziehen?
community-settings-move-anyway = Trotzdem umziehen
community-settings-moving = Umzug auf neue Relays
community-settings-moved = Alle folgen der Community auf ihre neuen Relays
community-settings-moved-gaps = Umgezogen, mit ein paar Lücken
community-settings-unban-failed = Entsperren fehlgeschlagen
community-settings-report-copied = Sync-Bericht kopiert
community-settings-report-unread = Der Bericht konnte nicht gelesen werden.
community-settings-audit-unread = Das Audit-Protokoll konnte nicht gelesen werden.

## What could go wrong moving to these relays

community-settings-caution-throttled = { $relays } hat einen kurzen Schwall Testereignisse gedrosselt. Eine Community auf einem ratenbegrenzten Relay kann bei hoher Last Beiträge verlieren und aus dem Takt geraten.
community-settings-caution-tor = { $count ->
    [one] { $relays } ist nur über Tor erreichbar. Mitglieder, die Vector über Standard oder I2P nutzen, erreichen es nicht.
   *[other] { $relays } sind nur über Tor erreichbar. Mitglieder, die Vector über Standard oder I2P nutzen, erreichen sie nicht.
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } ist nur über Tor erreichbar. Mitglieder, die Vector über Standard oder I2P nutzen, erreichen es nicht und würden ohne weiteres Relay diese Community verlieren.
   *[other] { $relays } sind nur über Tor erreichbar. Mitglieder, die Vector über Standard oder I2P nutzen, erreichen sie nicht und würden ohne weiteres Relay diese Community verlieren.
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } ist nur über I2P erreichbar. Mitglieder, die Vector über Standard oder Tor nutzen, erreichen es nicht.
   *[other] { $relays } sind nur über I2P erreichbar. Mitglieder, die Vector über Standard oder Tor nutzen, erreichen sie nicht.
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } ist nur über I2P erreichbar. Mitglieder, die Vector über Standard oder Tor nutzen, erreichen es nicht und würden ohne weiteres Relay diese Community verlieren.
   *[other] { $relays } sind nur über I2P erreichbar. Mitglieder, die Vector über Standard oder Tor nutzen, erreichen sie nicht und würden ohne weiteres Relay diese Community verlieren.
}

## Changing a community's icon or banner

community-art-upload-stopped = Der Upload wurde abgebrochen
community-art-icon-failed = Symbol konnte nicht aktualisiert werden
community-art-pick-icon = Community-Symbol wählen
community-art-pick-image = Bild wählen
community-art-unreadable = Dieses Bild konnte nicht gelesen werden
