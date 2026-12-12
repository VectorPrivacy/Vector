### de: machine-drafted, awaiting review by native speakers.

routing-standard = Standard
routing-in-use = In Verwendung
routing-choose = Wähle, wie Vector sich verbindet.
routing-missing = Dieser Build enthält { $network } nicht.
routing-direct-note = Verbindet sich direkt mit Relays und Servern.
routing-connected = Verbunden.
routing-bootstrapping-at = Bootstrapping { $percent } %…
routing-bootstrapping = Bootstrapping…
routing-failed = Start fehlgeschlagen.
routing-starting = Startet …
routing-connected-inside = Nur innerhalb von I2P verbunden.
routing-finding-router = Suche nach deinem Router …
routing-building-tunnels = Tunnel werden aufgebaut …
routing-not-in-use = Nicht in Verwendung.
routing-held-call = Beende den Anruf, um das Netzwerk zu wechseln.
routing-held-tor = Warte, bis Tor die Verbindung hergestellt hat.
routing-retrying-in = Neuer Versuch in { $seconds } s.
routing-retry-now = Jetzt erneut versuchen
routing-retry = Erneut versuchen
routing-choose-title = Netzwerk wählen
routing-tor-title = Datenverkehr über Tor leiten
routing-direct-title = Direktverbindung
routing-route-through = Datenverkehr über { $network } leiten
routing-spoken-connected = { $network } verbunden.
routing-spoken-failed = { $network } konnte nicht gestartet werden.
routing-spoken-connecting = { $network } verbindet.
routing-visit-tor = torproject.org besuchen
routing-use = { $network } verwenden

## Tor

routing-tor-external = Laufendes Tor verwenden
routing-save = Speichern
routing-find = Finden
routing-port = Port
routing-found-tor-browser = Tor Browser an Port { $port } gefunden.
routing-found-tor = Tor an Port { $port } gefunden.
routing-no-tor = Kein Tor gefunden. Öffne den Tor Browser oder starte tor.
routing-bridges = Bridges verwenden
routing-multi-circuit = Multi-Circuit
routing-bridges-none = Keine Bridges konfiguriert.
routing-bridges-count = { $count ->
    [one] { $count } Bridge konfiguriert
   *[other] { $count } Bridges konfiguriert
}
routing-obfs4-missing = obfs4-Bridges benötigen installiertes obfs4proxy. Das Speichern schlägt fehl, bis es verfügbar ist.
routing-bridges-hint = Eine Bridge pro Zeile. obfs4 empfohlen (umgeht DPI). Auch einfache IP:Port-Fingerprint-Angaben funktionieren für private Bridges.
routing-bridges-get = Bridges gibt es unter bridges.torproject.org.
routing-apply-reconnect = Anwenden & neu verbinden
routing-circuit-new-tip = Neuen Circuit aufbauen
routing-circuit-new = Neu
routing-circuits = Circuits
routing-circuit-active = Aktiver Circuit
routing-circuits-external = Dieses Tor baut die Circuits. „Neu“ gibt jedem Server einen frischen.
routing-circuits-active = { $count ->
    [one] aktiver Circuit
   *[other] aktive Circuits
}
routing-circuits-across = { $hosts ->
    [one] über { $hosts } Host. Der Circuit jedes Hosts steht in dessen Infos.
   *[other] über { $hosts } Relays und Server. Der Circuit jedes Hosts steht in dessen Infos.
}
routing-circuit-building = Circuit wird aufgebaut …
routing-circuit-failed = Fehlgeschlagen: { $error }
routing-circuit-none = Kein aktiver Circuit.
routing-hop-guard = Guard
routing-hop-middle = Middle
routing-hop-exit = Exit
routing-hop-onion = Onion
routing-hop-rendezvous = Rendezvous
routing-hop-bridge = { $position } · Bridge

## I2P

routing-connection = Verbindung
routing-test = Testen
routing-router = Router
routing-signs-in-as = Meldet sich als { $user } an.
routing-remove = Entfernen
routing-sam-password = SAM-Passwort
routing-username = Benutzername
routing-password = Passwort
routing-add-sam-password = SAM-Passwort hinzufügen
routing-address = Adresse
routing-address-account = deine Relays
routing-address-shared = andere Server
routing-new-address = Neue Adresse
routing-renew = Erneuern
routing-i2p-only = Nur I2P
routing-stranded = Keines deiner Relays ist in I2P.
routing-open-network = Offenes Netzwerk
routing-only-note = Nur I2P-Server und von dir hinzugefügte I2P-Adressen.
routing-outproxies = Outproxys
routing-reset = Zurücksetzen
routing-move-up = Nach oben
routing-move-down = Nach unten
routing-stale = Zuletzt bekannt. I2P ist nicht verbunden.
routing-on = An
routing-off = Aus
routing-name = Name
routing-add-outproxy = Outproxy hinzufügen
routing-outproxies-max = Du kannst bis zu { $count } Outproxys hinzufügen.
routing-foot = Funktioniert mit i2pd oder Java I2P mit aktiviertem SAM.
routing-health-untried = Nicht versucht
routing-health-resting = Pause { $minutes } min
routing-health-failing = Fehlerhaft
routing-health-ok = OK
routing-health-ok-except = OK, nicht Port { $ports }
routing-health-refuses = Lehnt Port { $ports } ab
routing-health-unreached = Noch nicht erreicht

## The line over the chat list while the network holds traffic back

routing-notice-router-unreachable = I2P-Router antwortet nicht.
routing-notice-sam-refused = Dieser Port ist kein I2P-Router.
routing-notice-sam-too-old = I2P-Router zu alt für Vector.
routing-notice-sam-auth-required = I2P-Router verlangt ein Passwort.
routing-notice-sam-auth-failed = I2P-Router hat das Passwort abgelehnt.
routing-notice-session-failed = I2P-Router konnte keine Sitzung öffnen.
routing-notice-session-lost = Verbindung zu I2P wird wiederhergestellt.
routing-notice-tor-failed = Tor konnte keine Verbindung herstellen.
routing-notice-not-starting = { $network } startet nicht.
routing-notice-unnamed-not-starting = Das Netzwerk startet nicht.
routing-notice-stranded = Nur I2P ist an und keines deiner Relays ist in I2P.
routing-notice-no-outproxy = Derzeit ist kein Outproxy erreichbar.

## Routing's popups, toasts and notes

routing-new-address-toast = Neue I2P-Adresse in Verwendung.
routing-port-auto = Auto
routing-i2p-only-ask = „Nur I2P“ aktivieren?
routing-i2p-only-ask-text = Keines deiner Relays ist in I2P. „Nur I2P“ trotzdem aktivieren?
routing-i2p-only-ask-confirm = Aktivieren
routing-outproxy-remove-ask = { $name } entfernen?
routing-outproxy-remove-text = Vector nutzt diesen Outproxy nicht mehr.
routing-outproxies-reset-ask = Die integrierten Outproxys verwenden?
routing-outproxies-reset-own = Deine eigenen Outproxys werden entfernt.
routing-outproxies-reset-order = Die integrierte Reihenfolge kehrt zurück.
routing-address-copied = Adresse kopiert
routing-no-router = Kein I2P-Router hat an Port { $port } geantwortet.
routing-switch-i2p-ask = Zu I2P wechseln?
routing-switch-i2p-text = { $reason } Trotzdem wechseln?
routing-switch = Wechseln
routing-keep-realtime-ask = Deine Mini-App-Sitzung behalten?
routing-keep-realtime-text = Sie verbindet sich direkt, außerhalb von { $network }.
routing-keep-realtime-end = Beende sie, um alles in { $network } zu halten.
routing-keep = Behalten
routing-end = Beenden
routing-bridges-add-apply = Füge Bridge-Zeilen hinzu und wende sie dann an.
routing-bridges-add-save = Füge Bridge-Zeilen hinzu und speichere dann.
routing-bridges-enabling = Bridges werden aktiviert, Neuverbindung …
routing-bridges-disabling = Bridges werden deaktiviert, Neuverbindung …
routing-bridges-applying = Wird angewendet & neu verbunden …
routing-bridges-saving = Wird gespeichert …
routing-bridges-enabled = Bridges aktiviert. Tor hat neu verbunden.
routing-bridges-disabled = Bridges deaktiviert. Tor hat direkt neu verbunden.
routing-bridges-on = Bridges an. Tor verbindet sich darüber.
routing-bridges-off = Bridges aus. Tor verbindet sich direkt.
routing-bridges-saved = Bridges gespeichert. Tor wird sie verwenden.
routing-bridges-applied = Bridges angewendet. Tor hat neu verbunden.
routing-port-range = Gib einen Port von 1 bis 65535 ein.

## Why a network change was refused

routing-pref-not-loaded = Die Netzwerkeinstellung ist nicht geladen.
routing-change-before-login = Das Netzwerk kann hier nur vor der Anmeldung geändert werden.
routing-finish-signer = Schließe zuerst die Signierer-Verbindung ab oder brich sie ab.
routing-end-call = Beende den Anruf, um das Netzwerk zu wechseln.
routing-save-failed = Die Netzwerkauswahl konnte nicht gespeichert werden. Sie gilt, bis Vector neu startet.
routing-alias-needs-network = Nutze Tor oder I2P, um diese Adresse zu prüfen.
routing-alias-own-relays = Vector schlägt diese nur für deine eigenen Relays nach.
routing-tor-before-login = Tor kann hier nur vor der Anmeldung umgeschaltet werden.
routing-circuit-timeout = Zeitüberschreitung beim Aufbau/Lesen des Circuits (20 s)
