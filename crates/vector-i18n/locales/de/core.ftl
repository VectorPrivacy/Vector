### de: machine-drafted, awaiting review by native speakers.
core-upload-stalled-accepted-nothing-bytes = Upload hängt: { $server } hat { $seconds } s lang nichts angenommen ({ $sent } von { $total } Bytes gesendet)
core-upload-stalled-received-all-bytes = Upload hängt: { $server } hat alle { $total } Bytes erhalten, aber innerhalb von { $seconds } s nicht geantwortet
core-upload-request-failed = Upload-Anfrage fehlgeschlagen: { $error }
core-upload-no-upload-attempts-were = Es wurde kein Upload versucht
core-upload-accepted-upload-but-blob = { $server } hat den Upload angenommen, aber der Blob ist nicht abrufbar
core-upload-no-media-server-configured = Kein Medienserver eingerichtet.
core-upload-accept-files = { $host } nimmt keine Dateien vom Typ { $kind } an.
core-upload-refused-files-before = { $host } hat bereits Dateien ab { $size } abgelehnt.
core-upload-today-upload-allowance-used = Das heutige Upload-Kontingent von { $limit } auf { $host } ist aufgebraucht ({ $used } bisher hochgeladen). Es wird um Mitternacht UTC zurückgesetzt.
core-upload-today-s-upload-allowance-on-is = Das heutige Upload-Kontingent auf { $host } ist aufgebraucht. Es wird um Mitternacht UTC zurückgesetzt.
core-upload-storage-full-delete-some = Dein Speicher auf { $host } ist voll ({ $used } von { $limit }). Lösche dort einige Dateien oder nutze einen anderen Server.
core-upload-storage-full = Dein Speicher auf { $host } ist voll.
core-upload-allows-files-up-account = { $host } erlaubt für dein Konto Dateien bis { $limit }.
core-upload-accept-file-large = { $host } nimmt keine so große Datei an.
core-upload-accept-kind-file = { $host } nimmt diese Art von Datei nicht an.
core-upload-only-takes-uploads-from = { $host } nimmt nur Uploads von Vector-Konten an, die es erkennt. { $detail }
core-upload-rate-limiting-try-again = { $host } drosselt dich; versuche es in { $seconds } s erneut.
core-upload-is-rate-limiting-you-try-again = { $host } drosselt dich; versuche es gleich erneut.
core-upload-out-space = { $host } hat keinen Speicherplatz mehr.
core-upload-blocked-file = { $host } hat diese Datei blockiert.
core-upload-vector-checking-time-relays = Vector prüft die Uhrzeit bei deinen Relays; versuche es gleich noch einmal.
core-upload-turn-decentralised-clock-settings = Aktiviere in den Einstellungen die dezentrale Uhr oder stelle die Uhr dieses Geräts auf automatische Aktualisierung.
core-upload-rejected-upload-signature-timestamp = { $host } hat den Zeitstempel der Upload-Signatur abgelehnt – die Uhr dieses Geräts geht möglicherweise falsch.
core-upload-rejected-upload-authorization = { $host } hat die Upload-Autorisierung abgelehnt ({ $detail }).
core-upload-hit-internal-error = { $host } hat einen internen Fehler.
core-upload-refused-vector-upload-signature = { $host } hat die Upload-Signatur von Vector abgelehnt ({ $detail }).
core-upload-having-trouble-http = { $host } hat Probleme (HTTP { $status }).
core-upload-request-failed-short = Upload-Anfrage fehlgeschlagen
core-upload-cancelled = Upload abgebrochen
core-upload-stalled = Upload hängt
core-upload-stopped-accepting-file-mid = { $host } hat die Datei mittendrin nicht mehr angenommen.
core-upload-could-not-reached = { $host } ist nicht erreichbar.
core-upload-altered-file-instead-storing = { $host } hat die Datei verändert, statt sie zu speichern.
core-upload-no-media-server-is-configured-add = Kein Medienserver eingerichtet. Füge einen unter Einstellungen → Netzwerk hinzu.
core-upload-no-media-server-accepted = Kein Medienserver hat die Datei angenommen:
core-upload-i2p-only-media-servers = „Nur I2P“ ist aktiv, daher sind deine Medienserver aus.
core-upload-take-uploads-from-account = { $host } nimmt keine Uploads von diesem Konto an.
core-upload-allows-files-up = { $host } erlaubt Dateien bis { $bytes }.
core-upload-invalid-server-url = Ungültige Server-URL: { $error }
core-upload-clock-slow = { $host } meldet, dass die Uhr dieses Geräts etwa { $span } nachgeht. { $hint }
core-upload-clock-fast = { $host } meldet, dass die Uhr dieses Geräts etwa { $span } vorgeht. { $hint }
core-span-seconds = { $count ->
    [one] { $count } Sekunde
   *[other] { $count } Sekunden
}
core-span-minutes = { $count ->
    [one] { $count } Minute
   *[other] { $count } Minuten
}
core-span-hours = { $count ->
    [one] { $count } Stunde
   *[other] { $count } Stunden
}
core-span-days = { $count ->
    [one] { $count } Tag
   *[other] { $count } Tage
}

core-media-server-url-cannot-empty = Die URL darf nicht leer sein
core-media-server-url-must-use-https = Die URL muss https:// oder http:// verwenden
core-media-server-url-must-include-host = Die URL muss einen Host enthalten
core-media-server-invalid-url = Ungültige URL: { $error }

core-reaction-message-reached-reaction-limit = Diese Nachricht hat ihr Reaktionslimit erreicht
core-reaction-used-all-new-reactions = Du hast alle neuen Reaktionen auf diese Nachricht aufgebraucht

core-call-calls-not-available = Anrufe sind nicht verfügbar
core-call-voice-available-platform-yet = Sprache ist auf dieser Plattform noch nicht verfügbar
core-call-not-available-platform = Auf dieser Plattform nicht verfügbar
core-call-not-valid-npub = Kein gültiger npub
core-call-leave-voice-channel-first = Verlasse zuerst den Sprachkanal
core-call-already-call = Du bist bereits in einem Anruf
core-call-no-incoming-call-accept = Kein eingehender Anruf zum Annehmen
core-call-no-call = Kein Anruf
core-call-they-cannot-receive-video = Die Person kann kein Video empfangen
core-call-screen-recording-off-vector = Die Bildschirmaufnahme ist für Vector in den Systemeinstellungen ausgeschaltet

core-voice-not-call = Nicht in diesem Anruf
core-voice-unavailable = Sprache nicht verfügbar: { $error }
core-voice-end-call-first = Beende zuerst deinen Anruf
core-voice-channel = Das ist kein Sprachkanal
core-voice-channel-key-hasn-arrived = Der Schlüssel dieses Kanals ist noch nicht angekommen
core-voice-connect-channel = Du kannst dich nicht mit diesem Kanal verbinden
core-voice-share-video-channel = Du kannst in diesem Kanal kein Video teilen
core-voice-not-in-that-call = Nicht in diesem Anruf
core-voice-moderator-muted-call = Ein Moderator hat dich in diesem Anruf stummgeschaltet
core-voice-moderator-deafened-call = Ein Moderator hat in diesem Anruf deinen Ton ausgeschaltet
core-voice-video-ready-call-yet = Das Video ist in diesem Anruf noch nicht bereit
core-voice-they-share-video-here = Die Person kann hier kein Video teilen
core-voice-no-such-channel = Kein solcher Kanal

core-preset-one-message = { $count ->
    [one] { $count } Treffer
   *[other] { $count } Treffer
} in einer Nachricht
core-preset-window = { $count ->
    [one] { $count } Treffer
   *[other] { $count } Treffer
} im Zeitfenster
core-preset-trips = Löst aus bei { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } Wort
   *[other] { $count } Wörter
} auf der Liste, als ganze Wörter abgeglichen, außer du setzt sie in *.
core-preset-link-domains = Link-Domains
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } Domain
   *[other] { $count } Domains
} gesperrt, Subdomains eingeschlossen.
core-preset-same-message-repeated = Dieselbe Nachricht wiederholt
core-preset-one-account-posting-same = Ein Konto, das innerhalb von { $minutes ->
    [one] { $minutes } Minute
   *[other] { $minutes } Minuten
} immer wieder dasselbe schreibt. Groß- und Kleinschreibung, Satzzeichen und Ziffern werden ignoriert, Änderungen daran helfen also nicht.
core-preset-one-account-posting-the-same-thing = Ein Konto, das immer wieder dasselbe schreibt. Groß- und Kleinschreibung, Satzzeichen und Ziffern werden ignoriert, Änderungen daran helfen also nicht.
core-preset-posting-too-fast = Zu schnelles Schreiben
core-preset-one-account-messages-counted = Nachrichten eines Kontos, gezählt über beliebige { $seconds ->
    [one] { $seconds } Sekunde
   *[other] { $seconds } Sekunden
}, egal was darin steht.
core-preset-mass-tagging = Massen-Markierung
core-preset-how-many-distinct-people = Wie viele VERSCHIEDENE Personen eine Nachricht nennt. Dieselbe Person mehrfach zu markieren zählt einmal.
core-preset-many-accounts-one-line = Viele Konten, eine Zeile
core-preset-more-separate-accounts-posting = { $count } oder mehr getrennte Konten, die zur selben Zeit dieselbe Zeile schreiben. Das Muster eines Raids.
core-preset-join-flood = Beitrittsflut
core-preset-more-joins-within-minutes = { $count } oder mehr Beitritte innerhalb von { $minutes ->
    [one] { $minutes } Minute
   *[other] { $minutes } Minuten
}.
core-preset-new-account = Neues Konto
core-preset-joined-less-than-hours = Vor weniger als { $hours ->
    [one] { $hours } Stunde
   *[other] { $hours } Stunden
} beigetreten.
core-preset-barely-posted = Kaum geschrieben
core-preset-posted-most = Hat höchstens { $count ->
    [one] { $count } Nachricht
   *[other] { $count } Nachrichten
} geschrieben.
core-preset-someone-posts-word-from = Jemand schreibt ein Wort von deiner Liste.
core-preset-words-catch = Zu erfassende Wörter
core-preset-one-per-line-use = Eines pro Zeile. Mit *Wort* wird auch innerhalb längerer Wörter abgeglichen.
core-preset-someone-posts-link-domain = Jemand postet einen Link zu einer Domain von deiner Liste.
core-preset-domains-block = Zu sperrende Domains
core-preset-one-per-line-matches = Eine pro Zeile. Erfasst die Domain und ihre Subdomains.
core-preset-one-account-posting-same-thing-over-over = Ein Konto, das innerhalb einer halben Stunde immer wieder dasselbe schreibt. Groß- und Kleinschreibung, Satzzeichen und Ziffern werden ignoriert, Änderungen daran helfen also nicht.
core-preset-one-message-naming-crowd = Eine Nachricht, die eine ganze Menge Leute nennt. Gezählt werden verschiedene Personen: Zwanzig Pings an dieselbe Person sind eine Person – nervig, aber kein Raid.
core-preset-one-account-posting-faster = Ein Konto, das schneller schreibt, als ein Mensch üblicherweise tippt, egal was darin steht. Fängt Spammer ab, die ihren Text gerade so abwandeln, dass er jedes Mal anders aussieht.
core-preset-over-how-many-seconds = Über wie viele Sekunden
core-preset-span-counts-within-10 = Der Zeitraum, in dem gezählt wird. 10 erfasst einen Schub; 60 eine anhaltende Flut.
core-preset-separate-accounts-posting-same = Getrennte Konten, die zur selben Zeit dieselbe Zeile schreiben. Das Muster eines Raids.
core-preset-vector-defaults = Vector-Standard
core-preset-raid-detection-running-here = Raid-Erkennung, die hier bereits läuft. Öffne sie, um jede Regel zu lesen, oder speichere deine eigene Version.
core-preset-swarm-fresh-accounts-posting = Ein Schwarm frischer Konten, die eine Zeile schreiben
core-preset-built-anti-raid-policy = Eine eingebaute Anti-Raid-Richtlinie: erkennt Raids vorausschauend und meldet dir eine Liste Verdächtiger zur schnellen Bearbeitung.
core-preset-what-these-rules-do = Was diese Regeln tun
core-preset-every-rule-runs-here = Jede Regel, die hier läuft, der Reihe nach.
core-preset-how-much-takes-trip = Wie viel nötig ist, damit eine Regel auslöst, und wie sicher das Ergebnis ist.
core-preset-scam-links = Betrugslinks
core-preset-blocks-link-shorteners-redirectors = Blockiert Link-Verkürzer und Weiterleitungen, hinter denen sich Betrug versteckt.
core-preset-claim-airdrop-bit-ly = Hol dir deinen Airdrop auf bit.ly/…
core-preset-only-catches-shorteners-bundled = Erfasst nur die Verkürzer der mitgelieferten Liste plus jede Domain, die du hinzufügst.
core-preset-also-block-these-domains = Diese Domains zusätzlich sperren
core-preset-one-per-line-bundled = Eine pro Zeile. Die mitgelieferte Verkürzer-Liste ist immer enthalten.
core-preset-never-flag-these-domains = Diese Domains nie markieren
core-preset-own-links-docs-anything = Deine eigenen Links, Dokumente, alles, dem du vertraust.
core-preset-no-spam = Kein Spam
core-preset-same-message-over-over = Immer wieder dieselbe Nachricht, von einem oder vielen Konten.
core-preset-same-pitch-twelve-times = Derselbe Werbetext, zwölfmal
core-preset-counts-shapes-not-words = Zählt Muster, nicht Wörter: Groß- und Kleinschreibung, Satzzeichen oder Ziffern zu ändern hilft Spammern nicht.
core-preset-word-filter = Wortfilter
core-preset-any-list-words-choose = Eine beliebige Wortliste deiner Wahl, mit Ausnahmen pro Kanal.
core-preset-spoilers-slurs-scam-phrase = Spoiler, Beleidigungen oder eine Betrugsphrase
core-preset-whole-words-default-filtering = Standardmäßig ganze Wörter, sodass das Filtern von „art“ „start“ in Ruhe lässt.
core-preset-allowed-these-channels = In diesen Kanälen erlaubt
core-preset-filter-ignores-these-channels = Der Filter ignoriert diese Kanäle vollständig.
core-preset-mass-tagging-name = Massen-Markierung
core-preset-one-message-names-crowd = Eine Nachricht, die eine ganze Menge statt einer Person nennt.
core-preset-post-tagging-twelve-people = Ein Beitrag, der zwölf Personen auf einmal markiert
core-preset-counts-distinct-people-per = Zählt verschiedene Personen pro Nachricht: Eine Person zwanzigmal zu pingen zählt als eine, weil es eine ist.
core-preset-announcement-channels-where-tagging = Ankündigungskanäle, in denen das Markieren aller der Sinn ist.
core-preset-rate-limit = Ratenbegrenzung
core-preset-too-many-messages-too = Zu viele Nachrichten zu schnell von einem Konto, egal was darin steht.
core-preset-twelve-messages-ten-seconds = Zwölf Nachrichten in zehn Sekunden
core-preset-counts-messages-not-content = Zählt Nachrichten, nicht Inhalt: Wer schnell tippt, kann in einem lebhaften Kanal auslösen, also vor dem Aktivieren die Vorschau ansehen.
core-preset-start-from-scratch = Bei null anfangen
core-preset-empty-policy-name-add = Eine leere Richtlinie. Gib ihr einen Namen, füge die gewünschten Regeln hinzu und sieh dir die Vorschau an, bevor irgendetwas läuft.
core-preset-whatever-community-actually-needs = Was diese Community wirklich braucht
core-preset-policy-no-rules-catches = Eine Richtlinie ohne Regeln erfasst nichts, und die Vorschau sagt dir das auch.
core-preset-policy-name = Name der Richtlinie
core-preset-what-will-see-list = Das siehst du in der Liste.
core-preset-add-many-like-any = Füge so viele hinzu, wie du magst. Jede einzelne kann für sich allein verurteilen.
core-preset-these-channels-ignored-entirely = Diese Kanäle werden vollständig ignoriert.
core-preset-new-policy = Neue Richtlinie
core-preset-words = Wörter
core-preset-patterns = Muster
core-preset-rules = Regeln
core-preset-expressions = { $count ->
    [one] { $count } Ausdruck
   *[other] { $count } Ausdrücke
} wird mit jeder Nachricht abgeglichen.
core-preset-hits = { $count ->
    [one] { $count } Treffer
   *[other] { $count } Treffer
}
core-preset-then = { $first }, dann { $next }

core-policy-posted-same-message-other = Hat dieselbe Nachricht geschrieben wie { $count ->
    [one] { $count } anderes Mitglied
   *[other] { $count } andere Mitglieder
} – „{ $quoted }“
core-policy-joined-burst = Im Schub von { $count } beigetreten
core-policy-barely-posted = Hat kaum geschrieben
core-policy-repeated-one-message-times = Hat eine Nachricht { $count ->
    [one] einmal
   *[other] { $count }-mal
} wiederholt
core-policy-posted-flagged-link = Hat { $count ->
    [one] { $count } markierten Link
   *[other] { $count } markierte Links
} gepostet
core-policy-posted-flagged-link-s = Hat { $count ->
    [one] { $count } markierten Link
   *[other] { $count } markierte Links
} gepostet: { $domains }
core-policy-used-time = Hat { $name } verwendet { $count ->
    [one] (einmal)
   *[other] ({ $count }-mal)
}
core-policy-matched-rule = Regel { $rule } getroffen
core-policy-long-standing-member = Langjähriges Mitglied
core-policy-sent-messages = Hat { $count ->
    [one] { $count } Nachricht
   *[other] { $count } Nachrichten
} in { $seconds } s gesendet

core-raid-community-owner = Community-Eigentümer
core-raid-holds-role = Hat eine Rolle
core-raid-posted-same-message-other = Hat dieselbe Nachricht geschrieben wie { $count ->
    [one] { $count } anderes Mitglied
   *[other] { $count } andere Mitglieder
}
core-raid-joined-last-24h = In den letzten 24 Std. beigetreten
core-raid-never-posted = Hat noch nie geschrieben
core-raid-only-message = Nur { $count ->
    [one] { $count } Nachricht
   *[other] { $count } Nachrichten
}
core-raid-repeats-one-message = Wiederholt eine Nachricht
core-raid-long-standing-active-member = Langjähriges, aktives Mitglied
core-raid-varied-conversation-history = Abwechslungsreicher Gesprächsverlauf

core-community-svg-supported-community-icons = SVG wird für Community-Symbole oder -Banner nicht unterstützt
core-community-relay-stopped-answering = Das Relay antwortet nicht mehr
core-community-still-connecting-wait-moment = { $network } verbindet sich noch. Warte einen Moment und versuche es erneut.
core-community-none-community-relays-reachable = Keines der Relays dieser Community ist über { $network } erreichbar.
core-community-no-relay-accepted-event = Kein Relay hat das Ereignis angenommen
core-community-no-relay-accepted-the-event-within = Kein Relay hat das Ereignis innerhalb von { $seconds } s angenommen
core-community-only-community-staff-hold = Nur das Team der Community besitzt den Schreibschlüssel dieser Community; bitte einen Admin, deine Beförderung erneut zu senden
core-community-already-invite-link-labeled = Du hast bereits einen Einladungslink mit der Bezeichnung „{ $label }“. Wähle eine andere Bezeichnung.
core-community-needs-permission = { $action } erfordert die Berechtigung { $permission }
core-community-category-needs-name = Eine Kategorie braucht einen Namen
core-community-holds-most-categories = Eine Community kann höchstens { $max } Kategorien enthalten
core-community-no-room-another-category = Kein Platz für eine weitere Kategorie
core-community-no-room-between-those = Kein Platz zwischen diesen Kategorien
core-community-no-room-between-those-channels = Kein Platz zwischen diesen Kanälen
core-community-category-sets-own-permissions = Diese Kategorie legt eigene Berechtigungen fest, daher braucht ein Kanal darin „Rollen verwalten“, um sie zu ändern
core-community-duplicate-private-channel-read = Du kannst keinen privaten Kanal duplizieren, den du nicht lesen kannst
core-community-channel-permissions-set-above = Dieser Kanal hat Berechtigungen oberhalb deiner Rollen, daher kann ihn nur jemand über dir duplizieren
core-community-channel-made-but-not = Der Kanal wurde erstellt, aber nicht alles wurde darauf kopiert: { $error }
core-community-no-room-order-these = Kein Platz, um diese zu ordnen
core-community-making-channel-private-needs = Um einen Kanal privat zu machen, muss die Community die neuen Rollen verwenden
core-community-only-edit-private-channel = Du kannst nur einen privaten Kanal bearbeiten, den du lesen kannst
core-community-channel-public-every-member = Der Kanal ist öffentlich: Jedes Mitglied liest ihn bereits
core-community-channel-is-public-every-member-already = Der Kanal ist öffentlich – jedes Mitglied liest ihn bereits
core-community-not-authorized-manage-channel = Keine Berechtigung, den Zugriff auf diesen Kanal zu verwalten
core-community-channel-no-permission-less = Der Kanal hat keine Zugriffsrolle ohne Berechtigungen, die vergeben werden könnte
core-community-channel-public-there-no = Der Kanal ist öffentlich – es gibt keinen Zugriff zu entziehen
core-community-owner-supreme-cannot-removed = Der Eigentümer steht über allem und kann nicht entfernt werden
core-community-channel-access-role-not = Die Zugriffsrolle dieses Kanals ist noch nicht übernommen – versuche es erneut, sobald die Control Plane sie liefert
core-community-we-hold-no-key = Wir haben keinen Schlüssel für diesen Kanal und können ihn daher nicht rotieren
core-community-roster-read-whole-no = Die Mitgliederliste konnte nicht vollständig gelesen werden, daher wurde noch kein Kanal rotiert
core-community-the-roster-couldn-t-be-read = Die Mitgliederliste konnte nicht vollständig gelesen werden, daher wurde noch kein Kanal rotiert; beim nächsten Durchlauf wird es erneut versucht
core-community-too-many-invite-links = Zu viele Einladungslinks zum Synchronisieren: Widerrufe zuerst einige oder lass sie ablaufen
core-community-private-channel-key-not = Der Schlüssel dieses privaten Kanals ist noch nicht angekommen
core-community-copy-invite-list-read = Eine Kopie deiner Einladungsliste konnte nicht gelesen werden, daher wird sie nicht überschrieben: { $error }
core-community-channel-pins-sealed-under = Die angehefteten Nachrichten dieses Kanals sind unter einem Schlüssel versiegelt, den du nicht hast; Anheften würde sie löschen
core-community-channel-already-holds-pins = Dieser Kanal enthält bereits { $max } angeheftete Nachrichten; löse zuerst eine
core-community-message-not-found-device = Nachricht im Verlauf dieses Geräts nicht gefunden
core-community-message-wrap-no-longer = Die Hülle der Nachricht wird von den Relays dieser Community nicht mehr ausgeliefert
core-community-message-from-key-epoch = Diese Nachricht stammt aus einer Schlüssel-Epoche, die dieses Gerät nicht mehr hat
core-community-message-seal-form-cannot = Die Siegelform dieser Nachricht kann nicht angeheftet werden
core-community-message-proof-did-not = Der Nachweis dieser Nachricht ließ sich nicht verifizieren
core-community-message-from-root-epoch = Diese Nachricht stammt aus einer Wurzel-Epoche, die dieses Gerät nicht mehr hat
core-community-no-invite-list-found = Keine Einladungsliste zum Widerrufen gefunden
core-community-control-plane-read-whole = Die Control Plane konnte nicht vollständig gelesen werden
core-community-invite-expired = Diese Einladung ist abgelaufen
core-community-invite-link-been-revoked = Dieser Einladungslink wurde widerrufen
core-community-invite-bundle-not-found = Einladungspaket auf den Relays nicht gefunden
core-community-timed-out-here-until = Du bist hier bis { $time } in Auszeit
core-community-not-authorized-kick-member = Keine Berechtigung, dieses Mitglied rauszuwerfen
core-community-only-time-out-members = Du kannst nur Mitglieder unter dir mit „Mitgliedern eine Auszeit geben“ in Auszeit schicken
core-community-nickname-hold-line-breaks = Ein Spitzname darf keine Zeilenumbrüche oder Steuerzeichen enthalten
core-community-nickname-most-characters = Ein Spitzname darf höchstens { $max } Zeichen lang sein
core-community-change-nickname-here = Du kannst deinen Spitznamen hier nicht ändern
core-community-only-change-nicknames-members = Du kannst nur die Spitznamen von Mitgliedern unter dir mit „Spitznamen verwalten“ ändern
core-community-do-not-outrank-member = Du stehst nicht über diesem Mitglied
core-community-rescuing-stranded-members-requires = Gestrandete Mitglieder zu retten erfordert Rotationsberechtigung (Eigentümer oder BAN)
core-community-rescue-requires-split-community = Die Rettung erfordert eine geteilte Community (kein Control-Schlüssel vorhanden)
core-community-dissolved-accepts-no-new = Diese Community ist aufgelöst – sie nimmt keine neuen Moderationsaktionen an
core-community-hide-message-channel = Du kannst diese Nachricht in diesem Kanal nicht ausblenden
core-community-only-owner-dissolve-community = Nur der Eigentümer kann eine Community auflösen
core-community-been-dissolved-cannot-founded = Diese Community wurde aufgelöst; sie kann nicht neu gegründet werden
core-community-founding-requires-ban-permission = Die Neugründung erfordert die Berechtigung „Mitglieder sperren“ und dass du über jedem entfernten Mitglied stehst
core-community-control-plane-too-deep = Die Control Plane der Community ist gerade zu tief, um sie vollständig zu lesen; die Neugründung wurde gestoppt, damit kein Mitglied zurückbleibt.
core-community-do-member = Das kannst du mit diesem Mitglied nicht tun
core-community-move-them-voice-channel = Verschiebe die Person in einen Sprachkanal
core-community-banned-from-community = Du bist in dieser Community gesperrt
core-community-fragment-would-not-open = Ein Fragment ließ sich nicht öffnen und könnte die neueste Kopie sein – Schreiben wird verweigert
core-community-no-relay-we-write = Kein Relay, auf das wir schreiben, hat das Lesen beantwortet
core-community-hold-fragments-refusing-rewrite = Wir haben { $count } von { $total } Fragmenten – eine Menge, die wir nicht vollständig gelesen haben, wird nicht neu geschrieben
core-community-tombstone-published-but-relays = Der Tombstone wurde veröffentlicht, ist aber nicht auf den Relays
core-community-admin-rights-synced-device = Deine Admin-Rechte sind auf diesem Gerät noch nicht synchronisiert – öffne die Community erneut und versuche es noch einmal
core-community-founded-mid-action-epoch = Die Community wurde mitten in der Aktion neu gegründet (Epoche { $old } -> { $new }); versuche es erneut
core-community-hold-community-staff-write = Du hast den Team-Schreibschlüssel dieser Community nicht, daher kannst du noch niemanden ins Team befördern
core-community-held-staff-write-key = Der gespeicherte Team-Schreibschlüssel dieser Community ist beschädigt; synchronisiere neu, bevor du jemanden beförderst
core-community-only-community-owner-grant = Nur der Community-Eigentümer kann @admin vergeben
core-community-only-community-owner-revoke = Nur der Community-Eigentümer kann @admin entziehen
core-community-managing-roles-needs-manage = Zum Verwalten von Rollen ist die Berechtigung „Rollen verwalten“ nötig
core-community-role-current-state-could = Der aktuelle Stand dieser Rolle konnte nicht abgerufen werden; versuche es erneut, sobald die Relays die Control Plane liefern
core-community-holds-most-roles = Eine Community kann höchstens { $max } Rollen enthalten
core-community-there-no-room-beneath = Unter deiner Rolle ist kein Platz für eine neue; ordne zuerst die Rollen neu
core-community-give-role-permissions-hold = Du kannst einer Rolle keine Berechtigungen geben, die du nicht hast
core-community-only-edit-roles-beneath = Du kannst nur Rollen unter deiner eigenen bearbeiten
core-community-role-channel-changed-once = Der Kanal einer Rolle kann nach dem Erstellen nicht mehr geändert werden
core-community-move-permissions-hold = Du kannst „{ $role }“ nicht verschieben: Sie hat Berechtigungen, die du nicht hast
core-community-still-uses-legacy-roster = Diese Community verwendet noch die alte Mitgliederliste
core-community-roles-read-try-again = Die Rollen der Community konnten nicht gelesen werden; versuche es erneut
core-community-no-room-left-bottom = Unten ist kein Platz mehr; ordne zuerst die Rollen neu
core-community-only-move-roles-beneath = Du kannst nur Rollen unter deiner eigenen verschieben, und nur an eine Stelle unter deiner eigenen
core-community-no-room-between-those-roles-move = Zwischen diesen Rollen ist kein Platz; verschiebe zuerst eine benachbarte
core-community-moving-there-would-take = Wenn „{ $role }“ dorthin verschoben wird, verlieren Mitglieder die Rolle, denen du sie nicht geben kannst
core-community-only-delete-roles-beneath = Du kannst nur Rollen unter deiner eigenen löschen
core-community-give-everyone-permissions-hold = Du kannst allen keine Berechtigungen geben, die du nicht hast
core-community-only-channel-permissions-set = Pro Kanal lassen sich nur Kanalberechtigungen festlegen
core-community-no-such-channel-category = Kein solcher Kanal oder keine solche Kategorie
core-community-owner-holds-every-permission = Der Eigentümer hat überall jede Berechtigung
core-community-only-set-permissions-hold = Du kannst nur Berechtigungen festlegen, die du selbst hast, und nur für Rollen und Mitglieder unter dir
core-community-syncing-swaps-permissions-set = Die Synchronisierung würde Berechtigungen austauschen, die du nicht festlegen kannst; frag jemanden, der das kann
core-community-change-who-see-private = Du kannst nicht ändern, wer diesen privaten Kanal sehen kann: Du hast selbst keinen Zugriff darauf.
core-community-device-hold-channel-key = Dieses Gerät hat den Schlüssel dieses Kanals nicht
core-community-active-signer-account = Der aktive Signierer gehört nicht zu diesem Konto
core-community-roster-read-whole-no-key-delivered = Die Mitgliederliste konnte nicht vollständig gelesen werden; es wurde kein Schlüssel zugestellt
core-community-only-owner-moves-community = Nur der Eigentümer kann eine Community auf die neuen Rollen umstellen
core-community-already-uses-new-roles = Diese Community verwendet bereits die neuen Rollen
core-community-moves-new-roles-most = Eine Community kann mit höchstens { $max } Kanälen auf die neuen Rollen umgestellt werden
core-community-too-many-roles-carry = Zu viele Rollen zum Übernehmen
core-community-the-control-plane-couldn-t-be = Die Control Plane konnte nicht vollständig gelesen werden; es wurde nichts geändert
core-community-member-holds-permissions-their = Dieses Mitglied hat Berechtigungen, die du nicht hast, daher ihre Entscheidung
core-community-member-decided-more-than = Dieses Mitglied hat mehr entschieden, als ein Datensatz fassen kann; es wurde nichts geändert
core-community-member-earlier-record-being = Der frühere Datensatz dieses Mitglieds wird nicht ausgeliefert; es wurde nichts geändert, versuche es gleich noch einmal
core-community-only-owner-sets-owner = Nur der Eigentümer legt die Rollen des Eigentümers fest
core-community-owner-holds-roles-only = Der Eigentümer hat Rollen nur bei den neuen Rollen
core-community-only-change-roles-members = Du kannst nur die Rollen von Mitgliedern unter dir ändern
core-community-grant-beneath-own-role = Du kannst „{ $role }“ nicht vergeben: Sie steht nicht unter deiner eigenen Rolle
core-community-remove-beneath-own-role = Du kannst „{ $role }“ nicht entfernen: Sie steht nicht unter deiner eigenen Rolle
core-community-member-holds-most-roles = Ein Mitglied kann höchstens { $max } Rollen haben
core-community-give-opens-access-someone = Du kannst { $what } nicht vergeben: Es gibt Zugriff auf { $channels }, auf die du keinen Zugriff hast. Jemand mit Zugriff muss es tun, oder du brauchst zuerst Zugriff.
core-community-member-current-grant-could = Die aktuelle Vergabe dieses Mitglieds konnte nicht abgerufen werden; versuche es erneut, sobald die Relays die Control Plane liefern
core-community-editing-banlist-needs-ban = Zum Bearbeiten der Sperrliste ist die Berechtigung „Mitglieder sperren“ nötig
core-community-you-do-not-outrank-a-member = Du stehst nicht über einem Mitglied, das von dieser Sperre betroffen ist
core-community-private-channel-details-sealed = Die Details dieses privaten Kanals sind unter einem Schlüssel versiegelt, der diesem Gerät fehlt
core-community-history-read-full-try = Der Verlauf dieser Community konnte nicht vollständig gelesen werden; versuche es gleich noch einmal

core-move-relay-address = { $address } ist keine Relay-Adresse
core-move-community-needs-least-one = Eine Community braucht mindestens ein Relay
core-move-community-lists-most-relays = Eine Community kann höchstens { $max } Relays auflisten
core-move-answer = { $relay } hat nicht geantwortet
core-move-account-changed-during-move = Das Konto hat sich während des Umzugs geändert
core-move-accept-which-concord-community = { $relay } nimmt { $what } nicht an, das eine Concord-Community braucht, daher wurde nichts geändert. Antwort: { $error }
core-move-rate-limiting-check-relay = Es hat die Prüfung gedrosselt, und ein Relay, das unter Last Angenommenes verwirft, würde Beiträge dieser Community verlieren, wenn viel los ist.
core-move-said-saved-test-but = { $relay } meldete, einen Test-{ $what } gespeichert zu haben, liefert ihn aber nicht zurück, daher wurde nichts geändert.{ $load }
core-move-only-reached-over-device = { $relay } ist nur über { $kind } erreichbar, und dieses Gerät nutzt { $kind } gerade nicht, daher konnte es nicht geprüft werden und nichts wurde geändert.
core-move-checking = { $relay } wird geprüft
core-move-checking-relays = { $count ->
    [one] { $count } Relay wird geprüft
   *[other] { $count } Relays werden geprüft
}
core-move-copying-message-history-far = Nachrichtenverlauf wird kopiert (bisher { $count })
core-move-refused-some-message-history = { $relay } hat einen Teil des Nachrichtenverlaufs abgelehnt ({ $error })
core-move-catching-up-anything-posted = Zwischenzeitlich Gepostetes wird nachgeholt
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } Kanalverlauf
   *[other] { $count } Kanalverläufe
} konnte von den alten Relays nicht vollständig gelesen werden, daher fehlen auf den neuen möglicherweise alte Beiträge
core-move-reading-community-from-relays = Die Community wird von ihren Relays gelesen
core-move-none-relays-could-read = Keines ihrer Relays konnte gelesen werden
core-move-read-end = { $relay } konnte nicht bis zum Ende gelesen werden
core-move-read-whole = Es konnte nicht vollständig gelesen werden
core-move-community-rules-read-full = Die Regeln dieser Community konnten nicht vollständig gelesen werden ({ $error }), daher wurde nichts geändert.
core-move-parts-community-history-read = { $count ->
    [one] { $count } Teil
   *[other] { $count } Teile
} des Community-Verlaufs konnte von den alten Relays nicht vollständig gelesen werden
core-move-copying-community-structure = Die Struktur der Community wird kopiert
core-move-accept-all-community-events = { $relay } hat nicht alle Ereignisse der Community angenommen, daher wurde nichts geändert. Antwort: { $error }
core-move-confirming-holds = Es wird bestätigt, dass { $relay } es hat
core-move-accepted-community-events-but = { $relay } hat die Ereignisse der Community angenommen, liefert sie aber nicht alle zurück, daher wurde nichts geändert.
core-move-announcing-move = Der Umzug wird angekündigt
core-move-community-no-longer-held = Diese Community wird nicht mehr gehalten
core-move-community-relays-changed-while = Die Relays der Community haben sich während des Umzugs geändert, daher wurde nichts angekündigt; versuche es erneut
core-move-none-current-relays-took = Keines der aktuellen Relays hat die Ankündigung angenommen, daher konnten Mitglieder nichts vom Umzug erfahren und nichts wurde geändert ({ $error })
core-move-take-announcement = { $relay } hat die Ankündigung nicht angenommen ({ $error })
core-move-updating-community-list = Deine Community-Liste wird aktualisiert

core-channel-join-calls-channel = Du kannst Anrufen in diesem Kanal nicht beitreten
core-channel-only-channel-writers-post = Nur Schreibberechtigte dieses Kanals können hier posten

core-crypto-account-changed-before-write = Das Konto hat sich vor diesem Schreibvorgang geändert; sein Schlüssel ist nicht mehr entsperrt
core-crypto-decryption-failed-wrong-key = Entschlüsselung fehlgeschlagen (falscher Schlüssel oder beschädigte Daten)
core-crypto-account-key-derivation-from = Die Schlüsselableitung dieses Kontos stammt von einer neueren Vector-Version; aktualisiere, um es zu entsperren
core-crypto-account-key-derivation-record = Der Schlüsselableitungs-Datensatz dieses Kontos ist beschädigt
core-crypto-account-encryption-changed-while = Die Verschlüsselung dieses Kontos hat sich beim Entsperren geändert; gib deine PIN erneut ein
core-crypto-incorrect-password = Falsches Passwort
core-crypto-encryption-failed = Verschlüsselung fehlgeschlagen: { $error }
core-crypto-file-too-large-encrypt = Datei zu groß, um sie als einen Anhang zu verschlüsseln (über 64 GiB)
core-crypto-refusing-download-name-outside = Ein Download-Name außerhalb des Download-Ordners wird abgelehnt
core-crypto-file-changed-while-being = Die Datei hat sich beim Senden geändert. Hänge sie erneut an, um sie zu senden.

core-delete-account-changed-before-deletion = Das Konto hat sich geändert, bevor das Löschen signiert wurde

core-emoji-pack-not-found-any = Paket auf keinem Relay gefunden
core-emoji-equip-most-packs-remove = Du kannst höchstens { $max } Pakete ausrüsten. Entferne eines, um ein anderes hinzuzufügen.
core-emoji-pack-hold-most-emojis = Ein Paket kann höchstens { $max } Emojis enthalten.
core-emoji-cannot-delete-pack-own = Ein Paket, das dir nicht gehört, kann nicht gelöscht werden
core-emoji-account-swapped-during-reorder = Konto beim Neuordnen gewechselt – abgebrochen

core-send-too-large-send-once = Zu groß zum Senden: { $size } nach der Verschlüsselung, Relays nehmen höchstens 64 KB an
core-send-read-file = Die Datei konnte nicht gelesen werden: { $error }
core-send-upload-failed = Upload fehlgeschlagen:
core-send-upload-failed-error = Upload fehlgeschlagen: { $error }
core-send-no-relay-accepted-message = Kein Relay hat die Nachricht angenommen.
core-send-failed-send-dm-after = Direktnachricht nach { $max } Versuchen nicht gesendet (kein Relay hat den Gift-Wrap angenommen)
core-send-invalid-npub = Ungültiger npub: { $error }

core-i2p-service-port-i2p-sam = Der Dienst auf Port { $port } ist keine I2P-SAM-Bridge.
core-i2p-sam-port = SAM { $version } auf Port { $port }
core-i2p-not-answering = Antwortet nicht
core-i2p-building = Wird aufgebaut … { $seconds } s
core-i2p-off-i2p-only = Aus (Nur I2P)
core-i2p-no-outproxy-answering = Kein Outproxy antwortet
core-i2p-through = Über { $name }
core-i2p-not-used-yet = Noch nicht verwendet
core-i2p-reach-i2p-router-127 = Dein I2P-Router unter 127.0.0.1:{ $port } ist nicht erreichbar.
core-i2p-router-open-session = Dein Router konnte keine Sitzung öffnen: { $error }
core-i2p-lost-i2p-session-reconnecting = Die I2P-Sitzung ging verloren. Verbindung wird neu aufgebaut.
core-i2p-refused-port = Port { $port } abgelehnt ({ $code })
core-i2p-busy = Ausgelastet ({ $code })
core-i2p-router-closed-session = Der Router hat die Sitzung geschlossen
core-i2p-router-closed-connection = Der Router hat die Verbindung geschlossen
core-i2p-no-router-answered-port = Kein Router hat auf Port { $port } geantwortet
core-i2p-found-router-sam = Router gefunden. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Auf diesem Port hat kein Router geantwortet.
core-i2p-port-sam-bridge = Dieser Port ist keine SAM-Bridge.
core-i2p-router-asks-sam-username = Dein Router verlangt einen SAM-Benutzernamen und ein Passwort.
core-i2p-router-turned-down-sam = Dein Router hat den SAM-Benutzernamen oder das Passwort abgelehnt.
core-i2p-router-sam-too-old = Das SAM deines Routers ist zu alt. Vector braucht 3.2 oder neuer.
core-i2p-router-speaks-sam-vector = Dein Router spricht SAM { $version }. Vector braucht 3.2 oder neuer.
core-i2p-looking = Suche läuft …
core-i2p-tunnels = Tunnel
core-i2p-ready = Bereit
core-i2p-waiting = Warten …

core-image-svg-images-supported-use = SVG-Bilder werden nicht unterstützt; nutze PNG, JPEG, GIF oder WebP
core-image-not-image-vector-read = Kein Bild, das Vector lesen kann (PNG, JPEG, GIF oder WebP)
core-image-read-strip-metadata = Dieses { $format } konnte nicht gelesen werden, um seine Metadaten zu entfernen
core-image-x-too-many-pixels = Dieses Bild ist { $width }x{ $height }: zu viele Pixel zum Neukodieren
core-image-brought-under-kb = Dieses Bild lässt sich nicht unter { $size } KB bringen
core-image-gif-declares-x-canvas = Dieses GIF deklariert eine Leinwand von { $width }x{ $height }; höchstens 4096x4096

core-inbox-i2p-only-their-inbox = „Nur I2P“ ist aktiv, daher sind ihre Posteingangs-Relays aus.
core-inbox-their-inbox-relays-only = Ihre Posteingangs-Relays sind nur über { $network } erreichbar.
core-inbox-none-their-inbox-relays = Keines ihrer Posteingangs-Relays ist in diesem Netzwerk erreichbar.
core-inbox-i2p-only-vector-find = „Nur I2P“ ist aktiv, daher kann Vector ihre Posteingangs-Relays nicht finden.
core-inbox-vector-find-their-inbox = Vector kann ihre Posteingangs-Relays in diesem Netzwerk nicht finden.

core-app-dms-no-per-message = Direktnachrichten haben kein Ablaufdatum pro Nachricht
core-app-only-own-author-withdraw = Nur der Autor selbst kann eine Reaktion zurückziehen
core-app-empty-image-file = Leere Bilddatei
core-app-no-blossom-servers-configured = Keine Blossom-Server eingerichtet
core-app-not-vector-invite-link = Kein Vector-Einladungslink
core-app-community-been-dissolved-invite = Diese Community wurde aufgelöst – die Einladung wurde entfernt
core-app-npub-hex-pubkey = { $bot } ist kein npub oder Hex-Pubkey
core-app-empty-file = Leere Datei
core-app-community-been-dissolved = Diese Community wurde aufgelöst
core-app-reacted-message-not-found = Die Nachricht, auf die reagiert wurde, wurde nicht gefunden
core-app-message-not-found-already = Nachricht nicht gefunden (bereits gelöscht?)
core-app-no-such-channel-community = Kein solcher Kanal in dieser Community
core-app-private-channel-no-key = Dieser private Kanal hat noch keinen Schlüssel (wartet auf die Zustellung des neuen Schlüssels)
core-app-moderation-tools-require-concord = Moderationswerkzeuge erfordern eine Concord-v2-Community
core-app-policies-require-concord-v2 = Richtlinien erfordern eine Concord-v2-Community
core-app-policy-exceeds-maximum-document = Die Richtlinie überschreitet die maximale Dokumentgröße
core-app-none-relays-answered = Keines deiner Relays hat geantwortet
core-app-founding-requires-concord-v2 = Die Neugründung erfordert eine Concord-v2-Community
core-app-kicking-requires-concord-v2 = Rauswerfen erfordert eine Concord-v2-Community
core-app-pins-only-available-concord = Angeheftete Nachrichten gibt es nur in Concord-v2-Communities
core-app-message-not-pinned = Diese Nachricht ist nicht angeheftet
core-app-pin-carries-no-attachment = Diese angeheftete Nachricht hat keinen Anhang
core-app-roles-need-concord-v2 = Rollen erfordern eine Concord-v2-Community
core-app-new-roles-channel-access = Bei den neuen Rollen wird der Kanalzugriff am Kanal festgelegt
core-app-needs-concord-v2-community = Dafür ist eine Concord-v2-Community nötig
core-app-rescuing-requires-concord-v2 = Die Rettung erfordert eine Concord-v2-Community
core-app-community-image-url-refused = Community-Bild-URL abgelehnt: { $error }
core-app-community-image-too-large = Community-Bild zu groß
core-app-community-image-failed-integrity = Das Community-Bild hat die Integritätsprüfung nicht bestanden
core-app-relay-address = { $relay } ist keine Relay-Adresse
core-app-voice-relay-https-address = { $relay }: Ein Sprach-Relay ist eine https://-Adresse
core-app-most-voice-relays = Höchstens { $max } Sprach-Relays
core-app-join-leave-messages-go = Beitritts- und Austrittsnachrichten gehen in einen Chat-Kanal
core-app-new-members-start-public = Neue Mitglieder starten in einem öffentlichen Text- oder Forumkanal
core-app-send-uncompressed-share = { $error }; sende sie unkomprimiert, um sie unverändert zu teilen
core-app-invalid-nsec = Ungültiger nsec: { $error }

core-media-file-changed-while-being = Die Datei hat sich beim Verschieben geändert
core-media-keep-file = Die Datei konnte nicht behalten werden: { $error }

core-net-only-http-urls-allowed = Nur HTTP(S)-URLs sind erlaubt
core-net-private-internal-ip-addresses = Private/interne IP-Adressen sind nicht erlaubt
core-net-local-hostnames-not-allowed = Lokale Hostnamen sind nicht erlaubt
core-net-vector-open-local-proxy = Vector konnte seinen lokalen Proxy nicht öffnen.
core-net-network-changed = Das Netzwerk hat sich geändert.

core-embed-not-post-article-video = Kein Verweis auf einen Beitrag, Artikel oder ein Video
core-embed-not-found-any-relay = Auf keinem Relay gefunden
core-embed-repost-say-what-reposted = Dieser Repost gibt nicht an, was repostet wurde
core-embed-reposted-post-wasn-found = Der repostete Beitrag wurde nicht gefunden
core-embed-unsupported-nostr-event-kind = Nicht unterstütztes Nostr-Ereignis (Typ { $kind })

core-notify-sent-message = Hat eine Nachricht gesendet
core-notify-sent-you-a-message = Hat dir eine Nachricht gesendet
core-notify-new-message = Neue Nachricht
core-notify-received-message = Du hast eine Nachricht erhalten

core-pins-pin-up-chats-unpin = Du kannst bis zu { $max } Chats anheften – löse zuerst einen
core-pins-chat-not-pinned = Dieser Chat ist nicht angeheftet

core-profile-relays-one-vector-read = Dein Profil auf den Relays kann Vector nicht lesen, daher blieb es unverändert
core-profile-find-profile-relays = Dein Profil wurde auf deinen Relays nicht gefunden
core-profile-read-profile-from-relays = Dein Profil konnte nicht von deinen Relays gelesen werden

core-rail-arranged-newer-version-vector = Diese Leiste wurde von einer neueren Vector-Version angeordnet
core-rail-holds-most-folders = Eine Leiste kann höchstens { $max } Ordner enthalten
core-rail-no-such-folder = Kein solcher Ordner
core-rail-no-such-row = Keine solche Zeile
core-rail-no-such-community = Keine solche Community

core-download-file-exceeds-maximum-download = Die Datei überschreitet die maximale Download-Größe
core-download-cancelled = Download abgebrochen
core-download-failed-prepare-download = Der Download konnte nicht vorbereitet werden
core-download-failed-save-download = Der Download konnte nicht gespeichert werden

core-expiry-message-already-expired = Diese Nachricht ist bereits abgelaufen

core-signer-network-changed-try-again = Das Netzwerk hat sich geändert. Versuche es erneut.
core-signer-connected-yet = Dein Signierer ist noch nicht verbunden.
core-signer-invalid-bunker-url = Ungültige Bunker-URL: { $error }

core-start-pinned = Das kann nicht angeheftet werden
core-start-pins-were-arranged-newer = Deine angehefteten Einträge wurden von einer neueren Vector-Version angeordnet; aktualisiere, um sie zu ändern
core-start-holds-up-pins = Start fasst bis zu { $max } angeheftete Einträge

core-sync-archive-full-chats = Das Archiv ist voll ({ $max } Chats)
core-sync-still-syncing-settings-try = Deine Einstellungen werden noch synchronisiert, versuche es gleich noch einmal
core-sync-list-full-would-no = Diese Liste ist voll: Sie würde nicht mehr in ein Ereignis passen

core-tor-exit-timed-out-reaching = Der Tor-Exit hat beim Erreichen dieses Servers das Zeitlimit überschritten.
core-tor-timed-out-building-path = Tor hat beim Aufbau eines Pfads das Zeitlimit überschritten. Versuche es erneut.
core-tor-server-refused-connection-from = Dieser Server hat die Verbindung von Tor abgelehnt.
core-tor-no-tor-exit-allows = Kein Tor-Exit erlaubt diesen Port.
core-tor-exit-find-server = Der Tor-Exit konnte diesen Server nicht finden.
core-tor-exit-reach-server = Der Tor-Exit konnte diesen Server nicht erreichen.
core-tor-server-closed-connection = Dieser Server hat die Verbindung geschlossen.
core-tor-relays-busy-try-again = Die Tor-Relays sind ausgelastet. Versuche es erneut.
core-tor-onion-service-found = Dieser Onion-Dienst wurde nicht gefunden.
core-tor-onion-service-online-right = Dieser Onion-Dienst ist gerade nicht online.
core-tor-reach-onion-service = Dieser Onion-Dienst konnte nicht erreicht werden.
core-tor-onion-service-answered-incorrectly = Dieser Onion-Dienst hat falsch geantwortet.
core-tor-onion-service-needs-key = Dieser Onion-Dienst braucht einen Schlüssel, den Vector nicht hat.
core-tor-onion-address-valid = Diese Onion-Adresse ist ungültig.
core-tor-reach-server = Tor konnte diesen Server nicht erreichen.
core-tor-needs-data-directories = Tor braucht seine Datenverzeichnisse.
core-tor-timed-out-after = Tor hat nach { $seconds } s das Zeitlimit überschritten.
core-tor-closed-connection = Tor hat die Verbindung geschlossen.
core-tor-program-port-tor = Das Programm auf diesem Port ist nicht Tor.
core-tor-refused-vector-connection = Tor hat die Verbindung von Vector abgelehnt.
core-tor-answered-incorrectly = Tor hat falsch geantwortet.
core-tor-exit-policy-refused-connection = Die Exit-Richtlinie von Tor hat diese Verbindung abgelehnt.
core-tor-exit-reach-server-network = Der Tor-Exit konnte das Netzwerk dieses Servers nicht erreichen.
core-tor-onion-service-descriptor-invalid = Der Deskriptor dieses Onion-Dienstes ist ungültig.
core-tor-waiting-tor-port-open = Warte auf Tor an Port { $port }. Öffne den Tor Browser oder starte tor.
core-tor-waiting-tor-open-tor = Warte auf Tor. Öffne den Tor Browser oder starte tor.
core-tor-vector-built-without-tor = Vector wurde ohne die Funktion `tor` gebaut.
core-tor-install-via-brew-install = Installiere mit `brew install obfs4proxy`.
core-tor-install-via-apt-install = Installiere mit `apt install obfs4proxy` (oder dem Paketmanager deiner Distribution).
core-tor-download-obfs4proxy-exe-from = Lade `obfs4proxy.exe` von torproject.org herunter und füge es zu PATH hinzu.
core-tor-obfs4-supported-android-yet = Obfs4 wird unter Android noch nicht unterstützt.
core-tor-install-obfs4proxy-platform-add = Installiere `obfs4proxy` für deine Plattform und füge es zu PATH hinzu.
core-tor-obfs4-bridges-configured-but = Obfs4-Bridges sind eingerichtet, aber `obfs4proxy` (oder `lyrebird`) wurde nicht gefunden. { $hint }
core-tor-not-running = Tor läuft nicht

core-transfer-code-look-right-number = Dieser Code sieht nicht richtig aus. Er besteht aus einer Zahl und drei Wörtern, etwa 7-orbit-lemon-stage.
core-transfer-one-code-words-check = „{ $word }“ ist keines der Code-Wörter. Prüfe die Schreibweise.
core-transfer-account-no-key-device = Dieses Konto hat auf diesem Gerät keinen Schlüssel zum Übertragen
core-transfer-newer-transfer-replaced-one = Eine neuere Übertragung hat diese ersetzt
core-transfer-no-transfer-running = Es läuft keine Übertragung
core-transfer-codes-match-check-code = Die Codes stimmten nicht überein. Prüfe den Code und versuche es erneut.
core-transfer-another-device-tried-use = Ein anderes Gerät hat versucht, diesen Code zu verwenden, daher wurde die Übertragung gestoppt. Starte mit einem neuen Code neu.
core-transfer-both-devices-signed-new = Beide Geräte sind angemeldet. Wähle auf dem neuen Gerät auf dem Anmeldebildschirm „Mit anderem Gerät anmelden“.
core-transfer-neither-device-signed-signed = Keines der Geräte ist angemeldet. Öffne auf deinem angemeldeten Gerät die Einstellungen und wähle „Auf anderem Gerät anmelden“.
core-transfer-other-device-running-different = Das andere Gerät hat eine andere Vector-Version. Aktualisiere beide und versuche es erneut.
core-transfer-declined-other-device = Die Übertragung wurde auf deinem anderen Gerät abgelehnt.
core-transfer-account-arrive-intact-nothing = Das Konto ist nicht vollständig angekommen, daher wurde nichts gespeichert. Versuche es erneut.
core-transfer-number-entered-wrong-too = Die Zahl wurde zu oft falsch eingegeben. Starte neu.
core-transfer-something-went-wrong-between = Zwischen den Geräten ist etwas schiefgegangen. Versuche es erneut.
core-transfer-both-devices-same-side = Beide Geräte stehen auf derselben Seite der Übertragung. Eines muss angemeldet und das andere neu sein.
core-transfer-the-number-was-entered-wrong-too = Die Zahl wurde auf deinem anderen Gerät zu oft falsch eingegeben. Starte neu.
core-transfer-other-device-stopped-waiting = Dein anderes Gerät hat aufgehört zu warten. Starte neu.
core-transfer-cancelled-other-device = Die Übertragung wurde auf deinem anderen Gerät abgebrochen.
core-transfer-lost-connection-relays-check = Die Verbindung zu den Relays ging verloren. Prüfe deine Verbindung und ob die Uhr des Geräts stimmt.
core-transfer-nothing-happened-while-transfer = Eine Weile ist nichts passiert, daher wurde die Übertragung gestoppt. Starte neu, wenn du bereit bist.
core-transfer-code-expired-start-again = Der Code ist abgelaufen. Starte neu, um einen neuen zu bekommen.
core-transfer-reach-relays-check-connection = Die Relays waren nicht erreichbar. Prüfe deine Verbindung und versuche es erneut.

core-network-valid-server-address = Das ist keine gültige Serveradresse.
core-network-enter-b32-i2p-address = Gib eine .b32.i2p-Adresse ein.
core-network-enter-onion-address = Gib eine .onion-Adresse ein.
core-network-addresses-supported-yet = { $kind }-Adressen werden noch nicht unterstützt.
core-network-already-running = Ein Netzwerk läuft bereits.
core-network-add-up-8-outproxies = Du kannst bis zu 8 Outproxys hinzufügen.
core-network-enter-name-up-32 = Gib einen Namen mit bis zu 32 Zeichen ein.
core-network-enter-b32-i2p-i2p = Gib eine .b32.i2p- oder .i2p-Adresse ein.
core-network-outproxy-already-list = Dieser Outproxy ist bereits in der Liste.
core-network-keep-one-outproxy-turn = Lass einen Outproxy eingeschaltet oder aktiviere „Nur I2P“.
core-network-save-applies-until-vector = Das konnte nicht gespeichert werden. Es gilt, bis Vector neu startet.
core-network-i2p-address = I2P-Adresse
core-network-vector-still-connecting = Vector verbindet sich noch.
core-network-still-connecting = { $network } verbindet sich noch.
core-network-cant-reach-tor = Tor ist unter 127.0.0.1:{ $port } nicht erreichbar.
core-network-i2p-name-router-address = Dieser I2P-Name steht nicht im Adressbuch deines Routers. Nutze seine .b32.i2p-Adresse.
core-network-i2p-address-online-right = Diese I2P-Adresse ist gerade nicht online.
core-network-outproxy-reach-server = Der Outproxy { $name } konnte diesen Server nicht erreichen.
core-network-no-outproxy-here-allows = Kein Outproxy hier erlaubt Port { $port }.
core-network-timed-out = Zeitüberschreitung.
core-network-use-wss-ws-i2p = Nutze wss://, oder ws:// für eine .i2p- oder .onion-Adresse.
core-network-relay-url-must-include = Die Relay-URL muss einen Host enthalten
core-network-server-only-reachable-over = Dieser Server ist nur über { $network } erreichbar.
core-network-vector-reach-addresses-yet = Vector kann { $network }-Adressen noch nicht erreichen.
core-network-i2p-only-server-off = „Nur I2P“ ist aktiv, daher ist dieser Server aus.
core-network-i2p-reach-bare-ip = I2P kann eine reine IP-Adresse nicht erreichen.
core-network-local-addresses-reachable-over = Lokale Adressen sind über I2P nicht erreichbar.
core-network-blocked = Blockiert: { $detail }
core-network-inside = Innerhalb von { $network }
core-network-through = Über seine { $address }
core-network-through-tor = Über Tor
core-network-through-outproxy = Über den Outproxy { $name }
core-network-through-an-outproxy = Über einen Outproxy
core-network-build-include = Diese Version enthält { $network } nicht.
core-network-look-up-i2p-only = Im Modus „Nur I2P“ nicht nachschlagbar.
core-network-relay-list = Dieses Relay listet keine { $noun } auf.
core-network-relay-lists = Dieses Relay listet eine { $noun } auf.
core-network-checked-serves = Geprüft. Es bedient { $host }.
core-network-address-serve-vector-use = Diese Adresse bedient { $host } nicht. Vector verwendet sie nicht.
core-network-connect-check-address = Verbinde dich mit { $network }, um diese Adresse zu prüfen.
core-network-server-no-yet = Dieser Server hat noch keine { $address }.
core-network-cancelled = Abgebrochen.

core-wallpaper-image-too-large-mb = Das Bild ist zu groß ({ $size } MB). Hintergrundbilder dürfen höchstens { $max } MB groß sein.
core-wallpaper-wallpapers-must-image-files = Hintergrundbilder müssen Bilddateien sein.
core-wallpaper-svg-too-complex-use = Dieses SVG ist zu komplex für ein Hintergrundbild.
core-wallpaper-no-wallpaper-preview-publish = Keine Hintergrundbild-Vorschau zum Veröffentlichen. Wähle zuerst ein Bild.
core-wallpaper-upload-failed = Hintergrundbild-Upload fehlgeschlagen: { $error }
core-wallpaper-send-wallpaper-check-relays = Das Hintergrundbild konnte nicht gesendet werden. Prüfe, ob die Relays, die du und dein Kontakt gemeinsam habt, erreichbar sind, und versuche es erneut. ({ $error })
core-wallpaper-download-failed = Hintergrundbild-Download fehlgeschlagen: { $error }
core-wallpaper-remove-wallpaper-check-relays = Das Hintergrundbild konnte nicht entfernt werden. Prüfe, ob die Relays, die du und dein Kontakt gemeinsam habt, erreichbar sind, und versuche es erneut. ({ $error })

core-permission-read-clipboard = Zwischenablage lesen
core-permission-write-clipboard = Zwischenablage beschreiben
core-permission-autoplay-media = Medien automatisch abspielen
core-permission-screen-capture = Bildschirmaufnahme
core-permission-midi-devices = MIDI-Geräte
core-permission-keep-screen = Bildschirm anlassen
core-permission-speaker-selection = Lautsprecherauswahl
core-permission-light-sensor = Lichtsensor
core-permission-access-microphone-voice-chat = Auf dein Mikrofon für Sprachchat oder Aufnahmen zugreifen
core-permission-access-camera-video-calls = Auf deine Kamera für Videoanrufe oder Fotos zugreifen
core-permission-access-device-location = Auf den Standort deines Geräts zugreifen
core-permission-read-text-from-clipboard = Text aus deiner Zwischenablage lesen
core-permission-copy-text-clipboard = Text in deine Zwischenablage kopieren
core-permission-enter-fullscreen-mode = In den Vollbildmodus wechseln
core-permission-automatically-play-audio-video = Audio und Video automatisch abspielen
core-permission-capture-screen-window = Deinen Bildschirm oder dein Fenster aufnehmen
core-permission-connect-midi-instruments-controllers = Mit MIDI-Instrumenten und -Controllern verbinden
core-permission-play-video-floating-window = Video in einem schwebenden Fenster abspielen
core-permission-prevent-screen-from-sleeping = Verhindern, dass dein Bildschirm in den Ruhezustand geht
core-permission-choose-which-speaker-use = Wählen, welcher Lautsprecher für Audio genutzt wird
core-permission-detect-device-acceleration-movement = Beschleunigung und Bewegung des Geräts erfassen
core-permission-detect-device-rotation-orientation = Drehung und Ausrichtung des Geräts erfassen
core-permission-access-compass-magnetic-field = Auf Kompass- und Magnetfelddaten zugreifen
core-permission-detect-ambient-light-levels = Umgebungslichtstärke erfassen
core-permission-connect-bluetooth-devices = Mit Bluetooth-Geräten verbinden
core-permission-camera = Kamera
core-permission-location = Standort
core-permission-fullscreen = Vollbild
core-permission-accelerometer = Beschleunigungssensor
core-permission-gyroscope = Gyroskop
core-permission-magnetometer = Magnetometer
core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Ein Eintrag behält seine App-ID
core-miniapp-only-publisher-edit-listing = Nur der Herausgeber kann diesen Eintrag bearbeiten
core-miniapp-realtime-unavailable = Echtzeit nicht verfügbar: { $error }
core-miniapp-not-community-channel = Kein Community-Kanal
core-miniapp-invalid-mini-app = Ungültige Mini-App: { $error }
core-miniapp-invalid-manifest-too-large = Ungültiges Manifest: zu groß
core-miniapp-invalid-manifest = Ungültiges Manifest: { $error }
core-search-prepare-failed = Suchanfrage konnte nicht vorbereitet werden: { $error }
core-search-query-failed = Suchanfrage konnte nicht ausgeführt werden: { $error }
