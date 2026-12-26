### nb: machine-drafted, awaiting review by native speakers.
security-pin = PIN
security-password = Passord
security-pin-desc = En kode på 6 sifre. Rask og enkel.
security-password-desc = Et vanlig passord. Tryggere, men tar lengre tid å skrive.
security-continue = Fortsett

security-checking-pin = Sjekker PIN-koden din …
security-checking-password = Sjekker passordet ditt …
security-incorrect-pin = Feil PIN-kode, prøv igjen.
security-incorrect-password = Feil passord, prøv igjen.
security-locked-minutes = For mange feil forsøk. Prøv igjen om { $count } min.
security-locked-seconds = For mange feil forsøk. Prøv igjen om { $count } s.
security-verify-failed = Kunne ikke bekrefte

security-pin-rules = Skriv inn en PIN-kode på 6 sifre.
security-password-rules = Skriv inn et passord (minst 4 tegn).
security-password-short = For kort. Bruk minst 4 tegn.
security-create-pin = Lag PIN-kode
security-create-password = Lag passord
security-confirm-pin = Bekreft PIN-koden
security-confirm-password = Bekreft passordet
security-reenter-pin = Skriv inn PIN-koden på nytt.
security-reenter-password = Skriv inn passordet på nytt.
security-mismatch-pin = PIN-kodene var ikke like. Prøv igjen.
security-mismatch-password = Passordene var ikke like. Prøv igjen.

security-enable-title = Sett opp kryptering
security-enable-text = Velg hvordan du vil beskytte dataene på denne enheten. Hvis du glemmer det, kan det ikke gjenopprettes!
security-enabling = Slår på kryptering
security-enabled = Kryptering er på
security-enable-failed = Kunne ikke kryptere
security-enable-failed-text = Kunne ikke slå på kryptering: { $error }

security-disable-title = Slå av kryptering?
security-disable-text = Dette dekrypterer alle dataene på enheten og fjerner PIN-beskyttelsen.<br><br><b>Meldingene og nøklene dine blir lagret helt ukryptert.</b><br><br>Appen starter raskere, men sikkerheten blir dårligere hvis du mister enheten eller den blir stjålet.
security-disable-enter-pin = Skriv inn PIN-kode
security-disable-enter-password = Skriv inn passord
security-disable-lead-pin = Skriv inn PIN-koden din for å slå av lokal kryptering.
security-disable-lead-password = Skriv inn passordet ditt for å slå av lokal kryptering.
security-disabling = Slår av kryptering
security-disabled = Kryptering er av
security-disable-failed = Kunne ikke dekryptere
security-disable-failed-text = Kunne ikke slå av kryptering: { $error }

security-current-pin = Skriv inn nåværende PIN-kode
security-current-password = Skriv inn nåværende passord
security-current-lead-pin = Skriv inn den nåværende PIN-koden for å fortsette.
security-current-lead-password = Skriv inn det nåværende passordet for å fortsette.
security-change-pin = Endre PIN-kode
security-change-password = Endre passord
security-change-text = Velg en ny sikkerhetstype og en ny kode eller et nytt passord.
security-changing = Endrer opplåsingsmetode
security-changed = Opplåsingsmetoden er oppdatert
security-change-failed = Kunne ikke bytte nøkkel
security-change-failed-text = Kunne ikke endre opplåsingsmetoden: { $error }

security-preparing = Klargjør …
security-phase-decrypting = Dekrypterer meldinger … { $done } / { $total }
security-phase-encrypting = Krypterer meldinger … { $done } / { $total }
security-phase-rekeying = Krypterer meldinger på nytt … { $done } / { $total }
security-phase-finalizing = Gjør ferdig …
security-dont-close = Ikke lukk appen mens dette pågår

security-keys-ask = Vise privatnøkler?
security-keys-title = Nøklene dine
security-keys-enter = Vis privatnøkler
security-keys-lead-pin = Skriv inn PIN-koden din for å vise nøklene dine.
security-keys-lead-password = Skriv inn passordet ditt for å vise nøklene dine.
security-keys-transfer = Logg inn på en annen enhet
security-keys-transfer-hint = Skal du bruke Vector på en annen enhet, velger du heller <b>{ $button }</b>. Det er raskere, og ingen andre kan lese nøklene dine underveis.
security-keys-warning = Vis nøklene bare hvis du skal sikkerhetskopiere dem på papir eller bruke dem i en annen Nostr-app. Alle som ser dem, kan lese meldingene dine og utgi seg for å være deg.
security-keys-proceed = Vis nøklene likevel
security-keys-lead = Nøklene dine er kontoen din. Alle som har dem, kan lese meldingene dine og utgi seg for å være deg. <b>Skriv dem ned på papir, og del dem aldri.</b>
security-keys-seed = Gjenopprettingsfrase
security-keys-nsec = Privatnøkkel
security-keys-copy = Kopier
security-keys-reveal = Trykk for å vise
security-keys-done = Ferdig
security-keys-moving = Skal du over på en annen enhet? Logg heller inn der med en kode
security-export-failed = Kunne ikke eksportere

security-migration-running = Kryptering eller dekryptering pågår allerede
security-wait-for-change = Vent til krypteringen er ferdig endret
security-not-enabled = Lokal kryptering er ikke slått på
security-already-enabled = Kryptering er allerede slått på
security-account-changed = Kontoen ble byttet, så ingenting ble endret
security-export-external = Denne kontoen bruker ekstern signering. Nøkkelen din ligger i signeringsappen, aldri på denne enheten, så det er ingenting å eksportere her.
security-export-account-changed = Kontoen ble byttet, så ingenting ble eksportert

security-rekey-starting = Starter …
security-rekey-keep-open = Ikke lukk appen mens dette pågår

security-biometric-offer-title = Beskytte med biometri?
security-biometric-offer-text = Lås opp Vector med fingeravtrykk, ansikt eller PIN-koden til enheten. Da slipper du å huske en egen PIN-kode.<br><br>Velg Avbryt for å bruke PIN-kode eller passord i stedet.
security-use-biometrics = Bruk biometri
security-biometric-warning-title = Før du fortsetter
security-biometric-warning-text = Vector beskyttes av skjermlåsen på enheten: fingeravtrykk, ansikt eller PIN-kode.<br><br><b>Ikke fjern skjermlåsen på telefonen uten å slå av lokal kryptering i Vector først.</b> Ellers mister enheten tilgangen til de krypterte dataene, og du må logge inn med nøklene dine på nytt.<br><br>Det er alltid trygt å endre PIN-koden eller legge til fingeravtrykk.
security-biometric-rejected = Biometrien på enheten avviste nøkkelen, prøv igjen
security-biometric-failed = Kunne ikke slå på biometri
security-switch-credential-title = Bytt til PIN-kode eller passord
security-switch-credential-text = Velg hva som skal låse opp Vector fra nå av. Hvis du glemmer det, kan det ikke gjenopprettes!
security-switch-biometric-lead-pin = Skriv inn den nåværende PIN-koden for å bytte til biometri.
security-switch-biometric-lead-password = Skriv inn det nåværende passordet for å bytte til biometri.
security-now-biometric = Biometri låser nå opp Vector
security-switch-failed = Kunne ikke bytte
