### Riječi i redovi koje dijeli mnogo zaslona.

## Gumbi u skočnim prozorima

dialog-okay = U redu
dialog-confirm = Potvrdi
dialog-cancel = Odustani
dialog-close = Zatvori
dialog-open = Otvori
dialog-rename = Preimenuj
dialog-save = Spremi
dialog-shift-skip = Savjet: drži Shift dok klikaš da preskočiš ovu potvrdu.

## Naslovna traka prozora

window-minimize = Minimiziraj
window-restore = Vrati
window-maximize = Maksimiziraj
window-close = Zatvori
help = Pomoć

## Prikazuje se kad odgovor na radnju nikad nije stigao jer se pozadinski dio aplikacije zaustavio

backend-stopped = Pozadinski dio se zaustavio

## Obavijesti nakon što je nešto u međuspremniku

copied = Kopirano
copied-link = Poveznica kopirana
copied-clipboard = Kopirano u međuspremnik
copied-app-link = Poveznica aplikacije kopirana
copy-link = Kopiraj poveznicu
save-failed = Spremanje nije uspjelo

## Napredak preuzimanja

progress-mb = { NUMBER($done, minimumFractionDigits: 1, maximumFractionDigits: 1) }/{ NUMBER($total, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB

## Prikazuje se kad je radnja prekinuta prije završetka

cancelled = Otkazano

## Rezervirani tekst u polju za pretraživanje

search = Traži

## Kopiranje ID-a, u naprednom načinu: redak izbornika, a .done je obavijest nakon kopiranja

copy-id-message = Kopiraj ID poruke
    .done = ID poruke kopiran
copy-id-user = Kopiraj ID korisnika
    .done = ID korisnika kopiran
copy-id-role = Kopiraj ID uloge
    .done = ID uloge kopiran
copy-id-community = Kopiraj ID zajednice
    .done = ID zajednice kopiran
copy-id-channel = Kopiraj ID kanala
    .done = ID kanala kopiran

## Duljine vremena, za izbore poput isteka

time-seconds = { $count ->
    [one] { $count } sekunda
    [few] { $count } sekunde
   *[other] { $count } sekundi
}
time-minutes = { $count ->
    [one] { $count } minuta
    [few] { $count } minute
   *[other] { $count } minuta
}
time-hours = { $count ->
    [one] { $count } sat
    [few] { $count } sata
   *[other] { $count } sati
}
time-days = { $count ->
    [one] { $count } dan
    [few] { $count } dana
   *[other] { $count } dana
}
time-weeks = { $count ->
    [one] { $count } tjedan
    [few] { $count } tjedna
   *[other] { $count } tjedana
}

## Kratki oblik odbrojavanja

countdown-days = { $days } d { $hours } h
countdown-hours = { $hours } h { $minutes } min

## Prebacivač Glavnog izbornika

main-menu-pin = Prikvači na Glavni izbornik
main-menu-unpin = Otkvači

## Brojevi

percent = { $value }%

## Spajanje imena

either = { $first } ili { $second }

## Zamjenska imena

community-unnamed = Zajednica

## Vrste datoteka u sistemskom odabiru datoteka

picker-filter-images = Slike
picker-filter-image = Slika
picker-filter-audio = Audiodatoteke
picker-filter-program = Programi
picker-filter-files = Datoteke
select-search = Pretraži
select-no-match = Nema rezultata

## Vector Web: skriveni gumb, prvi na stranici, koji pronalazi čitač zaslona.

a11y-web-enable = Uključi podršku za čitač zaslona
