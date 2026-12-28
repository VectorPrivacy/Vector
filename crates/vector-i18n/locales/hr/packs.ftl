### Emoji paketi: izbornik paketa te izrada i uređivanje paketa.

## Izbornik paketa u biraču emojija

packs-share = Podijeli paket
packs-edit = Uredi paket
packs-remove = Ukloni paket

## Izbornik emojija pri izradi paketa

packs-emoji-rename = Preimenuj emoji
packs-emoji-delete = Izbriši emoji

## Dodavanje i uklanjanje paketa

packs-remove-failed = Paket se nije mogao ukloniti
packs-add-failed = Paket se nije mogao dodati
packs-equipped = Paket je aktiviran
packs-full-title = Mjesta za pakete su popunjena!
packs-full-text = Vector podržava do { $max } aktiviranih paketa. Ukloni jedan da dodaš drugi.
packs-full-hint = Prvo ukloni paket.

## Izrada ili uređivanje paketa. Pogreška prikazuje mali redak iznad naslova, zatim naslov,
## zatim pojedinosti. Gumbi se prikazuju velikim slovima.

packs-name-placeholder = Naziv paketa
packs-save = Spremi paket
packs-upload = Prenesi emoji
packs-upload-drop = ili ispusti datoteke, mapu ili zip
packs-upload-many = odaberi više njih ili zip
packs-upload-full = Dosegnut maksimum od { $max }
packs-icon-gone = Ova ikona paketa više nije dostupna (možda je izbrisana).
packs-emoji-gone = Ovaj emoji više nije dostupan (možda je izbrisan).
packs-got-it = Razumijem
packs-try-again = Pokušaj ponovno
packs-error-title = Pokušaj ponovno.
packs-skip = Preskoči
packs-discard = Odbaci
packs-delete = Izbriši

## Imenovanje emojija

packs-name-title = Imenuj ovaj emoji
packs-shortcode-rules = Samo slova, brojevi i podcrte.
packs-name-progress = { $done } od { $total }
packs-shortcode-used = :{ $shortcode }: već se koristi u ovom paketu.
packs-shortcode-taken = Ups! Naziv je već zauzet!
packs-shortcode-taken-text = :{ $shortcode }: već koristi drugi emoji u ovom paketu. Odaberi drugi naziv.
packs-shortcode-taken-title = Dvostruka kratica.

## Dodavanje slika

packs-crop-failed = Ups! Obrezivanje nije uspjelo!
packs-too-big = Ups! Prekoračena veličina datoteke!
packs-too-big-text = Ova se slika nije mogla smanjiti ispod 256 KB. Pokušaj s manjom ili jednostavnijom.
packs-crop-too-big = Ups! Prevelika nakon obrezivanja!
packs-crop-too-big-text = Obrezivanjem u kvadrat slika je ponovno kodirana preko ograničenja od 256 KB. Pokušaj s već kvadratnom verzijom ili je malo smanji prije dodavanja.
packs-crop-too-big-title = Obrezivanje ju je preteglo.
packs-bad-format = Ups! Nepodržan format!
packs-bad-format-text = Koristi PNG, JPG, GIF ili WebP.
packs-unreadable = Ups! Nije se moglo pročitati!
packs-unreadable-text = { $count ->
    [one] Ta se slika nije mogla uvesti. Pokušaj PNG, JPG, GIF ili WebP.
    [few] { $count } slike nisu se mogle uvesti. Pokušaj PNG, JPG, GIF ili WebP.
   *[other] { $count } slika nije se moglo uvesti. Pokušaj PNG, JPG, GIF ili WebP.
}
packs-unreadable-title = Nepodržana slika.

## Emoji koji se više ne može koristiti

packs-emoji-large = Ups! Emoji je prevelik!
packs-emoji-large-text = Ovaj emoji premašuje ograničenje od 1 MB pa se ne može koristiti. Komprimiraj ga ispod 1 MB, zatim izbriši ovaj i prenesi manju verziju.
packs-emoji-large-title = Komprimiraj i ponovno prenesi.
packs-emoji-unavailable = Ups! Emoji nije dostupan!
packs-emoji-unavailable-text = Ovaj emoji je izbrisao njegov host. Ponovni prijenos to će riješiti: izbriši ovaj emoji, zatim ga ponovno prenesi.
packs-emoji-unavailable-title = Izbriši ga i ponovno prenesi.

## Spremanje

packs-need-emoji = Ups! Prvo dodaj emoji!
packs-need-emoji-text = Paket treba barem jedan emoji. Dodaj jedan da ga spremiš ili ga izbriši da odbaciš nacrt.
packs-need-name = Ups! Prvo imenuj paket!
packs-need-name-text = Daj mu naziv da ga spremiš ili ga izbriši da odbaciš nacrt.
packs-need-shortcodes = Ups! Tvoji emojiji trebaju nazive!
packs-need-shortcodes-text = Daj svakom emojiju naziv, zatim spremi.
packs-save-failed = Paket se nije mogao spremiti
packs-save-failed-text = Tvoji emojiji su sigurni, ništa nije izgubljeno. Prijenos nije završen (obično prolazna mrežna greška). Dodirni Gotovo za ponovni pokušaj.
packs-save-failed-title = Tvoj napredak je siguran.

## Odbacivanje ili brisanje paketa

packs-discard-title = Odbaciti ovaj paket?
packs-discard-text = Ovaj paket nikad nije spremljen. Emojiji koje si dodao bit će izgubljeni.
packs-delete-title = Izbrisati ovaj paket?
packs-delete-text = Ovom se radnjom trajno uklanjaju datoteke emojija s tvojih medijskih poslužitelja i paket s Nostra. Ova se radnja ne može poništiti.
packs-deleting = Brisanje paketa
packs-deleting-files = { $count ->
    [one] Uklanjanje { $count } datoteke s medijskih poslužitelja…
    [few] Uklanjanje { $count } datoteke s medijskih poslužitelja…
   *[other] Uklanjanje { $count } datoteka s medijskih poslužitelja…
}
packs-deleting-nostr = Uklanjanje s Nostra…
packs-deleting-emoji = Brisanje emojija { $done } od { $total } s medijskih poslužitelja…
packs-deleting-icon = Brisanje ikone paketa ({ $done } od { $total })…
packs-deleting-orphans = { $count ->
    [one] Čišćenje { $count } zaostale datoteke…
    [few] Čišćenje { $count } zaostale datoteke…
   *[other] Čišćenje { $count } zaostalih datoteka…
}
packs-deleting-pack = Uklanjanje paketa s Nostra…

## Kartica paketa i pojedinosti

packs-loading = Učitavanje paketa…
packs-unavailable = Paket nije dostupan
packs-fetch-failed = Dohvaćanje nije uspjelo
packs-untitled = Bez naziva
packs-empty = Prazan paket
packs-removing = Uklanjanje…
packs-adding = Dodavanje…
packs-card-remove = Ukloni
packs-add-pack = Dodaj paket
packs-copy-share-link = Kopiraj poveznicu za dijeljenje
packs-details-count = { $count ->
    [one] <b>{ $count }</b> emoji
    [few] <b>{ $count }</b> emojija
   *[other] <b>{ $count }</b> emojija
}
packs-emoji-count = { $count ->
    [one] { $count } emoji
    [few] { $count } emojija
   *[other] { $count } emojija
}

## Zašto se emoji ili paket nije mogao prenijeti

packs-image-unreadable = Slika se nije mogla pročitati (nepodržana ili oštećena datoteka)
packs-file-too-large = Datoteka je { $size } KB, maksimum je { $max } KB.
packs-file-empty = Datoteka je prazna.
packs-no-media-servers = Nisu postavljeni Blossom poslužitelji.
packs-needs-emoji = Paket treba barem jedan emoji.
packs-import-title = Uvoz emojija
packs-import-reading = Čitanje tvojih slika…
packs-import-count = Odabrano: { $count }, slobodnih mjesta: { $room }
packs-import-fill = Ispuni kvadrat
packs-import-keep = Zadrži kadar
packs-import-upload = { $count ->
    [one] Prenesi { $count } emoji
    [few] Prenesi { $count } emojija
   *[other] Prenesi { $count } emojija
}
packs-import-over = { $over ->
    [one] { $over } emoji previše za ovaj paket.
    [few] { $over } emojija previše za ovaj paket.
   *[other] { $over } emojija previše za ovaj paket.
}
packs-import-trim = Izostavi višak
packs-import-skipped = { $count ->
    [one] Preskočena je { $count } datoteka koja nije slika.
    [few] Preskočene su { $count } datoteke koje nisu slike.
   *[other] Preskočeno je { $count } datoteka koje nisu slike.
}
packs-import-cut = Uzete su samo prve slike: { $max }.
packs-import-bad-zip = Zip se nije mogao otvoriti ili je prevelik.
packs-import-empty = Ondje nema slika.
packs-import-hint = Odaberi emoji da ga preimenuješ ili izrežeš.
packs-import-crop = Izreži
packs-import-uncrop = Poništi izrezivanje
packs-import-remove = Ukloni
packs-import-renamed = Taj je naziv zauzet, pa je dodan broj.
packs-import-wide = Ova je slika vrlo široka ili visoka, pa može izgledati sitno.
packs-import-duplicate = Dva emojija ne mogu imati isti naziv.
packs-import-unreadable = Ova se slika nije mogla pročitati.
packs-import-too-large = Ova je slika prevelika za učitavanje.
packs-import-too-long = Ova animacija ima previše sličica.
packs-import-too-big = I nakon smanjivanja veća je od 256 KB. Pokušaj je izrezati.
packs-import-left-out = { $count ->
    [one] { $count } slika ne može se upotrijebiti i bit će izostavljena.
    [few] { $count } slike ne mogu se upotrijebiti i bit će izostavljene.
   *[other] { $count } slika ne može se upotrijebiti i bit će izostavljeno.
}
packs-retry = { $count ->
    [one] Ponovi { $count } prijenos
    [few] Ponovi { $count } prijenosa
   *[other] Ponovi { $count } prijenosa
}
packs-upload-partial = Nisu preneseni emojiji: { $failed } od { $total }. Ostali su spremljeni ovdje: ponovi da dovršiš paket.
