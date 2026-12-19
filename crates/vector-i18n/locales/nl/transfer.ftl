### nl: machine-drafted, awaiting review by native speakers.

## Approving the transfer with your PIN or password

transfer-approve-title = Overdracht goedkeuren
transfer-approve-pin = Voer je pincode in om dit account naar het nieuwe apparaat te sturen.
transfer-approve-password = Voer je wachtwoord in om dit account naar het nieuwe apparaat te sturen.

## The card's title at each step

transfer-title-match = Controleer het nummer
transfer-title-approve = Inloggen op een nieuw apparaat?
transfer-title-finishing = Inloggen
transfer-title-sent = Verzonden
transfer-title-done = Klaar
transfer-title-stopped = Overdracht gestopt
transfer-title-send = Inloggen op een ander apparaat
transfer-title-receive = Inloggen met een ander apparaat

## Scanning the other device's code

transfer-pick-lead = Open op je ingelogde apparaat de instellingen en kies Inloggen op een ander apparaat. Scan dan de QR-code die wordt getoond.
transfer-scan = QR-code scannen
transfer-text-instead = Gebruik in plaats daarvan een tekstcode
transfer-scan-other-instead = Scan in plaats daarvan het andere apparaat
transfer-scan-instead = Scan in plaats daarvan

## Showing a code

transfer-unnamed = Naamloos account
transfer-code-lead-send = Tik op het nieuwe apparaat op Inloggen, dan op Inloggen met een ander apparaat, en scan dit of typ de code.
transfer-code-lead-receive = Open op je ingelogde apparaat de instellingen en kies Inloggen op een ander apparaat, en scan dit of typ de code.
transfer-copy = Kopiëren
transfer-code-copied = Code gekopieerd
transfer-expires = Verloopt over { $clock }
transfer-expired = Verlopen
transfer-new-code = Nieuwe code ophalen
transfer-type-instead = Typ in plaats daarvan de code van het andere apparaat

## Typing a code

transfer-enter-lead = Typ de code die op je andere apparaat staat. Het is een nummer en drie woorden.
transfer-connect = Verbinden
transfer-connecting = Verbinden…
transfer-show-instead = Toon in plaats daarvan een code op dit apparaat

## Matching the number

transfer-match-lead = Typ dit nummer op je andere apparaat om goed te keuren.
transfer-signing-in-as = Inloggen als
transfer-approve-warning = Je geeft een ander apparaat volledige, permanente controle over dit account. <b>Ga alleen verder als je nu je eigen apparaat instelt.</b> Vector vraagt hier nooit om om iets te verifiëren, te ontgrendelen of deel te nemen.
transfer-number-label = Nummer op het nieuwe apparaat
transfer-approve = Goedkeuren
transfer-deny = Weigeren
transfer-wrong-number = { $count ->
    [one] Dat is niet het nummer op het nieuwe apparaat. Nog { $count } poging.
   *[other] Dat is niet het nummer op het nieuwe apparaat. Nog { $count } pogingen.
}

## Sending and finishing

transfer-sending = Je account verzenden…
transfer-sent-unconfirmed = Je account is onderweg. Kijk op het nieuwe apparaat om het inloggen af te ronden.
transfer-sent = Je nieuwe apparaat logt in. Je chats en communities worden daar vanzelf gesynchroniseerd.
transfer-done = Klaar
transfer-signing-in = Inloggen…
transfer-try-again = Opnieuw proberen

## When it stops

transfer-stopped-early = De overdracht stopte voordat ze begon
transfer-ended = De overdracht is beëindigd
transfer-stopped = De overdracht is gestopt.
transfer-arrival-expired = Het binnengekomen account is verlopen. Begin opnieuw.
transfer-finish-failed = Kon het inloggen niet afronden: { $error }

## Why an account transfer was refused

transfer-not-waiting = De overdracht wacht niet meer op goedkeuring
transfer-signer-account = De sleutel van dit account staat in je ondertekenaar-app, dus er is hier niets te verzenden. Log op het andere apparaat in met je ondertekenaar.
transfer-sign-in-first = Log eerst in
transfer-account-changed = Het account is gewijzigd, dus er is niets verzonden
transfer-key-mismatch = De opgeslagen sleutel van dit apparaat komt niet overeen met het account, dus er is niets verzonden
