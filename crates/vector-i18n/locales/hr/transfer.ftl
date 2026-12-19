### Slanje ovog računa na drugi uređaj

## Odobravanje prijenosa PIN-om ili lozinkom

transfer-approve-title = Odobri prijenos
transfer-approve-pin = Unesi svoj PIN da pošalješ ovaj račun na novi uređaj.
transfer-approve-password = Unesi svoju lozinku da pošalješ ovaj račun na novi uređaj.

## Naslov kartice u svakom koraku

transfer-title-match = Provjeri broj
transfer-title-approve = Prijava na novom uređaju?
transfer-title-finishing = Prijava
transfer-title-sent = Poslano
transfer-title-done = Sve je spremno
transfer-title-stopped = Prijenos je zaustavljen
transfer-title-send = Prijava na drugom uređaju
transfer-title-receive = Prijava s drugim uređajem

## Skeniranje koda s drugog uređaja

transfer-pick-lead = Na uređaju na kojem si prijavljen otvori Postavke i odaberi Prijava na drugom uređaju. Zatim skeniraj QR kod koji prikaže.
transfer-scan = Skeniraj QR kod
transfer-text-instead = Umjesto toga koristi tekstualni kod
transfer-scan-other-instead = Umjesto toga skeniraj drugi uređaj
transfer-scan-instead = Umjesto toga skeniraj

## Prikaz koda

transfer-unnamed = Račun bez imena
transfer-code-lead-send = Na novom uređaju dodirni Prijava, zatim Prijava s drugim uređajem, pa skeniraj ovo ili upiši kod.
transfer-code-lead-receive = Na uređaju na kojem si prijavljen otvori Postavke i odaberi Prijava na drugom uređaju, zatim skeniraj ovo ili upiši kod.
transfer-copy = Kopiraj
transfer-code-copied = Kod kopiran
transfer-expires = Istječe za { $clock }
transfer-expired = Isteklo
transfer-new-code = Dohvati novi kod
transfer-type-instead = Umjesto toga upiši kod s drugog uređaja

## Upisivanje koda

transfer-enter-lead = Upiši kod prikazan na tvom drugom uređaju. To je broj i tri riječi.
transfer-connect = Poveži
transfer-connecting = Povezivanje…
transfer-show-instead = Umjesto toga prikaži kod na ovom uređaju

## Podudaranje broja

transfer-match-lead = Na svom drugom uređaju upiši ovaj broj da odobriš.
transfer-signing-in-as = Prijava kao
transfer-approve-warning = Drugom uređaju daješ potpunu, trajnu kontrolu nad ovim računom. <b>Nastavi samo ako upravo postavljaš vlastiti uređaj.</b> Vector nikad ne traži ovo radi provjere, otključavanja ili pridruživanja bilo čemu.
transfer-number-label = Broj prikazan na novom uređaju
transfer-approve = Odobri
transfer-deny = Odbij
transfer-wrong-number = { $count ->
    [one] To nije broj na novom uređaju. Preostao je { $count } pokušaj.
    [few] To nije broj na novom uređaju. Preostala su { $count } pokušaja.
   *[other] To nije broj na novom uređaju. Preostalo je { $count } pokušaja.
}

## Slanje i završetak

transfer-sending = Slanje tvog računa…
transfer-sent-unconfirmed = Tvoj račun je na putu. Provjeri novi uređaj da dovršiš prijavu.
transfer-sent = Tvoj novi uređaj se prijavljuje. Tvoji chatovi i zajednice sinkronizirat će se tamo sami.
transfer-done = Gotovo
transfer-signing-in = Prijava…
transfer-try-again = Pokušaj ponovno

## Kad se zaustavi

transfer-stopped-early = Prijenos je zaustavljen prije početka
transfer-ended = Prijenos je završen
transfer-stopped = Prijenos je zaustavljen.
transfer-arrival-expired = Račun koji je stigao je istekao. Počni ispočetka.
transfer-finish-failed = Prijava nije dovršena: { $error }

## Zašto je prijenos računa odbijen

transfer-not-waiting = Prijenos više ne čeka odobrenje
transfer-signer-account = Ključ ovog računa nalazi se u tvojoj aplikaciji potpisnika, pa odavde nema što poslati. Na drugom uređaju prijavi se svojim potpisnikom.
transfer-sign-in-first = Prvo se prijavi
transfer-account-changed = Račun se promijenio, pa ništa nije poslano
transfer-key-mismatch = Ključ spremljen na ovom uređaju ne odgovara računu, pa ništa nije poslano
