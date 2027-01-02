### nl: machine-drafted, awaiting review by native speakers.

## The two ways to protect local data.

security-pin = Pincode
security-password = Wachtwoord
security-pin-desc = Een code van 6 cijfers. Snel en handig.
security-password-desc = Een wachtwoord met letters en tekens. Veiliger, maar trager om in te voeren.
security-continue = Doorgaan

## Checking the PIN or password you entered.

security-checking-pin = Je pincode controleren…
security-checking-password = Je wachtwoord controleren…
security-incorrect-pin = Onjuiste pincode, probeer het opnieuw.
security-incorrect-password = Onjuist wachtwoord, probeer het opnieuw.
security-locked-minutes = Te veel foute pogingen. Probeer het over { $count } min opnieuw.
security-locked-seconds = Te veel foute pogingen. Probeer het over { $count } s opnieuw.
security-verify-failed = Controleren mislukt

## Choosing a new PIN or password

security-pin-rules = Voer een pincode van 6 cijfers in.
security-password-rules = Voer een wachtwoord in (minimaal 4 tekens).
security-password-short = Te kort. Gebruik minstens 4 tekens.
security-create-pin = Pincode instellen
security-create-password = Wachtwoord instellen
security-confirm-pin = Pincode bevestigen
security-confirm-password = Wachtwoord bevestigen
security-reenter-pin = Voer je pincode nog een keer in.
security-reenter-password = Voer je wachtwoord nog een keer in.
security-mismatch-pin = De pincodes zijn niet gelijk. Probeer het opnieuw.
security-mismatch-password = De wachtwoorden zijn niet gelijk. Probeer het opnieuw.

## Turning encryption on

security-enable-title = Versleuteling instellen
security-enable-text = Kies hoe je de gegevens op dit apparaat beveiligt. Als je het vergeet, kun je er niet meer bij!
security-enabling = Versleuteling inschakelen
security-enabled = Versleuteling ingeschakeld
security-enable-failed = Versleuteling mislukt
security-enable-failed-text = Versleuteling inschakelen mislukt: { $error }

## Turning encryption off

security-disable-title = Versleuteling uitschakelen?
security-disable-text = Hiermee worden al je lokale gegevens ontsleuteld en vervalt de beveiliging met pincode.<br><br><b>Je berichten en sleutels worden onversleuteld opgeslagen.</b><br><br>De app start dan sneller, maar je bent minder goed beschermd als je apparaat kwijtraakt of wordt gestolen.
security-disable-enter-pin = Voer pincode in
security-disable-enter-password = Voer wachtwoord in
security-disable-lead-pin = Voer je pincode in om ‘Lokale versleuteling’ uit te zetten.
security-disable-lead-password = Voer je wachtwoord in om ‘Lokale versleuteling’ uit te zetten.
security-disabling = Versleuteling uitschakelen
security-disabled = Versleuteling uitgeschakeld
security-disable-failed = Ontsleutelen mislukt
security-disable-failed-text = Versleuteling uitschakelen mislukt: { $error }

## Changing the PIN or password

security-current-pin = Voer huidige pincode in
security-current-password = Voer huidig wachtwoord in
security-current-lead-pin = Voer je huidige pincode in om door te gaan.
security-current-lead-password = Voer je huidige wachtwoord in om door te gaan.
security-change-pin = Pincode wijzigen
security-change-password = Wachtwoord wijzigen
security-change-text = Kies hoe je Vector voortaan wilt ontgrendelen.
security-changing = Ontgrendelmethode wijzigen
security-changed = Ontgrendelmethode gewijzigd
security-change-failed = Opnieuw versleutelen mislukt
security-change-failed-text = Ontgrendelmethode wijzigen mislukt: { $error }

## While data is being encrypted or decrypted

security-preparing = Voorbereiden...
security-phase-decrypting = Berichten ontsleutelen... { $done } / { $total }
security-phase-encrypting = Berichten versleutelen... { $done } / { $total }
security-phase-rekeying = Berichten opnieuw versleutelen... { $done } / { $total }
security-phase-finalizing = Afronden...
security-dont-close = Sluit de app niet terwijl dit bezig is

## Showing your private keys

security-keys-ask = Privésleutels tonen?
security-keys-title = Je sleutels
security-keys-enter = Privésleutels tonen
security-keys-lead-pin = Voer je pincode in om je sleutels te tonen.
security-keys-lead-password = Voer je wachtwoord in om je sleutels te tonen.
security-keys-transfer = Inloggen op een ander apparaat
security-keys-transfer-hint = Wil je Vector op een ander apparaat gebruiken? Kies dan <b>{ $button }</b>. Dat gaat sneller, en niemand anders kan je sleutels onderweg lezen.
security-keys-warning = Toon je sleutels alleen om er offline een back-up van te maken of om ze in een andere Nostr-app te gebruiken. Wie ze ziet, kan je berichten lezen en zich als jou voordoen.
security-keys-proceed = Sleutels toch tonen
security-keys-lead = Je sleutels zijn je account. Wie ze heeft, kan je berichten lezen en namens jou berichten sturen. <b>Schrijf ze op papier op en deel ze nooit.</b>
security-keys-seed = Herstelzin
security-keys-nsec = Privésleutel
security-keys-copy = Kopiëren
security-keys-reveal = Tik om te tonen
security-keys-done = Klaar
security-keys-moving = Ga je naar een ander apparaat? Log daar in met een code
security-export-failed = Exporteren mislukt

## Why an encryption change or key export was refused

security-migration-running = Er is al een wijziging bezig
security-wait-for-change = Wacht tot de versleuteling klaar is
security-not-enabled = ‘Lokale versleuteling’ staat niet aan
security-already-enabled = Versleuteling staat al aan
security-account-changed = Je bent van account gewisseld, er is niets aangepast
security-export-external = Dit account gebruikt een ondertekenapp. Je privésleutel staat in die app en nooit op dit apparaat, dus er valt hier niets te exporteren.
security-export-account-changed = Je bent van account gewisseld, dus er is niets geëxporteerd

## Changing how the account is encrypted

security-rekey-starting = Starten...
security-rekey-keep-open = Sluit de app niet terwijl dit bezig is

## The phone's fingerprint or screen lock as the only credential

security-biometric-offer-title = Beveiligen met biometrie?
security-biometric-offer-text = Ontgrendel Vector met je vingerafdruk, je gezicht of de pincode van je apparaat. Je hoeft dan geen aparte pincode voor Vector te onthouden.<br><br>Kies Annuleren als je liever een pincode of wachtwoord instelt.
security-use-biometrics = Biometrie gebruiken
security-biometric-warning-title = Voordat je doorgaat
security-biometric-warning-text = Vector wordt beveiligd met de schermvergrendeling van je apparaat: vingerafdruk, gezicht of pincode.<br><br><b>Verwijder de schermvergrendeling van je telefoon pas nadat je ‘Lokale versleuteling’ in Vector hebt uitgezet.</b> Anders kan dit apparaat niet meer bij de versleutelde gegevens en moet je opnieuw inloggen met je sleutels.<br><br>Je pincode wijzigen of vingerafdrukken toevoegen kan altijd veilig.
security-biometric-rejected = De biometrische beveiliging van je apparaat weigerde de sleutel, probeer het opnieuw
security-biometric-failed = Biometrie inschakelen mislukt
security-switch-credential-title = Overschakelen naar pincode of wachtwoord
security-switch-credential-text = Kies waarmee je Vector voortaan wilt ontgrendelen. Als je het vergeet, kun je er niet meer bij!
security-switch-biometric-lead-pin = Voer je huidige pincode in om over te schakelen naar biometrisch ontgrendelen.
security-switch-biometric-lead-password = Voer je huidige wachtwoord in om over te schakelen naar biometrisch ontgrendelen.
security-now-biometric = Je ontgrendelt Vector nu met biometrie
security-switch-failed = Overschakelen mislukt
