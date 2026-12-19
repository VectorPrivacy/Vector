security-pin = PIN
security-password = Adgangskode
security-pin-desc = En kode på 6 cifre. Hurtig og nem.
security-password-desc = En tekstadgangskode. Mere sikker, men langsommere at indtaste.
security-continue = Fortsæt

security-checking-pin = Tjekker din PIN…
security-checking-password = Tjekker din adgangskode…
security-incorrect-pin = Forkert PIN, prøv igen.
security-incorrect-password = Forkert adgangskode, prøv igen.
security-locked-minutes = For mange forkerte forsøg. Prøv igen om { $count } min.
security-locked-seconds = For mange forkerte forsøg. Prøv igen om { $count } s.
security-verify-failed = Kunne ikke bekræfte

security-pin-rules = Angiv en PIN på 6 cifre.
security-password-rules = Angiv en adgangskode (mindst 4 tegn).
security-password-short = For kort. Brug mindst 4 tegn.
security-create-pin = Opret PIN
security-create-password = Opret adgangskode
security-confirm-pin = Bekræft PIN
security-confirm-password = Bekræft adgangskode
security-reenter-pin = Indtast din PIN igen.
security-reenter-password = Indtast din adgangskode igen.
security-mismatch-pin = PIN-koderne var ikke ens. Prøv igen.
security-mismatch-password = Adgangskoderne var ikke ens. Prøv igen.

security-enable-title = Opsæt kryptering
security-enable-text = Vælg, hvordan dine lokale data skal beskyttes. Der er ingen gendannelse, hvis du glemmer den!
security-enabling = Aktiverer kryptering
security-enabled = Kryptering aktiveret
security-enable-failed = Kryptering mislykkedes
security-enable-failed-text = Kunne ikke aktivere kryptering: { $error }

security-disable-title = Deaktivér kryptering?
security-disable-text = Det dekrypterer alle dine lokale data og fjerner PIN-beskyttelsen.<br><br><b>Dine beskeder og nøgler bliver gemt som almindelig tekst.</b><br><br>Det er praktisk, hvis du vil have hurtigere opstart på personlige enheder, men det mindsker sikkerheden, hvis din enhed bliver væk eller stjålet.
security-disable-enter-pin = Indtast PIN
security-disable-enter-password = Indtast adgangskode
security-disable-lead-pin = Indtast din PIN for at slå lokal kryptering fra.
security-disable-lead-password = Indtast din adgangskode for at slå lokal kryptering fra.
security-disabling = Deaktiverer kryptering
security-disabled = Kryptering deaktiveret
security-disable-failed = Dekryptering mislykkedes
security-disable-failed-text = Kunne ikke deaktivere kryptering: { $error }

security-current-pin = Indtast nuværende PIN
security-current-password = Indtast nuværende adgangskode
security-current-lead-pin = Indtast din nuværende PIN for at fortsætte.
security-current-lead-password = Indtast din nuværende adgangskode for at fortsætte.
security-change-pin = Skift PIN
security-change-password = Skift adgangskode
security-change-text = Vælg en ny sikkerhedstype og ny legitimation.
security-changing = Skifter legitimation
security-changed = Oplåsningsmetode opdateret
security-change-failed = Nøgleskift mislykkedes
security-change-failed-text = Kunne ikke skifte legitimation: { $error }

security-preparing = Forbereder...
security-phase-decrypting = Dekrypterer beskeder... { $done } / { $total }
security-phase-encrypting = Krypterer beskeder... { $done } / { $total }
security-phase-rekeying = Krypterer beskeder igen... { $done } / { $total }
security-phase-finalizing = Gør klar...
security-dont-close = Luk ikke appen under denne proces

security-keys-ask = Vis private nøgler?
security-keys-title = Dine nøgler
security-keys-enter = Vis private nøgler
security-keys-lead-pin = Indtast din PIN for at vise dine nøgler.
security-keys-lead-password = Indtast din adgangskode for at vise dine nøgler.
security-keys-transfer = Log ind på en anden enhed
security-keys-transfer-hint = Hvis du vil bruge Vector på en anden enhed, så brug <b>{ $button }</b> i stedet. Det er hurtigere, og dine nøgler forlader aldrig denne enhed i en form, som andre kan læse.
security-keys-warning = Vis kun dine nøgler for at lave en offline backup eller bruge dem i en anden Nostr-app. Alle, der ser dem, kan læse dine beskeder og handle som dig.
security-keys-proceed = Vis nøgler alligevel
security-keys-lead = Dine nøgler er din konto. Alle, der har dem, kan læse dine beskeder og skrive som dig. <b>Skriv dem ned offline, og del dem aldrig.</b>
security-keys-seed = Gendannelsesfrase
security-keys-nsec = Privat nøgle
security-keys-copy = Kopiér
security-keys-reveal = Tryk for at vise
security-keys-done = Færdig
security-keys-moving = Skal du flytte til en anden enhed? Log ind der med en kode i stedet
security-export-failed = Eksport mislykkedes

security-migration-running = En migrering er allerede i gang
security-wait-for-change = Vent, til krypteringsændringen er færdig
security-not-enabled = Lokal kryptering er ikke aktiveret
security-already-enabled = Kryptering er allerede aktiveret
security-account-changed = Kontoen blev ændret, intet blev ændret
security-export-external = Dette er en konto med ekstern signer. Din identitetsnøgle ligger på din signer-app, aldrig på denne enhed, så der er intet at eksportere her.
security-export-account-changed = Kontoen blev ændret, så intet blev eksporteret

security-rekey-starting = Starter...
security-rekey-keep-open = Luk ikke appen under denne proces

security-biometric-offer-title = Beskyt med biometri?
security-biometric-offer-text = Lås Vector op med dit fingeraftryk, ansigt eller enhedens PIN. Ingen Vector-PIN at huske.<br><br>Vælg Annullér for at angive en PIN eller adgangskode i stedet.
security-use-biometrics = Brug biometri
security-biometric-warning-title = Før du fortsætter
security-biometric-warning-text = Vector bliver beskyttet af din enheds skærmlås: fingeraftryk, ansigt eller enhedens PIN.<br><br><b>Fjern ikke din telefons skærmlås, uden først at deaktivere lokal kryptering i Vector</b>, ellers mister denne enhed adgangen til sine krypterede data, og du skal logge ind med dine nøgler igen.<br><br>Det er altid sikkert at skifte din PIN eller tilføje fingeraftryk.
security-biometric-rejected = Biometrihardwaren afviste nøglen, prøv igen
security-biometric-failed = Kunne ikke aktivere biometri
security-switch-credential-title = Skift til PIN eller adgangskode
security-switch-credential-text = Vælg den legitimation, der låser Vector op fra nu af. Der er ingen gendannelse, hvis du glemmer den!
security-switch-biometric-lead-pin = Indtast din nuværende PIN for at skifte til biometrisk oplåsning.
security-switch-biometric-lead-password = Indtast din nuværende adgangskode for at skifte til biometrisk oplåsning.
security-now-biometric = Låser nu op med biometri
security-switch-failed = Kunne ikke skifte
