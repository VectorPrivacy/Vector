### nb: machine-drafted, awaiting review by native speakers.
packs-share = Del pakke
packs-edit = Rediger pakke
packs-remove = Fjern pakke

packs-emoji-rename = Gi emojien nytt navn
packs-emoji-delete = Slett emoji

packs-remove-failed = Kunne ikke fjerne pakken
packs-add-failed = Kunne ikke legge til pakken
packs-equipped = Pakken er tatt i bruk
packs-full-title = Du har ikke plass til flere pakker!
packs-full-text = Du kan bruke maks { $max } pakker i Vector. Fjern én for å legge til en ny.
packs-full-hint = Fjern en pakke først.

packs-name-placeholder = Pakkenavn
packs-save = Lagre pakke
packs-upload = Last opp emoji
packs-upload-drop = eller slipp filer, en mappe eller en zip-fil her
packs-upload-many = velg flere, eller en zip-fil
packs-upload-full = Maks { $max } nådd
packs-icon-gone = Pakkeikonet er ikke lenger tilgjengelig (det kan være slettet).
packs-emoji-gone = Emojien er ikke lenger tilgjengelig (den kan være slettet).
packs-got-it = Greit
packs-try-again = Prøv igjen
packs-error-title = Prøv igjen.
packs-skip = Hopp over
packs-discard = Forkast
packs-delete = Slett

packs-name-title = Gi emojien et navn
packs-shortcode-rules = Bare bokstaver, tall og understreker.
packs-name-progress = { $done } av { $total }
packs-shortcode-used = :{ $shortcode }: er allerede i bruk i pakken.
packs-shortcode-taken = Ops! Navnet er tatt!
packs-shortcode-taken-text = :{ $shortcode }: brukes allerede av en annen emoji i pakken. Velg et annet navn.
packs-shortcode-taken-title = Kortkoden finnes fra før.

packs-crop-failed = Ops! Kunne ikke beskjære bildet!
packs-too-big = Ops! Filen er for stor!
packs-too-big-text = Bildet kunne ikke krympes til under 256 KB. Prøv et mindre eller enklere bilde.
packs-crop-too-big = Ops! For stort etter beskjæring!
packs-crop-too-big-text = Da bildet ble beskåret til en firkant, havnet det over grensen på 256 KB. Prøv et bilde som allerede er firkantet, eller krymp det litt før du legger det til.
packs-crop-too-big-title = Beskjæringen gjorde det for stort.
packs-bad-format = Ops! Formatet støttes ikke!
packs-bad-format-text = Bruk PNG, JPG, GIF eller WebP.
packs-unreadable = Ops! Kunne ikke lese filen!
packs-unreadable-text = { $count ->
    [one] Kunne ikke importere bildet. Prøv PNG, JPG, GIF eller WebP.
   *[other] Kunne ikke importere { $count } bilder. Prøv PNG, JPG, GIF eller WebP.
}
packs-unreadable-title = Bildet støttes ikke.

packs-emoji-large = Ops! Emojien er for stor!
packs-emoji-large-text = Emojien er større enn 1 MB og kan ikke brukes. Komprimer den til under 1 MB, slett denne og last opp den mindre versjonen.
packs-emoji-large-title = Komprimer og last opp på nytt.
packs-emoji-unavailable = Ops! Emojien er borte!
packs-emoji-unavailable-text = Serveren har slettet denne emojien. Slett den her og last den opp på nytt, så fungerer den igjen.
packs-emoji-unavailable-title = Slett den og last opp på nytt.

packs-need-emoji = Ops! Legg til en emoji først!
packs-need-emoji-text = En pakke må ha minst én emoji. Legg til en for å lagre pakken, eller slett den for å forkaste utkastet.
packs-need-name = Ops! Gi pakken et navn først!
packs-need-name-text = Gi den et navn for å lagre den, eller slett den for å forkaste utkastet.
packs-need-shortcodes = Ops! Emojiene dine må ha navn!
packs-need-shortcodes-text = Gi hver emoji et navn, og lagre så.
packs-save-failed = Kunne ikke lagre pakken
packs-save-failed-text = Emojiene dine er trygge, og ingenting gikk tapt. En opplasting ble ikke ferdig (som regel bare et kort nettverksproblem). Trykk på Ferdig for å prøve igjen.
packs-save-failed-title = Alt du har gjort, er trygt.

packs-discard-title = Forkaste denne pakken?
packs-discard-text = Denne pakken ble aldri lagret. Emojiene du la til går tapt.
packs-delete-title = Slette denne pakken?
packs-delete-text = Dette fjerner emojifilene fra medieserverne dine og pakken fra Nostr for godt. Det kan ikke angres.
packs-deleting = Sletter pakke
packs-deleting-files = { $count ->
    [one] Fjerner { $count } fil fra medieservere …
   *[other] Fjerner { $count } filer fra medieservere …
}
packs-deleting-nostr = Fjerner fra Nostr …
packs-deleting-emoji = Sletter emoji { $done } av { $total } fra medieservere …
packs-deleting-icon = Sletter pakkeikon ({ $done } av { $total }) …
packs-deleting-orphans = { $count ->
    [one] Rydder opp { $count } løs fil …
   *[other] Rydder opp { $count } løse filer …
}
packs-deleting-pack = Fjerner pakken fra Nostr …

packs-loading = Laster pakke …
packs-unavailable = Pakken er ikke tilgjengelig
packs-fetch-failed = Kunne ikke hente
packs-untitled = Uten navn
packs-empty = Tom pakke
packs-removing = Fjerner …
packs-adding = Legger til …
packs-card-remove = Fjern
packs-add-pack = Legg til pakke
packs-copy-share-link = Kopier delingslenke
packs-details-count = { $count ->
    [one] <b>{ $count }</b> emoji
   *[other] <b>{ $count }</b> emojier
}
packs-emoji-count = { $count ->
    [one] { $count } emoji
   *[other] { $count } emojier
}

packs-image-unreadable = Kunne ikke lese bildet (filen støttes ikke eller er skadet)
packs-file-too-large = Filen er på { $size } KB, og maks er { $max } KB.
packs-file-empty = Filen er tom.
packs-no-media-servers = Ingen Blossom-servere er satt opp.
packs-needs-emoji = En pakke må ha minst én emoji.
packs-import-title = Importer emojier
packs-import-reading = Leser bildene dine …
packs-import-count = { $count } valgt, { $room } ledige plasser
packs-import-fill = Fyll firkanten
packs-import-keep = Behold utsnittet
packs-import-upload = { $count ->
    [one] Last opp { $count } emoji
   *[other] Last opp { $count } emojier
}
packs-import-over = { $over ->
    [one] { $over } emoji for mye til denne pakken.
   *[other] { $over } emojier for mye til denne pakken.
}
packs-import-trim = Dropp de overflødige
packs-import-skipped = { $count ->
    [one] Hoppet over { $count } fil som ikke er et bilde.
   *[other] Hoppet over { $count } filer som ikke er bilder.
}
packs-import-cut = Bare de første { $max } bildene ble med.
packs-import-bad-zip = En zip-fil kunne ikke åpnes eller er for stor.
packs-import-empty = Fant ingen bilder der.
packs-import-hint = Velg en emoji for å gi den nytt navn eller beskjære den.
packs-import-crop = Beskjær
packs-import-uncrop = Angre beskjæring
packs-import-remove = Fjern
packs-import-renamed = Navnet var tatt, så vi la til et tall.
packs-import-wide = Denne er veldig bred eller høy, så den kan se liten ut.
packs-import-duplicate = To emojier kan ikke ha samme navn.
packs-import-unreadable = Kunne ikke lese bildet.
packs-import-too-large = Bildet er for stort til å tas med.
packs-import-too-long = Animasjonen har for mange bilder.
packs-import-too-big = Fortsatt over 256 KB etter krymping. Prøv å beskjære den.
packs-import-left-out = { $count ->
    [one] { $count } bilde kan ikke brukes og blir ikke med.
   *[other] { $count } bilder kan ikke brukes og blir ikke med.
}
packs-retry = { $count ->
    [one] Prøv { $count } opplasting igjen
   *[other] Prøv { $count } opplastinger igjen
}
packs-upload-partial = { $failed } av { $total } emojier ble ikke lastet opp. Resten er lagret her. Prøv igjen for å gjøre pakken ferdig.
