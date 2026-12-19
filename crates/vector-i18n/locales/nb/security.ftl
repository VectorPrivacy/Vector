security-pin = PIN
security-password = Passord
security-pin-desc = En kode på 6 sifre. Rask og praktisk.
security-password-desc = Et tekstpassord. Tryggere, men tregere å skrive inn.
security-continue = Fortsett

security-checking-pin = Sjekker PIN-koden din …
security-checking-password = Sjekker passordet ditt …
security-incorrect-pin = Feil PIN-kode, prøv igjen.
security-incorrect-password = Feil passord, prøv igjen.
security-locked-minutes = For mange feil forsøk. Prøv igjen om { $count } min.
security-locked-seconds = For mange feil forsøk. Prøv igjen om { $count } s.
security-verify-failed = Kunne ikke verifisere

security-pin-rules = Skriv inn en PIN-kode på 6 sifre.
security-password-rules = Skriv inn et passord (minst 4 tegn).
security-password-short = For kort. Bruk minst 4 tegn.
security-create-pin = Opprett PIN-kode
security-create-password = Opprett passord
security-confirm-pin = Bekreft PIN-koden
security-confirm-password = Bekreft passordet
security-reenter-pin = Skriv inn PIN-koden på nytt.
security-reenter-password = Skriv inn passordet på nytt.
security-mismatch-pin = PIN-kodene var ikke like. Prøv igjen.
security-mismatch-password = Passordene var ikke like. Prøv igjen.

security-enable-title = Sett opp kryptering
security-enable-text = Velg hvordan du vil beskytte de lokale dataene dine. Det finnes ingen gjenoppretting hvis du glemmer det!
security-enabling = Slår på kryptering
security-enabled = Kryptering er slått på
security-enable-failed = Krypteringen mislyktes
security-enable-failed-text = Kunne ikke slå på kryptering: { $error }

security-disable-title = Slå av kryptering?
security-disable-text = Dette dekrypterer alle de lokale dataene dine og fjerner PIN-beskyttelsen.<br><br><b>Meldingene og nøklene dine blir lagret som ren tekst.</b><br><br>Det er nyttig for raskere oppstart av appen på personlige enheter, men gir svakere sikkerhet hvis enheten din blir borte eller stjålet.
security-disable-enter-pin = Skriv inn PIN-kode
security-disable-enter-password = Skriv inn passord
security-disable-lead-pin = Skriv inn PIN-koden din for å slå av lokal kryptering.
security-disable-lead-password = Skriv inn passordet ditt for å slå av lokal kryptering.
security-disabling = Slår av kryptering
security-disabled = Kryptering er slått av
security-disable-failed = Dekrypteringen mislyktes
security-disable-failed-text = Kunne ikke slå av kryptering: { $error }

security-current-pin = Skriv inn gjeldende PIN-kode
security-current-password = Skriv inn gjeldende passord
security-current-lead-pin = Skriv inn gjeldende PIN-kode for å fortsette.
security-current-lead-password = Skriv inn gjeldende passord for å fortsette.
security-change-pin = Endre PIN-kode
security-change-password = Endre passord
security-change-text = Velg en ny sikkerhetstype og legitimasjon.
security-changing = Endrer legitimasjon
security-changed = Opplåsingsmetoden er oppdatert
security-change-failed = Ny nøkkelgenerering mislyktes
security-change-failed-text = Kunne ikke endre legitimasjon: { $error }

security-preparing = Forbereder …
security-phase-decrypting = Dekrypterer meldinger … { $done } / { $total }
security-phase-encrypting = Krypterer meldinger … { $done } / { $total }
security-phase-rekeying = Krypterer meldinger på nytt … { $done } / { $total }
security-phase-finalizing = Gjør ferdig …
security-dont-close = Ikke lukk appen mens dette pågår

security-keys-ask = Vise privatnøklene?
security-keys-title = Nøklene dine
security-keys-enter = Vis privatnøkler
security-keys-lead-pin = Skriv inn PIN-koden din for å vise nøklene dine.
security-keys-lead-password = Skriv inn passordet ditt for å vise nøklene dine.
security-keys-transfer = Logg inn på en annen enhet
security-keys-transfer-hint = Hvis du vil bruke Vector på en annen enhet, bruk <b>{ $button }</b> i stedet. Det er raskere, og nøklene dine forlater aldri denne enheten i en form andre kan lese.
security-keys-warning = Vis nøklene dine bare for å sikkerhetskopiere dem frakoblet eller bruke dem i en annen Nostr-app. Alle som ser dem kan lese meldingene dine og handle som deg.
security-keys-proceed = Vis nøklene likevel
security-keys-lead = Nøklene dine er kontoen din. Alle som har dem kan lese meldingene dine og snakke som deg. <b>Skriv dem ned frakoblet og del dem aldri.</b>
security-keys-seed = Gjenopprettingsfrase
security-keys-nsec = Privatnøkkel
security-keys-copy = Kopier
security-keys-reveal = Trykk for å vise
security-keys-done = Ferdig
security-keys-moving = Flytter du til en annen enhet? Logg heller inn der med en kode
security-export-failed = Eksporten mislyktes

security-migration-running = En migrering pågår allerede
security-wait-for-change = Vent til krypteringsendringen er ferdig
security-not-enabled = Lokal kryptering er ikke slått på
security-already-enabled = Kryptering er allerede slått på
security-account-changed = Kontoen ble endret, ingenting ble endret
security-export-external = Dette er en konto med ekstern signerer. Identitetsnøkkelen din ligger i signerer-appen din, aldri på denne enheten, så det er ingenting å eksportere her.
security-export-account-changed = Kontoen ble endret, så ingenting ble eksportert

security-rekey-starting = Starter …
security-rekey-keep-open = Ikke lukk appen mens dette pågår

security-biometric-offer-title = Beskytte med biometri?
security-biometric-offer-text = Lås opp Vector med fingeravtrykk, ansikt eller enhetens PIN-kode. Ingen Vector-PIN å huske.<br><br>Velg Avbryt for å angi en PIN-kode eller et passord i stedet.
security-use-biometrics = Bruk biometri
security-biometric-warning-title = Før du fortsetter
security-biometric-warning-text = Vector blir beskyttet av enhetens skjermlås: fingeravtrykk, ansikt eller enhetens PIN-kode.<br><br><b>Ikke fjern telefonens skjermlås uten først å slå av lokal kryptering i Vector</b>, ellers mister denne enheten tilgangen til de krypterte dataene sine, og du må logge inn med nøklene dine igjen.<br><br>Det er alltid trygt å endre PIN-koden eller legge til fingeravtrykk.
security-biometric-rejected = Biometrimaskinvaren avviste nøkkelen, prøv igjen
security-biometric-failed = Kunne ikke slå på biometri
security-switch-credential-title = Bytt til PIN-kode eller passord
security-switch-credential-text = Velg legitimasjonen som skal låse opp Vector fra nå av. Det finnes ingen gjenoppretting hvis du glemmer den!
security-switch-biometric-lead-pin = Skriv inn gjeldende PIN-kode for å bytte til biometrisk opplåsing.
security-switch-biometric-lead-password = Skriv inn gjeldende passord for å bytte til biometrisk opplåsing.
security-now-biometric = Låser nå opp med biometri
security-switch-failed = Kunne ikke bytte
