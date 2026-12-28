### de: machine-drafted, awaiting review by native speakers.
core-upload-stalled-accepted-nothing-bytes = Upload hängt: { $server } hat { $seconds } s lang nichts angenommen ({ $sent } von { $total } Bytes gesendet)
core-upload-stalled-received-all-bytes = Upload hängt: { $server } hat alle { $total } Bytes erhalten, aber innerhalb von { $seconds } s nicht geantwortet
core-upload-request-failed = Upload-Anfrage fehlgeschlagen: { $error }
core-upload-no-upload-attempts-were = Es wurde kein Upload versucht
core-upload-accepted-upload-but-blob = { $server } hat den Upload angenommen, die Datei ist dort aber nicht abrufbar
core-upload-no-media-server-configured = Kein Medienserver eingerichtet.
core-upload-accept-files = { $host } nimmt keine Dateien vom Typ { $kind } an.
core-upload-refused-files-before = { $host } hat bereits Dateien ab { $size } abgelehnt.
core-upload-today-upload-allowance-used = Dein Upload-Kontingent für heute auf { $host } ist aufgebraucht ({ $used } von { $limit }). Um Mitternacht (UTC) geht es weiter.
core-upload-today-s-upload-allowance-on-is = Dein Upload-Kontingent für heute auf { $host } ist aufgebraucht. Um Mitternacht (UTC) geht es weiter.
core-upload-storage-full-delete-some = Dein Speicher auf { $host } ist voll ({ $used } von { $limit }). Lösche dort einige Dateien oder nutze einen anderen Server.
core-upload-storage-full = Dein Speicher auf { $host } ist voll.
core-upload-allows-files-up-account = { $host } erlaubt für dein Konto Dateien bis { $limit }.
core-upload-accept-file-large = { $host } nimmt keine so große Datei an.
core-upload-accept-kind-file = { $host } nimmt diese Art von Datei nicht an.
core-upload-only-takes-uploads-from = { $host } nimmt nur Uploads von bekannten Vector-Konten an. { $detail }
core-upload-rate-limiting-try-again = { $host } bremst dich gerade aus. Versuche es in { $seconds } s noch einmal.
core-upload-is-rate-limiting-you-try-again = { $host } bremst dich gerade aus. Versuche es gleich noch einmal.
core-upload-out-space = { $host } hat keinen Speicherplatz mehr.
core-upload-blocked-file = { $host } hat diese Datei blockiert.
core-upload-vector-checking-time-relays = Vector prüft die Uhrzeit bei deinen Relays; versuche es gleich noch einmal.
core-upload-turn-decentralised-clock-settings = Aktiviere in den Einstellungen „Dezentrale Uhr“ oder lass die Uhr dieses Geräts automatisch stellen.
core-upload-rejected-upload-signature-timestamp = { $host } hat den Zeitstempel der Upload-Signatur abgelehnt – vielleicht geht die Uhr dieses Geräts falsch.
core-upload-rejected-upload-authorization = { $host } hat die Upload-Autorisierung abgelehnt ({ $detail }).
core-upload-hit-internal-error = Bei { $host } ist ein interner Fehler aufgetreten.
core-upload-refused-vector-upload-signature = { $host } hat die Upload-Signatur von Vector abgelehnt ({ $detail }).
core-upload-having-trouble-http = { $host } hat Probleme (HTTP { $status }).
core-upload-request-failed-short = Upload-Anfrage fehlgeschlagen
core-upload-cancelled = Upload abgebrochen
core-upload-stalled = Upload hängt
core-upload-stopped-accepting-file-mid = { $host } hat die Annahme der Datei mittendrin abgebrochen.
core-upload-could-not-reached = { $host } ist nicht erreichbar.
core-upload-altered-file-instead-storing = { $host } hat die Datei verändert, statt sie zu speichern.
core-upload-no-media-server-is-configured-add = Kein Medienserver eingerichtet. Füge einen unter Einstellungen → Netzwerk hinzu.
core-upload-no-media-server-accepted = Kein Medienserver hat die Datei angenommen:
core-upload-i2p-only-media-servers = „Nur I2P“ ist aktiv, daher sind deine Medienserver aus.
core-upload-take-uploads-from-account = { $host } nimmt von diesem Konto keine Uploads an.
core-upload-allows-files-up = { $host } erlaubt Dateien bis { $bytes }.
core-upload-invalid-server-url = Ungültige Server-URL: { $error }
core-upload-clock-slow = Laut { $host } geht die Uhr dieses Geräts etwa { $span } nach. { $hint }
core-upload-clock-fast = Laut { $host } geht die Uhr dieses Geräts etwa { $span } vor. { $hint }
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

core-reaction-message-reached-reaction-limit = Mehr Reaktionen gehen bei dieser Nachricht nicht
core-reaction-used-all-new-reactions = Mehr neue Reaktionen kannst du bei dieser Nachricht nicht hinzufügen

core-call-calls-not-available = Anrufe sind nicht verfügbar
core-call-voice-available-platform-yet = Sprachanrufe gibt es auf dieser Plattform noch nicht
core-call-not-available-platform = Auf dieser Plattform nicht verfügbar
core-call-not-valid-npub = Kein gültiger npub
core-call-leave-voice-channel-first = Verlasse zuerst den Sprachkanal
core-call-already-call = Du bist bereits in einem Anruf
core-call-no-incoming-call-accept = Kein eingehender Anruf zum Annehmen
core-call-no-call = Kein Anruf
core-call-they-cannot-receive-video = Die Person kann kein Video empfangen
core-call-their-vector-cannot-play = Das Vector der anderen Person kann dein Video nicht abspielen. Mit einer neueren Version klappt es.
core-call-screen-recording-off-vector = Die Bildschirmaufnahme ist für Vector in den Systemeinstellungen nicht erlaubt

core-voice-not-call = Nicht in diesem Anruf
core-voice-unavailable = Ton nicht verfügbar: { $error }
core-voice-end-call-first = Beende zuerst deinen Anruf
core-voice-channel = Das ist kein Sprachkanal
core-voice-channel-key-hasn-arrived = Der Schlüssel dieses Kanals ist noch nicht angekommen
core-voice-connect-channel = Du kannst diesem Sprachkanal nicht beitreten
core-voice-share-video-channel = Du kannst in diesem Kanal kein Video teilen
core-voice-not-in-that-call = Nicht in diesem Anruf
core-voice-moderator-muted-call = Die Moderation hat dich in diesem Anruf stummgeschaltet
core-voice-moderator-deafened-call = Die Moderation hat dir in diesem Anruf den Ton ausgeschaltet
core-voice-video-ready-call-yet = Das Video ist in diesem Anruf noch nicht bereit
core-voice-they-share-video-here = Die Person kann hier kein Video teilen
core-voice-no-such-channel = Diesen Kanal gibt es nicht

core-preset-one-message = { $count ->
    [one] { $count } Treffer
   *[other] { $count } Treffer
} in einer Nachricht
core-preset-window = { $count ->
    [one] { $count } Treffer
   *[other] { $count } Treffer
} im Zeitfenster
core-preset-trips = Schlägt an bei { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } Wort
   *[other] { $count } Wörter
} auf der Liste, als ganze Wörter abgeglichen, außer du setzt sie in *.
core-preset-link-domains = Link-Domains
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } Domain
   *[other] { $count } Domains
} gesperrt, samt Subdomains.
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
core-preset-mass-tagging = Massenerwähnungen
core-preset-how-many-distinct-people = Wie viele VERSCHIEDENE Personen eine Nachricht erwähnt. Wird dieselbe Person mehrfach erwähnt, zählt sie nur einmal.
core-preset-many-accounts-one-line = Viele Konten, ein Text
core-preset-more-separate-accounts-posting = Mindestens { $count } verschiedene Konten schreiben gleichzeitig denselben Text. Typisch für einen Raid.
core-preset-join-flood = Beitrittswelle
core-preset-more-joins-within-minutes = Mindestens { $count } Beitritte innerhalb von { $minutes ->
    [one] { $minutes } Minute
   *[other] { $minutes } Minuten
}.
core-preset-new-account = Neues Konto
core-preset-joined-less-than-hours = Vor weniger als { $hours ->
    [one] { $hours } Stunde
   *[other] { $hours } Stunden
} beigetreten.
core-preset-barely-posted = Kaum aktiv
core-preset-posted-most = Hat höchstens { $count ->
    [one] { $count } Nachricht
   *[other] { $count } Nachrichten
} geschrieben.
core-preset-someone-posts-word-from = Jemand schreibt ein Wort von deiner Liste.
core-preset-words-catch = Wörter, auf die geachtet wird
core-preset-one-per-line-use = Eins pro Zeile. Mit *Wort* wird es auch innerhalb längerer Wörter gefunden.
core-preset-someone-posts-link-domain = Jemand postet einen Link zu einer Domain auf deiner Liste.
core-preset-domains-block = Zu sperrende Domains
core-preset-one-per-line-matches = Eine pro Zeile. Gilt für die Domain und ihre Subdomains.
core-preset-one-account-posting-same-thing-over-over = Ein Konto, das innerhalb einer halben Stunde immer wieder dasselbe schreibt. Groß- und Kleinschreibung, Satzzeichen und Ziffern werden ignoriert, Änderungen daran helfen also nicht.
core-preset-one-message-naming-crowd = Eine Nachricht, die einen ganzen Haufen Leute erwähnt. Gezählt werden verschiedene Personen: Zwanzig Pings an dieselbe Person zählen als eine – nervig, aber kein Raid.
core-preset-one-account-posting-faster = Ein Konto, das schneller schreibt, als ein Mensch normalerweise tippt, egal was. So fliegt auch Spam auf, der seinen Text gerade so weit abwandelt, dass er jedes Mal anders aussieht.
core-preset-over-how-many-seconds = Über wie viele Sekunden
core-preset-span-counts-within-10 = Der Zeitraum, in dem gezählt wird. 10 erkennt kurze Schübe, 60 eine anhaltende Flut.
core-preset-separate-accounts-posting-same = Verschiedene Konten, die gleichzeitig denselben Text schreiben. Typisch für einen Raid.
core-preset-vector-defaults = Standardregeln von Vector
core-preset-raid-detection-running-here = Raid-Erkennung, die hier schon läuft. Öffne sie, um alle Regeln zu lesen, oder speichere deine eigene Version.
core-preset-swarm-fresh-accounts-posting = Ein Schwarm neuer Konten, die alle dasselbe schreiben
core-preset-built-anti-raid-policy = Eine eingebaute Anti-Raid-Richtlinie: Sie erkennt Raids früh und zeigt dir eine Liste der Verdächtigen, damit du schnell reagieren kannst.
core-preset-what-these-rules-do = Was diese Regeln bewirken
core-preset-every-rule-runs-here = Alle Regeln, die hier laufen, der Reihe nach.
core-preset-how-much-takes-trip = Was passieren muss, damit eine Regel anschlägt, und wie sicher das Ergebnis ist.
core-preset-scam-links = Betrugslinks
core-preset-blocks-link-shorteners-redirectors = Blockiert Kurzlinks und Weiterleitungen, hinter denen sich Betrug versteckt.
core-preset-claim-airdrop-bit-ly = Hol dir deinen Airdrop auf bit.ly/…
core-preset-only-catches-shorteners-bundled = Erkennt nur die Kurzlink-Dienste auf der mitgelieferten Liste und die Domains, die du selbst hinzufügst.
core-preset-also-block-these-domains = Diese Domains zusätzlich sperren
core-preset-one-per-line-bundled = Eine pro Zeile. Die mitgelieferte Liste der Kurzlink-Dienste gilt immer.
core-preset-never-flag-these-domains = Diese Domains nie markieren
core-preset-own-links-docs-anything = Deine eigenen Links, Dokumentationen, alles, dem du vertraust.
core-preset-no-spam = Kein Spam
core-preset-same-message-over-over = Immer wieder dieselbe Nachricht, von einem oder vielen Konten.
core-preset-same-pitch-twelve-times = Zwölfmal dieselbe Werbung
core-preset-counts-shapes-not-words = Achtet auf Muster, nicht auf Wörter: Andere Groß- und Kleinschreibung, Satzzeichen oder Ziffern helfen beim Spammen nicht weiter.
core-preset-word-filter = Wortfilter
core-preset-any-list-words-choose = Eine Wortliste nach deiner Wahl, mit Ausnahmen für einzelne Kanäle.
core-preset-spoilers-slurs-scam-phrase = Spoiler, Beleidigungen oder eine typische Betrugsmasche
core-preset-whole-words-default-filtering = Standardmäßig nur ganze Wörter: Ein Filter für „art“ lässt „Start“ in Ruhe.
core-preset-allowed-these-channels = In diesen Kanälen erlaubt
core-preset-filter-ignores-these-channels = In diesen Kanälen greift der Filter überhaupt nicht.
core-preset-mass-tagging-name = Massenerwähnungen
core-preset-one-message-names-crowd = Eine Nachricht, die gleich einen ganzen Haufen Leute erwähnt.
core-preset-post-tagging-twelve-people = Ein Beitrag, der zwölf Personen auf einmal erwähnt
core-preset-counts-distinct-people-per = Zählt verschiedene Personen pro Nachricht: Eine Person zwanzigmal zu pingen zählt als eine, denn es ist ja auch nur eine.
core-preset-announcement-channels-where-tagging = Ankündigungskanäle, in denen es gerade darum geht, alle zu erwähnen.
core-preset-rate-limit = Ratenbegrenzung
core-preset-too-many-messages-too = Zu viele Nachrichten in zu kurzer Zeit von einem Konto, egal mit welchem Inhalt.
core-preset-twelve-messages-ten-seconds = Zwölf Nachrichten in zehn Sekunden
core-preset-counts-messages-not-content = Zählt Nachrichten, nicht den Inhalt: Wer schnell tippt, kann in einem lebhaften Kanal schon mal auffallen. Schau dir vor dem Einschalten die Vorschau an.
core-preset-start-from-scratch = Bei null anfangen
core-preset-empty-policy-name-add = Eine leere Richtlinie. Gib ihr einen Namen, füge Regeln hinzu und schau dir die Vorschau an, bevor irgendetwas läuft.
core-preset-whatever-community-actually-needs = Was diese Community wirklich braucht
core-preset-policy-no-rules-catches = Eine Richtlinie ohne Regeln erkennt nichts, und das sagt dir auch die Vorschau.
core-preset-policy-name = Name der Richtlinie
core-preset-what-will-see-list = So steht sie in der Liste.
core-preset-add-many-like-any = Füge so viele hinzu, wie du magst. Jede einzelne reicht aus, um jemanden zu markieren.
core-preset-these-channels-ignored-entirely = Diese Kanäle bleiben komplett außen vor.
core-preset-new-policy = Neue Richtlinie
core-preset-words = Wörter
core-preset-patterns = Muster
core-preset-rules = Regeln
core-preset-expressions = { $count ->
    [one] { $count } Ausdruck, mit dem
   *[other] { $count } Ausdrücke, mit denen
} jede Nachricht verglichen wird.
core-preset-hits = { $count ->
    [one] { $count } Treffer
   *[other] { $count } Treffer
}
core-preset-then = { $first }, dann { $next }

core-policy-posted-same-message-other = Hat dieselbe Nachricht geschrieben wie { $count ->
    [one] { $count } anderes Mitglied
   *[other] { $count } andere Mitglieder
} – „{ $quoted }“
core-policy-joined-burst = Kam mit einer Welle von { $count } Beitritten
core-policy-barely-posted = Hat kaum geschrieben
core-policy-repeated-one-message-times = Hat eine Nachricht { $count ->
    [one] einmal
   *[other] { $count }-mal
} wiederholt
core-policy-posted-flagged-link = Hat { $count ->
    [one] { $count } verdächtigen Link
   *[other] { $count } verdächtige Links
} gepostet
core-policy-posted-flagged-link-s = Hat { $count ->
    [one] { $count } verdächtigen Link
   *[other] { $count } verdächtige Links
} gepostet: { $domains }
core-policy-used-time = Hat { $name } verwendet { $count ->
    [one] (einmal)
   *[other] ({ $count }-mal)
}
core-policy-matched-rule = Regel { $rule } hat angeschlagen
core-policy-long-standing-member = Schon lange dabei
core-policy-sent-messages = Hat { $count ->
    [one] { $count } Nachricht
   *[other] { $count } Nachrichten
} in { $seconds } s gesendet

core-raid-community-owner = Owner der Community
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
core-raid-long-standing-active-member = Schon lange dabei und aktiv
core-raid-varied-conversation-history = Schreibt über Verschiedenes

core-community-svg-supported-community-icons = SVG wird für Community-Symbole oder -Banner nicht unterstützt
core-community-relay-stopped-answering = Das Relay antwortet nicht mehr
core-community-still-connecting-wait-moment = { $network } verbindet sich noch. Warte einen Moment und versuche es erneut.
core-community-none-community-relays-reachable = Keines der Relays dieser Community ist über { $network } erreichbar.
core-community-no-relay-accepted-event = Kein Relay hat das Event angenommen
core-community-no-relay-accepted-the-event-within = Kein Relay hat das Event innerhalb von { $seconds } s angenommen
core-community-only-community-staff-hold = Nur das Team dieser Community hat den Schreibschlüssel; bitte einen Admin, dir die Teamrolle noch einmal zu geben
core-community-already-invite-link-labeled = Du hast bereits einen Einladungslink mit der Bezeichnung „{ $label }“. Wähle eine andere Bezeichnung.
core-community-needs-permission = Dafür brauchst du die Berechtigung „{ $permission }“: { $action }
core-community-category-needs-name = Eine Kategorie braucht einen Namen
core-community-holds-most-categories = Eine Community kann höchstens { $max } Kategorien haben
core-community-no-room-another-category = Kein Platz für eine weitere Kategorie
core-community-no-room-between-those = Kein Platz zwischen diesen Kategorien
core-community-no-room-between-those-channels = Kein Platz zwischen diesen Kanälen
core-community-category-sets-own-permissions = Diese Kategorie hat eigene Berechtigungen. Um darin einen Kanal anzulegen, brauchst du dort „Rollen verwalten“
core-community-duplicate-private-channel-read = Einen privaten Kanal, den du nicht lesen kannst, kannst du nicht duplizieren
core-community-channel-permissions-set-above = Dieser Kanal hat Berechtigungen, die über deinen Rollen stehen. Duplizieren kann ihn deshalb nur jemand mit höherem Rang
core-community-channel-made-but-not = Der Kanal wurde erstellt, aber nicht alles wurde mitkopiert: { $error }
core-community-no-room-order-these = So lässt sich das nicht anordnen, es ist kein Platz mehr
core-community-making-channel-private-needs = Damit ein Kanal privat werden kann, muss die Community die neuen Rollen verwenden
core-community-only-edit-private-channel = Du kannst nur private Kanäle bearbeiten, die du auch lesen kannst
core-community-turn-view-channel-back = Aktiviere „Kanal ansehen“ wieder für alle, bevor du diesen Kanal öffentlich machst
core-community-channel-public-every-member = Der Kanal ist öffentlich: Jedes Mitglied liest ihn bereits
core-community-channel-is-public-every-member-already = Der Kanal ist öffentlich – jedes Mitglied liest ihn bereits
core-community-not-authorized-manage-channel = Du darfst den Zugriff auf diesen Kanal nicht verwalten
core-community-channel-no-permission-less = Für diesen Kanal gibt es keine reine Zugriffsrolle, die sich vergeben ließe
core-community-channel-public-there-no = Der Kanal ist öffentlich – hier lässt sich niemandem der Zugriff entziehen
core-community-owner-supreme-cannot-removed = Der Owner steht über allen und kann nicht entfernt werden
core-community-channel-access-role-not = Die Zugriffsrolle dieses Kanals ist hier noch nicht angekommen – versuche es noch einmal, sobald die Relays sie liefern
core-community-we-hold-no-key = Für diesen Kanal ist hier kein Schlüssel vorhanden, deshalb lässt er sich nicht erneuern
core-community-roster-read-whole-no = Die Mitgliederliste konnte nicht vollständig gelesen werden, deshalb wurde noch kein Kanalschlüssel erneuert
core-community-the-roster-couldn-t-be-read = Die Mitgliederliste konnte nicht vollständig gelesen werden, deshalb wurde noch kein Kanalschlüssel erneuert; beim nächsten Durchlauf wird es erneut versucht
core-community-too-many-invite-links = Zu viele Einladungslinks zum Synchronisieren: Widerrufe zuerst ein paar oder lass sie ablaufen
core-community-private-channel-key-not = Der Schlüssel dieses privaten Kanals ist noch nicht angekommen
core-community-copy-invite-list-read = Eine Kopie deiner Einladungsliste konnte nicht gelesen werden und wird deshalb nicht überschrieben: { $error }
core-community-channel-pins-sealed-under = Die angehefteten Nachrichten dieses Kanals sind mit einem Schlüssel verschlüsselt, den du nicht hast. Würdest du etwas anheften, gingen sie verloren
core-community-channel-already-holds-pins = In diesem Kanal sind schon { $max } Nachrichten angeheftet; löse zuerst eine los
core-dm-already-holds-pins = In diesem Chat sind schon { $max } Nachrichten angeheftet. Löse zuerst eine los.
core-community-message-not-found-device = Nachricht im Verlauf dieses Geräts nicht gefunden
core-community-message-wrap-no-longer = Die Relays dieser Community liefern das Original dieser Nachricht nicht mehr aus
core-community-message-from-key-epoch = Diese Nachricht wurde mit einem Schlüssel gesendet, den dieses Gerät nicht mehr hat
core-community-message-seal-form-cannot = So wie diese Nachricht verschlüsselt ist, lässt sie sich nicht anheften
core-community-message-proof-did-not = Die Echtheit dieser Nachricht ließ sich nicht bestätigen
core-community-message-from-root-epoch = Diese Nachricht wurde mit einem Community-Schlüssel gesendet, den dieses Gerät nicht mehr hat
core-community-no-invite-list-found = Es gibt keine Einladungsliste, aus der sich etwas widerrufen ließe
core-community-control-plane-read-whole = Die Steuerdaten konnten nicht vollständig gelesen werden
core-community-invite-expired = Diese Einladung ist abgelaufen
core-community-invite-link-been-revoked = Dieser Einladungslink wurde widerrufen
core-community-invite-bundle-not-found = Die Einladungsdaten wurden auf den Relays nicht gefunden
core-community-timed-out-here-until = Du bist hier bis { $time } im Timeout
core-community-not-authorized-kick-member = Du darfst dieses Mitglied nicht kicken
core-community-only-time-out-members = Ein Timeout kannst du nur Mitgliedern mit niedrigerem Rang geben, und nur mit der Berechtigung „Timeouts vergeben“
core-community-nickname-hold-line-breaks = Ein Spitzname darf keine Zeilenumbrüche oder Steuerzeichen enthalten
core-community-nickname-most-characters = Ein Spitzname darf höchstens { $max } Zeichen lang sein
core-community-change-nickname-here = Du kannst deinen Spitznamen hier nicht ändern
core-community-only-change-nicknames-members = Du kannst nur Spitznamen von Mitgliedern mit niedrigerem Rang ändern, und nur mit der Berechtigung „Spitznamen verwalten“
core-community-do-not-outrank-member = Dein Rang ist nicht höher als der dieses Mitglieds
core-community-rescuing-stranded-members-requires = Abgehängte Mitglieder kann nur zurückholen, wer Schlüssel erneuern darf (Owner oder mit „Mitglieder bannen“)
core-community-rescue-requires-split-community = Zurückholen geht nur, wenn sich die Community aufgespalten hat (kein Steuerschlüssel vorhanden)
core-community-dissolved-accepts-no-new = Diese Community ist aufgelöst – hier lässt sich nichts mehr moderieren
core-community-hide-message-channel = Du kannst diese Nachricht hier nicht ausblenden
core-community-hide-system-channel = Du kannst in diesem Kanal keine Systemnachrichten ausblenden
core-community-only-owner-dissolve-community = Nur der Owner kann eine Community auflösen
core-community-been-dissolved-cannot-founded = Diese Community wurde aufgelöst und kann nicht neu gegründet werden
core-community-founding-requires-ban-permission = Für die Neugründung brauchst du die Berechtigung „Mitglieder bannen“ und einen höheren Rang als alle, die entfernt werden
core-community-control-plane-too-deep = Die Steuerdaten der Community sind gerade zu umfangreich, um sie vollständig zu lesen. Die Neugründung wurde gestoppt, damit niemand zurückbleibt.
core-community-do-member = Das kannst du mit diesem Mitglied nicht tun
core-community-move-them-voice-channel = In einen Sprachkanal verschieben
core-community-banned-from-community = Du wurdest aus dieser Community gebannt
core-community-fragment-would-not-open = Ein Teil ließ sich nicht öffnen, und es könnte der neueste sein – deshalb wird nichts überschrieben
core-community-no-relay-we-write = Keines der Relays, auf die geschrieben wird, hat auf die Leseanfrage geantwortet
core-community-hold-fragments-refusing-rewrite = Nur { $count } von { $total } Teilen vorhanden – was nicht vollständig gelesen wurde, wird nicht überschrieben
core-community-tombstone-published-but-relays = Die Auflösung wurde gesendet, ist aber nicht auf den Relays angekommen
core-community-admin-rights-synced-device = Deine Admin-Rechte sind auf diesem Gerät noch nicht angekommen – öffne die Community neu und versuche es noch einmal
core-community-founded-mid-action-epoch = Die Community wurde mittendrin neu gegründet (Epoche { $old } → { $new }); versuche es noch einmal
core-community-hold-community-staff-write = Dir fehlt noch der Team-Schreibschlüssel dieser Community, deshalb kannst du noch niemanden ins Team holen
core-community-held-staff-write-key = Der gespeicherte Team-Schreibschlüssel dieser Community ist beschädigt; synchronisiere neu, bevor du jemanden ins Team holst
core-community-only-community-owner-grant = Nur der Owner der Community kann @admin vergeben
core-community-only-community-owner-revoke = Nur der Owner der Community kann @admin entziehen
core-community-managing-roles-needs-manage = Um Rollen zu verwalten, brauchst du die Berechtigung „Rollen verwalten“
core-community-role-current-state-could = Der aktuelle Stand dieser Rolle konnte nicht abgerufen werden; versuche es noch einmal, sobald die Relays die Steuerdaten liefern
core-community-holds-most-roles = Eine Community kann höchstens { $max } Rollen haben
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
core-community-no-such-channel-category = Diesen Kanal oder diese Kategorie gibt es nicht
core-community-owner-holds-every-permission = Der Owner hat überall alle Berechtigungen
core-community-only-set-permissions-hold = Du kannst nur Berechtigungen festlegen, die du selbst hast, und nur für Rollen und Mitglieder mit niedrigerem Rang
core-community-syncing-swaps-permissions-set = Beim Synchronisieren würden sich Berechtigungen ändern, die du nicht festlegen kannst; frag jemanden, der das darf
core-community-change-who-see-private = Du kannst nicht ändern, wer diesen privaten Kanal sieht, weil du selbst keinen Zugriff darauf hast.
core-community-device-hold-channel-key = Dieses Gerät hat den Schlüssel dieses Kanals nicht
core-community-active-signer-account = Der aktive Signer gehört nicht zu diesem Konto
core-community-roster-read-whole-no-key-delivered = Die Mitgliederliste konnte nicht vollständig gelesen werden; es wurde kein Schlüssel verteilt
core-community-only-owner-moves-community = Nur der Owner kann eine Community auf die neuen Rollen umstellen
core-community-already-uses-new-roles = Diese Community verwendet bereits die neuen Rollen
core-community-moves-new-roles-most = Auf die neuen Rollen lässt sich nur eine Community mit höchstens { $max } Kanälen umstellen
core-community-too-many-roles-carry = Zu viele Rollen zum Übernehmen
core-community-the-control-plane-couldn-t-be = Die Steuerdaten konnten nicht vollständig gelesen werden; es wurde nichts geändert
core-community-member-holds-permissions-their = Dieses Mitglied hat Berechtigungen, die du nicht hast. Seine Entscheidungen lassen sich deshalb nicht übernehmen; frag jemanden, der diese Berechtigungen hat
core-community-member-decided-more-than = Die Entscheidungen dieses Mitglieds passen nicht alle in einen Eintrag; es wurde nichts geändert
core-community-member-earlier-record-being = Der frühere Eintrag dieses Mitglieds ist gerade nicht abrufbar; es wurde nichts geändert, versuche es gleich noch einmal
core-community-only-owner-sets-owner = Die Rollen des Owners legt nur der Owner selbst fest
core-community-owner-holds-roles-only = Rollen für den Owner gibt es nur mit den neuen Rollen
core-community-only-change-roles-members = Du kannst nur die Rollen von Mitgliedern mit niedrigerem Rang ändern
core-community-grant-beneath-own-role = Du kannst „{ $role }“ nicht vergeben, weil diese Rolle nicht unter deiner eigenen steht
core-community-remove-beneath-own-role = Du kannst „{ $role }“ nicht entfernen, weil diese Rolle nicht unter deiner eigenen steht
core-community-member-holds-most-roles = Ein Mitglied kann höchstens { $max } Rollen haben
core-community-give-opens-access-someone = Das kannst du nicht vergeben: { $what }. Damit gäbe es Zugriff auf { $channels }, und den hast du selbst nicht. Das muss jemand mit Zugriff übernehmen, oder du holst ihn dir zuerst.
core-community-member-current-grant-could = Die aktuellen Rollen dieses Mitglieds konnten nicht abgerufen werden; versuche es noch einmal, sobald die Relays die Steuerdaten liefern
core-community-editing-banlist-needs-ban = Um die Bannliste zu bearbeiten, brauchst du die Berechtigung „Mitglieder bannen“
core-community-you-do-not-outrank-a-member = Du stehst im Rang nicht über allen, die dieser Bann betrifft
core-community-private-channel-details-sealed = Die Angaben zu diesem privaten Kanal sind mit einem Schlüssel verschlüsselt, der auf diesem Gerät fehlt
core-community-history-read-full-try = Der Verlauf dieser Community konnte nicht vollständig gelesen werden; versuche es gleich noch einmal

core-move-relay-address = { $address } ist keine Relay-Adresse
core-move-community-needs-least-one = Eine Community braucht mindestens ein Relay
core-move-community-lists-most-relays = Eine Community kann höchstens { $max } Relays haben
core-move-answer = { $relay } hat nicht geantwortet
core-move-account-changed-during-move = Das Konto wurde während des Umzugs gewechselt
core-move-accept-which-concord-community = { $relay } nimmt { $what } nicht an. Eine Concord-Community braucht das aber, deshalb wurde nichts geändert. Antwort: { $error }
core-move-rate-limiting-check-relay = Außerdem hat es die Prüfung ausgebremst. Ein Relay, das unter Last wieder verwirft, was es angenommen hat, würde bei viel Betrieb Beiträge dieser Community verlieren.
core-move-said-saved-test-but = { $relay } will einen Test gespeichert haben ({ $what }), liefert ihn aber nicht zurück, deshalb wurde nichts geändert.{ $load }
core-move-only-reached-over-device = { $relay } ist nur über { $kind } erreichbar, und das nutzt dieses Gerät gerade nicht. Deshalb konnte es nicht geprüft werden und es wurde nichts geändert.
core-move-checking = { $relay } wird geprüft
core-move-checking-relays = { $count ->
    [one] { $count } Relay wird geprüft
   *[other] { $count } Relays werden geprüft
}
core-move-copying-message-history-far = Nachrichtenverlauf wird kopiert (bisher { $count })
core-move-refused-some-message-history = { $relay } hat einen Teil des Nachrichtenverlaufs abgelehnt ({ $error })
core-move-catching-up-anything-posted = Was in der Zwischenzeit gepostet wurde, wird nachgeholt
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } Kanalverlauf konnte
   *[other] { $count } Kanalverläufe konnten
} von den alten Relays nicht vollständig gelesen werden, deshalb fehlen auf den neuen vielleicht ältere Beiträge
core-move-reading-community-from-relays = Die Community wird von ihren Relays geladen
core-move-none-relays-could-read = Keines ihrer Relays konnte gelesen werden
core-move-read-end = { $relay } konnte nicht bis zum Ende gelesen werden
core-move-read-whole = Das konnte nicht vollständig gelesen werden
core-move-community-rules-read-full = Die Regeln dieser Community konnten nicht vollständig gelesen werden ({ $error }), daher wurde nichts geändert.
core-move-parts-community-history-read = { $count ->
    [one] { $count } Teil des Community-Verlaufs konnte
   *[other] { $count } Teile des Community-Verlaufs konnten
} von den alten Relays nicht vollständig gelesen werden
core-move-copying-community-structure = Die Struktur der Community wird kopiert
core-move-accept-all-community-events = { $relay } hat nicht alle Events der Community angenommen, deshalb wurde nichts geändert. Antwort: { $error }
core-move-confirming-holds = Es wird geprüft, ob alles auf { $relay } angekommen ist
core-move-accepted-community-events-but = { $relay } hat die Events der Community angenommen, liefert sie aber nicht alle zurück, deshalb wurde nichts geändert.
core-move-announcing-move = Der Umzug wird angekündigt
core-move-community-no-longer-held = Diese Community ist auf diesem Gerät nicht mehr vorhanden
core-move-community-relays-changed-while = Die Relays der Community haben sich während des Umzugs geändert, daher wurde nichts angekündigt; versuche es erneut
core-move-none-current-relays-took = Keines der aktuellen Relays hat die Ankündigung angenommen. Die Mitglieder hätten also nichts vom Umzug erfahren, deshalb wurde nichts geändert ({ $error })
core-move-take-announcement = { $relay } hat die Ankündigung nicht angenommen ({ $error })
core-move-updating-community-list = Deine Community-Liste wird aktualisiert

core-channel-join-calls-channel = Du kannst in diesem Kanal nicht an Anrufen teilnehmen
core-channel-only-channel-writers-post = Hier kann nur schreiben, wer in diesem Kanal Schreibrechte hat

core-crypto-account-changed-before-write = Das Konto wurde vor dem Speichern gewechselt; sein Schlüssel ist nicht mehr entsperrt
core-crypto-decryption-failed-wrong-key = Entschlüsselung fehlgeschlagen (falscher Schlüssel oder beschädigte Daten)
core-crypto-account-key-derivation-from = Dieses Konto wurde mit einer neueren Vector-Version verschlüsselt; aktualisiere Vector, um es zu entsperren
core-crypto-account-key-derivation-record = Die Angaben zur Schlüsselableitung dieses Kontos sind beschädigt
core-crypto-account-encryption-changed-while = Die Verschlüsselung dieses Kontos hat sich beim Entsperren geändert; gib deine PIN erneut ein
core-crypto-incorrect-password = Falsches Passwort
core-crypto-encryption-failed = Verschlüsselung fehlgeschlagen: { $error }
core-crypto-file-too-large-encrypt = Datei zu groß, um sie als einen Anhang zu verschlüsseln (über 64 GiB)
core-crypto-refusing-download-name-outside = Dieser Dateiname zeigt auf einen Ort außerhalb des Download-Ordners und wurde deshalb abgelehnt
core-crypto-file-changed-while-being = Die Datei hat sich beim Senden geändert. Hänge sie erneut an, um sie zu senden.

core-delete-account-changed-before-deletion = Das Konto wurde gewechselt, bevor das Löschen signiert war

core-emoji-pack-not-found-any = Paket auf keinem Relay gefunden
core-emoji-equip-most-packs-remove = Du kannst höchstens { $max } Pakete verwenden. Entferne eins, um ein anderes hinzuzufügen.
core-emoji-pack-hold-most-emojis = Ein Paket kann höchstens { $max } Emojis enthalten.
core-emoji-cannot-delete-pack-own = Du kannst nur deine eigenen Pakete löschen
core-emoji-account-swapped-during-reorder = Das Konto wurde beim Umsortieren gewechselt – abgebrochen

core-send-too-large-send-once = Zu groß zum Senden: { $size } nach dem Verschlüsseln, Relays nehmen höchstens 64 KB an
core-send-read-file = Die Datei konnte nicht gelesen werden: { $error }
core-send-upload-failed = Upload fehlgeschlagen:
core-send-upload-failed-error = Upload fehlgeschlagen: { $error }
core-send-no-relay-accepted-message = Kein Relay hat die Nachricht angenommen.
core-send-failed-send-dm-after = Die Direktnachricht konnte auch nach { $max } Versuchen nicht gesendet werden (kein Relay hat sie angenommen)
core-send-invalid-npub = Ungültiger npub: { $error }

core-i2p-service-port-i2p-sam = Der Dienst auf Port { $port } ist keine I2P-SAM-Bridge.
core-i2p-sam-port = SAM { $version } auf Port { $port }
core-i2p-not-answering = Antwortet nicht
core-i2p-building = Wird aufgebaut… { $seconds } s
core-i2p-off-i2p-only = Aus (Nur I2P)
core-i2p-no-outproxy-answering = Kein Outproxy antwortet
core-i2p-through = Über { $name }
core-i2p-not-used-yet = Noch nicht verwendet
core-i2p-reach-i2p-router-127 = Dein I2P-Router ist unter 127.0.0.1:{ $port } nicht erreichbar.
core-i2p-router-open-session = Dein Router konnte keine Sitzung öffnen: { $error }
core-i2p-lost-i2p-session-reconnecting = Die I2P-Sitzung ist abgebrochen. Verbindung wird neu aufgebaut.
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
core-i2p-router-sam-too-old = Die SAM-Version deines Routers ist zu alt. Vector braucht 3.2 oder neuer.
core-i2p-router-speaks-sam-vector = Dein Router nutzt SAM { $version }. Vector braucht 3.2 oder neuer.
core-i2p-looking = Suche läuft…
core-i2p-tunnels = Tunnel
core-i2p-ready = Bereit
core-i2p-waiting = Warten…

core-image-svg-images-supported-use = SVG-Bilder werden nicht unterstützt; nutze PNG, JPEG, GIF oder WebP
core-image-not-image-vector-read = Kein Bild, das Vector lesen kann (PNG, JPEG, GIF oder WebP)
core-image-read-strip-metadata = Aus dieser Datei ({ $format }) ließen sich die Metadaten nicht entfernen, weil sie nicht lesbar ist
core-image-x-too-many-pixels = Dieses Bild hat { $width }x{ $height } Pixel, das ist zu viel zum Umwandeln
core-image-brought-under-kb = Dieses Bild lässt sich nicht auf unter { $size } KB verkleinern
core-image-gif-declares-x-canvas = Dieses GIF ist laut Datei { $width }x{ $height } groß; erlaubt sind höchstens 4096x4096

core-inbox-i2p-only-their-inbox = „Nur I2P“ ist aktiv, deshalb sind die Posteingangs-Relays dieser Person aus.
core-inbox-their-inbox-relays-only = Die Posteingangs-Relays dieser Person sind nur über { $network } erreichbar.
core-inbox-none-their-inbox-relays = Keines der Posteingangs-Relays dieser Person ist in diesem Netzwerk erreichbar.
core-inbox-i2p-only-vector-find = „Nur I2P“ ist aktiv, deshalb kann Vector die Posteingangs-Relays dieser Person nicht finden.
core-inbox-vector-find-their-inbox = Vector kann die Posteingangs-Relays dieser Person in diesem Netzwerk nicht finden.

core-app-dms-no-per-message = Bei Direktnachrichten lässt sich kein Ablauf für einzelne Nachrichten festlegen
core-app-only-own-author-withdraw = Du kannst nur deine eigenen Reaktionen zurücknehmen
core-app-empty-image-file = Leere Bilddatei
core-app-no-blossom-servers-configured = Keine Blossom-Server eingerichtet
core-app-not-vector-invite-link = Kein Vector-Einladungslink
core-app-community-been-dissolved-invite = Diese Community wurde aufgelöst – die Einladung wurde entfernt
core-app-npub-hex-pubkey = { $bot } ist kein npub oder Hex-Pubkey
core-app-empty-file = Leere Datei
core-app-community-been-dissolved = Diese Community wurde aufgelöst
core-app-reacted-message-not-found = Die Nachricht zu dieser Reaktion wurde nicht gefunden
core-app-message-not-found-already = Nachricht nicht gefunden (bereits gelöscht?)
core-app-no-such-channel-community = Diesen Kanal gibt es in dieser Community nicht
core-app-private-channel-no-key = Dieser private Kanal hat noch keinen Schlüssel (der neue ist unterwegs)
core-app-moderation-tools-require-concord = Moderieren geht nur in einer Concord-v2-Community
core-app-policies-require-concord-v2 = Richtlinien gibt es nur in Concord-v2-Communitys
core-app-policy-exceeds-maximum-document = Die Richtlinie ist zu groß zum Speichern
core-app-none-relays-answered = Keines deiner Relays hat geantwortet
core-app-founding-requires-concord-v2 = Neu gründen lässt sich nur eine Concord-v2-Community
core-app-kicking-requires-concord-v2 = Kicken geht nur in einer Concord-v2-Community
core-app-pins-only-available-concord = Nachrichten anheften geht nur in einer Concord-v2-Community
core-app-message-not-pinned = Diese Nachricht ist nicht angeheftet
core-app-pin-carries-no-attachment = Diese angeheftete Nachricht hat keinen Anhang
core-app-roles-need-concord-v2 = Rollen gibt es nur in Concord-v2-Communitys
core-app-new-roles-channel-access = Mit den neuen Rollen wird der Zugriff direkt am Kanal festgelegt
core-app-needs-concord-v2-community = Das geht nur in einer Concord-v2-Community
core-app-rescuing-requires-concord-v2 = Zurückholen geht nur in einer Concord-v2-Community
core-app-community-image-url-refused = URL des Community-Bilds abgelehnt: { $error }
core-app-community-image-too-large = Community-Bild zu groß
core-app-community-image-failed-integrity = Das Community-Bild hat die Echtheitsprüfung nicht bestanden
core-app-relay-address = { $relay } ist keine Relay-Adresse
core-app-voice-relay-https-address = { $relay }: Ein Sprach-Relay ist eine https://-Adresse
core-app-most-voice-relays = Höchstens { $max } Sprach-Relays
core-app-join-leave-messages-go = Beitritts- und Austrittsmeldungen gehören in einen Chat-Kanal
core-app-new-members-start-public = Neue Mitglieder starten in einem öffentlichen Text- oder Forumkanal
core-app-send-uncompressed-share = { $error }; sende die Datei unkomprimiert, um sie unverändert zu teilen
core-app-invalid-nsec = Ungültiger nsec: { $error }

core-media-file-changed-while-being = Die Datei hat sich beim Verschieben geändert
core-media-keep-file = Die Datei konnte nicht aufbewahrt werden: { $error }

core-net-only-http-urls-allowed = Nur HTTP(S)-URLs sind erlaubt
core-net-private-internal-ip-addresses = Private/interne IP-Adressen sind nicht erlaubt
core-net-local-hostnames-not-allowed = Lokale Hostnamen sind nicht erlaubt
core-net-vector-open-local-proxy = Vector konnte seinen lokalen Proxy nicht starten.
core-net-network-changed = Das Netzwerk hat sich geändert.

core-embed-not-post-article-video = Kein Link zu einem Beitrag, Artikel oder Video
core-embed-not-found-any-relay = Auf keinem Relay gefunden
core-embed-repost-say-what-reposted = In diesem Repost steht nicht, was geteilt wurde
core-embed-reposted-post-wasn-found = Der geteilte Beitrag wurde nicht gefunden
core-embed-unsupported-nostr-event-kind = Nicht unterstütztes Nostr-Event (Typ { $kind })

core-notify-sent-message = Hat eine Nachricht gesendet
core-notify-sent-you-a-message = Hat dir eine Nachricht gesendet
core-notify-new-message = Neue Nachricht
core-notify-received-message = Du hast eine Nachricht erhalten

core-pins-pin-up-chats-unpin = Du kannst bis zu { $max } Chats anheften – löse zuerst einen los
core-pins-chat-not-pinned = Dieser Chat ist nicht angeheftet

core-profile-relays-one-vector-read = Vector kann dein Profil auf den Relays nicht lesen und hat es deshalb nicht verändert
core-profile-find-profile-relays = Dein Profil wurde auf deinen Relays nicht gefunden
core-profile-read-profile-from-relays = Dein Profil konnte nicht von deinen Relays gelesen werden

core-rail-arranged-newer-version-vector = Diese Seitenleiste wurde mit einer neueren Vector-Version angeordnet
core-rail-holds-most-folders = In die Seitenleiste passen höchstens { $max } Ordner
core-rail-no-such-folder = Diesen Ordner gibt es nicht
core-rail-no-such-row = Diese Zeile gibt es nicht
core-rail-no-such-community = Diese Community gibt es nicht

core-download-file-exceeds-maximum-download = Die Datei ist zu groß zum Herunterladen
core-download-cancelled = Download abgebrochen
core-download-failed-prepare-download = Der Download konnte nicht vorbereitet werden
core-download-failed-save-download = Der Download konnte nicht gespeichert werden

core-expiry-message-already-expired = Diese Nachricht ist bereits abgelaufen

core-signer-network-changed-try-again = Das Netzwerk hat sich geändert. Versuche es erneut.
core-signer-connected-yet = Dein Signer ist noch nicht verbunden.
core-signer-invalid-bunker-url = Ungültige Bunker-URL: { $error }

core-start-pinned = Das kann nicht angeheftet werden
core-start-pins-were-arranged-newer = Deine angehefteten Einträge wurden mit einer neueren Vector-Version angeordnet; aktualisiere Vector, um sie zu ändern
core-start-holds-up-pins = Im Startmenü ist Platz für bis zu { $max } angeheftete Einträge

core-sync-archive-full-chats = Das Archiv ist voll ({ $max } Chats)
core-sync-still-syncing-settings-try = Deine Einstellungen werden noch synchronisiert, versuche es gleich noch einmal
core-sync-list-full-would-no = Diese Liste ist voll: Mehr passt nicht in ein einzelnes Event

core-tor-exit-timed-out-reaching = Der Tor-Exit hat diesen Server nicht rechtzeitig erreicht.
core-tor-timed-out-building-path = Der Verbindungsaufbau über Tor hat zu lange gedauert. Versuche es noch einmal.
core-tor-server-refused-connection-from = Dieser Server hat die Verbindung von Tor abgelehnt.
core-tor-no-tor-exit-allows = Kein Tor-Exit lässt diesen Port zu.
core-tor-exit-find-server = Der Tor-Exit konnte diesen Server nicht finden.
core-tor-exit-reach-server = Der Tor-Exit konnte diesen Server nicht erreichen.
core-tor-server-closed-connection = Dieser Server hat die Verbindung geschlossen.
core-tor-relays-busy-try-again = Die Tor-Relays sind ausgelastet. Versuche es erneut.
core-tor-onion-service-found = Dieser Onion-Dienst wurde nicht gefunden.
core-tor-onion-service-online-right = Dieser Onion-Dienst ist gerade nicht online.
core-tor-reach-onion-service = Dieser Onion-Dienst konnte nicht erreicht werden.
core-tor-onion-service-answered-incorrectly = Dieser Onion-Dienst hat fehlerhaft geantwortet.
core-tor-onion-service-needs-key = Dieser Onion-Dienst braucht einen Schlüssel, den Vector nicht hat.
core-tor-onion-address-valid = Diese Onion-Adresse ist ungültig.
core-tor-reach-server = Tor konnte diesen Server nicht erreichen.
core-tor-needs-data-directories = Tor braucht seine Datenordner.
core-tor-timed-out-after = Tor hat nach { $seconds } s nicht reagiert.
core-tor-closed-connection = Tor hat die Verbindung geschlossen.
core-tor-program-port-tor = Das Programm auf diesem Port ist nicht Tor.
core-tor-refused-vector-connection = Tor hat die Verbindung von Vector abgelehnt.
core-tor-answered-incorrectly = Tor hat fehlerhaft geantwortet.
core-tor-exit-policy-refused-connection = Der Tor-Exit lässt diese Verbindung nicht zu.
core-tor-exit-reach-server-network = Der Tor-Exit konnte das Netzwerk dieses Servers nicht erreichen.
core-tor-onion-service-descriptor-invalid = Die Beschreibungsdaten dieses Onion-Dienstes sind ungültig.
core-tor-waiting-tor-port-open = Warten auf Tor an Port { $port }. Öffne den Tor Browser oder starte tor.
core-tor-waiting-tor-open-tor = Warten auf Tor. Öffne den Tor Browser oder starte tor.
core-tor-vector-built-without-tor = Diese Vector-Version wurde ohne das Feature `tor` gebaut.
core-tor-install-via-brew-install = Installiere mit `brew install obfs4proxy`.
core-tor-install-via-apt-install = Installiere mit `apt install obfs4proxy` (oder dem Paketmanager deiner Distribution).
core-tor-download-obfs4proxy-exe-from = Lade `obfs4proxy.exe` von torproject.org herunter und füge es zu PATH hinzu.
core-tor-obfs4-supported-android-yet = Obfs4 wird unter Android noch nicht unterstützt.
core-tor-install-obfs4proxy-platform-add = Installiere `obfs4proxy` für deine Plattform und füge es zu PATH hinzu.
core-tor-obfs4-bridges-configured-but = Obfs4-Bridges sind eingerichtet, aber `obfs4proxy` (oder `lyrebird`) wurde nicht gefunden. { $hint }
core-tor-not-running = Tor läuft nicht

core-transfer-code-look-right-number = Dieser Code scheint nicht zu stimmen. Er besteht aus einer Zahl und drei Wörtern, zum Beispiel 7-orbit-lemon-stage.
core-transfer-one-code-words-check = „{ $word }“ gehört nicht zu den Code-Wörtern. Prüfe die Schreibweise.
core-transfer-account-no-key-device = Auf diesem Gerät gibt es für dieses Konto keinen Schlüssel zum Übertragen
core-transfer-newer-transfer-replaced-one = Eine neuere Übertragung hat diese ersetzt
core-transfer-no-transfer-running = Es läuft keine Übertragung
core-transfer-codes-match-check-code = Die Codes stimmten nicht überein. Prüfe den Code und versuche es erneut.
core-transfer-another-device-tried-use = Ein anderes Gerät hat versucht, diesen Code zu verwenden, deshalb wurde die Übertragung gestoppt. Beginne noch einmal mit einem neuen Code.
core-transfer-both-devices-signed-new = Beide Geräte sind angemeldet. Wähle auf dem neuen Gerät auf dem Anmeldebildschirm „Mit anderem Gerät anmelden“.
core-transfer-neither-device-signed-signed = Keines der Geräte ist angemeldet. Öffne auf deinem angemeldeten Gerät die Einstellungen und wähle „Auf anderem Gerät anmelden“.
core-transfer-other-device-running-different = Das andere Gerät hat eine andere Vector-Version. Aktualisiere beide und versuche es erneut.
core-transfer-declined-other-device = Die Übertragung wurde auf deinem anderen Gerät abgelehnt.
core-transfer-account-arrive-intact-nothing = Das Konto ist nicht vollständig angekommen, daher wurde nichts gespeichert. Versuche es erneut.
core-transfer-number-entered-wrong-too = Die Zahl wurde zu oft falsch eingegeben. Beginne noch einmal von vorn.
core-transfer-something-went-wrong-between = Zwischen den Geräten ist etwas schiefgegangen. Versuche es erneut.
core-transfer-both-devices-same-side = Beide Geräte haben bei der Übertragung dieselbe Rolle. Eins muss angemeldet sein, das andere neu.
core-transfer-the-number-was-entered-wrong-too = Die Zahl wurde auf deinem anderen Gerät zu oft falsch eingegeben. Beginne noch einmal von vorn.
core-transfer-other-device-stopped-waiting = Dein anderes Gerät wartet nicht mehr. Beginne noch einmal von vorn.
core-transfer-cancelled-other-device = Die Übertragung wurde auf deinem anderen Gerät abgebrochen.
core-transfer-lost-connection-relays-check = Die Verbindung zu den Relays ist abgebrochen. Prüfe deine Internetverbindung und ob die Uhr des Geräts stimmt.
core-transfer-nothing-happened-while-transfer = Eine Weile ist nichts passiert, deshalb wurde die Übertragung gestoppt. Beginne noch einmal, wenn du so weit bist.
core-transfer-code-expired-start-again = Der Code ist abgelaufen. Beginne noch einmal, um einen neuen zu bekommen.
core-transfer-reach-relays-check-connection = Die Relays sind nicht erreichbar. Prüfe deine Verbindung und versuche es noch einmal.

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
core-network-save-applies-until-vector = Das ließ sich nicht speichern. Es gilt nur, bis Vector neu gestartet wird.
core-network-vector-still-connecting = Vector verbindet sich noch.
core-network-still-connecting = { $network } verbindet sich noch.
core-network-cant-reach-tor = Tor ist unter 127.0.0.1:{ $port } nicht erreichbar.
core-network-i2p-name-router-address = Dieser I2P-Name steht nicht im Adressbuch deines Routers. Nutze seine .b32.i2p-Adresse.
core-network-i2p-address-online-right = Diese I2P-Adresse ist gerade nicht online.
core-network-outproxy-reach-server = Der Outproxy { $name } konnte diesen Server nicht erreichen.
core-network-no-outproxy-here-allows = Keiner der Outproxys hier lässt Port { $port } zu.
core-network-timed-out = Zeitüberschreitung.
core-network-use-wss-ws-i2p = Nutze wss:// oder, für eine .i2p- oder .onion-Adresse, ws://.
core-network-relay-url-must-include = Die Relay-URL muss einen Host enthalten
core-network-server-only-reachable-over = Dieser Server ist nur über { $network } erreichbar.
core-network-vector-reach-addresses-yet = Vector kann { $network }-Adressen noch nicht erreichen.
core-network-i2p-only-server-off = „Nur I2P“ ist aktiv, daher ist dieser Server aus.
core-network-i2p-reach-bare-ip = I2P kann keine bloße IP-Adresse erreichen.
core-network-local-addresses-reachable-over = Lokale Adressen sind über I2P nicht erreichbar.
core-network-blocked = Blockiert: { $detail }
core-network-inside = Innerhalb von { $network }
core-network-through-onion-address = Über die Onion-Adresse dieses Servers
core-network-through-i2p-address = Über die I2P-Adresse dieses Servers
core-network-through-tor = Über Tor
core-network-through-outproxy = Über den Outproxy { $name }
core-network-through-an-outproxy = Über einen Outproxy
core-network-build-include = Diese Version enthält { $network } nicht.
core-network-look-up-i2p-only = Lässt sich mit „Nur I2P“ nicht nachschlagen.
core-network-relay-no-onion-address = Für dieses Relay ist keine Onion-Adresse eingetragen.
core-network-relay-no-i2p-address = Für dieses Relay ist keine I2P-Adresse eingetragen.
core-network-relay-onion-address = Für dieses Relay ist eine Onion-Adresse eingetragen.
core-network-relay-i2p-address = Für dieses Relay ist eine I2P-Adresse eingetragen.
core-network-checked-serves = Geprüft. Sie gehört zu { $host }.
core-network-address-serve-vector-use = Diese Adresse gehört nicht zu { $host }. Vector verwendet sie nicht.
core-network-connect-check-address = Verbinde dich mit { $network }, um diese Adresse zu prüfen.
core-network-server-no-onion-address = Dieser Server hat noch keine Onion-Adresse.
core-network-server-no-i2p-address = Dieser Server hat noch keine I2P-Adresse.
core-network-cancelled = Abgebrochen.

core-wallpaper-image-too-large-mb = Das Bild ist zu groß ({ $size } MB). Hintergrundbilder dürfen höchstens { $max } MB haben.
core-wallpaper-wallpapers-must-image-files = Hintergrundbilder müssen Bilddateien sein.
core-wallpaper-svg-too-complex-use = Dieses SVG ist zu komplex für ein Hintergrundbild.
core-wallpaper-no-wallpaper-preview-publish = Es gibt keine Vorschau zum Übernehmen. Wähle zuerst ein Bild.
core-wallpaper-upload-failed = Hintergrundbild konnte nicht hochgeladen werden: { $error }
core-wallpaper-send-wallpaper-check-relays = Das Hintergrundbild konnte nicht gesendet werden. Prüfe, ob die Relays, die du und dein Kontakt gemeinsam habt, erreichbar sind, und versuche es erneut. ({ $error })
core-wallpaper-download-failed = Hintergrundbild konnte nicht heruntergeladen werden: { $error }
core-wallpaper-remove-wallpaper-check-relays = Das Hintergrundbild konnte nicht entfernt werden. Prüfe, ob die Relays, die du und dein Kontakt gemeinsam habt, erreichbar sind, und versuche es erneut. ({ $error })

core-permission-read-clipboard = Zwischenablage lesen
core-permission-write-clipboard = In die Zwischenablage schreiben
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
core-permission-capture-screen-window = Deinen Bildschirm oder ein Fenster aufnehmen
core-permission-connect-midi-instruments-controllers = Mit MIDI-Instrumenten und -Controllern verbinden
core-permission-play-video-floating-window = Video in einem schwebenden Fenster abspielen
core-permission-prevent-screen-from-sleeping = Verhindern, dass sich dein Bildschirm ausschaltet
core-permission-choose-which-speaker-use = Auswählen, über welchen Lautsprecher der Ton kommt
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
core-miniapp-only-publisher-edit-listing = Diesen Eintrag kann nur bearbeiten, wer ihn veröffentlicht hat
core-miniapp-realtime-unavailable = Echtzeit nicht verfügbar: { $error }
core-miniapp-not-community-channel = Kein Community-Kanal
core-miniapp-invalid-mini-app = Ungültige Mini-App: { $error }
core-miniapp-invalid-manifest-too-large = Ungültiges Manifest: zu groß
core-miniapp-invalid-manifest = Ungültiges Manifest: { $error }
core-search-prepare-failed = Suchanfrage konnte nicht vorbereitet werden: { $error }
core-search-query-failed = Suchanfrage konnte nicht ausgeführt werden: { $error }
core-signer-not-answering = Dein Signer antwortet nicht. Prüfe, ob er geöffnet und online ist.
core-signer-undecided = Dein Signer hat nicht rechtzeitig eine Antwort bekommen. Bestätige die Anfrage dort und versuche es erneut.
core-signer-relays-unreachable = Keines der Relays deines Signers ist erreichbar. Prüfe deine Verbindung.
core-signer-declined = Dein Signer hat das abgelehnt.
core-signer-dismissed = Dein Signer wurde geschlossen, bevor er geantwortet hat.
core-signer-needs-foreground = Dein Signer braucht deine Bestätigung. Öffne Vector und versuche es erneut.
core-signer-missing = Deine Signer-App ist nicht mehr installiert. Installiere sie neu und versuche es erneut.
