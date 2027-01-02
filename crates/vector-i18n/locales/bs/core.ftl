### bs: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Otpremanje je zastalo: { $server } ne prima ništa već { $seconds } s (poslano { $sent } od { $total } bajtova)

core-upload-stalled-received-all-bytes = Otpremanje je zastalo: { $server } je primio svih { $total } bajtova, ali ne odgovara već { $seconds } s

core-upload-request-failed = Zahtjev za otpremanje nije uspio: { $error }

core-upload-no-upload-attempts-were = Nije bilo nijednog pokušaja otpremanja

core-upload-accepted-upload-but-blob = { $server } je prihvatio otpremanje, ali se fajl ne može preuzeti

core-upload-no-media-server-configured = Nije podešen nijedan medijski server.

core-upload-accept-files = { $host } ne prima fajlove vrste { $kind }.

core-upload-refused-files-before = { $host } je već odbijao fajlove veličine { $size }.

core-upload-today-upload-allowance-used = Današnja kvota za otpremanje na { $host } ({ $limit }) je potrošena (do sada otpremljeno { $used }). Obnavlja se u ponoć po UTC-u.

core-upload-today-s-upload-allowance-on-is = Današnja kvota za otpremanje na { $host } je potrošena. Obnavlja se u ponoć po UTC-u.

core-upload-storage-full-delete-some = Tvoj prostor na { $host } je pun ({ $used } od { $limit }). Izbriši neke fajlove ili koristi drugi server.

core-upload-storage-full = Tvoj prostor na { $host } je pun.

core-upload-allows-files-up-account = { $host } za tvoj račun dozvoljava fajlove do { $limit }.

core-upload-accept-file-large = { $host } ne prima ovako velike fajlove.

core-upload-accept-kind-file = { $host } ne prima ovu vrstu fajla.

core-upload-only-takes-uploads-from = { $host } prima fajlove samo od Vector računa koje prepoznaje. { $detail }

core-upload-rate-limiting-try-again = { $host } ti ograničava broj zahtjeva; pokušaj ponovo za { $seconds } s.

core-upload-is-rate-limiting-you-try-again = { $host } ti ograničava broj zahtjeva; pokušaj ponovo uskoro.

core-upload-out-space = { $host } nema više prostora.

core-upload-blocked-file = { $host } blokira ovaj fajl.

core-upload-vector-checking-time-relays = Vector provjerava vrijeme preko tvojih releja; pokušaj ponovo za koji trenutak.

core-upload-turn-decentralised-clock-settings = Uključi Decentralizovani sat u Postavkama ili podesi da se sat ovog uređaja ažurira automatski.

core-upload-rejected-upload-signature-timestamp = { $host } je odbio vremensku oznaku potpisa — sat ovog uređaja je možda netačan.

core-upload-rejected-upload-authorization = { $host } je odbio autorizaciju za otpremanje ({ $detail }).

core-upload-hit-internal-error = Interna greška na serveru { $host }.

core-upload-refused-vector-upload-signature = { $host } je odbio Vectorov potpis za otpremanje ({ $detail }).

core-upload-having-trouble-http = { $host } ima problema (HTTP { $status }).

core-upload-request-failed-short = Zahtjev za otpremanje nije uspio

core-upload-cancelled = Otpremanje je otkazano

core-upload-stalled = Otpremanje je zastalo

core-upload-stopped-accepting-file-mid = { $host } je na pola prestao primati fajl.

core-upload-could-not-reached = { $host } nije dostupan.

core-upload-altered-file-instead-storing = { $host } je izmijenio fajl umjesto da ga sačuva.

core-upload-no-media-server-is-configured-add = Nije podešen nijedan medijski server. Dodaj ga u Postavke → Mreža.

core-upload-no-media-server-accepted = Nijedan medijski server nije prihvatio fajl:

core-upload-i2p-only-media-servers = Uključena je opcija „Samo I2P”, pa su tvoji medijski serveri isključeni.

core-upload-take-uploads-from-account = { $host } ne prima fajlove s ovog računa.

core-upload-allows-files-up = { $host } dozvoljava fajlove do { $bytes }.

core-upload-invalid-server-url = Neispravan URL servera: { $error }

core-upload-clock-slow = { $host } kaže da sat ovog uređaja kasni oko { $span }. { $hint }

core-upload-clock-fast = { $host } kaže da sat ovog uređaja žuri oko { $span }. { $hint }

core-span-seconds = { $count ->
    [one] { $count } sekundu
    [few] { $count } sekunde
   *[other] { $count } sekundi
}

core-span-minutes = { $count ->
    [one] { $count } minutu
    [few] { $count } minute
   *[other] { $count } minuta
}

core-span-hours = { $count ->
    [one] { $count } sat
    [few] { $count } sata
   *[other] { $count } sati
}

core-span-days = { $count ->
    [one] { $count } dan
    [few] { $count } dana
   *[other] { $count } dana
}

core-media-server-url-cannot-empty = URL ne može biti prazan

core-media-server-url-must-use-https = URL mora počinjati sa https:// ili http://

core-media-server-url-must-include-host = URL mora sadržavati adresu servera

core-media-server-invalid-url = Neispravan URL: { $error }

core-reaction-message-reached-reaction-limit = Ova poruka je dostigla ograničenje broja reakcija

core-reaction-used-all-new-reactions = Nemaš više novih reakcija za ovu poruku

core-call-calls-not-available = Pozivi nisu dostupni

core-call-voice-available-platform-yet = Glas još nije dostupan na ovoj platformi

core-call-not-available-platform = Nije dostupno na ovoj platformi

core-call-not-valid-npub = Neispravan npub

core-call-leave-voice-channel-first = Prvo napusti glasovni kanal

core-call-already-call = Poziv je već u toku

core-call-no-incoming-call-accept = Nema dolaznog poziva za prihvatanje

core-call-no-call = Nema poziva

core-call-they-cannot-receive-video = Sagovornik ne može primati video

core-call-their-vector-cannot-play = Sagovornikov Vector ne može prikazati tvoj video. Novija verzija može.

core-call-screen-recording-off-vector = Snimanje ekrana je isključeno za Vector u postavkama sistema

core-voice-not-call = Nisi u ovom pozivu

core-voice-unavailable = Glas nije dostupan: { $error }

core-voice-end-call-first = Prvo završi svoj poziv

core-voice-channel = To nije glasovni kanal

core-voice-channel-key-hasn-arrived = Ključ ovog kanala još nije stigao

core-voice-connect-channel = Ne možeš ući u ovaj kanal

core-voice-share-video-channel = Ne možeš dijeliti video u ovom kanalu

core-voice-not-in-that-call = Ta osoba nije u tom pozivu

core-voice-moderator-muted-call = Moderator ti je isključio mikrofon u ovom pozivu

core-voice-moderator-deafened-call = Moderator ti je isključio zvuk u ovom pozivu

core-voice-video-ready-call-yet = Video još nije spreman u ovom pozivu

core-voice-they-share-video-here = Ta osoba ovdje ne može dijeliti video

core-voice-no-such-channel = Taj kanal ne postoji

core-preset-one-message = { $count ->
    [one] { $count } pogodak u jednoj poruci
    [few] { $count } pogotka u jednoj poruci
   *[other] { $count } pogodaka u jednoj poruci
}

core-preset-window = { $count ->
    [one] { $count } pogodak u periodu
    [few] { $count } pogotka u periodu
   *[other] { $count } pogodaka u periodu
}

core-preset-trips = Aktivira se na: { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] { $count } riječ na listi, traži se kao cijela riječ osim ako je staviš između *.
    [few] { $count } riječi na listi, traže se kao cijele riječi osim ako ih staviš između *.
   *[other] { $count } riječi na listi, traže se kao cijele riječi osim ako ih staviš između *.
}

core-preset-link-domains = Domene u linkovima

core-preset-blocked-subdomains-included = { $count ->
    [one] Blokirana { $count } domena, uključujući poddomene.
    [few] Blokirane { $count } domene, uključujući poddomene.
   *[other] Blokirano { $count } domena, uključujući poddomene.
}

core-preset-same-message-repeated = Ponavljanje iste poruke

core-preset-one-account-posting-same = Jedan račun stalno iznova objavljuje isto u roku od { $minutes ->
    [one] { $minutes } minute
    [few] { $minutes } minute
   *[other] { $minutes } minuta
}. Velika i mala slova, interpunkcija i cifre se zanemaruju, pa njihova izmjena ne pomaže.

core-preset-one-account-posting-the-same-thing = Jedan račun stalno iznova objavljuje isto. Velika i mala slova, interpunkcija i cifre se zanemaruju, pa njihova izmjena ne pomaže.

core-preset-posting-too-fast = Prebrzo objavljivanje

core-preset-one-account-messages-counted = Broje se poruke jednog računa u bilo kojem periodu od { $seconds ->
    [one] { $seconds } sekunde
    [few] { $seconds } sekunde
   *[other] { $seconds } sekundi
}, bez obzira na sadržaj.

core-preset-mass-tagging = Masovno spominjanje

core-preset-how-many-distinct-people = Koliko RAZLIČITIH osoba spominje jedna poruka. Ako se ista osoba spomene više puta, računa se jednom.

core-preset-many-accounts-one-line = Mnogo računa, ista poruka

core-preset-more-separate-accounts-posting = Isti tekst u isto vrijeme objavljuje više odvojenih računa (najmanje { $count }). Tako izgleda raid.

core-preset-join-flood = Navala novih članova

core-preset-more-joins-within-minutes = Pridruživanja: najmanje { $count } u roku od { $minutes ->
    [one] { $minutes } minute
    [few] { $minutes } minute
   *[other] { $minutes } minuta
}.

core-preset-new-account = Novi račun

core-preset-joined-less-than-hours = U zajednici manje od { $hours ->
    [one] { $hours } sata
    [few] { $hours } sata
   *[other] { $hours } sati
}.

core-preset-barely-posted = Skoro bez poruka

core-preset-posted-most = { $count ->
    [one] Najviše { $count } poslana poruka.
    [few] Najviše { $count } poslane poruke.
   *[other] Najviše { $count } poslanih poruka.
}

core-preset-someone-posts-word-from = Neko objavi riječ s tvoje liste.

core-preset-words-catch = Riječi koje treba hvatati

core-preset-one-per-line-use = Po jedna u redu. Koristi *riječ* da se nađe i unutar dužih riječi.

core-preset-someone-posts-link-domain = Neko objavi link na domenu s tvoje liste.

core-preset-domains-block = Domene koje treba blokirati

core-preset-one-per-line-matches = Po jedna u redu. Odnosi se na domenu i njene poddomene.

core-preset-one-account-posting-same-thing-over-over = Jedan račun stalno iznova objavljuje isto u roku od pola sata. Velika i mala slova, interpunkcija i cifre se zanemaruju, pa njihova izmjena ne pomaže.

core-preset-one-message-naming-crowd = Jedna poruka proziva gomilu ljudi. Broje se različite osobe, pa je dvadeset pingova jednoj osobi i dalje jedna osoba: naporno, ali nije raid.

core-preset-one-account-posting-faster = Jedan račun objavljuje brže nego što čovjek može tipkati, bez obzira na sadržaj. Hvata spamere koji tekst mijenjaju taman toliko da svaki put izgleda drugačije.

core-preset-over-how-many-seconds = U koliko sekundi

core-preset-span-counts-within-10 = Period u kojem se broji. 10 hvata kratak nalet, a 60 dugotrajnu poplavu poruka.

core-preset-separate-accounts-posting-same = Odvojeni računi objavljuju isti tekst u isto vrijeme. Tako izgleda raid.

core-preset-vector-defaults = Vectorove zadane postavke

core-preset-raid-detection-running-here = Otkrivanje raidova, već radi ovdje. Otvori da pročitaš sva pravila ili sačuvaš svoju verziju.

core-preset-swarm-fresh-accounts-posting = Roj novih računa objavljuje isti tekst

core-preset-built-anti-raid-policy = Ugrađena zaštita od raidova: sama ih otkriva i upozorava te uz listu sumnjivih, da možeš brzo reagovati.

core-preset-what-these-rules-do = Šta ova pravila rade

core-preset-every-rule-runs-here = Sva pravila koja ovdje rade, redom.

core-preset-how-much-takes-trip = Koliko je potrebno da se pravilo aktivira i koliko je rezultat pouzdan.

core-preset-scam-links = Linkovi za prevare

core-preset-blocks-link-shorteners-redirectors = Blokira skraćene i preusmjerene linkove iza kojih se kriju prevare.

core-preset-claim-airdrop-bit-ly = Preuzmi svoj airdrop na bit.ly/…

core-preset-only-catches-shorteners-bundled = Hvata samo skraćivače s ugrađene liste i domene koje dodaš.

core-preset-also-block-these-domains = Blokiraj i ove domene

core-preset-one-per-line-bundled = Po jedna u redu. Ugrađena lista skraćivača je uvijek uključena.

core-preset-never-flag-these-domains = Nikad ne označavaj ove domene

core-preset-own-links-docs-anything = Tvoji linkovi, dokumentacija, sve čemu vjeruješ.

core-preset-no-spam = Bez spama

core-preset-same-message-over-over = Ista poruka iznova i iznova, s jednog ili više računa.

core-preset-same-pitch-twelve-times = Ista reklama, dvanaest puta

core-preset-counts-shapes-not-words = Gleda oblik, a ne riječi: spameru ne pomaže da promijeni velika i mala slova, interpunkciju ili cifre.

core-preset-word-filter = Filter riječi

core-preset-any-list-words-choose = Bilo koja lista riječi, uz izuzetke po kanalima.

core-preset-spoilers-slurs-scam-phrase = Spojleri, uvrede ili fraza iz neke prevare

core-preset-whole-words-default-filtering = Traže se cijele riječi, pa filter za „rat” ne dira riječ „brat”.

core-preset-allowed-these-channels = Dozvoljeno u ovim kanalima

core-preset-filter-ignores-these-channels = Filter potpuno zanemaruje ove kanale.

core-preset-mass-tagging-name = Masovno spominjanje

core-preset-one-message-names-crowd = Jedna poruka koja proziva gomilu, a ne jednu osobu.

core-preset-post-tagging-twelve-people = Objava koja odjednom spominje dvanaest ljudi

core-preset-counts-distinct-people-per = Broji različite osobe u poruci: dvadeset pingova jednoj osobi računa se kao jedna osoba, jer to i jeste.

core-preset-announcement-channels-where-tagging = Kanali za najave, gdje je i cilj da se spomenu svi.

core-preset-rate-limit = Ograničenje brzine

core-preset-too-many-messages-too = Previše poruka u kratkom vremenu s jednog računa, bez obzira na sadržaj.

core-preset-twelve-messages-ten-seconds = Dvanaest poruka za deset sekundi

core-preset-counts-messages-not-content = Broji poruke, a ne sadržaj: može ga aktivirati i neko ko brzo tipka u živom kanalu, pa prvo pogledaj pregled.

core-preset-start-from-scratch = Kreni od nule

core-preset-empty-policy-name-add = Prazna zaštita. Daj joj naziv, dodaj pravila koja želiš i pogledaj pregled prije nego što je uključiš.

core-preset-whatever-community-actually-needs = Ono što ovoj zajednici zaista treba

core-preset-policy-no-rules-catches = Zaštita bez pravila ne hvata ništa, a to će ti i pregled pokazati.

core-preset-policy-name = Naziv zaštite

core-preset-what-will-see-list = Ovako će pisati na listi.

core-preset-add-many-like-any = Dodaj pravila koliko želiš. Dovoljno je da se aktivira bilo koje od njih.

core-preset-these-channels-ignored-entirely = Ovi kanali se potpuno zanemaruju.

core-preset-new-policy = Nova zaštita

core-preset-words = Riječi

core-preset-patterns = Obrasci

core-preset-rules = Pravila

core-preset-expressions = { $count ->
    [one] { $count } izraz se poredi sa svakom porukom.
    [few] { $count } izraza se porede sa svakom porukom.
   *[other] { $count } izraza se poredi sa svakom porukom.
}

core-preset-hits = { $count ->
    [one] { $count } pogodak
    [few] { $count } pogotka
   *[other] { $count } pogodaka
}

core-preset-then = { $first }, zatim { $next }

core-policy-posted-same-message-other = { $count ->
    [one] Ista poruka kao kod još { $count } člana
    [few] Ista poruka kao kod još { $count } člana
   *[other] Ista poruka kao kod još { $count } članova
} — „{ $quoted }”

core-policy-joined-burst = Pridruživanje u naletu (ukupno { $count })

core-policy-barely-posted = Skoro bez poruka

core-policy-repeated-one-message-times = { $count ->
    [1] Ista poruka ponovljena jednom
    [one] Ista poruka ponovljena { $count } put
    [few] Ista poruka ponovljena { $count } puta
   *[other] Ista poruka ponovljena { $count } puta
}

core-policy-posted-flagged-link = { $count ->
    [one] { $count } označen link
    [few] { $count } označena linka
   *[other] { $count } označenih linkova
}

core-policy-posted-flagged-link-s = { $count ->
    [one] { $count } označen link
    [few] { $count } označena linka
   *[other] { $count } označenih linkova
}: { $domains }

core-policy-used-time = Upotreba: { $name } { $count ->
    [1] (jednom)
    [one] ({ $count } put)
    [few] ({ $count } puta)
   *[other] ({ $count } puta)
}

core-policy-matched-rule = Odgovara pravilu { $rule }

core-policy-long-standing-member = Dugogodišnji član

core-policy-sent-messages = { $count ->
    [one] { $count } poruka
    [few] { $count } poruke
   *[other] { $count } poruka
} za { $seconds } s

core-raid-community-owner = Vlasnik zajednice

core-raid-holds-role = Ima ulogu

core-raid-posted-same-message-other = { $count ->
    [one] Ista poruka kao kod još { $count } člana
    [few] Ista poruka kao kod još { $count } člana
   *[other] Ista poruka kao kod još { $count } članova
}

core-raid-joined-last-24h = U zajednici manje od 24 h

core-raid-never-posted = Nema nijedne poruke

core-raid-only-message = Samo { $count ->
    [one] { $count } poruka
    [few] { $count } poruke
   *[other] { $count } poruka
}

core-raid-repeats-one-message = Ponavlja istu poruku

core-raid-long-standing-active-member = Dugogodišnji, aktivan član

core-raid-varied-conversation-history = Raznolika historija razgovora

core-community-svg-supported-community-icons = SVG nije podržan za ikone i banere zajednica

core-community-relay-stopped-answering = Relej je prestao odgovarati

core-community-still-connecting-wait-moment = { $network } se još povezuje. Sačekaj malo i pokušaj ponovo.

core-community-none-community-relays-reachable = Nijedan relej ove zajednice nije dostupan preko mreže { $network }.

core-community-no-relay-accepted-event = Nijedan relej nije prihvatio događaj

core-community-no-relay-accepted-the-event-within = Nijedan relej nije prihvatio događaj za { $seconds } s

core-community-only-community-staff-hold = Ključ za pisanje ove zajednice ima samo osoblje zajednice; zamoli admina da ti ponovo pošalje unapređenje

core-community-already-invite-link-labeled = Već imaš pozivni link s oznakom „{ $label }”. Odaberi drugu oznaku.

core-community-needs-permission = Za { $action } je potrebna dozvola „{ $permission }”

core-community-category-needs-name = Kategorija mora imati naziv

core-community-holds-most-categories = Zajednica može imati najviše { $max } kategorija

core-community-no-room-another-category = Nema mjesta za još jednu kategoriju

core-community-no-room-between-those = Nema mjesta između tih kategorija

core-community-no-room-between-those-channels = Nema mjesta između tih kanala

core-community-category-sets-own-permissions = Ova kategorija ima svoje dozvole, pa ti za kanal u njoj treba „Upravljanje ulogama”

core-community-duplicate-private-channel-read = Ne možeš duplirati privatni kanal koji ne možeš čitati

core-community-channel-permissions-set-above = Ovaj kanal ima dozvole postavljene iznad tvojih uloga, pa ga može duplirati samo neko iznad tebe

core-community-channel-made-but-not = Kanal je kreiran, ali nije sve kopirano: { $error }

core-community-no-room-order-these = Nema mjesta za ovaj redoslijed

core-community-making-channel-private-needs = Da bi kanal mogao biti privatan, zajednica mora koristiti nove uloge

core-community-only-edit-private-channel = Možeš uređivati samo privatni kanal koji možeš čitati
core-community-turn-view-channel-back = Ponovo uključi „Pregled kanala” za sve prije nego što ovaj kanal učiniš javnim

core-community-channel-public-every-member = Kanal je javan: već ga čita svaki član

core-community-channel-is-public-every-member-already = Kanal je javan: već ga čita svaki član

core-community-not-authorized-manage-channel = Nemaš ovlaštenje za upravljanje pristupom ovom kanalu

core-community-channel-no-permission-less = Kanal nema pristupnu ulogu bez dozvola koja bi se mogla dodijeliti

core-community-channel-public-there-no = Kanal je javan, pa nema pristupa koji bi se mogao oduzeti

core-community-owner-supreme-cannot-removed = Vlasnik je iznad svih i ne može se ukloniti

core-community-channel-access-role-not = Pristupna uloga ovog kanala još nije učitana. Pokušaj ponovo kad kontrolni podaci stignu s releja

core-community-we-hold-no-key = Nemamo ključ za ovaj kanal, pa ga ne možemo ni zamijeniti

core-community-roster-read-whole-no = Popis članova se ne može pročitati u cijelosti, pa još nijedan kanal nije dobio novi ključ

core-community-the-roster-couldn-t-be-read = Popis članova se ne može pročitati u cijelosti, pa još nijedan kanal nije dobio novi ključ; pokušat ćemo pri sljedećem praćenju

core-community-too-many-invite-links = Previše je pozivnih linkova za sinhronizaciju: prvo neke opozovi ili sačekaj da isteknu

core-community-private-channel-key-not = Ključ ovog privatnog kanala još nije stigao

core-community-copy-invite-list-read = Jedna kopija tvoje liste pozivnica se ne može pročitati, pa nije prepisana: { $error }

core-community-channel-pins-sealed-under = Zakačene poruke ovog kanala zaključane su ključem koji nemaš; novo kačenje bi ih izbrisalo

core-community-channel-already-holds-pins = Ovaj kanal već ima { $max } zakačenih poruka; prvo jednu otkači

core-community-message-not-found-device = Poruka nije pronađena u historiji ovog uređaja

core-community-message-wrap-no-longer = Omot te poruke više nije dostupan na relejima ove zajednice

core-community-message-from-key-epoch = Ta poruka je iz epohe ključa koju ovaj uređaj više nema

core-community-message-seal-form-cannot = Poruka zapečaćena na ovaj način ne može se zakačiti

core-community-message-proof-did-not = Dokaz ove poruke nije prošao provjeru

core-community-message-from-root-epoch = Ta poruka je iz osnovne epohe koju ovaj uređaj više nema

core-community-no-invite-list-found = Nije pronađena lista pozivnica iz koje bi se opozvalo

core-community-control-plane-read-whole = Kontrolni podaci se ne mogu pročitati u cijelosti

core-community-invite-expired = Ova pozivnica je istekla

core-community-invite-link-been-revoked = Ovaj pozivni link je opozvan

core-community-invite-bundle-not-found = Paket pozivnice nije pronađen na relejima

core-community-timed-out-here-until = Ne možeš pisati ovdje do { $time }

core-community-not-authorized-kick-member = Nemaš ovlaštenje da izbaciš ovog člana

core-community-only-time-out-members = Možeš ušutkati samo članove ispod sebe, uz dozvolu „Ušutkavanje članova”

core-community-nickname-hold-line-breaks = Nadimak ne može sadržavati prelome reda ni kontrolne znakove

core-community-nickname-most-characters = Nadimak može imati najviše { $max } znakova

core-community-change-nickname-here = Ovdje ne možeš promijeniti svoj nadimak

core-community-only-change-nicknames-members = Možeš mijenjati nadimke samo članovima ispod sebe, uz dozvolu „Upravljanje nadimcima”

core-community-do-not-outrank-member = Nemaš viši rang od ovog člana

core-community-rescuing-stranded-members-requires = Za spašavanje odsječenih članova moraš biti vlasnik ili imati dozvolu „Banovanje članova”

core-community-rescue-requires-split-community = Spašavanje je moguće samo u podijeljenoj zajednici (nema kontrolnog ključa)

core-community-dissolved-accepts-no-new = Ova zajednica je raspuštena i više ne prima radnje moderacije

core-community-hide-message-channel = Ne možeš sakriti tu poruku u ovom kanalu

core-community-hide-system-channel = Ne možeš sakrivati sistemske poruke u ovom kanalu

core-community-only-owner-dissolve-community = Zajednicu može raspustiti samo vlasnik

core-community-been-dissolved-cannot-founded = Ova zajednica je raspuštena i ne može se ponovo osnovati

core-community-founding-requires-ban-permission = Za ponovno osnivanje potrebna je dozvola „Banovanje članova” i viši rang od svakog uklonjenog člana

core-community-control-plane-too-deep = Kontrolni podaci zajednice su trenutno preobimni da se pročitaju u cijelosti; ponovno osnivanje je zaustavljeno da niko ne ostane izostavljen.

core-community-do-member = To ne možeš uraditi ovom članu

core-community-move-them-voice-channel = Premjesti člana u glasovni kanal

core-community-banned-from-community = Imaš ban u ovoj zajednici

core-community-fragment-would-not-open = Jedan dio se ne može otvoriti, a možda je baš najnoviji, pa ništa ne upisujemo

core-community-no-relay-we-write = Nijedan relej na koji pišemo nije odgovorio na čitanje

core-community-hold-fragments-refusing-rewrite = Dijelovi koje imamo: { $count } od { $total }. Ne prepisujemo ono što nismo u cijelosti pročitali

core-community-tombstone-published-but-relays = Oznaka brisanja je objavljena, ali je nema na relejima

core-community-admin-rights-synced-device = Tvoja admin prava još nisu sinhronizovana na ovom uređaju. Ponovo otvori zajednicu i pokušaj opet

core-community-founded-mid-action-epoch = Zajednica je usred radnje ponovo osnovana (epoha { $old } -> { $new }); pokušaj ponovo

core-community-hold-community-staff-write = Nemaš ključ za pisanje osoblja ove zajednice, pa još ne možeš nikoga unaprijediti u osoblje

core-community-held-staff-write-key = Sačuvani ključ za pisanje osoblja ove zajednice je oštećen; prvo ponovo sinhronizuj, pa onda unapređuj

core-community-only-community-owner-grant = @admin može dodijeliti samo vlasnik zajednice

core-community-only-community-owner-revoke = @admin može oduzeti samo vlasnik zajednice

core-community-managing-roles-needs-manage = Za upravljanje ulogama potrebna je dozvola „Upravljanje ulogama”

core-community-role-current-state-could = Trenutno stanje ove uloge nije dostupno; pokušaj ponovo kad kontrolni podaci stignu s releja

core-community-holds-most-roles = Zajednica može imati najviše { $max } uloga

core-community-there-no-room-beneath = Ispod tvoje uloge nema mjesta za novu; prvo promijeni redoslijed uloga

core-community-give-role-permissions-hold = Ne možeš ulozi dati dozvole koje nemaš

core-community-only-edit-roles-beneath = Možeš uređivati samo uloge ispod svoje

core-community-role-channel-changed-once = Kanal uloge se ne može promijeniti nakon što je uloga kreirana

core-community-move-permissions-hold = Ne možeš premjestiti ulogu „{ $role }”: ima dozvole koje ti nemaš

core-community-still-uses-legacy-roster = Ova zajednica još koristi stari popis članova

core-community-roles-read-try-again = Uloge zajednice se ne mogu pročitati; pokušaj ponovo

core-community-no-room-left-bottom = Na dnu više nema mjesta; prvo promijeni redoslijed uloga

core-community-only-move-roles-beneath = Možeš premještati samo uloge ispod svoje, i to na mjesto ispod svoje

core-community-no-room-between-those-roles-move = Nema mjesta između tih uloga; prvo pomjeri susjednu

core-community-moving-there-would-take = Premještanjem uloge „{ $role }” na to mjesto ostali bi bez nje članovi kojima je ne možeš dodijeliti

core-community-only-delete-roles-beneath = Možeš brisati samo uloge ispod svoje

core-community-give-everyone-permissions-hold = Ne možeš svima dati dozvole koje nemaš

core-community-only-channel-permissions-set = Po kanalu se mogu postaviti samo dozvole za kanale

core-community-no-such-channel-category = Taj kanal ili kategorija ne postoji

core-community-owner-holds-every-permission = Vlasnik svugdje ima sve dozvole

core-community-only-set-permissions-hold = Možeš postavljati samo dozvole koje imaš, i to za uloge i članove ispod sebe

core-community-syncing-swaps-permissions-set = Usklađivanje bi zamijenilo dozvole koje ne možeš postaviti; zamoli nekoga ko može

core-community-change-who-see-private = Ne možeš mijenjati ko vidi ovaj privatni kanal jer mu ni ti nemaš pristup.

core-community-device-hold-channel-key = Ovaj uređaj nema ključ tog kanala

core-community-active-signer-account = Aktivni potpisnik ne pripada ovom računu

core-community-roster-read-whole-no-key-delivered = Popis članova se ne može pročitati u cijelosti; nijedan ključ nije isporučen

core-community-only-owner-moves-community = Samo vlasnik može prebaciti zajednicu na nove uloge

core-community-already-uses-new-roles = Ova zajednica već koristi nove uloge

core-community-moves-new-roles-most = Na nove uloge može preći zajednica s najviše { $max } kanala

core-community-too-many-roles-carry = Previše je uloga za prenošenje

core-community-the-control-plane-couldn-t-be = Kontrolni podaci se ne mogu pročitati u cijelosti; ništa nije promijenjeno

core-community-member-holds-permissions-their = Ovaj član ima dozvole koje ti nemaš, pa se njegove odluke ne mogu zadržati; zamoli nekoga ko ih ima

core-community-member-decided-more-than = Ovaj član ima više odluka nego što stane u jedan zapis; ništa nije promijenjeno

core-community-member-earlier-record-being = Raniji zapis ovog člana trenutno nije dostupan; ništa nije promijenjeno, pokušaj ponovo uskoro

core-community-only-owner-sets-owner = Uloge vlasnika može postaviti samo vlasnik

core-community-owner-holds-roles-only = Vlasnik može imati uloge samo uz nove uloge

core-community-only-change-roles-members = Možeš mijenjati uloge samo članovima ispod sebe

core-community-grant-beneath-own-role = Ne možeš dodijeliti ulogu „{ $role }”: nije ispod tvoje

core-community-remove-beneath-own-role = Ne možeš ukloniti ulogu „{ $role }”: nije ispod tvoje

core-community-member-holds-most-roles = Član može imati najviše { $max } uloga

core-community-give-opens-access-someone = Ne možeš dodijeliti { $what }: time se otvara pristup kanalima kojima ti nemaš pristup ({ $channels }). To mora uraditi neko s pristupom ili ga prvo zatraži.

core-community-member-current-grant-could = Trenutne uloge ovog člana nisu dostupne; pokušaj ponovo kad kontrolni podaci stignu s releja

core-community-editing-banlist-needs-ban = Za uređivanje liste banovanih potrebna je dozvola „Banovanje članova”

core-community-you-do-not-outrank-a-member = Nemaš viši rang od jednog člana na kojeg se ovaj ban odnosi

core-community-private-channel-details-sealed = Detalji ovog privatnog kanala zaključani su ključem koji ovaj uređaj nema

core-community-history-read-full-try = Historija ove zajednice se ne može pročitati u cijelosti; pokušaj ponovo za koji trenutak

core-move-relay-address = { $address } nije adresa releja

core-move-community-needs-least-one = Zajednica mora imati barem jedan relej

core-move-community-lists-most-relays = Zajednica može imati najviše { $max } releja

core-move-answer = { $relay } nije odgovorio

core-move-account-changed-during-move = Račun je promijenjen tokom premještanja

core-move-accept-which-concord-community = { $relay } ne prihvata { $what }, a to Concord zajednici treba, pa ništa nije promijenjeno. Odgovor releja: { $error }

core-move-rate-limiting-check-relay = Relej je ograničavao broj zahtjeva tokom provjere, a relej koji pod opterećenjem odbacuje ono što je prihvatio gubio bi objave ove zajednice kad je u njoj živo.

core-move-said-saved-test-but = { $relay } kaže da je sačuvao probni zapis ({ $what }), ali ga ne vraća, pa ništa nije promijenjeno.{ $load }

core-move-only-reached-over-device = { $relay } je dostupan samo preko mreže { $kind }, a ovaj uređaj je trenutno ne koristi, pa provjera nije moguća i ništa nije promijenjeno.

core-move-checking = Provjera: { $relay }

core-move-checking-relays = { $count ->
    [one] Provjera { $count } releja
    [few] Provjera { $count } releja
   *[other] Provjera { $count } releja
}

core-move-copying-message-history-far = Kopiranje historije poruka (do sada { $count })

core-move-refused-some-message-history = { $relay } je odbio dio historije poruka ({ $error })

core-move-catching-up-anything-posted = Preuzimamo ono što je u međuvremenu objavljeno

core-move-channel-histories-read-whole = { $count ->
    [one] Historija { $count } kanala se ne može pročitati u cijelosti sa starih releja, pa neke stare objave možda neće biti na novim
    [few] Historija { $count } kanala se ne može pročitati u cijelosti sa starih releja, pa neke stare objave možda neće biti na novim
   *[other] Historija { $count } kanala se ne može pročitati u cijelosti sa starih releja, pa neke stare objave možda neće biti na novim
}

core-move-reading-community-from-relays = Čitanje zajednice s njenih releja

core-move-none-relays-could-read = Nijedan njen relej se ne može pročitati

core-move-read-end = { $relay } se ne može pročitati do kraja

core-move-read-whole = Ne može se pročitati u cijelosti

core-move-community-rules-read-full = Pravila ove zajednice se ne mogu pročitati u cijelosti ({ $error }), pa ništa nije promijenjeno.

core-move-parts-community-history-read = { $count ->
    [one] { $count } dio historije zajednice se ne može pročitati u cijelosti sa starih releja
    [few] { $count } dijela historije zajednice se ne mogu pročitati u cijelosti sa starih releja
   *[other] { $count } dijelova historije zajednice se ne može pročitati u cijelosti sa starih releja
}

core-move-copying-community-structure = Kopiranje strukture zajednice

core-move-accept-all-community-events = { $relay } nije prihvatio sve događaje zajednice, pa ništa nije promijenjeno. Odgovor releja: { $error }

core-move-confirming-holds = Provjeravamo ima li { $relay } sve podatke

core-move-accepted-community-events-but = { $relay } je prihvatio događaje zajednice, ali ih ne vraća sve, pa ništa nije promijenjeno.

core-move-announcing-move = Najava premještanja

core-move-community-no-longer-held = Ova zajednica više nije na uređaju

core-move-community-relays-changed-while = Releji zajednice su se promijenili tokom premještanja, pa ništa nije najavljeno; pokušaj ponovo

core-move-none-current-relays-took = Nijedan od trenutnih releja nije prihvatio najavu, pa članovi ne bi saznali za premještanje i ništa nije promijenjeno ({ $error })

core-move-take-announcement = { $relay } nije prihvatio najavu ({ $error })

core-move-updating-community-list = Ažuriranje tvoje liste zajednica

core-channel-join-calls-channel = Ne možeš ulaziti u pozive u ovom kanalu

core-channel-only-channel-writers-post = Ovdje mogu pisati samo članovi s dozvolom za pisanje u ovom kanalu

core-crypto-account-changed-before-write = Račun je promijenjen prije ovog upisa; njegov ključ više nije otključan

core-crypto-decryption-failed-wrong-key = Dešifriranje nije uspjelo (pogrešan ključ ili oštećeni podaci)

core-crypto-account-key-derivation-from = Zaštita ovog računa potiče iz novije verzije Vectora; ažuriraj da ga otključaš

core-crypto-account-key-derivation-record = Zapis o zaštiti ključa ovog računa je oštećen

core-crypto-account-encryption-changed-while = Šifriranje ovog računa se promijenilo tokom otključavanja; ponovo unesi PIN

core-crypto-incorrect-password = Pogrešna lozinka

core-crypto-encryption-failed = Šifriranje nije uspjelo: { $error }

core-crypto-file-too-large-encrypt = Fajl je prevelik da se šifrira kao jedan prilog (više od 64 GiB)

core-crypto-refusing-download-name-outside = Odbijen je naziv preuzimanja izvan foldera za preuzimanja

core-crypto-file-changed-while-being = Fajl se promijenio tokom slanja. Ponovo ga priloži da ga pošalješ.

core-delete-account-changed-before-deletion = Račun je promijenjen prije nego što je brisanje potpisano

core-emoji-pack-not-found-any = Paket nije pronađen ni na jednom releju

core-emoji-equip-most-packs-remove = Možeš koristiti najviše { $max } paketa. Ukloni jedan da dodaš drugi.

core-emoji-pack-hold-most-emojis = Paket može imati najviše { $max } emojija.

core-emoji-cannot-delete-pack-own = Ne možeš izbrisati paket koji nije tvoj

core-emoji-account-swapped-during-reorder = Račun je promijenjen tokom slaganja, pa je radnja prekinuta

core-send-too-large-send-once = Preveliko za slanje: { $size } nakon šifriranja, a releji primaju najviše 64 KB

core-send-read-file = Fajl se ne može pročitati: { $error }

core-send-upload-failed = Otpremanje nije uspjelo:

core-send-upload-failed-error = Otpremanje nije uspjelo: { $error }

core-send-no-relay-accepted-message = Nijedan relej nije prihvatio poruku.

core-send-failed-send-dm-after = Privatna poruka nije poslana ni nakon { $max } pokušaja (nijedan relej je nije prihvatio)

core-send-invalid-npub = Neispravan npub: { $error }

core-i2p-service-port-i2p-sam = Servis na portu { $port } nije I2P SAM most.

core-i2p-sam-port = SAM { $version } na portu { $port }

core-i2p-not-answering = Ne odgovara

core-i2p-building = Uspostavljanje… { $seconds } s

core-i2p-off-i2p-only = Isključeno (samo I2P)

core-i2p-no-outproxy-answering = Nijedan izlazni proxy ne odgovara

core-i2p-through = Preko: { $name }

core-i2p-not-used-yet = Još nije korišteno

core-i2p-reach-i2p-router-127 = Tvoj I2P ruter nije dostupan na 127.0.0.1:{ $port }.

core-i2p-router-open-session = Tvoj ruter nije uspio otvoriti sesiju: { $error }

core-i2p-lost-i2p-session-reconnecting = I2P sesija je izgubljena. Ponovo se povezujemo.

core-i2p-refused-port = Port { $port } je odbijen ({ $code })

core-i2p-busy = Zauzeto ({ $code })

core-i2p-router-closed-session = Ruter je zatvorio sesiju

core-i2p-router-closed-connection = Ruter je prekinuo vezu

core-i2p-no-router-answered-port = Nijedan ruter ne odgovara na portu { $port }

core-i2p-found-router-sam = Ruter je pronađen. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Nijedan ruter ne odgovara na ovom portu.

core-i2p-port-sam-bridge = Ovaj port nije SAM most.

core-i2p-router-asks-sam-username = Tvoj ruter traži SAM korisničko ime i lozinku.

core-i2p-router-turned-down-sam = Tvoj ruter je odbio SAM korisničko ime ili lozinku.

core-i2p-router-sam-too-old = SAM na tvom ruteru je prestar. Vectoru treba 3.2 ili noviji.

core-i2p-router-speaks-sam-vector = Tvoj ruter koristi SAM { $version }. Vectoru treba 3.2 ili noviji.

core-i2p-looking = Traženje…

core-i2p-tunnels = Tuneli

core-i2p-ready = Spremno

core-i2p-waiting = Čekanje…

core-image-svg-images-supported-use = SVG slike nisu podržane; koristi PNG, JPEG, GIF ili WebP

core-image-not-image-vector-read = Vector ne može pročitati ovu sliku (podržani su PNG, JPEG, GIF i WebP)

core-image-read-strip-metadata = Ovaj { $format } se ne može pročitati da bi mu se uklonili metapodaci

core-image-x-too-many-pixels = Ova slika je { $width }x{ $height }: previše piksela za ponovno kodiranje

core-image-brought-under-kb = Ova slika se ne može smanjiti ispod { $size } KB

core-image-gif-declares-x-canvas = Ovaj GIF navodi platno { $width }x{ $height }; najviše je dozvoljeno 4096x4096

core-inbox-i2p-only-their-inbox = Uključena je opcija „Samo I2P”, pa releji za primanje poruka ove osobe nisu dostupni.

core-inbox-their-inbox-relays-only = Releji za primanje poruka ove osobe dostupni su samo preko mreže { $network }.

core-inbox-none-their-inbox-relays = Nijedan relej za primanje poruka ove osobe nije dostupan na ovoj mreži.

core-inbox-i2p-only-vector-find = Uključena je opcija „Samo I2P”, pa Vector ne može pronaći releje za primanje poruka ove osobe.

core-inbox-vector-find-their-inbox = Vector na ovoj mreži ne može pronaći releje za primanje poruka ove osobe.

core-app-dms-no-per-message = Privatne poruke nemaju zaseban rok trajanja

core-app-only-own-author-withdraw = Reakciju može povući samo onaj ko ju je dodao

core-app-empty-image-file = Fajl slike je prazan

core-app-no-blossom-servers-configured = Nema podešenih Blossom servera

core-app-not-vector-invite-link = Ovo nije Vector pozivni link

core-app-community-been-dissolved-invite = Ova zajednica je raspuštena, pa je pozivnica uklonjena

core-app-npub-hex-pubkey = { $bot } nije npub ni hex javni ključ

core-app-empty-file = Prazan fajl

core-app-community-been-dissolved = Ova zajednica je raspuštena

core-app-reacted-message-not-found = Poruka na koju se odnosi reakcija nije pronađena

core-app-message-not-found-already = Poruka nije pronađena (možda je već izbrisana?)

core-app-no-such-channel-community = Taj kanal ne postoji u ovoj zajednici

core-app-private-channel-no-key = Ovaj privatni kanal još nema ključ (čeka se isporuka novog)

core-app-moderation-tools-require-concord = Alati za moderaciju zahtijevaju Concord v2 zajednicu

core-app-policies-require-concord-v2 = Za pravila zaštite potrebna je Concord v2 zajednica

core-app-policy-exceeds-maximum-document = Zaštita prelazi najveću dozvoljenu veličinu dokumenta

core-app-none-relays-answered = Nijedan od tvojih releja nije odgovorio

core-app-founding-requires-concord-v2 = Ponovno osnivanje zahtijeva Concord v2 zajednicu

core-app-kicking-requires-concord-v2 = Izbacivanje zahtijeva Concord v2 zajednicu

core-app-pins-only-available-concord = Zakačene poruke su dostupne samo u Concord v2 zajednicama

core-app-message-not-pinned = Ta poruka nije zakačena

core-app-pin-carries-no-attachment = Ova zakačena poruka nema prilog

core-app-roles-need-concord-v2 = Uloge zahtijevaju Concord v2 zajednicu

core-app-new-roles-channel-access = Uz nove uloge, pristup kanalu se postavlja na samom kanalu

core-app-needs-concord-v2-community = Za ovo je potrebna Concord v2 zajednica

core-app-rescuing-requires-concord-v2 = Spašavanje zahtijeva Concord v2 zajednicu

core-app-community-image-url-refused = URL slike zajednice je odbijen: { $error }

core-app-community-image-too-large = Slika zajednice je prevelika

core-app-community-image-failed-integrity = Slika zajednice nije prošla provjeru ispravnosti

core-app-relay-address = { $relay } nije adresa releja

core-app-voice-relay-https-address = { $relay }: adresa glasovnog releja mora početi sa https://

core-app-most-voice-relays = Najviše glasovnih releja: { $max }

core-app-join-leave-messages-go = Poruke o dolasku i odlasku idu u tekstualni kanal

core-app-new-members-start-public = Novi članovi počinju u javnom tekstualnom ili forumskom kanalu

core-app-send-uncompressed-share = { $error }; pošalji bez kompresije da ostane kakvo jeste

core-app-invalid-nsec = Neispravan nsec: { $error }

core-media-file-changed-while-being = Fajl se promijenio tokom premještanja

core-media-keep-file = Fajl nije sačuvan: { $error }

core-net-only-http-urls-allowed = Dozvoljeni su samo HTTP(S) URL-ovi

core-net-private-internal-ip-addresses = Privatne/interne IP adrese nisu dozvoljene

core-net-local-hostnames-not-allowed = Lokalni nazivi hostova nisu dozvoljeni

core-net-vector-open-local-proxy = Vector nije uspio otvoriti svoj lokalni proxy.

core-net-network-changed = Mreža se promijenila.

core-embed-not-post-article-video = Ovo nije oznaka objave, članka ili videa

core-embed-not-found-any-relay = Nije pronađeno ni na jednom releju

core-embed-repost-say-what-reposted = Iz ove proslijeđene objave se ne vidi šta je proslijeđeno

core-embed-reposted-post-wasn-found = Proslijeđena objava nije pronađena

core-embed-unsupported-nostr-event-kind = Nepodržan Nostr događaj (vrsta { $kind })

core-notify-sent-message = Nova poruka

core-notify-sent-you-a-message = Imaš novu poruku

core-notify-new-message = Nova poruka

core-notify-received-message = Stigla ti je poruka

core-pins-pin-up-chats-unpin = Možeš zakačiti najviše { $max } chatova. Prvo jedan otkači

core-pins-chat-not-pinned = Taj chat nije zakačen

core-profile-relays-one-vector-read = Vector ne može pročitati tvoj profil s releja, pa ga nije mijenjao

core-profile-find-profile-relays = Tvoj profil nije pronađen na tvojim relejima

core-profile-read-profile-from-relays = Tvoj profil se ne može pročitati s tvojih releja

core-rail-arranged-newer-version-vector = Ovu traku je uredila novija verzija Vectora

core-rail-holds-most-folders = Traka može imati najviše { $max } foldera

core-rail-no-such-folder = Taj folder ne postoji

core-rail-no-such-row = Taj red ne postoji

core-rail-no-such-community = Ta zajednica ne postoji

core-download-file-exceeds-maximum-download = Fajl prelazi najveću dozvoljenu veličinu za preuzimanje

core-download-cancelled = Preuzimanje je otkazano

core-download-failed-prepare-download = Priprema preuzimanja nije uspjela

core-download-failed-save-download = Preuzeti fajl nije sačuvan

core-expiry-message-already-expired = Ta poruka je već istekla

core-signer-network-changed-try-again = Mreža se promijenila. Pokušaj ponovo.

core-signer-connected-yet = Tvoj potpisnik još nije povezan.

core-signer-invalid-bunker-url = Neispravan bunker URL: { $error }

core-start-pinned = To se ne može zakačiti

core-start-pins-were-arranged-newer = Tvoje zakačene stavke su raspoređene u novijoj verziji Vectora; ažuriraj da ih mijenjaš

core-start-holds-up-pins = Na Glavni meni možeš zakačiti najviše { $max } stavki

core-sync-archive-full-chats = Arhiva je puna (broj chatova: { $max })

core-sync-still-syncing-settings-try = Tvoje postavke se još sinhronizuju, pokušaj ponovo za koji trenutak

core-sync-list-full-would-no = Ova lista je puna: više ne bi stala u jedan događaj

core-tor-exit-timed-out-reaching = Izlazni čvor Tora nije na vrijeme dobio odgovor ovog servera.

core-tor-timed-out-building-path = Tor nije na vrijeme uspostavio putanju. Pokušaj ponovo.

core-tor-server-refused-connection-from = Ovaj server je odbio vezu preko Tora.

core-tor-no-tor-exit-allows = Nijedan izlazni čvor Tora ne dozvoljava ovaj port.

core-tor-exit-find-server = Izlazni čvor Tora ne može pronaći ovaj server.

core-tor-exit-reach-server = Ovaj server nije dostupan preko izlaznog čvora Tora.

core-tor-server-closed-connection = Ovaj server je prekinuo vezu.

core-tor-relays-busy-try-again = Releji Tora su zauzeti. Pokušaj ponovo.

core-tor-onion-service-found = Ovaj onion servis se ne može pronaći.

core-tor-onion-service-online-right = Ovaj onion servis trenutno nije na mreži.

core-tor-reach-onion-service = Ovaj onion servis nije dostupan.

core-tor-onion-service-answered-incorrectly = Ovaj onion servis je neispravno odgovorio.

core-tor-onion-service-needs-key = Za ovaj onion servis treba ključ koji Vector nema.

core-tor-onion-address-valid = Ta onion adresa nije ispravna.

core-tor-reach-server = Ovaj server nije dostupan preko Tora.

core-tor-needs-data-directories = Toru su potrebni njegovi folderi s podacima.

core-tor-timed-out-after = Tor nije odgovorio ni nakon { $seconds } s.

core-tor-closed-connection = Tor je prekinuo vezu.

core-tor-program-port-tor = Program na ovom portu nije Tor.

core-tor-refused-vector-connection = Tor je odbio Vectorovu vezu.

core-tor-answered-incorrectly = Tor je neispravno odgovorio.

core-tor-exit-policy-refused-connection = Pravila izlaznog čvora Tora ne dozvoljavaju ovu vezu.

core-tor-exit-reach-server-network = Mreža ovog servera nije dostupna preko izlaznog čvora Tora.

core-tor-onion-service-descriptor-invalid = Deskriptor ovog onion servisa nije ispravan.

core-tor-waiting-tor-port-open = Čekamo Tor na portu { $port }. Otvori Tor Browser ili pokreni tor.

core-tor-waiting-tor-open-tor = Čekamo Tor. Otvori Tor Browser ili pokreni tor.

core-tor-vector-built-without-tor = Ova verzija Vectora je napravljena bez funkcije `tor`.

core-tor-install-via-brew-install = Instaliraj pomoću `brew install obfs4proxy`.

core-tor-install-via-apt-install = Instaliraj pomoću `apt install obfs4proxy` (ili upraviteljem paketa svoje distribucije).

core-tor-download-obfs4proxy-exe-from = Preuzmi `obfs4proxy.exe` sa torproject.org i dodaj ga u PATH.

core-tor-obfs4-supported-android-yet = Obfs4 još nije podržan na Androidu.

core-tor-install-obfs4proxy-platform-add = Instaliraj `obfs4proxy` za svoju platformu i dodaj ga u PATH.

core-tor-obfs4-bridges-configured-but = Obfs4 mostovi su podešeni, ali `obfs4proxy` (ili `lyrebird`) nije pronađen. { $hint }

core-tor-not-running = Tor nije pokrenut

core-transfer-code-look-right-number = Kod ne izgleda ispravno. Sastoji se od broja i tri riječi, npr. 7-orbit-lemon-stage.

core-transfer-one-code-words-check = „{ $word }” nije jedna od riječi koda. Provjeri kako je napisana.

core-transfer-account-no-key-device = Ovaj račun na ovom uređaju nema ključ koji bi se mogao prenijeti

core-transfer-newer-transfer-replaced-one = Ovaj prijenos je zamijenjen novijim

core-transfer-no-transfer-running = Nijedan prijenos nije u toku

core-transfer-codes-match-check-code = Kodovi se ne podudaraju. Provjeri kod i pokušaj ponovo.

core-transfer-another-device-tried-use = Drugi uređaj je pokušao iskoristiti ovaj kod, pa je prijenos zaustavljen. Kreni ispočetka s novim kodom.

core-transfer-both-devices-signed-new = Oba uređaja su prijavljena. Na novom uređaju, na ekranu za prijavu, odaberi „Prijavi se pomoću drugog uređaja”.

core-transfer-neither-device-signed-signed = Nijedan uređaj nije prijavljen. Na prijavljenom uređaju otvori Postavke i odaberi „Prijavi se na drugom uređaju”.

core-transfer-other-device-running-different = Na drugom uređaju je drugačija verzija Vectora. Ažuriraj oba i pokušaj ponovo.

core-transfer-declined-other-device = Prijenos je odbijen na tvom drugom uređaju.

core-transfer-account-arrive-intact-nothing = Račun nije stigao čitav, pa ništa nije sačuvano. Pokušaj ponovo.

core-transfer-number-entered-wrong-too = Previše puta je unesen pogrešan broj. Kreni ispočetka.

core-transfer-something-went-wrong-between = Nešto je pošlo po zlu između uređaja. Pokušaj ponovo.

core-transfer-both-devices-same-side = Oba uređaja su na istoj strani prijenosa. Jedan mora biti prijavljen, a drugi nov.

core-transfer-the-number-was-entered-wrong-too = Na tvom drugom uređaju je previše puta unesen pogrešan broj. Kreni ispočetka.

core-transfer-other-device-stopped-waiting = Tvoj drugi uređaj je prestao čekati. Kreni ispočetka.

core-transfer-cancelled-other-device = Prijenos je otkazan na tvom drugom uređaju.

core-transfer-lost-connection-relays-check = Veza s relejima je izgubljena. Provjeri vezu i da li je sat uređaja tačan.

core-transfer-nothing-happened-while-transfer = Neko vrijeme se ništa nije dešavalo, pa je prijenos zaustavljen. Kreni ispočetka kad ti odgovara.

core-transfer-code-expired-start-again = Kod je istekao. Kreni ispočetka da dobiješ novi.

core-transfer-reach-relays-check-connection = Releji nisu dostupni. Provjeri vezu i pokušaj ponovo.

core-network-valid-server-address = To nije ispravna adresa servera.

core-network-enter-b32-i2p-address = Unesi .b32.i2p adresu.

core-network-enter-onion-address = Unesi .onion adresu.

core-network-addresses-supported-yet = Adrese vrste { $kind } još nisu podržane.

core-network-already-running = Mreža je već pokrenuta.

core-network-add-up-8-outproxies = Možeš dodati najviše 8 izlaznih proxyja.

core-network-enter-name-up-32 = Unesi naziv do 32 znaka.

core-network-enter-b32-i2p-i2p = Unesi .b32.i2p ili .i2p adresu.

core-network-outproxy-already-list = Ovaj izlazni proxy je već na listi.

core-network-keep-one-outproxy-turn = Ostavi uključen barem jedan izlazni proxy ili uključi „Samo I2P”.

core-network-save-applies-until-vector = Ovo nije sačuvano. Vrijedi dok se Vector ponovo ne pokrene.


core-network-vector-still-connecting = Vector se još povezuje.

core-network-still-connecting = { $network } se još povezuje.

core-network-cant-reach-tor = Tor nije dostupan na 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Ovaj I2P naziv nije u adresaru tvog rutera. Koristi njegovu .b32.i2p adresu.

core-network-i2p-address-online-right = Ova I2P adresa trenutno nije na mreži.

core-network-outproxy-reach-server = Ovaj server nije dostupan preko izlaznog proxyja { $name }.

core-network-no-outproxy-here-allows = Nijedan izlazni proxy ovdje ne dozvoljava port { $port }.

core-network-timed-out = Vrijeme je isteklo.

core-network-use-wss-ws-i2p = Koristi wss://, a za .i2p ili .onion adrese ws://.

core-network-relay-url-must-include = URL releja mora sadržavati adresu servera

core-network-server-only-reachable-over = Ovaj server je dostupan samo preko mreže { $network }.

core-network-vector-reach-addresses-yet = Vector još ne može pristupiti { $network } adresama.

core-network-i2p-only-server-off = Uključena je opcija „Samo I2P”, pa je ovaj server isključen.

core-network-i2p-reach-bare-ip = I2P ne može pristupiti običnoj IP adresi.

core-network-local-addresses-reachable-over = Lokalne adrese nisu dostupne preko I2P-a.

core-network-blocked = Blokirano: { $detail }

core-network-inside = Unutar mreže { $network }

core-network-through-onion-address = Preko onion adrese
core-network-through-i2p-address = Preko I2P adrese

core-network-through-tor = Preko Tora

core-network-through-outproxy = Preko izlaznog proxyja { $name }

core-network-through-an-outproxy = Preko izlaznog proxyja

core-network-build-include = Ova verzija ne podržava { $network }.

core-network-look-up-i2p-only = Provjera nije moguća u režimu „Samo I2P”.

core-network-relay-no-onion-address = Na ovom releju nije navedena onion adresa.
core-network-relay-no-i2p-address = Na ovom releju nije navedena I2P adresa.

core-network-relay-onion-address = Na ovom releju je navedena onion adresa.
core-network-relay-i2p-address = Na ovom releju je navedena I2P adresa.

core-network-checked-serves = Provjereno. Poslužuje { $host }.

core-network-address-serve-vector-use = Ova adresa ne poslužuje { $host }. Vector je neće koristiti.

core-network-connect-check-address = Poveži se na { $network } da provjeriš ovu adresu.

core-network-server-no-onion-address = Ovaj server još nema onion adresu.
core-network-server-no-i2p-address = Ovaj server još nema I2P adresu.

core-network-cancelled = Otkazano.

core-wallpaper-image-too-large-mb = Slika je prevelika ({ $size } MB). Pozadine mogu imati najviše { $max } MB.

core-wallpaper-wallpapers-must-image-files = Pozadina mora biti fajl slike.

core-wallpaper-svg-too-complex-use = Taj SVG je presložen za pozadinu.

core-wallpaper-no-wallpaper-preview-publish = Nema pregleda pozadine za objavu. Prvo odaberi sliku.

core-wallpaper-upload-failed = Otpremanje pozadine nije uspjelo: { $error }

core-wallpaper-send-wallpaper-check-relays = Pozadina nije poslana. Provjeri jesu li dostupni releji koje dijeliš sa svojim kontaktom, pa pokušaj ponovo. ({ $error })

core-wallpaper-download-failed = Preuzimanje pozadine nije uspjelo: { $error }

core-wallpaper-remove-wallpaper-check-relays = Pozadina nije uklonjena. Provjeri jesu li dostupni releji koje dijeliš sa svojim kontaktom, pa pokušaj ponovo. ({ $error })

core-permission-read-clipboard = Čitanje međuspremnika

core-permission-write-clipboard = Pisanje u međuspremnik

core-permission-autoplay-media = Automatska reprodukcija medija

core-permission-screen-capture = Snimanje ekrana

core-permission-midi-devices = MIDI uređaji

core-permission-keep-screen = Uključen ekran

core-permission-speaker-selection = Odabir zvučnika

core-permission-light-sensor = Senzor svjetla

core-permission-access-microphone-voice-chat = Pristup mikrofonu za glasovni chat ili snimanje

core-permission-access-camera-video-calls = Pristup kameri za videopozive ili fotografije

core-permission-access-device-location = Pristup lokaciji uređaja

core-permission-read-text-from-clipboard = Čitanje teksta iz međuspremnika

core-permission-copy-text-clipboard = Kopiranje teksta u međuspremnik

core-permission-enter-fullscreen-mode = Prelazak na cijeli ekran

core-permission-automatically-play-audio-video = Automatsko puštanje zvuka i videa

core-permission-capture-screen-window = Snimanje ekrana ili prozora

core-permission-connect-midi-instruments-controllers = Povezivanje s MIDI instrumentima i kontrolerima

core-permission-play-video-floating-window = Puštanje videa u plutajućem prozoru

core-permission-prevent-screen-from-sleeping = Sprečavanje gašenja ekrana

core-permission-choose-which-speaker-use = Odabir zvučnika za zvuk

core-permission-detect-device-acceleration-movement = Praćenje ubrzanja i kretanja uređaja

core-permission-detect-device-rotation-orientation = Praćenje rotacije i položaja uređaja

core-permission-access-compass-magnetic-field = Pristup podacima kompasa i magnetnog polja

core-permission-detect-ambient-light-levels = Mjerenje osvjetljenja okoline

core-permission-connect-bluetooth-devices = Povezivanje s Bluetooth uređajima

core-permission-camera = Kamera

core-permission-location = Lokacija

core-permission-fullscreen = Cijeli ekran

core-permission-accelerometer = Akcelerometar

core-permission-gyroscope = Žiroskop

core-permission-magnetometer = Magnetometar

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Stavka zadržava svoj ID aplikacije

core-miniapp-only-publisher-edit-listing = Ovu stavku može uređivati samo onaj ko ju je objavio

core-miniapp-realtime-unavailable = Veza u stvarnom vremenu nije dostupna: { $error }

core-miniapp-not-community-channel = Ovo nije kanal zajednice

core-miniapp-invalid-mini-app = Neispravna mini aplikacija: { $error }

core-miniapp-invalid-manifest-too-large = Neispravan manifest: prevelik je

core-miniapp-invalid-manifest = Neispravan manifest: { $error }

core-search-prepare-failed = Priprema pretrage nije uspjela: { $error }

core-search-query-failed = Pretraga nije uspjela: { $error }
core-signer-not-answering = Potpisnik ne odgovara. Provjeri da li je otvoren i na mreži.
core-signer-undecided = Potpisnik nije na vrijeme dobio odgovor. Odobri zahtjev u njemu, pa pokušaj ponovo.
core-signer-relays-unreachable = Nijedan relej potpisnika nije dostupan. Provjeri vezu.
core-signer-declined = Potpisnik je odbio zahtjev.
core-signer-dismissed = Potpisnik je zatvoren prije nego što je odgovorio.
core-signer-needs-foreground = Potpisnik treba tvoje odobrenje. Otvori Vector i pokušaj ponovo.
core-signer-missing = Aplikacija potpisnika više nije instalirana. Instaliraj je ponovo, pa pokušaj opet.

core-dm-already-holds-pins = Ovaj chat već ima { $max } zakačenih poruka. Prvo otkači neku.
