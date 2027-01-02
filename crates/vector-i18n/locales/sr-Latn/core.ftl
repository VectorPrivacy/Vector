### sr-Latn: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Otpremanje je zapelo: { $server } već { $seconds } sek ne prima ništa (poslato { $sent } od { $total } bajtova)

core-upload-stalled-received-all-bytes = Otpremanje je zapelo: na { $server } je stigao ceo fajl (bajtova: { $total }), ali odgovora nema već { $seconds } sek

core-upload-request-failed = Zahtev za otpremanje nije uspeo: { $error }

core-upload-no-upload-attempts-were = Nije bilo nijednog pokušaja otpremanja

core-upload-accepted-upload-but-blob = Server { $server } je prihvatio fajl, ali ne može da se preuzme sa njega

core-upload-no-media-server-configured = Nije podešen nijedan medijski server.

core-upload-accept-files = Server { $host } ne prima fajlove tipa { $kind }.

core-upload-refused-files-before = Server { $host } je već odbijao fajlove od { $size }.

core-upload-today-upload-allowance-used = Današnji limit za otpremanje na { $host } je potrošen ({ $used } od { $limit }). Obnavlja se u ponoć po UTC vremenu.

core-upload-today-s-upload-allowance-on-is = Današnji limit za otpremanje na { $host } je potrošen. Obnavlja se u ponoć po UTC vremenu.

core-upload-storage-full-delete-some = Tvoj prostor na { $host } je pun ({ $used } od { $limit }). Obriši neke fajlove tamo ili koristi drugi server.

core-upload-storage-full = Tvoj prostor na { $host } je pun.

core-upload-allows-files-up-account = Server { $host } za tvoj nalog prima fajlove do { $limit }.

core-upload-accept-file-large = Server { $host } ne prima ovako velike fajlove.

core-upload-accept-kind-file = Server { $host } ne prima ovu vrstu fajla.

core-upload-only-takes-uploads-from = Server { $host } prima fajlove samo od Vector naloga koje prepoznaje. { $detail }

core-upload-rate-limiting-try-again = Previše zahteva za server { $host }. Pokušaj ponovo za { $seconds } sek.

core-upload-is-rate-limiting-you-try-again = Previše zahteva za server { $host }. Pokušaj ponovo malo kasnije.

core-upload-out-space = Na serveru { $host } nema više mesta.

core-upload-blocked-file = Server { $host } je blokirao ovaj fajl.

core-upload-vector-checking-time-relays = Vector proverava vreme preko tvojih releja. Pokušaj ponovo za koji trenutak.

core-upload-turn-decentralised-clock-settings = Uključi Decentralizovani sat u Podešavanjima ili podesi da se sat na ovom uređaju ažurira automatski.

core-upload-rejected-upload-signature-timestamp = Server { $host } je odbio otpremanje zbog vremena u potpisu. Možda sat na ovom uređaju nije tačan.

core-upload-rejected-upload-authorization = Server { $host } nije odobrio otpremanje ({ $detail }).

core-upload-hit-internal-error = Interna greška na serveru { $host }.

core-upload-refused-vector-upload-signature = Server { $host } je odbio potpis za otpremanje ({ $detail }).

core-upload-having-trouble-http = Server { $host } trenutno ima problema (HTTP { $status }).

core-upload-request-failed-short = Zahtev za otpremanje nije uspeo

core-upload-cancelled = Otpremanje je otkazano

core-upload-stalled = Otpremanje je zapelo

core-upload-stopped-accepting-file-mid = Server { $host } je na pola puta prestao da prima fajl.

core-upload-could-not-reached = Server { $host } nije dostupan.

core-upload-altered-file-instead-storing = Server { $host } je izmenio fajl umesto da ga sačuva.

core-upload-no-media-server-is-configured-add = Nije podešen nijedan medijski server. Dodaj ga u Podešavanja → Mreža.

core-upload-no-media-server-accepted = Nijedan medijski server nije prihvatio fajl:

core-upload-i2p-only-media-servers = Uključena je opcija „Samo I2P”, pa su tvoji medijski serveri isključeni.

core-upload-take-uploads-from-account = Server { $host } ne prima fajlove sa ovog naloga.

core-upload-allows-files-up = Server { $host } prima fajlove do { $bytes }.

core-upload-invalid-server-url = Neispravan URL servera: { $error }

core-upload-clock-slow = Prema serveru { $host }, sat na ovom uređaju kasni oko { $span }. { $hint }

core-upload-clock-fast = Prema serveru { $host }, sat na ovom uređaju žuri oko { $span }. { $hint }

core-span-seconds = { $count ->
    [one] { $count } sekundu
    [few] { $count } sekunde
   *[other] { $count } sekundi
}

core-span-minutes = { $count ->
    [one] { $count } minut
    [few] { $count } minuta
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

core-media-server-url-cannot-empty = Unesi URL

core-media-server-url-must-use-https = URL mora da počinje sa https:// ili http://

core-media-server-url-must-include-host = URL mora da sadrži adresu servera

core-media-server-invalid-url = Neispravan URL: { $error }

core-reaction-message-reached-reaction-limit = Ova poruka već ima najveći dozvoljeni broj reakcija

core-reaction-used-all-new-reactions = Nemaš više novih reakcija za ovu poruku

core-call-calls-not-available = Pozivi nisu dostupni

core-call-voice-available-platform-yet = Glasovni pozivi još nisu dostupni na ovoj platformi

core-call-not-available-platform = Nije dostupno na ovoj platformi

core-call-not-valid-npub = Neispravan npub

core-call-leave-voice-channel-first = Prvo izađi iz glasovnog kanala

core-call-already-call = Poziv je već u toku

core-call-no-incoming-call-accept = Nema dolaznog poziva

core-call-no-call = Nema poziva

core-call-they-cannot-receive-video = Sagovornik ne može da prima video

core-call-their-vector-cannot-play = Sagovornikova verzija aplikacije Vector ne može da prikaže tvoj video. Novija može.

core-call-screen-recording-off-vector = Snimanje ekrana za Vector je isključeno u podešavanjima sistema

core-voice-not-call = Nisi u ovom pozivu

core-voice-unavailable = Glasovni poziv nije dostupan: { $error }

core-voice-end-call-first = Prvo završi poziv

core-voice-channel = To nije glasovni kanal

core-voice-channel-key-hasn-arrived = Ključ za ovaj kanal još nije stigao

core-voice-connect-channel = Ne možeš da uđeš u ovaj kanal

core-voice-share-video-channel = Ne možeš da deliš video u ovom kanalu

core-voice-not-in-that-call = Ta osoba nije u tom pozivu

core-voice-moderator-muted-call = Moderator ti je isključio mikrofon u ovom pozivu

core-voice-moderator-deafened-call = Moderator ti je isključio zvuk u ovom pozivu

core-voice-video-ready-call-yet = Video u ovom pozivu još nije spreman

core-voice-they-share-video-here = Ta osoba ovde ne može da deli video

core-voice-no-such-channel = Taj kanal ne postoji

core-preset-one-message = { $count ->
    [one] { $count } pogodak u jednoj poruci
    [few] { $count } pogotka u jednoj poruci
   *[other] { $count } pogodaka u jednoj poruci
}

core-preset-window = { $count ->
    [one] { $count } pogodak u zadatom periodu
    [few] { $count } pogotka u zadatom periodu
   *[other] { $count } pogodaka u zadatom periodu
}

core-preset-trips = Aktivira se na: { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] { $count } reč na listi
    [few] { $count } reči na listi
   *[other] { $count } reči na listi
}. Traže se samo cele reči, osim ako ih staviš između *.

core-preset-link-domains = Domeni u linkovima

core-preset-blocked-subdomains-included = { $count ->
    [one] Blokiran je { $count } domen
    [few] Blokirana su { $count } domena
   *[other] Blokirano je { $count } domena
}, uključujući poddomene.

core-preset-same-message-repeated = Ponavljanje iste poruke

core-preset-one-account-posting-same = Jedan nalog stalno šalje istu poruku u roku od { $minutes ->
    [one] { $minutes } minuta
    [few] { $minutes } minuta
   *[other] { $minutes } minuta
}. Velika i mala slova, interpunkcija i cifre se ne gledaju, pa njihova izmena ne pomaže.

core-preset-one-account-posting-the-same-thing = Jedan nalog stalno šalje istu poruku. Velika i mala slova, interpunkcija i cifre se ne gledaju, pa njihova izmena ne pomaže.

core-preset-posting-too-fast = Prebrzo slanje poruka

core-preset-one-account-messages-counted = Broj poruka sa jednog naloga u roku od { $seconds ->
    [one] { $seconds } sekunde
    [few] { $seconds } sekunde
   *[other] { $seconds } sekundi
}, šta god u njima pisalo.

core-preset-mass-tagging = Masovno pominjanje

core-preset-how-many-distinct-people = Koliko RAZLIČITIH ljudi pominje jedna poruka. Ista osoba se računa jednom, koliko god puta da je pomenuta.

core-preset-many-accounts-one-line = Mnogo naloga, ista poruka

core-preset-more-separate-accounts-posting = { $count } ili više različitih naloga u isto vreme šalje isti tekst. Tako izgleda rejd.

core-preset-join-flood = Navala novih članova

core-preset-more-joins-within-minutes = { $count } ili više novih članova u roku od { $minutes ->
    [one] { $minutes } minuta
    [few] { $minutes } minuta
   *[other] { $minutes } minuta
}.

core-preset-new-account = Nov nalog

core-preset-joined-less-than-hours = U zajednici manje od { $hours ->
    [one] { $hours } sata
    [few] { $hours } sata
   *[other] { $hours } sati
}.

core-preset-barely-posted = Skoro bez poruka

core-preset-posted-most = { $count ->
    [one] Najviše { $count } poslata poruka.
    [few] Najviše { $count } poslate poruke.
   *[other] Najviše { $count } poslatih poruka.
}

core-preset-someone-posts-word-from = Neko napiše reč sa tvoje liste.

core-preset-words-catch = Reči koje se traže

core-preset-one-per-line-use = Po jedna u redu. Napiši *reč* da se pronađe i unutar dužih reči.

core-preset-someone-posts-link-domain = Neko pošalje link ka domenu sa tvoje liste.

core-preset-domains-block = Domeni za blokiranje

core-preset-one-per-line-matches = Po jedan u redu. Važi za domen i njegove poddomene.

core-preset-one-account-posting-same-thing-over-over = Jedan nalog stalno šalje istu poruku u roku od pola sata. Velika i mala slova, interpunkcija i cifre se ne gledaju, pa njihova izmena ne pomaže.

core-preset-one-message-naming-crowd = Jedna poruka pominje gomilu ljudi. Broje se različite osobe, pa je dvadeset pominjanja iste osobe i dalje jedna osoba: naporno, ali nije rejd.

core-preset-one-account-posting-faster = Jedan nalog šalje poruke brže nego što čovek stiže da kuca, šta god u njima pisalo. Hvata spamere koji tekst menjaju taman toliko da svaki put izgleda drugačije.

core-preset-over-how-many-seconds = U koliko sekundi

core-preset-span-counts-within-10 = Period u kom se broji. 10 hvata kratak nalet, a 60 duže zasipanje porukama.

core-preset-separate-accounts-posting-same = Različiti nalozi u isto vreme šalju isti tekst. Tako izgleda rejd.

core-preset-vector-defaults = Podrazumevana zaštita

core-preset-raid-detection-running-here = Otkrivanje rejdova koje ovde već radi. Otvori da vidiš sve uslove ili da sačuvaš svoju verziju.

core-preset-swarm-fresh-accounts-posting = Roj novih naloga šalje isti tekst

core-preset-built-anti-raid-policy = Ugrađena zaštita od rejdova: sama ih otkriva i šalje ti listu sumnjivih naloga da brzo reaguješ.

core-preset-what-these-rules-do = Šta ovi uslovi rade

core-preset-every-rule-runs-here = Svi uslovi koji se ovde proveravaju, redom.

core-preset-how-much-takes-trip = Koliko je potrebno da se pravilo aktivira i koliko je rezultat pouzdan.

core-preset-scam-links = Prevarantski linkovi

core-preset-blocks-link-shorteners-redirectors = Blokira skraćene i preusmerene linkove iza kojih se kriju prevare.

core-preset-claim-airdrop-bit-ly = Preuzmi besplatne tokene na bit.ly/…

core-preset-only-catches-shorteners-bundled = Hvata samo skraćivače sa ugrađene liste i domene koje dodaš.

core-preset-also-block-these-domains = Blokiraj i ove domene

core-preset-one-per-line-bundled = Po jedan u redu. Ugrađena lista skraćivača je uvek uključena.

core-preset-never-flag-these-domains = Nikad ne označavaj ove domene

core-preset-own-links-docs-anything = Tvoji linkovi, dokumentacija, sve u šta imaš poverenja.

core-preset-no-spam = Bez spama

core-preset-same-message-over-over = Ista poruka iznova i iznova, sa jednog naloga ili sa više njih.

core-preset-same-pitch-twelve-times = Ista reklama, dvanaest puta

core-preset-counts-shapes-not-words = Gleda oblik, a ne reči: spameru ne pomaže da promeni velika i mala slova, interpunkciju ili cifre.

core-preset-word-filter = Filter reči

core-preset-any-list-words-choose = Bilo koja lista reči, uz izuzetke po kanalima.

core-preset-spoilers-slurs-scam-phrase = Spojleri, uvrede ili fraza iz neke prevare

core-preset-whole-words-default-filtering = Podrazumevano se traže cele reči, pa filter za „rat” ne dira reč „brat”.

core-preset-allowed-these-channels = Dozvoljeno u ovim kanalima

core-preset-filter-ignores-these-channels = Filter potpuno preskače ove kanale.

core-preset-mass-tagging-name = Masovno pominjanje

core-preset-one-message-names-crowd = Jedna poruka koja pominje gomilu ljudi, a ne jednu osobu.

core-preset-post-tagging-twelve-people = Objava koja pominje dvanaest ljudi odjednom

core-preset-counts-distinct-people-per = Broji različite ljude u poruci: kad neko dvadeset puta pomene istu osobu, to je i dalje jedna osoba.

core-preset-announcement-channels-where-tagging = Kanali za najave, gde i jeste poenta da se pomenu svi.

core-preset-rate-limit = Ograničenje brzine

core-preset-too-many-messages-too = Previše poruka za kratko vreme sa jednog naloga, šta god u njima pisalo.

core-preset-twelve-messages-ten-seconds = Dvanaest poruka za deset sekundi

core-preset-counts-messages-not-content = Broji poruke, a ne sadržaj: u živom kanalu može da ga aktivira i neko ko samo brzo kuca, pa pre uključivanja baci pogled na pregled.

core-preset-start-from-scratch = Kreni od nule

core-preset-empty-policy-name-add = Prazno pravilo. Daj mu naziv, dodaj uslove i pogledaj pregled pre nego što ga uključiš.

core-preset-whatever-community-actually-needs = Ono što ovoj zajednici zaista treba

core-preset-policy-no-rules-catches = Pravilo bez uslova ne hvata ništa, a to će ti pokazati i pregled.

core-preset-policy-name = Naziv pravila

core-preset-what-will-see-list = Ovako će pisati na listi.

core-preset-add-many-like-any = Dodaj ih koliko želiš. Svaki je dovoljan sam za sebe.

core-preset-these-channels-ignored-entirely = Ovi kanali se potpuno preskaču.

core-preset-new-policy = Novo pravilo

core-preset-words = Reči

core-preset-patterns = Obrasci

core-preset-rules = Uslovi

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
}: „{ $quoted }”

core-policy-joined-burst = Deo navale novih članova (ukupno { $count })

core-policy-barely-posted = Skoro bez poruka

core-policy-repeated-one-message-times = { $count ->
    [1] Ista poruka ponovljena jednom
    [one] Ista poruka ponovljena { $count } put
    [few] Ista poruka ponovljena { $count } puta
   *[other] Ista poruka ponovljena { $count } puta
}

core-policy-posted-flagged-link = { $count ->
    [one] { $count } sumnjiv link
    [few] { $count } sumnjiva linka
   *[other] { $count } sumnjivih linkova
}

core-policy-posted-flagged-link-s = { $count ->
    [one] { $count } sumnjiv link
    [few] { $count } sumnjiva linka
   *[other] { $count } sumnjivih linkova
}: { $domains }

core-policy-used-time = Upotrebljeno: { $name } { $count ->
    [1] (jednom)
    [one] ({ $count } put)
    [few] ({ $count } puta)
   *[other] ({ $count } puta)
}

core-policy-matched-rule = Ispunjen uslov: { $rule }

core-policy-long-standing-member = Dugo u zajednici

core-policy-sent-messages = { $count ->
    [one] { $count } poruka
    [few] { $count } poruke
   *[other] { $count } poruka
} za { $seconds } sek

core-raid-community-owner = Vlasnik zajednice

core-raid-holds-role = Ima ulogu

core-raid-posted-same-message-other = { $count ->
    [one] Ista poruka kao kod još { $count } člana
    [few] Ista poruka kao kod još { $count } člana
   *[other] Ista poruka kao kod još { $count } članova
}

core-raid-joined-last-24h = U zajednici manje od 24 sata

core-raid-never-posted = Nijedna poruka do sada

core-raid-only-message = Samo { $count ->
    [one] { $count } poruka
    [few] { $count } poruke
   *[other] { $count } poruka
}

core-raid-repeats-one-message = Ponavlja istu poruku

core-raid-long-standing-active-member = Dugo u zajednici, aktivno učestvuje

core-raid-varied-conversation-history = Raznovrsne poruke u istoriji

core-community-svg-supported-community-icons = SVG nije podržan za ikonice i banere zajednica

core-community-relay-stopped-answering = Relej je prestao da odgovara

core-community-still-connecting-wait-moment = { $network } se još povezuje. Sačekaj malo i pokušaj ponovo.

core-community-none-community-relays-reachable = Nijedan relej ove zajednice nije dostupan preko mreže { $network }.

core-community-no-relay-accepted-event = Nijedan relej nije prihvatio događaj

core-community-no-relay-accepted-the-event-within = Nijedan relej nije prihvatio događaj za { $seconds } sek

core-community-only-community-staff-hold = Ključ za pisanje u ovoj zajednici ima samo njeno osoblje. Zamoli admina da te ponovo unapredi

core-community-already-invite-link-labeled = Već imaš link pozivnice sa oznakom „{ $label }”. Izaberi drugu oznaku.

core-community-needs-permission = Potrebna je dozvola „{ $permission }” ({ $action })

core-community-category-needs-name = Unesi naziv kategorije

core-community-holds-most-categories = Zajednica može da ima najviše { $max } kategorija

core-community-no-room-another-category = Nema mesta za još jednu kategoriju

core-community-no-room-between-those = Nema mesta između tih kategorija

core-community-no-room-between-those-channels = Nema mesta između tih kanala

core-community-category-sets-own-permissions = Ova kategorija ima svoje dozvole, pa ti za kanal u njoj treba dozvola „Upravljanje ulogama”

core-community-duplicate-private-channel-read = Ne možeš da dupliraš privatni kanal koji ne možeš da čitaš

core-community-channel-permissions-set-above = Ovaj kanal ima dozvole postavljene iznad tvojih uloga, pa može da ga duplira samo neko iznad tebe

core-community-channel-made-but-not = Kanal je napravljen, ali nije sve kopirano: { $error }

core-community-no-room-order-these = Nema mesta za ovaj redosled

core-community-making-channel-private-needs = Da bi kanal mogao da bude privatan, zajednica mora da koristi nove uloge

core-community-only-edit-private-channel = Možeš da menjaš samo privatne kanale koje možeš da čitaš
core-community-turn-view-channel-back = Ponovo uključi „Pregled kanala“ za sve pre nego što ovaj kanal učiniš javnim

core-community-channel-public-every-member = Kanal je javan: svi članovi ga već čitaju

core-community-channel-is-public-every-member-already = Kanal je javan: svi članovi ga već čitaju

core-community-not-authorized-manage-channel = Nemaš dozvolu da upravljaš pristupom ovom kanalu

core-community-channel-no-permission-less = Kanal nema ulogu samo za pristup, bez drugih dozvola, koja bi mogla da se dodeli

core-community-channel-public-there-no = Kanal je javan, pa nema pristupa koji bi mogao da se oduzme

core-community-owner-supreme-cannot-removed = Vlasnik je iznad svih i ne može da se ukloni

core-community-channel-access-role-not = Uloga za pristup ovom kanalu još nije učitana. Pokušaj ponovo kad kontrolni podaci stignu sa releja

core-community-we-hold-no-key = Na ovom uređaju nema ključa za ovaj kanal, pa ne može ni da se zameni

core-community-roster-read-whole-no = Spisak članova nije učitan do kraja, pa još nijedan kanal nije dobio novi ključ

core-community-the-roster-couldn-t-be-read = Spisak članova nije učitan do kraja, pa još nijedan kanal nije dobio novi ključ. Novi pokušaj sledi pri narednom osvežavanju

core-community-too-many-invite-links = Previše je linkova pozivnica za sinhronizaciju. Prvo opozovi neke ili sačekaj da isteknu

core-community-private-channel-key-not = Ključ za ovaj privatni kanal još nije stigao

core-community-copy-invite-list-read = Jedna kopija tvoje liste pozivnica ne može da se pročita, pa nije ni zamenjena: { $error }

core-community-channel-pins-sealed-under = Zakačene poruke u ovom kanalu su zaključane ključem koji nemaš. Novo kačenje bi ih obrisalo

core-community-channel-already-holds-pins = Ovaj kanal već ima { $max } zakačenih poruka. Prvo otkači neku

core-community-message-not-found-device = Poruka nije pronađena u istoriji na ovom uređaju

core-community-message-wrap-no-longer = Releji ove zajednice više nemaju original te poruke

core-community-message-from-key-epoch = Ta poruka je iz epohe čiji ključ ovaj uređaj više nema

core-community-message-seal-form-cannot = Poruka zapečaćena na ovaj način ne može da se zakači

core-community-message-proof-did-not = Provera autentičnosti ove poruke nije uspela

core-community-message-from-root-epoch = Ta poruka je iz osnovne epohe koju ovaj uređaj više nema

core-community-no-invite-list-found = Nije pronađena lista pozivnica iz koje bi nešto moglo da se opozove

core-community-control-plane-read-whole = Kontrolni podaci nisu učitani do kraja

core-community-invite-expired = Ova pozivnica je istekla

core-community-invite-link-been-revoked = Ovaj link pozivnice je opozvan

core-community-invite-bundle-not-found = Podaci pozivnice nisu pronađeni na relejima

core-community-timed-out-here-until = Ne možeš da pišeš ovde do { $time }

core-community-not-authorized-kick-member = Nemaš dozvolu da izbaciš ovog člana

core-community-only-time-out-members = Možeš da ućutkaš samo članove ispod sebe, uz dozvolu „Ućutkavanje članova”

core-community-nickname-hold-line-breaks = Nadimak ne može da sadrži prelom reda ni kontrolne znakove

core-community-nickname-most-characters = Nadimak može da ima najviše { $max } znakova

core-community-change-nickname-here = Ovde ne možeš da promeniš svoj nadimak

core-community-only-change-nicknames-members = Možeš da menjaš nadimke samo članovima ispod sebe, uz dozvolu „Upravljanje nadimcima”

core-community-do-not-outrank-member = Tvoja uloga nije iznad uloge ovog člana

core-community-rescuing-stranded-members-requires = Odsečene članove može da vrati samo vlasnik ili neko sa dozvolom „Banovanje članova”

core-community-rescue-requires-split-community = Vraćanje odsečenih članova radi samo u podeljenoj zajednici (nema kontrolnog ključa)

core-community-dissolved-accepts-no-new = Ova zajednica je raspuštena i više ne prima moderatorske radnje

core-community-hide-message-channel = Ne možeš da sakriješ tu poruku u ovom kanalu

core-community-hide-system-channel = Ne možeš da sakriješ sistemske poruke u ovom kanalu

core-community-only-owner-dissolve-community = Samo vlasnik može da raspusti zajednicu

core-community-been-dissolved-cannot-founded = Ova zajednica je raspuštena i ne može ponovo da se osnuje

core-community-founding-requires-ban-permission = Za ponovno osnivanje potrebna je dozvola „Banovanje članova” i uloga iznad svih uklonjenih članova

core-community-control-plane-too-deep = Kontrolni podaci zajednice su trenutno preobimni da se učitaju do kraja. Ponovno osnivanje je zaustavljeno da niko ne bi bio izostavljen.

core-community-do-member = To ne možeš da uradiš ovom članu

core-community-move-them-voice-channel = Premesti člana u glasovni kanal

core-community-banned-from-community = Imaš ban u ovoj zajednici

core-community-fragment-would-not-open = Jedan deo ne može da se otvori, a možda je baš on najnoviji, pa ništa nije upisano

core-community-no-relay-we-write = Nijedan relej na koji se upisuje nije odgovorio na čitanje

core-community-hold-fragments-refusing-rewrite = Dostupni delovi: { $count } od { $total }. Ništa se ne menja dok se ne učitaju svi

core-community-tombstone-published-but-relays = Oznaka brisanja je objavljena, ali je nema na relejima

core-community-admin-rights-synced-device = Tvoja admin prava još nisu sinhronizovana na ovom uređaju. Ponovo otvori zajednicu i pokušaj opet

core-community-founded-mid-action-epoch = Zajednica je u međuvremenu ponovo osnovana (epoha { $old } -> { $new }). Pokušaj ponovo

core-community-hold-community-staff-write = Nemaš ključ za pisanje koji koristi osoblje ove zajednice, pa još ne možeš nikog da unaprediš u osoblje

core-community-held-staff-write-key = Sačuvani ključ za pisanje koji koristi osoblje ove zajednice je oštećen. Ponovo sinhronizuj, pa onda unapređuj članove

core-community-only-community-owner-grant = @admin može da dodeli samo vlasnik zajednice

core-community-only-community-owner-revoke = @admin može da oduzme samo vlasnik zajednice

core-community-managing-roles-needs-manage = Za upravljanje ulogama potrebna je dozvola „Upravljanje ulogama”

core-community-role-current-state-could = Trenutno stanje ove uloge nije dostupno. Pokušaj ponovo kad kontrolni podaci stignu sa releja

core-community-holds-most-roles = Zajednica može da ima najviše { $max } uloga

core-community-there-no-room-beneath = Ispod tvoje uloge nema mesta za novu. Prvo promeni redosled uloga

core-community-give-role-permissions-hold = Ne možeš ulozi da daš dozvole koje nemaš

core-community-only-edit-roles-beneath = Možeš da menjaš samo uloge ispod svoje

core-community-role-channel-changed-once = Kanal uloge ne može da se promeni kad je uloga već napravljena

core-community-move-permissions-hold = Ne možeš da premestiš ulogu „{ $role }”: ima dozvole koje ti nemaš

core-community-still-uses-legacy-roster = Ova zajednica još koristi stari spisak članova

core-community-roles-read-try-again = Uloge zajednice nisu učitane. Pokušaj ponovo

core-community-no-room-left-bottom = Na dnu više nema mesta. Prvo promeni redosled uloga

core-community-only-move-roles-beneath = Možeš da premeštaš samo uloge ispod svoje, i to na mesto ispod svoje

core-community-no-room-between-those-roles-move = Nema mesta između tih uloga. Prvo pomeri susednu

core-community-moving-there-would-take = Ako premestiš ulogu „{ $role }” tamo, izgubiće je članovi kojima ne možeš da je dodeliš

core-community-only-delete-roles-beneath = Možeš da brišeš samo uloge ispod svoje

core-community-give-everyone-permissions-hold = Ne možeš svima da daš dozvole koje nemaš

core-community-only-channel-permissions-set = Za pojedini kanal mogu da se podese samo dozvole za kanale

core-community-no-such-channel-category = Taj kanal ili kategorija ne postoji

core-community-owner-holds-every-permission = Vlasnik svuda ima sve dozvole

core-community-only-set-permissions-hold = Možeš da podešavaš samo dozvole koje imaš, i to za uloge i članove ispod sebe

core-community-syncing-swaps-permissions-set = Sinhronizacija bi promenila dozvole koje ne možeš da podešavaš. Zamoli nekog ko može

core-community-change-who-see-private = Ne možeš da menjaš ko vidi ovaj privatni kanal jer mu ni ti nemaš pristup.

core-community-device-hold-channel-key = Ovaj uređaj nema ključ za taj kanal

core-community-active-signer-account = Aktivni potpisnik ne pripada ovom nalogu

core-community-roster-read-whole-no-key-delivered = Spisak članova nije učitan do kraja. Nijedan ključ nije isporučen

core-community-only-owner-moves-community = Samo vlasnik može da prebaci zajednicu na nove uloge

core-community-already-uses-new-roles = Ova zajednica već koristi nove uloge

core-community-moves-new-roles-most = Na nove uloge može da pređe zajednica sa najviše { $max } kanala

core-community-too-many-roles-carry = Previše je uloga za prenos

core-community-the-control-plane-couldn-t-be = Kontrolni podaci nisu učitani do kraja. Ništa nije promenjeno

core-community-member-holds-permissions-their = Ovaj član ima dozvole koje ti nemaš, pa njegove odluke ne mogu da se zadrže. Zamoli nekog ko ih ima

core-community-member-decided-more-than = Ovaj član ima više odluka nego što staje u jedan zapis. Ništa nije promenjeno

core-community-member-earlier-record-being = Raniji zapis ovog člana trenutno nije dostupan. Ništa nije promenjeno, pokušaj ponovo malo kasnije

core-community-only-owner-sets-owner = Uloge vlasnika može da odredi samo vlasnik

core-community-owner-holds-roles-only = Vlasnik može da ima uloge samo ako zajednica koristi nove uloge

core-community-only-change-roles-members = Možeš da menjaš uloge samo članovima ispod sebe

core-community-grant-beneath-own-role = Ne možeš da dodeliš ulogu „{ $role }”: nije ispod tvoje

core-community-remove-beneath-own-role = Ne možeš da ukloniš ulogu „{ $role }”: nije ispod tvoje

core-community-member-holds-most-roles = Član može da ima najviše { $max } uloga

core-community-give-opens-access-someone = Ne možeš da dodeliš { $what }: time se otvaraju kanali kojima nemaš pristup ({ $channels }). To mora da uradi neko ko ima pristup, ili ga prvo zatraži za sebe.

core-community-member-current-grant-could = Trenutne uloge ovog člana nisu dostupne. Pokušaj ponovo kad kontrolni podaci stignu sa releja

core-community-editing-banlist-needs-ban = Za izmenu liste banovanih potrebna je dozvola „Banovanje članova”

core-community-you-do-not-outrank-a-member = Tvoja uloga nije iznad uloge člana na koga se ovaj ban odnosi

core-community-private-channel-details-sealed = Detalji ovog privatnog kanala su zaključani ključem koji ovaj uređaj nema

core-community-history-read-full-try = Istorija ove zajednice nije učitana do kraja. Pokušaj ponovo za koji trenutak

core-move-relay-address = { $address } nije adresa releja

core-move-community-needs-least-one = Zajednici treba bar jedan relej

core-move-community-lists-most-relays = Zajednica može da ima najviše { $max } releja

core-move-answer = Relej { $relay } ne odgovara

core-move-account-changed-during-move = Nalog je promenjen tokom premeštanja

core-move-accept-which-concord-community = Relej { $relay } ne prihvata { $what }, a to je potrebno svakoj Concord zajednici, pa ništa nije promenjeno. Odgovor releja: { $error }

core-move-rate-limiting-check-relay = Relej je ograničavao broj zahteva tokom provere. Ako pod opterećenjem odbacuje ono što je već prihvatio, gubile bi se objave ove zajednice kad je gužva.

core-move-said-saved-test-but = Relej { $relay } tvrdi da je sačuvao probni zapis ({ $what }), ali ga ne vraća, pa ništa nije promenjeno.{ $load }

core-move-only-reached-over-device = Relej { $relay } je dostupan samo preko mreže { $kind }, a ovaj uređaj je trenutno ne koristi. Provera zato nije moguća i ništa nije promenjeno.

core-move-checking = Provera: { $relay }

core-move-checking-relays = { $count ->
    [one] Provera { $count } releja
    [few] Provera { $count } releja
   *[other] Provera { $count } releja
}

core-move-copying-message-history-far = Kopiranje istorije poruka (do sada { $count })

core-move-refused-some-message-history = Relej { $relay } je odbio deo istorije poruka ({ $error })

core-move-catching-up-anything-posted = Preuzimanje onoga što je objavljeno u međuvremenu

core-move-channel-histories-read-whole = { $count ->
    [one] Istorija { $count } kanala nije učitana do kraja sa starih releja, pa na novim možda neće biti nekih starih objava
    [few] Istorija { $count } kanala nije učitana do kraja sa starih releja, pa na novim možda neće biti nekih starih objava
   *[other] Istorija { $count } kanala nije učitana do kraja sa starih releja, pa na novim možda neće biti nekih starih objava
}

core-move-reading-community-from-relays = Učitavanje zajednice sa njenih releja

core-move-none-relays-could-read = Nijedan relej zajednice nije mogao da se pročita

core-move-read-end = Podaci sa releja { $relay } nisu učitani do kraja

core-move-read-whole = Nije učitano do kraja

core-move-community-rules-read-full = Pravila ove zajednice nisu učitana do kraja ({ $error }), pa ništa nije promenjeno.

core-move-parts-community-history-read = { $count ->
    [one] { $count } deo istorije zajednice nije učitan do kraja sa starih releja
    [few] { $count } dela istorije zajednice nisu učitana do kraja sa starih releja
   *[other] { $count } delova istorije zajednice nije učitano do kraja sa starih releja
}

core-move-copying-community-structure = Kopiranje strukture zajednice

core-move-accept-all-community-events = Relej { $relay } nije prihvatio sve događaje zajednice, pa ništa nije promenjeno. Odgovor releja: { $error }

core-move-confirming-holds = Provera da li je sve stiglo na { $relay }

core-move-accepted-community-events-but = Relej { $relay } je prihvatio događaje zajednice, ali ih ne vraća sve, pa ništa nije promenjeno.

core-move-announcing-move = Objavljivanje premeštanja

core-move-community-no-longer-held = Ove zajednice više nema na uređaju

core-move-community-relays-changed-while = Releji zajednice su promenjeni tokom premeštanja, pa ništa nije objavljeno. Pokušaj ponovo

core-move-none-current-relays-took = Nijedan od trenutnih releja nije prihvatio obaveštenje o premeštanju. Članovi ne bi saznali za njega, pa ništa nije promenjeno ({ $error })

core-move-take-announcement = Relej { $relay } nije prihvatio obaveštenje o premeštanju ({ $error })

core-move-updating-community-list = Ažuriranje tvoje liste zajednica

core-channel-join-calls-channel = Ne možeš da ulaziš u pozive u ovom kanalu

core-channel-only-channel-writers-post = Ovde mogu da pišu samo članovi koji imaju dozvolu za pisanje u ovom kanalu

core-crypto-account-changed-before-write = Nalog je promenjen pre ovog upisa i njegov ključ više nije otključan

core-crypto-decryption-failed-wrong-key = Dešifrovanje nije uspelo (pogrešan ključ ili oštećeni podaci)

core-crypto-account-key-derivation-from = Ovaj nalog je zaštićen u novijoj verziji aplikacije Vector. Ažuriraj je da ga otključaš

core-crypto-account-key-derivation-record = Podaci za otključavanje ovog naloga su oštećeni

core-crypto-account-encryption-changed-while = Šifrovanje ovog naloga se promenilo tokom otključavanja. Unesi PIN ponovo

core-crypto-incorrect-password = Pogrešna lozinka

core-crypto-encryption-failed = Šifrovanje nije uspelo: { $error }

core-crypto-file-too-large-encrypt = Fajl je prevelik da se šifruje kao jedan prilog (više od 64 GiB)

core-crypto-refusing-download-name-outside = Preuzimanje je odbijeno jer naziv fajla vodi van foldera za preuzimanja

core-crypto-file-changed-while-being = Fajl se promenio tokom slanja. Priloži ga ponovo da ga pošalješ.

core-delete-account-changed-before-deletion = Nalog je promenjen pre nego što je brisanje potpisano

core-emoji-pack-not-found-any = Paket nije pronađen ni na jednom releju

core-emoji-equip-most-packs-remove = Možeš da koristiš najviše { $max } paketa. Ukloni neki da dodaš drugi.

core-emoji-pack-hold-most-emojis = Paket može da ima najviše { $max } emodžija.

core-emoji-cannot-delete-pack-own = Ne možeš da obrišeš paket koji nije tvoj

core-emoji-account-swapped-during-reorder = Nalog je promenjen tokom promene redosleda, pa je radnja prekinuta

core-send-too-large-send-once = Preveliko za slanje: { $size } posle šifrovanja, a releji primaju najviše 64 KB

core-send-read-file = Fajl ne može da se pročita: { $error }

core-send-upload-failed = Otpremanje nije uspelo:

core-send-upload-failed-error = Otpremanje nije uspelo: { $error }

core-send-no-relay-accepted-message = Nijedan relej nije prihvatio poruku.

core-send-failed-send-dm-after = Privatna poruka nije poslata (broj pokušaja: { $max }). Nijedan relej je nije prihvatio

core-send-invalid-npub = Neispravan npub: { $error }

core-i2p-service-port-i2p-sam = Servis na portu { $port } nije I2P SAM most.

core-i2p-sam-port = SAM { $version } na portu { $port }

core-i2p-not-answering = Ne odgovara

core-i2p-building = Povezivanje… { $seconds } sek

core-i2p-off-i2p-only = Isključeno (samo I2P)

core-i2p-no-outproxy-answering = Nijedan izlazni proksi ne odgovara

core-i2p-through = Preko: { $name }

core-i2p-not-used-yet = Još nije korišćeno

core-i2p-reach-i2p-router-127 = Tvoj I2P ruter nije dostupan na 127.0.0.1:{ $port }.

core-i2p-router-open-session = Ruter nije uspeo da otvori sesiju: { $error }

core-i2p-lost-i2p-session-reconnecting = I2P sesija je prekinuta. Ponovo se povezujemo.

core-i2p-refused-port = Port { $port } je odbijen ({ $code })

core-i2p-busy = Zauzeto ({ $code })

core-i2p-router-closed-session = Ruter je zatvorio sesiju

core-i2p-router-closed-connection = Ruter je prekinuo vezu

core-i2p-no-router-answered-port = Nijedan ruter ne odgovara na portu { $port }

core-i2p-found-router-sam = Ruter je pronađen. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Nijedan ruter ne odgovara na ovom portu.

core-i2p-port-sam-bridge = Na ovom portu nije SAM most.

core-i2p-router-asks-sam-username = Ruter traži SAM korisničko ime i lozinku.

core-i2p-router-turned-down-sam = Ruter je odbio SAM korisničko ime ili lozinku.

core-i2p-router-sam-too-old = SAM na tvom ruteru je prestar. Za Vector je potreban 3.2 ili noviji.

core-i2p-router-speaks-sam-vector = Tvoj ruter koristi SAM { $version }. Za Vector je potreban 3.2 ili noviji.

core-i2p-looking = Traženje…

core-i2p-tunnels = Tuneli

core-i2p-ready = Spremno

core-i2p-waiting = Čekanje…

core-image-svg-images-supported-use = SVG slike nisu podržane. Koristi PNG, JPEG, GIF ili WebP

core-image-not-image-vector-read = Vector ne može da otvori ovu sliku (podržani su PNG, JPEG, GIF i WebP)

core-image-read-strip-metadata = Ovaj { $format } ne može da se pročita da bi mu se uklonili metapodaci

core-image-x-too-many-pixels = Ova slika je { $width }x{ $height }: previše piksela za ponovno kodiranje

core-image-brought-under-kb = Ova slika ne može da se smanji ispod { $size } KB

core-image-gif-declares-x-canvas = Ovaj GIF je { $width }x{ $height }, a dozvoljeno je najviše 4096x4096

core-inbox-i2p-only-their-inbox = Uključena je opcija „Samo I2P”, pa releji na koje ova osoba prima poruke nisu dostupni.

core-inbox-their-inbox-relays-only = Releji na koje ova osoba prima poruke dostupni su samo preko mreže { $network }.

core-inbox-none-their-inbox-relays = Nijedan relej na koji ova osoba prima poruke nije dostupan na ovoj mreži.

core-inbox-i2p-only-vector-find = Uključena je opcija „Samo I2P”, pa Vector ne može da pronađe releje na koje ova osoba prima poruke.

core-inbox-vector-find-their-inbox = Vector na ovoj mreži ne može da pronađe releje na koje ova osoba prima poruke.

core-app-dms-no-per-message = U privatnim porukama rok trajanja ne može da se zada za svaku poruku posebno

core-app-only-own-author-withdraw = Reakciju može da povuče samo onaj ko ju je dodao

core-app-empty-image-file = Fajl slike je prazan

core-app-no-blossom-servers-configured = Nije podešen nijedan Blossom server

core-app-not-vector-invite-link = Ovo nije Vector link pozivnice

core-app-community-been-dissolved-invite = Ova zajednica je raspuštena, pa je pozivnica uklonjena

core-app-npub-hex-pubkey = { $bot } nije npub ni hex javni ključ

core-app-empty-file = Prazan fajl

core-app-community-been-dissolved = Ova zajednica je raspuštena

core-app-reacted-message-not-found = Poruka na koju se odnosi reakcija nije pronađena

core-app-message-not-found-already = Poruka nije pronađena (možda je već obrisana)

core-app-no-such-channel-community = Taj kanal ne postoji u ovoj zajednici

core-app-private-channel-no-key = Ovaj privatni kanal još nema ključ (čeka se isporuka novog)

core-app-moderation-tools-require-concord = Alati za moderaciju rade samo u Concord v2 zajednicama

core-app-policies-require-concord-v2 = Pravila moderacije rade samo u Concord v2 zajednicama

core-app-policy-exceeds-maximum-document = Pravilo moderacije prelazi najveću dozvoljenu veličinu dokumenta

core-app-none-relays-answered = Nijedan od tvojih releja nije odgovorio

core-app-founding-requires-concord-v2 = Ponovno osnivanje radi samo u Concord v2 zajednicama

core-app-kicking-requires-concord-v2 = Izbacivanje radi samo u Concord v2 zajednicama

core-app-pins-only-available-concord = Zakačene poruke postoje samo u Concord v2 zajednicama

core-app-message-not-pinned = Ta poruka nije zakačena

core-app-pin-carries-no-attachment = Ova zakačena poruka nema prilog

core-app-roles-need-concord-v2 = Uloge rade samo u Concord v2 zajednicama

core-app-new-roles-channel-access = Uz nove uloge, pristup kanalu se podešava na samom kanalu

core-app-needs-concord-v2-community = Za ovo je potrebna Concord v2 zajednica

core-app-rescuing-requires-concord-v2 = Vraćanje odsečenih članova radi samo u Concord v2 zajednicama

core-app-community-image-url-refused = URL slike zajednice je odbijen: { $error }

core-app-community-image-too-large = Slika zajednice je prevelika

core-app-community-image-failed-integrity = Slika zajednice nije prošla proveru ispravnosti

core-app-relay-address = { $relay } nije adresa releja

core-app-voice-relay-https-address = { $relay }: adresa glasovnog releja mora da počinje sa https://

core-app-most-voice-relays = Najviše glasovnih releja: { $max }

core-app-join-leave-messages-go = Poruke o dolasku i odlasku idu u tekstualni kanal

core-app-new-members-start-public = Novi članovi počinju u javnom tekstualnom kanalu ili forumu

core-app-send-uncompressed-share = { $error }. Pošalji bez kompresije da ostane kako jeste

core-app-invalid-nsec = Neispravan nsec: { $error }

core-media-file-changed-while-being = Fajl se promenio tokom premeštanja

core-media-keep-file = Fajl nije sačuvan: { $error }

core-net-only-http-urls-allowed = Dozvoljeni su samo HTTP(S) linkovi

core-net-private-internal-ip-addresses = Privatne i interne IP adrese nisu dozvoljene

core-net-local-hostnames-not-allowed = Lokalni nazivi hostova nisu dozvoljeni

core-net-vector-open-local-proxy = Vector nije uspeo da otvori svoj lokalni proksi.

core-net-network-changed = Mreža se promenila.

core-embed-not-post-article-video = Ovo ne vodi ni na objavu, ni na članak, ni na video

core-embed-not-found-any-relay = Nije pronađeno ni na jednom releju

core-embed-repost-say-what-reposted = U ovom repostu ne piše šta je repostovano

core-embed-reposted-post-wasn-found = Repostovana objava nije pronađena

core-embed-unsupported-nostr-event-kind = Nepodržan Nostr događaj (vrsta { $kind })

core-notify-sent-message = Nova poruka

core-notify-sent-you-a-message = Imaš novu poruku

core-notify-new-message = Nova poruka

core-notify-received-message = Stigla ti je poruka

core-pins-pin-up-chats-unpin = Možeš da zakačiš najviše { $max } ćaskanja. Prvo otkači neko

core-pins-chat-not-pinned = To ćaskanje nije zakačeno

core-profile-relays-one-vector-read = Vector ne može da pročita tvoj profil sa releja, pa ga nije menjao

core-profile-find-profile-relays = Tvoj profil nije pronađen na tvojim relejima

core-profile-read-profile-from-relays = Tvoj profil nije učitan sa tvojih releja

core-rail-arranged-newer-version-vector = Ovu traku je uredila novija verzija aplikacije Vector

core-rail-holds-most-folders = Traka može da ima najviše { $max } foldera

core-rail-no-such-folder = Taj folder ne postoji

core-rail-no-such-row = Taj red ne postoji

core-rail-no-such-community = Ta zajednica ne postoji

core-download-file-exceeds-maximum-download = Fajl prelazi najveću dozvoljenu veličinu za preuzimanje

core-download-cancelled = Preuzimanje je otkazano

core-download-failed-prepare-download = Priprema preuzimanja nije uspela

core-download-failed-save-download = Preuzeti fajl nije sačuvan

core-expiry-message-already-expired = Ta poruka je već istekla

core-signer-network-changed-try-again = Mreža se promenila. Pokušaj ponovo.

core-signer-connected-yet = Tvoj potpisnik još nije povezan.

core-signer-invalid-bunker-url = Neispravan bunker URL: { $error }

core-start-pinned = Ovo ne može da se zakači

core-start-pins-were-arranged-newer = Tvoje zakačene stavke su raspoređene u novijoj verziji aplikacije Vector. Ažuriraj je da ih menjaš

core-start-holds-up-pins = U Glavni meni staje najviše { $max } zakačenih stavki

core-sync-archive-full-chats = Arhiva je puna (broj ćaskanja: { $max })

core-sync-still-syncing-settings-try = Tvoja podešavanja se još sinhronizuju. Pokušaj ponovo za koji trenutak

core-sync-list-full-would-no = Ova lista je puna: više ne bi stala u jedan događaj

core-tor-exit-timed-out-reaching = Izlazni čvor mreže Tor nije na vreme dobio odgovor ovog servera.

core-tor-timed-out-building-path = Tor nije na vreme uspostavio putanju. Pokušaj ponovo.

core-tor-server-refused-connection-from = Ovaj server je odbio vezu preko mreže Tor.

core-tor-no-tor-exit-allows = Nijedan izlazni čvor mreže Tor ne dozvoljava ovaj port.

core-tor-exit-find-server = Izlazni čvor mreže Tor ne može da pronađe ovaj server.

core-tor-exit-reach-server = Ovaj server nije dostupan preko izlaznog čvora mreže Tor.

core-tor-server-closed-connection = Ovaj server je prekinuo vezu.

core-tor-relays-busy-try-again = Tor releji su zauzeti. Pokušaj ponovo.

core-tor-onion-service-found = Ovaj onion servis ne može da se pronađe.

core-tor-onion-service-online-right = Ovaj onion servis trenutno nije na mreži.

core-tor-reach-onion-service = Ovaj onion servis nije dostupan.

core-tor-onion-service-answered-incorrectly = Ovaj onion servis je neispravno odgovorio.

core-tor-onion-service-needs-key = Za ovaj onion servis je potreban ključ koji Vector nema.

core-tor-onion-address-valid = Ta onion adresa nije ispravna.

core-tor-reach-server = Ovaj server nije dostupan preko mreže Tor.

core-tor-needs-data-directories = Za Tor su potrebni njegovi folderi sa podacima.

core-tor-timed-out-after = Tor nije odgovorio ni posle { $seconds } sek.

core-tor-closed-connection = Tor je prekinuo vezu.

core-tor-program-port-tor = Program na ovom portu nije Tor.

core-tor-refused-vector-connection = Tor je odbio vezu iz aplikacije Vector.

core-tor-answered-incorrectly = Tor je neispravno odgovorio.

core-tor-exit-policy-refused-connection = Pravila izlaznog čvora mreže Tor ne dozvoljavaju ovu vezu.

core-tor-exit-reach-server-network = Mreža ovog servera nije dostupna preko izlaznog čvora mreže Tor.

core-tor-onion-service-descriptor-invalid = Deskriptor ovog onion servisa nije ispravan.

core-tor-waiting-tor-port-open = Čekamo Tor na portu { $port }. Otvori Tor Browser ili pokreni tor.

core-tor-waiting-tor-open-tor = Čekamo Tor. Otvori Tor Browser ili pokreni tor.

core-tor-vector-built-without-tor = Ova verzija aplikacije Vector je napravljena bez funkcije `tor`.

core-tor-install-via-brew-install = Instaliraj pomoću `brew install obfs4proxy`.

core-tor-install-via-apt-install = Instaliraj pomoću `apt install obfs4proxy` (ili menadžera paketa svoje distribucije).

core-tor-download-obfs4proxy-exe-from = Preuzmi `obfs4proxy.exe` sa torproject.org i dodaj ga u PATH.

core-tor-obfs4-supported-android-yet = Obfs4 još nije podržan na Android-u.

core-tor-install-obfs4proxy-platform-add = Instaliraj `obfs4proxy` za svoju platformu i dodaj ga u PATH.

core-tor-obfs4-bridges-configured-but = Obfs4 mostovi su podešeni, ali `obfs4proxy` (ili `lyrebird`) nije pronađen. { $hint }

core-tor-not-running = Tor nije pokrenut

core-transfer-code-look-right-number = Kod nije ispravan. Sastoji se od broja i tri reči, npr. 7-orbit-lemon-stage.

core-transfer-one-code-words-check = „{ $word }” nije među rečima koje se koriste u kodu. Proveri kako je napisano.

core-transfer-account-no-key-device = Ovaj nalog na ovom uređaju nema ključ koji bi mogao da se prenese

core-transfer-newer-transfer-replaced-one = Ovaj prenos je zamenjen novijim

core-transfer-no-transfer-running = Nijedan prenos nije u toku

core-transfer-codes-match-check-code = Kodovi se ne poklapaju. Proveri kod i pokušaj ponovo.

core-transfer-another-device-tried-use = Drugi uređaj je pokušao da iskoristi ovaj kod, pa je prenos zaustavljen. Počni ispočetka sa novim kodom.

core-transfer-both-devices-signed-new = Oba uređaja su već prijavljena. Na novom uređaju, na ekranu za prijavu, izaberi „Prijavi se pomoću drugog uređaja”.

core-transfer-neither-device-signed-signed = Nijedan uređaj nije prijavljen. Na uređaju na kom koristiš nalog otvori Podešavanja i izaberi „Prijavi se na drugom uređaju”.

core-transfer-other-device-running-different = Na drugom uređaju je drugačija verzija aplikacije Vector. Ažuriraj je na oba i pokušaj ponovo.

core-transfer-declined-other-device = Prenos je odbijen na tvom drugom uređaju.

core-transfer-account-arrive-intact-nothing = Nalog nije stigao čitav, pa ništa nije sačuvano. Pokušaj ponovo.

core-transfer-number-entered-wrong-too = Previše puta je unet pogrešan broj. Počni ispočetka.

core-transfer-something-went-wrong-between = Došlo je do greške između uređaja. Pokušaj ponovo.

core-transfer-both-devices-same-side = Oba uređaja su na istoj strani prenosa. Jedan mora da bude prijavljen, a drugi nov.

core-transfer-the-number-was-entered-wrong-too = Na tvom drugom uređaju je previše puta unet pogrešan broj. Počni ispočetka.

core-transfer-other-device-stopped-waiting = Drugi uređaj je prestao da čeka. Počni ispočetka.

core-transfer-cancelled-other-device = Prenos je otkazan na tvom drugom uređaju.

core-transfer-lost-connection-relays-check = Veza sa relejima je prekinuta. Proveri internet vezu i da li je sat na uređaju tačan.

core-transfer-nothing-happened-while-transfer = Neko vreme se ništa nije dešavalo, pa je prenos zaustavljen. Počni ispočetka kad ti odgovara.

core-transfer-code-expired-start-again = Kod je istekao. Počni ispočetka da dobiješ novi.

core-transfer-reach-relays-check-connection = Releji nisu dostupni. Proveri internet vezu i pokušaj ponovo.

core-network-valid-server-address = To nije ispravna adresa servera.

core-network-enter-b32-i2p-address = Unesi .b32.i2p adresu.

core-network-enter-onion-address = Unesi .onion adresu.

core-network-addresses-supported-yet = { $kind } adrese još nisu podržane.

core-network-already-running = Mreža je već pokrenuta.

core-network-add-up-8-outproxies = Možeš da dodaš najviše 8 izlaznih proksija.

core-network-enter-name-up-32 = Unesi naziv do 32 znaka.

core-network-enter-b32-i2p-i2p = Unesi .b32.i2p ili .i2p adresu.

core-network-outproxy-already-list = Ovaj izlazni proksi je već na listi.

core-network-keep-one-outproxy-turn = Ostavi uključen bar jedan izlazni proksi ili uključi „Samo I2P”.

core-network-save-applies-until-vector = Ovo nije sačuvano. Važi dok se Vector ponovo ne pokrene.


core-network-vector-still-connecting = Vector se još povezuje.

core-network-still-connecting = { $network } se još povezuje.

core-network-cant-reach-tor = Tor nije dostupan na 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Ovaj I2P naziv nije u adresaru tvog rutera. Koristi njegovu .b32.i2p adresu.

core-network-i2p-address-online-right = Ova I2P adresa trenutno nije na mreži.

core-network-outproxy-reach-server = Ovaj server nije dostupan preko izlaznog proksija { $name }.

core-network-no-outproxy-here-allows = Nijedan izlazni proksi ovde ne dozvoljava port { $port }.

core-network-timed-out = Vreme je isteklo.

core-network-use-wss-ws-i2p = Koristi wss://, a za .i2p ili .onion adrese ws://.

core-network-relay-url-must-include = URL releja mora da sadrži adresu servera

core-network-server-only-reachable-over = Ovaj server je dostupan samo preko mreže { $network }.

core-network-vector-reach-addresses-yet = Vector još ne može da pristupi { $network } adresama.

core-network-i2p-only-server-off = Uključena je opcija „Samo I2P”, pa je ovaj server isključen.

core-network-i2p-reach-bare-ip = I2P ne može da pristupi običnoj IP adresi.

core-network-local-addresses-reachable-over = Lokalne adrese nisu dostupne preko mreže I2P.

core-network-blocked = Blokirano: { $detail }

core-network-inside = Unutar mreže { $network }

core-network-through-onion-address = Preko svoje onion adrese
core-network-through-i2p-address = Preko svoje I2P adrese

core-network-through-tor = Preko mreže Tor

core-network-through-outproxy = Preko izlaznog proksija { $name }

core-network-through-an-outproxy = Preko izlaznog proksija

core-network-build-include = Ova verzija ne podržava { $network }.

core-network-look-up-i2p-only = Provera nije moguća u režimu „Samo I2P”.

core-network-relay-no-onion-address = Za ovaj relej nije navedena onion adresa.
core-network-relay-no-i2p-address = Za ovaj relej nije navedena I2P adresa.

core-network-relay-onion-address = Za ovaj relej je navedena onion adresa.
core-network-relay-i2p-address = Za ovaj relej je navedena I2P adresa.

core-network-checked-serves = Provereno. Vodi na { $host }.

core-network-address-serve-vector-use = Ova adresa ne vodi na { $host }. Vector je neće koristiti.

core-network-connect-check-address = Poveži se na mrežu { $network } da proveriš ovu adresu.

core-network-server-no-onion-address = Ovaj server još nema onion adresu.
core-network-server-no-i2p-address = Ovaj server još nema I2P adresu.

core-network-cancelled = Otkazano.

core-wallpaper-image-too-large-mb = Slika je prevelika ({ $size } MB). Pozadina može da ima najviše { $max } MB.

core-wallpaper-wallpapers-must-image-files = Pozadina mora da bude slika.

core-wallpaper-svg-too-complex-use = Taj SVG je previše složen za pozadinu.

core-wallpaper-no-wallpaper-preview-publish = Nema pregleda pozadine za objavljivanje. Prvo izaberi sliku.

core-wallpaper-upload-failed = Otpremanje pozadine nije uspelo: { $error }

core-wallpaper-send-wallpaper-check-relays = Pozadina nije poslata. Proveri da li su dostupni releji koje deliš sa ovim kontaktom, pa pokušaj ponovo. ({ $error })

core-wallpaper-download-failed = Preuzimanje pozadine nije uspelo: { $error }

core-wallpaper-remove-wallpaper-check-relays = Pozadina nije uklonjena. Proveri da li su dostupni releji koje deliš sa ovim kontaktom, pa pokušaj ponovo. ({ $error })

core-permission-read-clipboard = Čitanje klipborda

core-permission-write-clipboard = Kopiranje u klipbord

core-permission-autoplay-media = Automatsko puštanje medija

core-permission-screen-capture = Snimanje ekrana

core-permission-midi-devices = MIDI uređaji

core-permission-keep-screen = Ekran stalno uključen

core-permission-speaker-selection = Izbor zvučnika

core-permission-light-sensor = Senzor svetla

core-permission-access-microphone-voice-chat = Pristup mikrofonu za glasovno ćaskanje ili snimanje

core-permission-access-camera-video-calls = Pristup kameri za video-pozive ili fotografije

core-permission-access-device-location = Pristup lokaciji uređaja

core-permission-read-text-from-clipboard = Čitanje teksta iz klipborda

core-permission-copy-text-clipboard = Kopiranje teksta u klipbord

core-permission-enter-fullscreen-mode = Prelazak na ceo ekran

core-permission-automatically-play-audio-video = Automatsko puštanje zvuka i videa

core-permission-capture-screen-window = Snimanje ekrana ili prozora

core-permission-connect-midi-instruments-controllers = Povezivanje sa MIDI instrumentima i kontrolerima

core-permission-play-video-floating-window = Puštanje videa u plutajućem prozoru

core-permission-prevent-screen-from-sleeping = Sprečavanje gašenja ekrana

core-permission-choose-which-speaker-use = Izbor zvučnika za reprodukciju zvuka

core-permission-detect-device-acceleration-movement = Praćenje ubrzanja i kretanja uređaja

core-permission-detect-device-rotation-orientation = Praćenje rotacije i položaja uređaja

core-permission-access-compass-magnetic-field = Pristup podacima kompasa i magnetnog polja

core-permission-detect-ambient-light-levels = Merenje osvetljenja okoline

core-permission-connect-bluetooth-devices = Povezivanje sa Bluetooth uređajima

core-permission-camera = Kamera

core-permission-location = Lokacija

core-permission-fullscreen = Ceo ekran

core-permission-accelerometer = Akcelerometar

core-permission-gyroscope = Žiroskop

core-permission-magnetometer = Magnetometar

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Stavka zadržava svoj ID aplikacije

core-miniapp-only-publisher-edit-listing = Ovu stavku može da menja samo onaj ko ju je objavio

core-miniapp-realtime-unavailable = Veza u realnom vremenu nije dostupna: { $error }

core-miniapp-not-community-channel = Ovo nije kanal zajednice

core-miniapp-invalid-mini-app = Neispravna mini-aplikacija: { $error }

core-miniapp-invalid-manifest-too-large = Neispravan manifest: prevelik je

core-miniapp-invalid-manifest = Neispravan manifest: { $error }

core-search-prepare-failed = Priprema pretrage nije uspela: { $error }

core-search-query-failed = Pretraga nije uspela: { $error }
core-signer-not-answering = Potpisnik ne odgovara. Proveri da li je otvoren i na mreži.
core-signer-undecided = Potpisnik nije na vreme dobio odgovor. Odobri zahtev u njemu, pa pokušaj ponovo.
core-signer-relays-unreachable = Nijedan relej potpisnika nije dostupan. Proveri vezu.
core-signer-declined = Potpisnik je odbio zahtev.
core-signer-dismissed = Potpisnik je zatvoren pre nego što je odgovorio.
core-signer-needs-foreground = Potpisniku treba tvoje odobrenje. Otvori Vector i pokušaj ponovo.
core-signer-missing = Aplikacija potpisnika više nije instalirana. Instaliraj je ponovo, pa pokušaj opet.

core-dm-already-holds-pins = Ovo ćaskanje već ima { $max } zakačenih poruka. Prvo otkači neku.
