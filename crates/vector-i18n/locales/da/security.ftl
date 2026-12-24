### da: machine-drafted, awaiting review by native speakers.
security-pin = PIN
security-password = Adgangskode
security-pin-desc = En kode på 6 cifre. Hurtig og nem.
security-password-desc = En adgangskode med tekst. Mere sikker, men langsommere at indtaste.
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

security-enable-title = Slå kryptering til
security-enable-text = Vælg, hvordan dine lokale data skal beskyttes. Du kan ikke komme ind igen, hvis du glemmer koden!
security-enabling = Aktiverer kryptering
security-enabled = Kryptering aktiveret
security-enable-failed = Kunne ikke kryptere
security-enable-failed-text = Kunne ikke aktivere kryptering: { $error }

security-disable-title = Vil du slå kryptering fra?
security-disable-text = Alle dine lokale data bliver dekrypteret, og PIN-beskyttelsen fjernes.<br><br><b>Dine beskeder og nøgler gemmes som almindelig tekst.</b><br><br>Så starter appen hurtigere på en personlig enhed, men sikkerheden er dårligere, hvis enheden bliver væk eller stjålet.
security-disable-enter-pin = Indtast PIN
security-disable-enter-password = Indtast adgangskode
security-disable-lead-pin = Indtast din PIN for at slå lokal kryptering fra.
security-disable-lead-password = Indtast din adgangskode for at slå lokal kryptering fra.
security-disabling = Deaktiverer kryptering
security-disabled = Kryptering deaktiveret
security-disable-failed = Kunne ikke dekryptere
security-disable-failed-text = Kunne ikke deaktivere kryptering: { $error }

security-current-pin = Indtast nuværende PIN
security-current-password = Indtast nuværende adgangskode
security-current-lead-pin = Indtast din nuværende PIN for at fortsætte.
security-current-lead-password = Indtast din nuværende adgangskode for at fortsætte.
security-change-pin = Skift PIN
security-change-password = Skift adgangskode
security-change-text = Vælg en ny oplåsningsmetode og en ny kode.
security-changing = Skifter oplåsningsmetode
security-changed = Oplåsningsmetode opdateret
security-change-failed = Kunne ikke skifte nøgle
security-change-failed-text = Kunne ikke skifte oplåsningsmetode: { $error }

security-preparing = Gør klar...
security-phase-decrypting = Dekrypterer beskeder... { $done } / { $total }
security-phase-encrypting = Krypterer beskeder... { $done } / { $total }
security-phase-rekeying = Krypterer beskeder igen... { $done } / { $total }
security-phase-finalizing = Gør det sidste færdigt...
security-dont-close = Luk ikke appen imens

security-keys-ask = Vil du vise dine private nøgler?
security-keys-title = Dine nøgler
security-keys-enter = Vis private nøgler
security-keys-lead-pin = Indtast din PIN for at vise dine nøgler.
security-keys-lead-password = Indtast din adgangskode for at vise dine nøgler.
security-keys-transfer = Log ind på en anden enhed
security-keys-transfer-hint = Hvis du vil bruge Vector på en anden enhed, så brug <b>{ $button }</b> i stedet. Det er hurtigere, og dine nøgler forlader aldrig denne enhed i en form, som andre kan læse.
security-keys-warning = Vis kun dine nøgler, hvis du vil skrive dem ned som backup eller bruge dem i en anden Nostr-app. Alle, der ser dem, kan læse dine beskeder og udgive sig for at være dig.
security-keys-proceed = Vis nøgler alligevel
security-keys-lead = Dine nøgler er din konto. Alle, der har dem, kan læse dine beskeder og skrive som dig. <b>Skriv dem ned på papir, og del dem aldrig.</b>
security-keys-seed = Gendannelsesfrase
security-keys-nsec = Privat nøgle
security-keys-copy = Kopiér
security-keys-reveal = Tryk for at vise
security-keys-done = Færdig
security-keys-moving = Skal du flytte til en anden enhed? Log ind på den med en kode i stedet
security-export-failed = Kunne ikke eksportere

security-migration-running = En ændring er allerede i gang
security-wait-for-change = Vent, til ændringen af krypteringen er færdig
security-not-enabled = Lokal kryptering er ikke slået til
security-already-enabled = Kryptering er allerede slået til
security-account-changed = Kontoen blev skiftet, så intet blev ændret
security-export-external = Denne konto bruger en ekstern signer. Din identitetsnøgle ligger i din signer-app, aldrig på denne enhed, så der er ikke noget at eksportere her.
security-export-account-changed = Kontoen blev skiftet, så intet blev eksporteret

security-rekey-starting = Starter...
security-rekey-keep-open = Luk ikke appen imens

security-biometric-offer-title = Vil du beskytte med biometri?
security-biometric-offer-text = Lås Vector op med fingeraftryk, ansigt eller enhedens PIN, så du ikke skal huske en PIN til Vector.<br><br>Vælg Annullér for at bruge en PIN eller adgangskode i stedet.
security-use-biometrics = Brug biometri
security-biometric-warning-title = Før du fortsætter
security-biometric-warning-text = Vector bliver beskyttet af enhedens skærmlås: fingeraftryk, ansigt eller enhedens PIN.<br><br><b>Fjern ikke telefonens skærmlås uden først at slå lokal kryptering fra i Vector</b>. Ellers mister enheden adgangen til sine krypterede data, og du skal logge ind med dine nøgler igen.<br><br>Du kan altid trygt skifte din PIN eller tilføje fingeraftryk.
security-biometric-rejected = Enhedens sikkerhedschip afviste nøglen, prøv igen
security-biometric-failed = Kunne ikke slå biometri til
security-switch-credential-title = Skift til PIN eller adgangskode
security-switch-credential-text = Vælg, hvad der skal låse Vector op fra nu af. Du kan ikke komme ind igen, hvis du glemmer koden!
security-switch-biometric-lead-pin = Indtast din nuværende PIN for at skifte til biometrisk oplåsning.
security-switch-biometric-lead-password = Indtast din nuværende adgangskode for at skifte til biometrisk oplåsning.
security-now-biometric = Vector låses nu op med biometri
security-switch-failed = Kunne ikke skifte
