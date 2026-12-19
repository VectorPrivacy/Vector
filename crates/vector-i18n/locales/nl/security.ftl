### nl: machine-drafted, awaiting review by native speakers.

## The two ways to protect local data.

security-pin = Pincode
security-password = Wachtwoord
security-pin-desc = Een code van 6 cijfers. Snel en handig.
security-password-desc = Een tekstwachtwoord. Veiliger, maar langzamer in te voeren.
security-continue = Doorgaan

## Checking the PIN or password you entered.

security-checking-pin = Je pincode controleren…
security-checking-password = Je wachtwoord controleren…
security-incorrect-pin = Onjuiste pincode, probeer het opnieuw.
security-incorrect-password = Onjuist wachtwoord, probeer het opnieuw.
security-locked-minutes = Te veel foute pogingen. Probeer het over { $count } min opnieuw.
security-locked-seconds = Te veel foute pogingen. Probeer het over { $count } s opnieuw.
security-verify-failed = Kon niet verifiëren

## Choosing a new PIN or password

security-pin-rules = Voer een pincode van 6 cijfers in.
security-password-rules = Voer een wachtwoord in (minimaal 4 tekens).
security-password-short = Te kort. Gebruik minstens 4 tekens.
security-create-pin = Pincode maken
security-create-password = Wachtwoord maken
security-confirm-pin = Pincode bevestigen
security-confirm-password = Wachtwoord bevestigen
security-reenter-pin = Voer je pincode opnieuw in.
security-reenter-password = Voer je wachtwoord opnieuw in.
security-mismatch-pin = De pincodes kwamen niet overeen. Probeer het opnieuw.
security-mismatch-password = De wachtwoorden kwamen niet overeen. Probeer het opnieuw.

## Turning encryption on

security-enable-title = Versleuteling instellen
security-enable-text = Kies hoe je je lokale gegevens beschermt. Er is geen herstel als je het vergeet!
security-enabling = Versleuteling inschakelen
security-enabled = Versleuteling ingeschakeld
security-enable-failed = Versleuteling mislukt
security-enable-failed-text = Kon versleuteling niet inschakelen: { $error }

## Turning encryption off

security-disable-title = Versleuteling uitschakelen?
security-disable-text = Hiermee worden al je lokale gegevens ontsleuteld en wordt de pincodebeveiliging verwijderd.<br><br><b>Je berichten en sleutels worden als platte tekst opgeslagen.</b><br><br>Dit is handig voor sneller opstarten op persoonlijke apparaten, maar vermindert de beveiliging als je apparaat verloren of gestolen wordt.
security-disable-enter-pin = Voer pincode in
security-disable-enter-password = Voer wachtwoord in
security-disable-lead-pin = Voer je pincode in om lokale versleuteling uit te zetten.
security-disable-lead-password = Voer je wachtwoord in om lokale versleuteling uit te zetten.
security-disabling = Versleuteling uitschakelen
security-disabled = Versleuteling uitgeschakeld
security-disable-failed = Ontsleutelen mislukt
security-disable-failed-text = Kon versleuteling niet uitschakelen: { $error }

## Changing the PIN or password

security-current-pin = Voer huidige pincode in
security-current-password = Voer huidig wachtwoord in
security-current-lead-pin = Voer je huidige pincode in om door te gaan.
security-current-lead-password = Voer je huidige wachtwoord in om door te gaan.
security-change-pin = Pincode wijzigen
security-change-password = Wachtwoord wijzigen
security-change-text = Kies een nieuw beveiligingstype en nieuwe inloggegevens.
security-changing = Inloggegevens wijzigen
security-changed = Ontgrendelmethode bijgewerkt
security-change-failed = Opnieuw versleutelen mislukt
security-change-failed-text = Kon inloggegevens niet wijzigen: { $error }

## While data is being encrypted or decrypted

security-preparing = Voorbereiden...
security-phase-decrypting = Berichten ontsleutelen... { $done } / { $total }
security-phase-encrypting = Berichten versleutelen... { $done } / { $total }
security-phase-rekeying = Berichten opnieuw versleutelen... { $done } / { $total }
security-phase-finalizing = Afronden...
security-dont-close = Sluit de app niet tijdens dit proces

## Showing your private keys

security-keys-ask = Privésleutels tonen?
security-keys-title = Je sleutels
security-keys-enter = Privésleutels tonen
security-keys-lead-pin = Voer je pincode in om je sleutels te tonen.
security-keys-lead-password = Voer je wachtwoord in om je sleutels te tonen.
security-keys-transfer = Inloggen op een ander apparaat
security-keys-transfer-hint = Om Vector op een ander apparaat te gebruiken, kies je beter <b>{ $button }</b>. Dat is sneller, en je sleutels verlaten dit apparaat nooit in een vorm die iemand anders kan lezen.
security-keys-warning = Toon je sleutels alleen om ze offline te bewaren of in een andere Nostr-app te gebruiken. Iedereen die ze ziet, kan je berichten lezen en als jou optreden.
security-keys-proceed = Sleutels toch tonen
security-keys-lead = Je sleutels zijn je account. Iedereen die ze heeft, kan je berichten lezen en als jou spreken. <b>Schrijf ze offline op en deel ze nooit.</b>
security-keys-seed = Herstelzin
security-keys-nsec = Privésleutel
security-keys-copy = Kopiëren
security-keys-reveal = Tik om te tonen
security-keys-done = Klaar
security-keys-moving = Ga je naar een ander apparaat? Log daar in met een code
security-export-failed = Exporteren mislukt

## Why an encryption change or key export was refused

security-migration-running = Er is al een migratie bezig
security-wait-for-change = Wacht tot de wijziging van de versleuteling klaar is
security-not-enabled = Lokale versleuteling staat niet aan
security-already-enabled = Versleuteling staat al aan
security-account-changed = Account gewijzigd, er is niets aangepast
security-export-external = Dit is een account met externe ondertekenaar. Je identiteitssleutel staat in je ondertekenaar-app, nooit op dit apparaat, dus er is hier niets te exporteren.
security-export-account-changed = Het account is gewijzigd, dus er is niets geëxporteerd

## Changing how the account is encrypted

security-rekey-starting = Starten...
security-rekey-keep-open = Sluit de app niet tijdens dit proces

## The phone's fingerprint or screen lock as the only credential

security-biometric-offer-title = Beschermen met biometrie?
security-biometric-offer-text = Ontgrendel Vector met je vingerafdruk, gezicht of apparaatpincode. Geen Vector-pincode om te onthouden.<br><br>Kies Annuleren om in plaats daarvan een pincode of wachtwoord in te stellen.
security-use-biometrics = Biometrie gebruiken
security-biometric-warning-title = Voordat je doorgaat
security-biometric-warning-text = Vector wordt beschermd door de schermvergrendeling van je apparaat: vingerafdruk, gezicht of apparaatpincode.<br><br><b>Verwijder de schermvergrendeling van je telefoon niet zonder eerst lokale versleuteling in Vector uit te zetten</b>, anders verliest dit apparaat de toegang tot de versleutelde gegevens en moet je opnieuw inloggen met je sleutels.<br><br>Je pincode wijzigen of vingerafdrukken toevoegen is altijd veilig.
security-biometric-rejected = De biometrische hardware weigerde de sleutel, probeer het opnieuw
security-biometric-failed = Kon biometrie niet inschakelen
security-switch-credential-title = Overschakelen naar pincode of wachtwoord
security-switch-credential-text = Kies de inloggegevens waarmee Vector voortaan wordt ontgrendeld. Er is geen herstel als je ze vergeet!
security-switch-biometric-lead-pin = Voer je huidige pincode in om over te schakelen naar biometrisch ontgrendelen.
security-switch-biometric-lead-password = Voer je huidige wachtwoord in om over te schakelen naar biometrisch ontgrendelen.
security-now-biometric = Ontgrendelen gaat nu met biometrie
security-switch-failed = Kon niet overschakelen
