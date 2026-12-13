### sv: machine-drafted, awaiting review by native speakers.

security-pin = PIN-kod

security-password = Lösenord

security-pin-desc = En 6-siffrig kod. Snabbt och smidigt.

security-password-desc = Ett textlösenord. Säkrare, men långsammare att skriva.

security-continue = Fortsätt

security-checking-pin = Kontrollerar din PIN-kod…

security-checking-password = Kontrollerar ditt lösenord…

security-incorrect-pin = Fel PIN-kod, försök igen.

security-incorrect-password = Fel lösenord, försök igen.

security-locked-minutes = För många felaktiga försök. Försök igen om { $count } min.

security-locked-seconds = För många felaktiga försök. Försök igen om { $count } s.

security-verify-failed = Det gick inte att verifiera

security-pin-rules = Ange en 6-siffrig PIN-kod.

security-password-rules = Ange ett lösenord (minst 4 tecken).

security-password-short = För kort. Använd minst 4 tecken.

security-create-pin = Skapa PIN-kod

security-create-password = Skapa lösenord

security-confirm-pin = Bekräfta PIN-kod

security-confirm-password = Bekräfta lösenord

security-reenter-pin = Ange din PIN-kod igen.

security-reenter-password = Ange ditt lösenord igen.

security-mismatch-pin = PIN-koderna stämde inte överens. Försök igen.

security-mismatch-password = Lösenorden stämde inte överens. Försök igen.

security-enable-title = Ställ in kryptering

security-enable-text = Välj hur du vill skydda dina lokala data. Det går inte att återställa om du glömmer!

security-enabling = Aktiverar kryptering

security-enabled = Kryptering aktiverad

security-enable-failed = Krypteringen misslyckades

security-enable-failed-text = Det gick inte att aktivera kryptering: { $error }

security-disable-title = Inaktivera kryptering?

security-disable-text = Detta dekrypterar alla dina lokala data och tar bort PIN-skyddet.<br><br><b>Dina meddelanden och nycklar lagras som ren text.</b><br><br>Det är användbart för snabbare appstart på personliga enheter, men minskar säkerheten om din enhet tappas bort eller stjäls.

security-disable-enter-pin = Ange PIN-kod

security-disable-enter-password = Ange lösenord

security-disable-lead-pin = Ange din PIN-kod för att stänga av lokal kryptering.

security-disable-lead-password = Ange ditt lösenord för att stänga av lokal kryptering.

security-disabling = Inaktiverar kryptering

security-disabled = Kryptering inaktiverad

security-disable-failed = Dekrypteringen misslyckades

security-disable-failed-text = Det gick inte att inaktivera kryptering: { $error }

security-current-pin = Ange nuvarande PIN-kod

security-current-password = Ange nuvarande lösenord

security-current-lead-pin = Ange din nuvarande PIN-kod för att fortsätta.

security-current-lead-password = Ange ditt nuvarande lösenord för att fortsätta.

security-change-pin = Ändra PIN-kod

security-change-password = Ändra lösenord

security-change-text = Välj en ny säkerhetstyp och ny inloggningsuppgift.

security-changing = Ändrar inloggningsuppgift

security-changed = Upplåsningsmetoden uppdaterad

security-change-failed = Omnyckling misslyckades

security-change-failed-text = Det gick inte att ändra inloggningsuppgiften: { $error }

security-preparing = Förbereder...

security-phase-decrypting = Dekrypterar meddelanden... { $done } / { $total }

security-phase-encrypting = Krypterar meddelanden... { $done } / { $total }

security-phase-rekeying = Krypterar om meddelanden... { $done } / { $total }

security-phase-finalizing = Slutför...

security-dont-close = Stäng inte appen under den här processen

security-keys-ask = Visa privata nycklar?

security-keys-title = Dina nycklar

security-keys-enter = Visa privata nycklar

security-keys-lead-pin = Ange din PIN-kod för att visa dina nycklar.

security-keys-lead-password = Ange ditt lösenord för att visa dina nycklar.

security-keys-transfer = Logga in på en annan enhet

security-keys-transfer-hint = Om du vill använda Vector på en annan enhet, använd <b>{ $button }</b> i stället. Det går snabbare, och dina nycklar lämnar aldrig den här enheten i en form som någon annan kan läsa.

security-keys-warning = Visa bara dina nycklar för att säkerhetskopiera dem offline eller för att använda dem i en annan Nostr-app. Den som ser dem kan läsa dina meddelanden och agera som dig.

security-keys-proceed = Visa nycklar ändå

security-keys-lead = Dina nycklar är ditt konto. Alla som har dem kan läsa dina meddelanden och skriva som dig. <b>Skriv ner dem offline och dela dem aldrig.</b>

security-keys-seed = Seed-fras

security-keys-nsec = Privat nyckel

security-keys-copy = Kopiera

security-keys-reveal = Tryck för att visa

security-keys-done = Klar

security-keys-moving = Byter du enhet? Logga in där med en kod istället

security-export-failed = Exporten misslyckades

security-migration-running = En migrering pågår redan

security-wait-for-change = Vänta tills krypteringsändringen är klar

security-not-enabled = Lokal kryptering är inte aktiverad

security-already-enabled = Kryptering är redan aktiverad

security-account-changed = Kontot ändrades, inget ändrades

security-export-external = Det här är ett konto med extern signerare. Din identitetsnyckel finns i din signeringsapp, aldrig på den här enheten, så det finns inget att exportera här.

security-export-account-changed = Kontot ändrades, så inget exporterades

security-rekey-starting = Startar...

security-rekey-keep-open = Stäng inte appen under den här processen

security-biometric-offer-title = Skydda med biometri?

security-biometric-offer-text = Lås upp Vector med ditt fingeravtryck, ansikte eller enhets-PIN. Ingen Vector-PIN att komma ihåg.<br><br>Välj Avbryt för att ange en PIN-kod eller ett lösenord istället.

security-use-biometrics = Använd biometri

security-biometric-warning-title = Innan du fortsätter

security-biometric-warning-text = Vector skyddas av enhetens skärmlås: fingeravtryck, ansikte eller enhets-PIN.<br><br><b>Ta inte bort telefonens skärmlås utan att först inaktivera lokal kryptering i Vector</b>, annars förlorar den här enheten åtkomsten till sina krypterade data och du måste logga in med dina nycklar igen.<br><br>Att ändra din PIN-kod eller lägga till fingeravtryck är alltid säkert.

security-biometric-rejected = Biometrihårdvaran avvisade nyckeln, försök igen

security-biometric-failed = Det gick inte att aktivera biometri

security-switch-credential-title = Byt till PIN-kod eller lösenord

security-switch-credential-text = Välj den inloggningsuppgift som låser upp Vector från och med nu. Det går inte att återställa om du glömmer den!

security-switch-biometric-lead-pin = Ange din nuvarande PIN-kod för att byta till biometrisk upplåsning.

security-switch-biometric-lead-password = Ange ditt nuvarande lösenord för att byta till biometrisk upplåsning.

security-now-biometric = Låser nu upp med biometri

security-switch-failed = Det gick inte att byta
