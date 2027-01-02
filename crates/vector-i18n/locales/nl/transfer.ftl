### nl: machine-drafted, awaiting review by native speakers.

## Approving the transfer with your PIN or password

transfer-approve-title = Overdracht goedkeuren
transfer-approve-pin = Voer je pincode in om dit account naar het nieuwe apparaat te sturen.
transfer-approve-password = Voer je wachtwoord in om dit account naar het nieuwe apparaat te sturen.

## The card's title at each step

transfer-title-match = Controleer het getal
transfer-title-approve = Inloggen op een nieuw apparaat?
transfer-title-finishing = Inloggen
transfer-title-sent = Verstuurd
transfer-title-done = Klaar
transfer-title-stopped = Overdracht gestopt
transfer-title-send = Inloggen op een ander apparaat
transfer-title-receive = Inloggen met een ander apparaat

## Scanning the other device's code

transfer-pick-lead = Open op je ingelogde apparaat de instellingen en kies ‘Inloggen op een ander apparaat’. Scan daarna de QR-code die je ziet.
transfer-scan = QR-code scannen
transfer-text-instead = Tekstcode gebruiken
transfer-scan-other-instead = Liever het andere apparaat scannen
transfer-scan-instead = Liever scannen

## Showing a code

transfer-unnamed = Naamloos account
transfer-code-lead-send = Tik op het nieuwe apparaat op ‘Inloggen’ en daarna op ‘Inloggen met een ander apparaat’. Scan dit of typ de code over.
transfer-code-lead-receive = Open op je ingelogde apparaat de instellingen en kies ‘Inloggen op een ander apparaat’. Scan dit of typ de code over.
transfer-copy = Kopiëren
transfer-code-copied = Code gekopieerd
transfer-expires = Verloopt over { $clock }
transfer-expired = Verlopen
transfer-new-code = Nieuwe code maken
transfer-type-instead = Liever de code van het andere apparaat typen

## Typing a code

transfer-enter-lead = Typ de code die op je andere apparaat staat: een getal en drie woorden.
transfer-connect = Verbinden
transfer-connecting = Verbinden…
transfer-show-instead = Liever een code op dit apparaat tonen

## Matching the number

transfer-match-lead = Typ dit getal op je andere apparaat om goed te keuren.
transfer-signing-in-as = Inloggen als
transfer-approve-warning = Je geeft een ander apparaat voorgoed volledige toegang tot dit account. <b>Ga alleen verder als je nu zelf je eigen apparaat aan het instellen bent.</b> Vector vraagt dit nooit om iets te controleren, te ontgrendelen of ergens lid van te worden.
transfer-number-label = Getal op het nieuwe apparaat
transfer-approve = Goedkeuren
transfer-deny = Weigeren
transfer-wrong-number = { $count ->
    [one] Dat getal staat niet op het nieuwe apparaat. Nog { $count } poging.
   *[other] Dat getal staat niet op het nieuwe apparaat. Nog { $count } pogingen.
}

## Sending and finishing

transfer-sending = Je account versturen…
transfer-sent-unconfirmed = Je account is onderweg. Rond het inloggen af op het nieuwe apparaat.
transfer-sent = Je nieuwe apparaat logt in. Je chats en community's verschijnen daar vanzelf.
transfer-done = Klaar
transfer-signing-in = Inloggen…
transfer-try-again = Opnieuw proberen

## When it stops

transfer-stopped-early = De overdracht is gestopt voordat die begon
transfer-ended = De overdracht is afgelopen
transfer-stopped = De overdracht is gestopt.
transfer-arrival-expired = Het ontvangen account is verlopen. Begin opnieuw.
transfer-finish-failed = Inloggen afronden mislukt: { $error }

## Why an account transfer was refused

transfer-not-waiting = De overdracht wacht niet meer op goedkeuring
transfer-signer-account = De sleutel van dit account staat in je ondertekenapp, dus van hieruit valt er niets te versturen. Log op het andere apparaat in met je ondertekenapp.
transfer-sign-in-first = Log eerst in
transfer-account-changed = Je bent van account gewisseld, dus er is niets verstuurd
transfer-key-mismatch = De sleutel op dit apparaat hoort niet bij dit account, dus er is niets verstuurd
