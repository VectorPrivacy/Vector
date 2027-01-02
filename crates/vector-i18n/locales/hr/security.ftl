### Lokalno šifriranje (PIN ili lozinka) i prikaz tvojih privatnih ključeva.

## Dva načina zaštite lokalnih podataka. PIN i Lozinka su naslovi pločica; opisi su ispod njih.

security-pin = PIN
security-password = Lozinka
security-pin-desc = 6-znamenkasti kod. Brzo i praktično.
security-password-desc = Tekstualna lozinka. Sigurnija, ali sporija za upis.
security-continue = Nastavi

## Provjera upisanog PIN-a ili lozinke. Svaka dolazi u obliku za PIN i za lozinku.

security-checking-pin = Provjera tvog PIN-a…
security-checking-password = Provjera tvoje lozinke…
security-incorrect-pin = Neispravan PIN, pokušaj ponovno.
security-incorrect-password = Neispravna lozinka, pokušaj ponovno.
security-locked-minutes = Previše pogrešnih pokušaja. Pokušaj ponovno za { $count } min.
security-locked-seconds = Previše pogrešnih pokušaja. Pokušaj ponovno za { $count } s.
security-verify-failed = Provjera nije uspjela

## Odabir novog PIN-a ili lozinke

security-pin-rules = Upiši 6-znamenkasti PIN.
security-password-rules = Upiši lozinku (4+ znaka).
security-password-short = Prekratko. Koristi najmanje 4 znaka.
security-create-pin = Izradi PIN
security-create-password = Izradi lozinku
security-confirm-pin = Potvrdi PIN
security-confirm-password = Potvrdi lozinku
security-reenter-pin = Ponovno upiši svoj PIN.
security-reenter-password = Ponovno upiši svoju lozinku.
security-mismatch-pin = PIN-ovi se nisu podudarali. Pokušaj ponovno.
security-mismatch-password = Lozinke se nisu podudarale. Pokušaj ponovno.

## Uključivanje šifriranja

security-enable-title = Postavi šifriranje
security-enable-text = Odaberi kako zaštititi svoje lokalne podatke. Oporavka nema ako zaboraviš!
security-enabling = Uključivanje šifriranja
security-enabled = Šifriranje uključeno
security-enable-failed = Šifriranje nije uspjelo
security-enable-failed-text = Uključivanje šifriranja nije uspjelo: { $error }

## Isključivanje šifriranja

security-disable-title = Isključiti šifriranje?
security-disable-text = Ovo će dešifrirati sve tvoje lokalne podatke i ukloniti zaštitu PIN-om.<br><br><b>Tvoje poruke i ključevi bit će spremljeni kao običan tekst.</b><br><br>To je korisno za brže pokretanje aplikacije na osobnim uređajima, ali smanjuje sigurnost ako se uređaj izgubi ili ukrade.
security-disable-enter-pin = Upiši PIN
security-disable-enter-password = Upiši lozinku
security-disable-lead-pin = Upiši svoj PIN da isključiš lokalno šifriranje.
security-disable-lead-password = Upiši svoju lozinku da isključiš lokalno šifriranje.
security-disabling = Isključivanje šifriranja
security-disabled = Šifriranje isključeno
security-disable-failed = Dešifriranje nije uspjelo
security-disable-failed-text = Isključivanje šifriranja nije uspjelo: { $error }

## Promjena PIN-a ili lozinke

security-current-pin = Upiši trenutni PIN
security-current-password = Upiši trenutnu lozinku
security-current-lead-pin = Upiši svoj trenutni PIN za nastavak.
security-current-lead-password = Upiši svoju trenutnu lozinku za nastavak.
security-change-pin = Promijeni PIN
security-change-password = Promijeni lozinku
security-change-text = Odaberi novu vrstu zaštite i vjerodajnicu.
security-changing = Promjena vjerodajnice
security-changed = Način otključavanja ažuriran
security-change-failed = Ponovno šifriranje nije uspjelo
security-change-failed-text = Promjena vjerodajnice nije uspjela: { $error }

## Dok se podaci šifriraju ili dešifriraju

security-preparing = Priprema...
security-phase-decrypting = Dešifriranje poruka... { $done } / { $total }
security-phase-encrypting = Šifriranje poruka... { $done } / { $total }
security-phase-rekeying = Ponovno šifriranje poruka... { $done } / { $total }
security-phase-finalizing = Dovršavanje...
security-dont-close = Ne zatvaraj aplikaciju tijekom ovog postupka

## Prikaz tvojih privatnih ključeva

security-keys-ask = Prikazati privatne ključeve?
security-keys-title = Tvoji ključevi
security-keys-enter = Prikaži privatne ključeve
security-keys-lead-pin = Upiši svoj PIN da prikažeš svoje ključeve.
security-keys-lead-password = Upiši svoju lozinku da prikažeš svoje ključeve.
security-keys-transfer = Prijava na drugom uređaju
security-keys-transfer-hint = Za korištenje Vectora na drugom uređaju umjesto toga koristi <b>{ $button }</b>. Brže je, a tvoji ključevi nikad ne napuštaju ovaj uređaj u obliku koji bi itko drugi mogao pročitati.
security-keys-warning = Ključeve prikaži samo da ih izvanmrežno sigurnosno kopiraš ili da ih koristiš u drugoj Nostr aplikaciji. Tko ih vidi može čitati tvoje poruke i djelovati kao ti.
security-keys-proceed = Ipak prikaži ključeve
security-keys-lead = Tvoji ključevi su tvoj račun. Tko ih ima može čitati tvoje poruke i govoriti kao ti. <b>Zapiši ih izvanmrežno i nikad ih ne dijeli.</b>
security-keys-seed = Fraza za oporavak
security-keys-nsec = Privatni ključ
security-keys-copy = Kopiraj
security-keys-reveal = Dodirni za prikaz
security-keys-done = Gotovo
security-keys-moving = Prelaziš na drugi uređaj? Prijavi se tamo kodom
security-export-failed = Izvoz nije uspio

## Zašto je promjena šifriranja ili izvoz ključeva odbijen

security-migration-running = Migracija je već u tijeku
security-wait-for-change = Pričekaj da se promjena šifriranja završi
security-not-enabled = Lokalno šifriranje nije uključeno
security-already-enabled = Šifriranje je već uključeno
security-account-changed = Račun je promijenjen, ništa nije izmijenjeno
security-export-external = Ovo je račun s vanjskim potpisnikom. Tvoj identitetski ključ živi u aplikaciji potpisnika, nikad na ovom uređaju, pa ovdje nema što izvesti.
security-export-account-changed = Račun je promijenjen, pa ništa nije izvezeno

## Promjena načina šifriranja računa

security-rekey-starting = Pokretanje...
security-rekey-keep-open = Ne zatvaraj aplikaciju tijekom ovog postupka

## Otisak prsta ili zaključavanje zaslona telefona kao jedina vjerodajnica

security-biometric-offer-title = Zaštititi biometrijom?
security-biometric-offer-text = Otključaj Vector otiskom prsta, licem ili PIN-om uređaja. Nema Vectorova PIN-a za pamćenje.<br><br>Odaberi Odustani da umjesto toga postaviš PIN ili lozinku.
security-use-biometrics = Koristi biometriju
security-biometric-warning-title = Prije nego nastaviš
security-biometric-warning-text = Vector će biti zaštićen zaključavanjem zaslona tvog uređaja: otiskom prsta, licem ili PIN-om uređaja.<br><br><b>Ne uklanjaj zaključavanje zaslona telefona prije nego u Vectoru isključiš lokalno šifriranje</b>, inače ovaj uređaj gubi pristup svojim šifriranim podacima i morat ćeš se ponovno prijaviti svojim ključevima.<br><br>Promjena PIN-a ili dodavanje otisaka prstiju uvijek je sigurno.
security-biometric-rejected = Biometrijski hardver odbio je ključ, pokušaj ponovno
security-biometric-failed = Biometrija se nije mogla uključiti
security-switch-credential-title = Prijeđi na PIN ili lozinku
security-switch-credential-text = Odaberi vjerodajnicu koja će od sada otključavati Vector. Oporavka nema ako je zaboraviš!
security-switch-biometric-lead-pin = Upiši svoj trenutni PIN da prijeđeš na biometrijsko otključavanje.
security-switch-biometric-lead-password = Upiši svoju trenutnu lozinku da prijeđeš na biometrijsko otključavanje.
security-now-biometric = Sada se otključava biometrijom
security-switch-failed = Prelazak nije uspio
