### Tekst koji Vectorov mehanizam piše za ljude: pogreške, stanje mreže, pravila moderiranja.

## Prijenos datoteke na medijski poslužitelj.

core-upload-stalled-accepted-nothing-bytes = Prijenos je zapeo: { $server } nije prihvatio ništa { $seconds } s (poslano { $sent } od { $total } bajtova)
core-upload-stalled-received-all-bytes = Prijenos je zapeo: { $server } je primio svih { $total } bajtova, ali nije odgovorio u { $seconds } s
core-upload-request-failed = Zahtjev za prijenos nije uspio: { $error }
core-upload-no-upload-attempts-were = Nije bilo pokušaja prijenosa
core-upload-accepted-upload-but-blob = { $server } je prihvatio prijenos, ali se blob ne može dohvatiti
core-upload-no-media-server-configured = Nije postavljen nijedan medijski poslužitelj.
core-upload-accept-files = { $host } ne prihvaća datoteke vrste { $kind }.
core-upload-refused-files-before = { $host } je već ranije odbio datoteke od { $size }.
core-upload-today-upload-allowance-used = Današnja kvota prijenosa od { $limit } na { $host } je potrošena (do sada preneseno { $used }). Obnavlja se u ponoć po UTC-u.
core-upload-today-s-upload-allowance-on-is = Današnja kvota prijenosa na { $host } je potrošena. Obnavlja se u ponoć po UTC-u.
core-upload-storage-full-delete-some = Tvoj prostor na { $host } je pun ({ $used } od { $limit }). Izbriši neke datoteke ondje ili koristi drugi poslužitelj.
core-upload-storage-full = Tvoj prostor na { $host } je pun.
core-upload-allows-files-up-account = { $host } za tvoj račun dopušta datoteke do { $limit }.
core-upload-accept-file-large = { $host } neće prihvatiti ovako veliku datoteku.
core-upload-accept-kind-file = { $host } ne prihvaća ovu vrstu datoteke.
core-upload-only-takes-uploads-from = { $host } prihvaća prijenose samo s Vector računa koje prepoznaje. { $detail }
core-upload-rate-limiting-try-again = { $host } te ograničava; pokušaj ponovo za { $seconds } s.
core-upload-is-rate-limiting-you-try-again = { $host } te ograničava; pokušaj ponovo uskoro.
core-upload-out-space = { $host } nema više prostora.
core-upload-blocked-file = { $host } je blokirao ovu datoteku.
core-upload-vector-checking-time-relays = Vector provjerava vrijeme s tvojim relejima; pokušaj ponovo za trenutak.
core-upload-turn-decentralised-clock-settings = Uključi Decentralizirani sat u Postavkama ili postavi sat ovog uređaja da se ažurira automatski.
core-upload-rejected-upload-signature-timestamp = { $host } je odbio vremensku oznaku potpisa prijenosa — sat ovog uređaja možda nije točan.
core-upload-rejected-upload-authorization = { $host } je odbio ovlaštenje za prijenos ({ $detail }).
core-upload-hit-internal-error = { $host } je naišao na internu pogrešku.
core-upload-refused-vector-upload-signature = { $host } je odbio Vectorov potpis prijenosa ({ $detail }).
core-upload-having-trouble-http = { $host } ima problema (HTTP { $status }).
core-upload-request-failed-short = Zahtjev za prijenos nije uspio
core-upload-cancelled = Prijenos je otkazan
core-upload-stalled = Prijenos je zapeo
core-upload-stopped-accepting-file-mid = { $host } je usred prijenosa prestao prihvaćati datoteku.
core-upload-could-not-reached = { $host } nije dostupan.
core-upload-altered-file-instead-storing = { $host } je izmijenio datoteku umjesto da je pohrani.
core-upload-no-media-server-is-configured-add = Nije postavljen nijedan medijski poslužitelj. Dodaj ga u Postavke → Mreža.
core-upload-no-media-server-accepted = Nijedan medijski poslužitelj nije prihvatio datoteku:
core-upload-i2p-only-media-servers = Uključeno je samo I2P, pa su tvoji medijski poslužitelji isključeni.
core-upload-take-uploads-from-account = { $host } neće prihvaćati prijenose s ovog računa.
core-upload-allows-files-up = { $host } dopušta datoteke do { $bytes }.
core-upload-invalid-server-url = Neispravan URL poslužitelja: { $error }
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

## Dodavanje medijskog poslužitelja.

core-media-server-url-cannot-empty = URL ne smije biti prazan
core-media-server-url-must-use-https = URL mora koristiti https:// ili http://
core-media-server-url-must-include-host = URL mora sadržavati host
core-media-server-invalid-url = Neispravan URL: { $error }

## Reagiranje na poruku.

core-reaction-message-reached-reaction-limit = Ova poruka je dosegla ograničenje reakcija
core-reaction-used-all-new-reactions = Iskorištene su sve tvoje nove reakcije na ovu poruku

## Pozivi jedan na jedan.

core-call-calls-not-available = Pozivi nisu dostupni
core-call-voice-available-platform-yet = Glas još nije dostupan na ovoj platformi
core-call-not-available-platform = Nije dostupno na ovoj platformi
core-call-not-valid-npub = Nije ispravan npub
core-call-leave-voice-channel-first = Prvo napusti glasovni kanal
core-call-already-call = Već si u pozivu
core-call-no-incoming-call-accept = Nema dolaznog poziva za prihvaćanje
core-call-no-call = Nema poziva
core-call-they-cannot-receive-video = Ne mogu primati video
core-call-their-vector-cannot-play = Vector druge strane ne može reproducirati tvoj video. Novija verzija može.
core-call-screen-recording-off-vector = Snimanje zaslona isključeno je za Vector u postavkama sustava

## Glasovni kanali u zajednici.

core-voice-not-call = Nisi u ovom pozivu
core-voice-unavailable = Glas nije dostupan: { $error }
core-voice-end-call-first = Prvo završi poziv
core-voice-channel = To nije glasovni kanal
core-voice-channel-key-hasn-arrived = Ključ ovog kanala još nije stigao
core-voice-connect-channel = Ne možeš se spojiti na ovaj kanal
core-voice-share-video-channel = Ne možeš dijeliti video u ovom kanalu
core-voice-not-in-that-call = Nisi u tom pozivu
core-voice-moderator-muted-call = Moderator te je utišao u ovom pozivu
core-voice-moderator-deafened-call = Moderator ti je isključio zvuk u ovom pozivu
core-voice-video-ready-call-yet = Video još nije spreman u ovom pozivu
core-voice-they-share-video-here = Ne mogu ovdje dijeliti video
core-voice-no-such-channel = Takav kanal ne postoji

## Pravila moderiranja od kojih zajednica može krenuti: nazivi, opisi, primjeri i postavke.

core-preset-one-message = { $count ->
    [one] { $count } podudaranje
    [few] { $count } podudaranja
   *[other] { $count } podudaranja
} u jednoj poruci
core-preset-window = { $count ->
    [one] { $count } podudaranje
    [few] { $count } podudaranja
   *[other] { $count } podudaranja
} u vremenskom okviru
core-preset-trips = Aktivira se kod { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } riječ
    [few] { $count } riječi
   *[other] { $count } riječi
} na popisu, podudara se s cijelim riječima osim ako ih ne okružiš znakom *.
core-preset-link-domains = Domene poveznica
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } domena
    [few] { $count } domene
   *[other] { $count } domena
} blokirano, uključujući poddomene.
core-preset-same-message-repeated = Ponavljanje iste poruke
core-preset-one-account-posting-same = Jedan račun objavljuje isto iznova i iznova unutar { $minutes ->
    [one] { $minutes } minute
    [few] { $minutes } minuta
   *[other] { $minutes } minuta
}. Velika/mala slova, interpunkcija i znamenke se zanemaruju, pa njihova promjena ne pomaže.
core-preset-one-account-posting-the-same-thing = Jedan račun objavljuje isto iznova i iznova. Velika/mala slova, interpunkcija i znamenke se zanemaruju, pa njihova promjena ne pomaže.
core-preset-posting-too-fast = Prebrzo objavljivanje
core-preset-one-account-messages-counted = Računaju se poruke jednog računa unutar bilo kojih { $seconds ->
    [one] { $seconds } sekunde
    [few] { $seconds } sekunde
   *[other] { $seconds } sekundi
}, bez obzira što pišu.
core-preset-mass-tagging = Masovno označavanje
core-preset-how-many-distinct-people = Koliko RAZLIČITIH osoba jedna poruka imenuje. Ponovljeno označavanje iste osobe računa se jednom.
core-preset-many-accounts-one-line = Mnogo računa, jedan redak
core-preset-more-separate-accounts-posting = { $count } ili više zasebnih računa objavljuje isti redak istovremeno. Obrazac napada (raida).
core-preset-join-flood = Poplava pridruživanja
core-preset-more-joins-within-minutes = { $count } ili više pridruživanja unutar { $minutes ->
    [one] { $minutes } minute
    [few] { $minutes } minuta
   *[other] { $minutes } minuta
}.
core-preset-new-account = Novi račun
core-preset-joined-less-than-hours = Pridruživanje prije manje od { $hours ->
    [one] { $hours } sata
    [few] { $hours } sata
   *[other] { $hours } sati
}.
core-preset-barely-posted = Jedva objavljivao
core-preset-posted-most = Najviše { $count ->
    [one] { $count } objavljena poruka
    [few] { $count } objavljene poruke
   *[other] { $count } objavljenih poruka
}.
core-preset-someone-posts-word-from = Netko objavi riječ s tvog popisa.
core-preset-words-catch = Riječi za hvatanje
core-preset-one-per-line-use = Jedna po retku. Koristi *riječ* za podudaranje unutar dužih riječi.
core-preset-someone-posts-link-domain = Netko objavi poveznicu na domenu s tvog popisa.
core-preset-domains-block = Domene za blokiranje
core-preset-one-per-line-matches = Jedna po retku. Podudara se s domenom i njezinim poddomenama.
core-preset-one-account-posting-same-thing-over-over = Jedan račun objavljuje isto iznova i iznova unutar pola sata. Velika/mala slova, interpunkcija i znamenke se zanemaruju, pa njihova promjena ne pomaže.
core-preset-one-message-naming-crowd = Jedna poruka koja imenuje gomilu. Broje se različite osobe, pa dvadeset označavanja jedne osobe znači jednu osobu — naporno, ali nije napad.
core-preset-one-account-posting-faster = Jedan račun objavljuje brže nego što osoba razumno tipka, bez obzira što piše. Hvata spamera koji mijenja tekst taman toliko da svaki put izgleda drukčije.
core-preset-over-how-many-seconds = Tijekom koliko sekundi
core-preset-span-counts-within-10 = Razdoblje unutar kojeg se računa. 10 hvata nalet; 60 hvata dugotrajnu poplavu.
core-preset-separate-accounts-posting-same = Zasebni računi objavljuju isti redak istovremeno. Obrazac napada (raida).
core-preset-vector-defaults = Vectorove zadane postavke
core-preset-raid-detection-running-here = Otkrivanje napada, već aktivno ovdje. Otvori ga da pročitaš sva pravila ili spremi vlastitu verziju.
core-preset-swarm-fresh-accounts-posting = Roj svježih računa objavljuje isti redak
core-preset-built-anti-raid-policy = Ugrađeno pravilo protiv napada: proaktivno otkriva napade i upozorava te popisom sumnjivaca za brzo rješavanje.
core-preset-what-these-rules-do = Što ova pravila rade
core-preset-every-rule-runs-here = Sva pravila koja se ovdje izvode, redom.
core-preset-how-much-takes-trip = Koliko je potrebno da se pravilo aktivira i koliko je rezultat pouzdan.
core-preset-scam-links = Poveznice za prijevare
core-preset-blocks-link-shorteners-redirectors = Blokira skraćivače i preusmjerivače poveznica iza kojih se kriju prijevare.
core-preset-claim-airdrop-bit-ly = Preuzmi svoj airdrop na bit.ly/…
core-preset-only-catches-shorteners-bundled = Hvata samo skraćivače s priloženog popisa, plus svaku domenu koju dodaš.
core-preset-also-block-these-domains = Blokiraj i ove domene
core-preset-one-per-line-bundled = Jedna po retku. Priloženi popis skraćivača uvijek je uključen.
core-preset-never-flag-these-domains = Nikad ne označavaj ove domene
core-preset-own-links-docs-anything = Tvoje vlastite poveznice, dokumenti, sve čemu vjeruješ.
core-preset-no-spam = Bez spama
core-preset-same-message-over-over = Ista poruka iznova i iznova, s jednog računa ili s više njih.
core-preset-same-pitch-twelve-times = Ista ponuda, dvanaest puta
core-preset-counts-shapes-not-words = Broji oblike, ne riječi: promjena velikih/malih slova, interpunkcije ili znamenki ne pomaže spameru.
core-preset-word-filter = Filtar riječi
core-preset-any-list-words-choose = Bilo koji popis riječi koji odabereš, s iznimkama po kanalu.
core-preset-spoilers-slurs-scam-phrase = Spoileri, uvrede ili fraza iz prijevare
core-preset-whole-words-default-filtering = Prema zadanim postavkama cijele riječi, pa filtriranje riječi „art” ne dira „start”.
core-preset-allowed-these-channels = Dopušteno u ovim kanalima
core-preset-filter-ignores-these-channels = Filtar potpuno zanemaruje ove kanale.
core-preset-mass-tagging-name = Masovno označavanje
core-preset-one-message-names-crowd = Jedna poruka koja imenuje gomilu, a ne osobu.
core-preset-post-tagging-twelve-people = Objava koja odjednom označava dvanaest osoba
core-preset-counts-distinct-people-per = Broji različite osobe po poruci: označavanje jedne osobe dvadeset puta računa se kao jedna, jer to i jest.
core-preset-announcement-channels-where-tagging = Kanali za obavijesti u kojima je označavanje svih upravo svrha.
core-preset-rate-limit = Ograničenje brzine
core-preset-too-many-messages-too = Previše poruka prebrzo s jednog računa, bez obzira što pišu.
core-preset-twelve-messages-ten-seconds = Dvanaest poruka u deset sekundi
core-preset-counts-messages-not-content = Broji poruke, a ne sadržaj: brz tipkač u živahnom kanalu može aktivirati pravilo, pa pregledaj prije uključivanja.
core-preset-start-from-scratch = Kreni od nule
core-preset-empty-policy-name-add = Prazno pravilo. Daj mu ime, dodaj pravila koja želiš i pregledaj prije nego išta počne raditi.
core-preset-whatever-community-actually-needs = Što god ovoj zajednici zaista treba
core-preset-policy-no-rules-catches = Pravilo bez pravila ne hvata ništa, a pregled će ti to i reći.
core-preset-policy-name = Naziv pravila
core-preset-what-will-see-list = Ono što ćeš vidjeti na popisu.
core-preset-add-many-like-any = Dodaj ih koliko želiš. Svako od njih samo može osuditi.
core-preset-these-channels-ignored-entirely = Ovi kanali se potpuno zanemaruju.
core-preset-new-policy = Novo pravilo
core-preset-words = Riječi
core-preset-patterns = Obrasci
core-preset-rules = Pravila
core-preset-expressions = { $count ->
    [one] { $count } izraz
    [few] { $count } izraza
   *[other] { $count } izraza
} uspoređen sa svakom porukom.
core-preset-hits = { $count ->
    [one] { $count } podudaranje
    [few] { $count } podudaranja
   *[other] { $count } podudaranja
}
core-preset-then = { $first }, zatim { $next }

## Zašto je pravilo moderiranja označilo člana, u pregledu.

core-policy-posted-same-message-other = Objavljena ista poruka kao i kod { $count } { $count ->
    [one] drugog člana
    [few] druga člana
   *[other] drugih članova
} — „{ $quoted }”
core-policy-joined-burst = Pridruživanje u naletu od { $count }
core-policy-barely-posted = Jedva da je išta objavio
core-policy-repeated-one-message-times = Jedna poruka ponovljena { $count ->
    [one] jednom
   *[other] { $count } puta
}
core-policy-posted-flagged-link = Objavljeno { $count ->
    [one] { $count } označena poveznica
    [few] { $count } označene poveznice
   *[other] { $count } označenih poveznica
}
core-policy-posted-flagged-link-s = Objavljeno { $count ->
    [one] { $count } označena poveznica
    [few] { $count } označene poveznice
   *[other] { $count } označenih poveznica
}: { $domains }
core-policy-used-time = Korišteno { $name } { $count ->
    [one] (jednom)
   *[other] ({ $count } puta)
}
core-policy-matched-rule = Podudara se s pravilom { $rule }
core-policy-long-standing-member = Dugogodišnji član
core-policy-sent-messages = Poslano { $count ->
    [one] { $count } poruka
    [few] { $count } poruke
   *[other] { $count } poruka
} u { $seconds } s

## Zašto provjera napada sumnja u člana ili ga oslobađa sumnje.

core-raid-community-owner = Vlasnik zajednice
core-raid-holds-role = Ima ulogu
core-raid-posted-same-message-other = Objavljena ista poruka kao i kod { $count } { $count ->
    [one] drugog člana
    [few] druga člana
   *[other] drugih članova
}
core-raid-joined-last-24h = Pridruživanje u zadnja 24 sata
core-raid-never-posted = Nikad ništa nije objavio
core-raid-only-message = Samo { $count ->
    [one] { $count } poruka
    [few] { $count } poruke
   *[other] { $count } poruka
}
core-raid-repeats-one-message = Ponavlja jednu poruku
core-raid-long-standing-active-member = Dugogodišnji, aktivan član
core-raid-varied-conversation-history = Raznolika povijest razgovora

## Zajednice: dopuštenja, uloge, kanali, pozivnice i moderiranje. Pogreške počinju malim slovom na engleskom jer ih aplikacija prikazuje onako kako su napisane; započni ih kako odgovara tvom jeziku.

core-community-svg-supported-community-icons = SVG nije podržan za ikone ili bannere zajednice
core-community-relay-stopped-answering = Relej je prestao odgovarati
core-community-still-connecting-wait-moment = { $network } se još spaja. Pričekaj trenutak i pokušaj ponovo.
core-community-none-community-relays-reachable = Nijedan relej ove zajednice nije dostupan na mreži { $network }.
core-community-no-relay-accepted-event = Nijedan relej nije prihvatio događaj
core-community-no-relay-accepted-the-event-within = Nijedan relej nije prihvatio događaj unutar { $seconds } s
core-community-only-community-staff-hold = Samo osoblje zajednice ima ključ za pisanje ove zajednice; zamoli administratora da ponovno pošalje tvoje unapređenje
core-community-already-invite-link-labeled = Već imaš poveznicu za pozivnicu s oznakom „{ $label }”. Odaberi drugu oznaku.
core-community-needs-permission = { $action } zahtijeva dopuštenje { $permission }
core-community-category-needs-name = Kategorija treba naziv
core-community-holds-most-categories = Zajednica može imati najviše { $max } kategorija
core-community-no-room-another-category = Nema mjesta za još jednu kategoriju
core-community-no-room-between-those = Nema mjesta između tih kategorija
core-community-no-room-between-those-channels = Nema mjesta između tih kanala
core-community-category-sets-own-permissions = Ova kategorija ima vlastita dopuštenja, pa kanal u njoj nad njima traži Upravljanje ulogama
core-community-duplicate-private-channel-read = Ne možeš duplicirati privatni kanal koji ne možeš čitati
core-community-channel-permissions-set-above = Ovaj kanal ima dopuštenja postavljena iznad tvojih uloga, pa ga može duplicirati samo netko iznad tebe
core-community-channel-made-but-not = Kanal je izrađen, ali nije sve kopirano na njega: { $error }
core-community-no-room-order-these = Nema mjesta za slaganje ovih
core-community-making-channel-private-needs = Da bi kanal bio privatan, zajednica mora biti na novim ulogama
core-community-only-edit-private-channel = Možeš uređivati samo privatni kanal koji možeš čitati
core-community-turn-view-channel-back = Ponovno uključi „Pregled kanala” za sve prije nego što ovaj kanal učiniš javnim
core-community-channel-public-every-member = Kanal je javan: svaki član ga već čita
core-community-channel-is-public-every-member-already = Kanal je javan — svaki član ga već čita
core-community-not-authorized-manage-channel = Nemaš ovlasti za upravljanje pristupom ovom kanalu
core-community-channel-no-permission-less = Kanal nema pristupnu ulogu bez dopuštenja koju bi mogao dodijeliti
core-community-channel-public-there-no = Kanal je javan — nema pristupa koji bi se opozvao
core-community-owner-supreme-cannot-removed = Vlasnik je vrhovni i ne može se ukloniti
core-community-channel-access-role-not = Pristupna uloga ovog kanala još nije obrađena — pokušaj ponovo kad je upravljačka ravnina posluži
core-community-we-hold-no-key = Nemamo ključ za ovaj kanal, pa ga ne možemo rotirati
core-community-roster-read-whole-no = Popis članova nije se mogao pročitati u cijelosti, pa još nijedan kanal nije rotiran
core-community-the-roster-couldn-t-be-read = Popis članova nije se mogao pročitati u cijelosti, pa još nijedan kanal nije rotiran; pokušavam ponovo pri sljedećem praćenju
core-community-too-many-invite-links = Previše poveznica za pozivnice za sinkronizaciju: prvo opozovi neke ili pusti da isteknu
core-community-private-channel-key-not = Ključ ovog privatnog kanala još nije stigao
core-community-copy-invite-list-read = Kopija tvog popisa pozivnica nije se mogla pročitati, pa se ne prepisuje: { $error }
core-community-channel-pins-sealed-under = Prikvačene poruke ovog kanala zapečaćene su ključem koji nemaš; prikvačivanje bi ih izbrisalo
core-community-channel-already-holds-pins = Ovaj kanal već ima { $max } prikvačenih poruka; prvo otkvači jednu
core-dm-already-holds-pins = U ovom je chatu već najviše prikvačenih poruka ({ $max }). Prvo otkvači jednu.
core-community-message-not-found-device = Poruka nije pronađena u povijesti ovog uređaja
core-community-message-wrap-no-longer = Releji ove zajednice više ne poslužuju omot (wrap) poruke
core-community-message-from-key-epoch = Ta poruka je iz epohe ključa koju ovaj uređaj više nema
core-community-message-seal-form-cannot = Ova poruka u zapečaćenom obliku ne može se prikvačiti
core-community-message-proof-did-not = Dokaz ove poruke nije prošao provjeru
core-community-message-from-root-epoch = Ta poruka je iz korijenske epohe koju ovaj uređaj više nema
core-community-no-invite-list-found = Nije pronađen popis pozivnica iz kojeg bi se opozvalo
core-community-control-plane-read-whole = Upravljačka ravnina nije se mogla pročitati u cijelosti
core-community-invite-expired = Ova pozivnica je istekla
core-community-invite-link-been-revoked = Ova poveznica za pozivnicu je opozvana
core-community-invite-bundle-not-found = Paket pozivnice nije pronađen na relejima
core-community-timed-out-here-until = Privremeno si utišan ovdje do { $time }
core-community-not-authorized-kick-member = Nemaš ovlasti izbaciti ovog člana
core-community-only-time-out-members = Privremeno možeš utišati samo članove ispod sebe, uz dopuštenje Privremeno utišavanje članova
core-community-nickname-hold-line-breaks = Nadimak ne smije sadržavati prijelome redaka ni kontrolne znakove
core-community-nickname-most-characters = Nadimak može imati najviše { $max } znakova
core-community-change-nickname-here = Ovdje ne možeš promijeniti svoj nadimak
core-community-only-change-nicknames-members = Nadimke možeš mijenjati samo članovima ispod sebe, uz dopuštenje Upravljanje nadimcima
core-community-do-not-outrank-member = Nisi iznad ovog člana
core-community-rescuing-stranded-members-requires = Spašavanje nasukanih članova zahtijeva ovlast za rotaciju (vlasnik ili BAN)
core-community-rescue-requires-split-community = Spašavanje zahtijeva podijeljenu zajednicu (bez ključa upravljanja)
core-community-dissolved-accepts-no-new = Ova zajednica je raspuštena — ne prihvaća nove radnje moderiranja
core-community-hide-message-channel = Ne možeš sakriti tu poruku u ovom kanalu
core-community-hide-system-channel = U ovom kanalu ne možeš sakrivati sistemske poruke
core-community-only-owner-dissolve-community = Samo vlasnik može raspustiti zajednicu
core-community-been-dissolved-cannot-founded = Ova zajednica je raspuštena; ne može se ponovno osnovati
core-community-founding-requires-ban-permission = Ponovno osnivanje zahtijeva dopuštenje BAN i da si iznad svakog uklonjenog člana
core-community-control-plane-too-deep = Upravljačka ravnina zajednice je trenutačno preduboka za potpuno čitanje; ponovno osnivanje je zaustavljeno da nijedan član ne ostane iza.
core-community-do-member = To ne možeš napraviti ovom članu
core-community-move-them-voice-channel = Premjesti ih u glasovni kanal
core-community-banned-from-community = Banovan si iz ove zajednice
core-community-fragment-would-not-open = Fragment se nije htio otvoriti, a možda je najnovija kopija — odbijam pisati
core-community-no-relay-we-write = Nijedan relej na koji pišemo nije odgovorio na čitanje
core-community-hold-fragments-refusing-rewrite = Imamo { $count } od { $total } fragmenata — odbijam prepisati skup koji nismo u potpunosti pročitali
core-community-tombstone-published-but-relays = Nadgrobna oznaka (tombstone) je objavljena, ali nije na relejima
core-community-admin-rights-synced-device = Tvoja administratorska prava još nisu sinkronizirana na ovom uređaju — ponovno otvori zajednicu i pokušaj opet
core-community-founded-mid-action-epoch = Zajednica je ponovno osnovana usred radnje (epoha { $old } -> { $new }); pokušaj ponovo
core-community-hold-community-staff-write = Nemaš ključ za pisanje osoblja ove zajednice, pa još ne možeš unaprijediti u osoblje
core-community-held-staff-write-key = Spremljeni ključ za pisanje osoblja ove zajednice je oštećen; sinkroniziraj ponovo prije unapređenja
core-community-only-community-owner-grant = Samo vlasnik zajednice može dodijeliti @admin
core-community-only-community-owner-revoke = Samo vlasnik zajednice može oduzeti @admin
core-community-managing-roles-needs-manage = Upravljanje ulogama zahtijeva dopuštenje Upravljanje ulogama
core-community-role-current-state-could = Trenutačno stanje ove uloge nije se moglo dohvatiti; pokušaj ponovo kad releji poslože upravljačku ravninu
core-community-holds-most-roles = Zajednica može imati najviše { $max } uloga
core-community-there-no-room-beneath = Ispod tvoje uloge nema mjesta za novu; prvo promijeni redoslijed uloga
core-community-give-role-permissions-hold = Ne možeš ulozi dati dopuštenja koja sam nemaš
core-community-only-edit-roles-beneath = Možeš uređivati samo uloge ispod svoje
core-community-role-channel-changed-once = Kanal uloge ne može se promijeniti nakon što je izrađena
core-community-move-permissions-hold = Ne možeš premjestiti „{ $role }”: ima dopuštenja koja sam nemaš
core-community-still-uses-legacy-roster = Ova zajednica još koristi stari popis članova
core-community-roles-read-try-again = Uloge zajednice nisu se mogle pročitati; pokušaj ponovo
core-community-no-room-left-bottom = Nema više mjesta na dnu; prvo promijeni redoslijed uloga
core-community-only-move-roles-beneath = Možeš premještati samo uloge ispod svoje, na mjesto ispod svoje
core-community-no-room-between-those-roles-move = Nema mjesta između tih uloga; prvo premjesti susjednu
core-community-moving-there-would-take = Premještanje „{ $role }” tamo oduzelo bi je članovima kojima je ne možeš dati
core-community-only-delete-roles-beneath = Možeš brisati samo uloge ispod svoje
core-community-give-everyone-permissions-hold = Ne možeš svima dati dopuštenja koja sam nemaš
core-community-only-channel-permissions-set = Po kanalu se mogu postaviti samo dopuštenja za kanale
core-community-no-such-channel-category = Takav kanal ili kategorija ne postoji
core-community-owner-holds-every-permission = Vlasnik ima svako dopuštenje svugdje
core-community-only-set-permissions-hold = Možeš postaviti samo dopuštenja koja imaš, za uloge i članove ispod sebe
core-community-syncing-swaps-permissions-set = Sinkronizacija zamjenjuje dopuštenja koja ne možeš postaviti; zamoli nekoga tko može
core-community-change-who-see-private = Ne možeš mijenjati tko vidi ovaj privatni kanal: ni sam nemaš pristup njemu.
core-community-device-hold-channel-key = Ovaj uređaj nema ključ tog kanala
core-community-active-signer-account = Aktivni potpisnik nije ovaj račun
core-community-roster-read-whole-no-key-delivered = Popis članova nije se mogao pročitati u cijelosti; nijedan ključ nije isporučen
core-community-only-owner-moves-community = Samo vlasnik prebacuje zajednicu na nove uloge
core-community-already-uses-new-roles = Ova zajednica već koristi nove uloge
core-community-moves-new-roles-most = Zajednica se na nove uloge može prebaciti s najviše { $max } kanala
core-community-too-many-roles-carry = Previše uloga za prijenos
core-community-the-control-plane-couldn-t-be = Upravljačka ravnina nije se mogla pročitati u cijelosti; ništa nije promijenjeno
core-community-member-holds-permissions-their = Ovaj član ima dopuštenja koja ti nemaš, pa se njegove odluke ne mogu zadržati; zamoli nekoga tko ih ima
core-community-member-decided-more-than = Ovaj član je odlučio više nego što jedan zapis može zadržati; ništa nije promijenjeno
core-community-member-earlier-record-being = Raniji zapis ovog člana se ne poslužuje; ništa nije promijenjeno, pokušaj uskoro ponovo
core-community-only-owner-sets-owner = Samo vlasnik postavlja uloge vlasnika
core-community-owner-holds-roles-only = Vlasnik ima uloge samo na novim ulogama
core-community-only-change-roles-members = Uloge možeš mijenjati samo članovima ispod sebe
core-community-grant-beneath-own-role = Ne možeš dodijeliti „{ $role }”: nije ispod tvoje uloge
core-community-remove-beneath-own-role = Ne možeš ukloniti „{ $role }”: nije ispod tvoje uloge
core-community-member-holds-most-roles = Član može imati najviše { $max } uloga
core-community-give-opens-access-someone = Ne možeš dati { $what }: otvara { $channels } kojima nemaš pristup. Netko s pristupom to mora učiniti ili prvo dobij pristup.
core-community-member-current-grant-could = Trenutačna dodjela ovog člana nije se mogla dohvatiti; pokušaj ponovo kad releji poslože upravljačku ravninu
core-community-editing-banlist-needs-ban = Uređivanje popisa banova zahtijeva dopuštenje BAN
core-community-you-do-not-outrank-a-member = Nisi iznad člana na kojeg se ovaj ban odnosi
core-community-private-channel-details-sealed = Pojedinosti ovog privatnog kanala zapečaćene su ključem koji ovaj uređaj nema
core-community-history-read-full-try = Povijest ove zajednice nije se mogla pročitati u cijelosti; pokušaj ponovo za trenutak

## Premještanje zajednice na nove releje, korak po korak.

core-move-relay-address = { $address } nije adresa releja
core-move-community-needs-least-one = Zajednica treba barem jedan relej
core-move-community-lists-most-relays = Zajednica može navesti najviše { $max } releja
core-move-answer = { $relay } nije odgovorio
core-move-account-changed-during-move = Račun se promijenio tijekom premještanja
core-move-accept-which-concord-community = { $relay } ne prihvaća { $what }, što Concord zajednica treba, pa ništa nije promijenjeno. Rekao je: { $error }
core-move-rate-limiting-check-relay = Ograničavao je provjeru, a relej koji pod opterećenjem odbacuje ono što prihvati izgubio bi objave ove zajednice kad je zauzet.
core-move-said-saved-test-but = { $relay } je rekao da je spremio probni { $what }, ali ga ne poslužuje natrag, pa ništa nije promijenjeno.{ $load }
core-move-only-reached-over-device = { $relay } je dostupan samo preko { $kind }, a ovaj uređaj trenutačno ne koristi { $kind }, pa se nije mogao provjeriti i ništa nije promijenjeno.
core-move-checking = Provjeravam { $relay }
core-move-checking-relays = Provjeravam { $count ->
    [one] { $count } relej
    [few] { $count } releja
   *[other] { $count } releja
}
core-move-copying-message-history-far = Kopiram povijest poruka (do sada { $count })
core-move-refused-some-message-history = { $relay } je odbio dio povijesti poruka ({ $error })
core-move-catching-up-anything-posted = Sustižem sve što je u međuvremenu objavljeno
core-move-channel-histories-read-whole = Povijest { $count } kanala nije se mogla u cijelosti pročitati sa starih releja, pa na novima možda nedostaju neke stare objave
core-move-reading-community-from-relays = Čitam zajednicu s njezinih releja
core-move-none-relays-could-read = Nijedan njezin relej nije se mogao pročitati
core-move-read-end = { $relay } nije se mogao pročitati do kraja
core-move-read-whole = Nije se mogao pročitati u cijelosti
core-move-community-rules-read-full = Pravila ove zajednice nisu se mogla pročitati u cijelosti ({ $error }), pa ništa nije promijenjeno.
core-move-parts-community-history-read = Sa starih releja nije se mogla u cijelosti pročitati { $count ->
    [one] { $count } dio povijesti zajednice
    [few] { $count } dijela povijesti zajednice
   *[other] { $count } dijelova povijesti zajednice
}
core-move-copying-community-structure = Kopiram strukturu zajednice
core-move-accept-all-community-events = { $relay } nije prihvatio sve događaje zajednice, pa ništa nije promijenjeno. Rekao je: { $error }
core-move-confirming-holds = Potvrđujem da { $relay } to ima
core-move-accepted-community-events-but = { $relay } je prihvatio događaje zajednice, ali ih ne poslužuje sve natrag, pa ništa nije promijenjeno.
core-move-announcing-move = Objavljujem premještanje
core-move-community-no-longer-held = Ova zajednica se više ne drži
core-move-community-relays-changed-while = Releji zajednice promijenili su se dok je premještanje trajalo, pa ništa nije objavljeno; pokušaj ponovo
core-move-none-current-relays-took = Nijedan trenutačni relej nije primio objavu, pa članovi nisu mogli saznati za premještanje i ništa nije promijenjeno ({ $error })
core-move-take-announcement = { $relay } nije primio objavu ({ $error })
core-move-updating-community-list = Ažuriram tvoj popis zajednica

## Objavljivanje u kanalu zajednice.

core-channel-join-calls-channel = Ne možeš se pridružiti pozivima u ovom kanalu
core-channel-only-channel-writers-post = Ovdje mogu objavljivati samo autori ovog kanala

## Otključavanje i šifriranje tvojih podataka.

core-crypto-account-changed-before-write = Račun se promijenio prije ovog zapisivanja; njegov ključ više nije otključan
core-crypto-decryption-failed-wrong-key = Dešifriranje nije uspjelo (pogrešan ključ ili oštećeni podaci)
core-crypto-account-key-derivation-from = Izvođenje ključa ovog računa je iz novijeg Vectora; ažuriraj da ga otključaš
core-crypto-account-key-derivation-record = Zapis o izvođenju ključa ovog računa je oštećen
core-crypto-account-encryption-changed-while = Šifriranje ovog računa promijenilo se tijekom otključavanja; ponovo unesi svoj PIN
core-crypto-incorrect-password = Netočna lozinka
core-crypto-encryption-failed = Šifriranje nije uspjelo: { $error }
core-crypto-file-too-large-encrypt = Datoteka je prevelika za šifriranje kao jedan privitak (preko 64 GiB)
core-crypto-refusing-download-name-outside = Odbijam naziv preuzimanja izvan mape za preuzimanja
core-crypto-file-changed-while-being = Datoteka se promijenila dok se slala. Priloži je ponovo da je pošalješ.

## Brisanje poruka.

core-delete-account-changed-before-deletion = Račun se promijenio prije nego što je brisanje potpisano

## Emoji paketi.

core-emoji-pack-not-found-any = Paket nije pronađen ni na jednom releju
core-emoji-equip-most-packs-remove = Možeš koristiti najviše { $max } paketa. Ukloni jedan da dodaš drugi.
core-emoji-pack-hold-most-emojis = Paket može sadržavati najviše { $max } emojija.
core-emoji-cannot-delete-pack-own = Ne možeš izbrisati paket koji nije tvoj
core-emoji-account-swapped-during-reorder = Račun je zamijenjen tijekom promjene redoslijeda — prekinuto

## Slanje poruka i datoteka.

core-send-too-large-send-once = Prevelika za slanje: { $size } nakon šifriranja, releji primaju najviše 64 KB
core-send-read-file = Datoteka se nije mogla pročitati: { $error }
core-send-upload-failed = Prijenos nije uspio:
core-send-upload-failed-error = Prijenos nije uspio: { $error }
core-send-no-relay-accepted-message = Nijedan relej nije prihvatio poruku.
core-send-failed-send-dm-after = Slanje izravne poruke nije uspjelo nakon { $max } pokušaja (nijedan relej nije prihvatio gift-wrap)
core-send-invalid-npub = Neispravan npub: { $error }

## I2P: router, njegov SAM most i izlazni proxyji.

core-i2p-service-port-i2p-sam = Usluga na portu { $port } nije I2P SAM most.
core-i2p-sam-port = SAM { $version } na portu { $port }
core-i2p-not-answering = Ne odgovara
core-i2p-building = Izgradnja… { $seconds } s
core-i2p-off-i2p-only = Isključeno (samo I2P)
core-i2p-no-outproxy-answering = Nijedan izlazni proxy ne odgovara
core-i2p-through = Preko { $name }
core-i2p-not-used-yet = Još nije korišteno
core-i2p-reach-i2p-router-127 = Ne mogu doći do tvog I2P routera na 127.0.0.1:{ $port }.
core-i2p-router-open-session = Tvoj router nije mogao otvoriti sesiju: { $error }
core-i2p-lost-i2p-session-reconnecting = I2P sesija je izgubljena. Ponovno se spajam.
core-i2p-refused-port = Odbijen port { $port } ({ $code })
core-i2p-busy = Zauzeto ({ $code })
core-i2p-router-closed-session = Router je zatvorio sesiju
core-i2p-router-closed-connection = Router je zatvorio vezu
core-i2p-no-router-answered-port = Nijedan router nije odgovorio na portu { $port }
core-i2p-found-router-sam = Router je pronađen. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Nijedan router nije odgovorio na ovom portu.
core-i2p-port-sam-bridge = Ovaj port nije SAM most.
core-i2p-router-asks-sam-username = Tvoj router traži SAM korisničko ime i lozinku.
core-i2p-router-turned-down-sam = Tvoj router je odbio SAM korisničko ime ili lozinku.
core-i2p-router-sam-too-old = SAM tvog routera je prestar. Vector treba 3.2 ili noviji.
core-i2p-router-speaks-sam-vector = Tvoj router govori SAM { $version }. Vector treba 3.2 ili noviji.
core-i2p-looking = Tražim…
core-i2p-tunnels = Tuneli
core-i2p-ready = Spremno
core-i2p-waiting = Čekanje…

## Priprema slike za slanje.

core-image-svg-images-supported-use = SVG slike nisu podržane; koristi PNG, JPEG, GIF ili WebP
core-image-not-image-vector-read = Nije slika koju Vector može pročitati (PNG, JPEG, GIF ili WebP)
core-image-read-strip-metadata = Ovaj { $format } nije se mogao pročitati radi uklanjanja metapodataka
core-image-x-too-many-pixels = Ova slika je { $width }x{ $height }: previše piksela za ponovno kodiranje
core-image-brought-under-kb = Ova slika ne može se smanjiti ispod { $size } KB
core-image-gif-declares-x-canvas = Ovaj GIF navodi platno od { $width }x{ $height }; najviše 4096x4096

## Pronalaženje kamo isporučiti izravnu poruku.

core-inbox-i2p-only-their-inbox = Uključeno je samo I2P, pa su njihovi releji pristigle pošte isključeni.
core-inbox-their-inbox-relays-only = Njihovi releji pristigle pošte dostupni su samo preko { $network }.
core-inbox-none-their-inbox-relays = Nijedan njihov relej pristigle pošte nije dostupan na ovoj mreži.
core-inbox-i2p-only-vector-find = Uključeno je samo I2P, pa Vector ne može pronaći njihove releje pristigle pošte.
core-inbox-vector-find-their-inbox = Vector ne može pronaći njihove releje pristigle pošte na ovoj mreži.

## Zajednice, datoteke i poruke.

core-app-dms-no-per-message = Izravne poruke nemaju istek po poruci
core-app-only-own-author-withdraw = Reakciju može povući samo njezin autor

core-app-empty-image-file = Prazna slikovna datoteka
core-app-no-blossom-servers-configured = Nisu postavljeni Blossom poslužitelji
core-app-not-vector-invite-link = Nije Vectorova poveznica za pozivnicu
core-app-community-been-dissolved-invite = Ova zajednica je raspuštena — pozivnica je uklonjena
core-app-npub-hex-pubkey = { $bot } nije npub ni hex javni ključ
core-app-empty-file = Prazna datoteka
core-app-community-been-dissolved = Ova zajednica je raspuštena
core-app-reacted-message-not-found = Poruka na koju je reagirano nije pronađena
core-app-message-not-found-already = Poruka nije pronađena (možda je već izbrisana?)
core-app-no-such-channel-community = U ovoj zajednici nema takvog kanala
core-app-private-channel-no-key = Ovaj privatni kanal još nema ključ (čeka isporuku novog ključa)
core-app-moderation-tools-require-concord = Alati za moderiranje zahtijevaju Concord v2 zajednicu
core-app-policies-require-concord-v2 = Pravila zahtijevaju Concord v2 zajednicu
core-app-policy-exceeds-maximum-document = Pravilo premašuje najveću veličinu dokumenta
core-app-none-relays-answered = Nijedan tvoj relej nije odgovorio
core-app-founding-requires-concord-v2 = Ponovno osnivanje zahtijeva Concord v2 zajednicu
core-app-kicking-requires-concord-v2 = Izbacivanje zahtijeva Concord v2 zajednicu
core-app-pins-only-available-concord = Prikvačene poruke dostupne su samo u Concord v2 zajednicama
core-app-message-not-pinned = Ta poruka nije prikvačena
core-app-pin-carries-no-attachment = Ova prikvačena poruka nema privitak
core-app-roles-need-concord-v2 = Uloge zahtijevaju Concord v2 zajednicu
core-app-new-roles-channel-access = Na novim ulogama pristup kanalu postavlja se na samom kanalu
core-app-needs-concord-v2-community = Ovo zahtijeva Concord v2 zajednicu
core-app-rescuing-requires-concord-v2 = Spašavanje zahtijeva Concord v2 zajednicu
core-app-community-image-url-refused = URL slike zajednice je odbijen: { $error }
core-app-community-image-too-large = Slika zajednice je prevelika
core-app-community-image-failed-integrity = Slika zajednice nije prošla provjeru cjelovitosti
core-app-relay-address = { $relay } nije adresa releja
core-app-voice-relay-https-address = { $relay }: glasovni relej je https:// adresa
core-app-most-voice-relays = Najviše { $max } glasovnih releja
core-app-join-leave-messages-go = Poruke o pridruživanju i odlasku idu u chat kanal
core-app-new-members-start-public = Novi članovi počinju u javnom tekstualnom ili forum kanalu
core-app-send-uncompressed-share = { $error }; pošalji je nekomprimiranu da je podijeliš kakva jest
core-app-invalid-nsec = Neispravan nsec: { $error }

## Datoteke pohranjene na ovom uređaju.

core-media-file-changed-while-being = Datoteka se promijenila dok se premještala
core-media-keep-file = Datoteka se nije mogla zadržati: { $error }

## Web adrese koje Vector odbija posjetiti.

core-net-only-http-urls-allowed = Dopušteni su samo HTTP(S) URL-ovi
core-net-private-internal-ip-addresses = Privatne/interne IP adrese nisu dopuštene
core-net-local-hostnames-not-allowed = Lokalna imena hosta nisu dopuštena
core-net-vector-open-local-proxy = Vector nije mogao otvoriti svoj lokalni proxy.
core-net-network-changed = Mreža se promijenila.

## Pregledi Nostr objava u poruci.

core-embed-not-post-article-video = Nije referenca na objavu, članak ili video
core-embed-not-found-any-relay = Nije pronađeno ni na jednom releju
core-embed-repost-say-what-reposted = Ovo dijeljenje ne kaže što je podijeljeno
core-embed-reposted-post-wasn-found = Podijeljena objava nije pronađena
core-embed-unsupported-nostr-event-kind = Nepodržan Nostr događaj (vrsta { $kind })

## Obavijesti kad je pregled poruke skriven.

core-notify-sent-message = Poslana poruka
core-notify-sent-you-a-message = Poslao ti je poruku
core-notify-new-message = Nova poruka
core-notify-received-message = Primio si poruku

## Prikvačeni chatovi.

core-pins-pin-up-chats-unpin = Možeš prikvačiti do { $max } chatova — prvo otkvači jedan
core-pins-chat-not-pinned = Taj chat nije prikvačen

## Tvoj profil.

core-profile-relays-one-vector-read = Tvoj profil na relejima Vector ne može pročitati, pa je ostavljen kakav jest
core-profile-find-profile-relays = Tvoj profil nije pronađen na tvojim relejima
core-profile-read-profile-from-relays = Tvoj profil nije se mogao pročitati s tvojih releja

## Traka zajednica i njezine mape.

core-rail-arranged-newer-version-vector = Ovu traku je posložila novija verzija Vectora
core-rail-holds-most-folders = Traka može imati najviše { $max } mapa
core-rail-no-such-folder = Takva mapa ne postoji
core-rail-no-such-row = Takav redak ne postoji
core-rail-no-such-community = Takva zajednica ne postoji

## Preuzimanje datoteka.

core-download-file-exceeds-maximum-download = Datoteka premašuje najveću veličinu preuzimanja
core-download-cancelled = Preuzimanje je otkazano
core-download-failed-prepare-download = Priprema preuzimanja nije uspjela
core-download-failed-save-download = Spremanje preuzimanja nije uspjelo

## Poruke koje nestaju.

core-expiry-message-already-expired = Ta poruka je već istekla

## Udaljeni potpisnici.

core-signer-network-changed-try-again = Mreža se promijenila. Pokušaj ponovo.
core-signer-connected-yet = Tvoj potpisnik još nije spojen.
core-signer-invalid-bunker-url = Neispravan bunker URL: { $error }

## Prikvačeno u Start izborniku.

core-start-pinned = To se ne može prikvačiti
core-start-pins-were-arranged-newer = Tvoje prikvačene stavke posložio je noviji Vector; ažuriraj da ih promijeniš
core-start-holds-up-pins = Start izbornik može imati do { $max } prikvačenih stavki

## Postavke sinkronizirane među tvojim uređajima.

core-sync-archive-full-chats = Arhiva je puna ({ $max } chatova)
core-sync-still-syncing-settings-try = Postavke se još sinkroniziraju, pokušaj ponovo za trenutak
core-sync-list-full-would-no = Ovaj popis je pun: više ne bi stao u jedan događaj

## Tor: spajanje, mostovi i onion usluge.

core-tor-exit-timed-out-reaching = Tor izlaz je istekao pri pokušaju dosezanja ovog poslužitelja.
core-tor-timed-out-building-path = Tor je istekao pri izgradnji puta. Pokušaj ponovo.
core-tor-server-refused-connection-from = Ovaj poslužitelj je odbio vezu s Tora.
core-tor-no-tor-exit-allows = Nijedan Tor izlaz ne dopušta ovaj port.
core-tor-exit-find-server = Tor izlaz nije mogao pronaći ovaj poslužitelj.
core-tor-exit-reach-server = Tor izlaz nije mogao doseći ovaj poslužitelj.
core-tor-server-closed-connection = Ovaj poslužitelj je zatvorio vezu.
core-tor-relays-busy-try-again = Tor releji su zauzeti. Pokušaj ponovo.
core-tor-onion-service-found = Ova onion usluga se ne može pronaći.
core-tor-onion-service-online-right = Ova onion usluga trenutačno nije na mreži.
core-tor-reach-onion-service = Nije bilo moguće doseći ovu onion uslugu.
core-tor-onion-service-answered-incorrectly = Ova onion usluga je odgovorila neispravno.
core-tor-onion-service-needs-key = Ova onion usluga treba ključ koji Vector nema.
core-tor-onion-address-valid = Ta onion adresa nije ispravna.
core-tor-reach-server = Tor nije mogao doseći ovaj poslužitelj.
core-tor-needs-data-directories = Tor treba svoje mape s podacima.
core-tor-timed-out-after = Tor je istekao nakon { $seconds } s.
core-tor-closed-connection = Tor je zatvorio vezu.
core-tor-program-port-tor = Program na ovom portu nije Tor.
core-tor-refused-vector-connection = Tor je odbio Vectorovu vezu.
core-tor-answered-incorrectly = Tor je odgovorio neispravno.
core-tor-exit-policy-refused-connection = Pravilo izlaza Tora odbilo je ovu vezu.
core-tor-exit-reach-server-network = Tor izlaz nije mogao doseći mrežu ovog poslužitelja.
core-tor-onion-service-descriptor-invalid = Opisnik ove onion usluge je neispravan.
core-tor-waiting-tor-port-open = Čekam Tor na portu { $port }. Otvori Tor Browser ili pokreni tor.
core-tor-waiting-tor-open-tor = Čekam Tor. Otvori Tor Browser ili pokreni tor.
core-tor-vector-built-without-tor = Vector je izgrađen bez značajke `tor`.
core-tor-install-via-brew-install = Instaliraj pomoću `brew install obfs4proxy`.
core-tor-install-via-apt-install = Instaliraj pomoću `apt install obfs4proxy` (ili upravitelja paketa svoje distribucije).
core-tor-download-obfs4proxy-exe-from = Preuzmi `obfs4proxy.exe` s torproject.org i dodaj ga u PATH.
core-tor-obfs4-supported-android-yet = Obfs4 još nije podržan na Androidu.
core-tor-install-obfs4proxy-platform-add = Instaliraj `obfs4proxy` za svoju platformu i dodaj ga u PATH.
core-tor-obfs4-bridges-configured-but = Obfs4 mostovi su postavljeni, ali `obfs4proxy` (ili `lyrebird`) nije pronađen. { $hint }
core-tor-not-running = Tor ne radi

## Premještanje tvog računa na drugi uređaj.

core-transfer-code-look-right-number = Taj kôd ne izgleda ispravno. To je broj i tri riječi, poput 7-orbit-lemon-stage.
core-transfer-one-code-words-check = „{ $word }” nije jedna od riječi kôda. Provjeri pravopis.
core-transfer-account-no-key-device = Ovaj račun nema ključ na ovom uređaju koji bi se premjestio
core-transfer-newer-transfer-replaced-one = Noviji prijenos zamijenio je ovaj
core-transfer-no-transfer-running = Nijedan prijenos nije u tijeku
core-transfer-codes-match-check-code = Kôdovi se nisu podudarali. Provjeri kôd i pokušaj ponovo.
core-transfer-another-device-tried-use = Drugi uređaj je pokušao upotrijebiti ovaj kôd, pa je prijenos zaustavljen. Počni ponovo s novim kôdom.
core-transfer-both-devices-signed-new = Oba uređaja su prijavljena. Na novom uređaju na zaslonu za prijavu odaberi Prijava s drugim uređajem.
core-transfer-neither-device-signed-signed = Nijedan uređaj nije prijavljen. Na prijavljenom uređaju otvori Postavke i odaberi Prijava na drugom uređaju.
core-transfer-other-device-running-different = Drugi uređaj koristi drukčiju verziju Vectora. Ažuriraj oba i pokušaj ponovo.
core-transfer-declined-other-device = Prijenos je odbijen na tvom drugom uređaju.
core-transfer-account-arrive-intact-nothing = Račun nije stigao neoštećen, pa ništa nije spremljeno. Pokušaj ponovo.
core-transfer-number-entered-wrong-too = Broj je previše puta pogrešno unesen. Počni ponovo.
core-transfer-something-went-wrong-between = Nešto je pošlo po zlu između uređaja. Pokušaj ponovo.
core-transfer-both-devices-same-side = Oba uređaja su na istoj strani prijenosa. Jedan mora biti prijavljen, a drugi nov.
core-transfer-the-number-was-entered-wrong-too = Broj je previše puta pogrešno unesen na tvom drugom uređaju. Počni ponovo.
core-transfer-other-device-stopped-waiting = Tvoj drugi uređaj je prestao čekati. Počni ponovo.
core-transfer-cancelled-other-device = Prijenos je otkazan na tvom drugom uređaju.
core-transfer-lost-connection-relays-check = Veza s relejima je izgubljena. Provjeri vezu i je li sat uređaja točan.
core-transfer-nothing-happened-while-transfer = Neko vrijeme se ništa nije dogodilo, pa je prijenos zaustavljen. Počni ponovo kad budeš spreman.
core-transfer-code-expired-start-again = Kôd je istekao. Počni ponovo za novi.
core-transfer-reach-relays-check-connection = Releji nisu dostupni. Provjeri vezu i pokušaj ponovo.

## Kako se Vector spaja: mreže, adrese i njihovo stanje.

core-network-valid-server-address = To nije ispravna adresa poslužitelja.
core-network-enter-b32-i2p-address = Unesi .b32.i2p adresu.
core-network-enter-onion-address = Unesi .onion adresu.
core-network-addresses-supported-yet = { $kind } adrese još nisu podržane.
core-network-already-running = Mreža je već pokrenuta.
core-network-add-up-8-outproxies = Možeš dodati do 8 izlaznih proxyja.
core-network-enter-name-up-32 = Unesi ime do 32 znaka.
core-network-enter-b32-i2p-i2p = Unesi .b32.i2p ili .i2p adresu.
core-network-outproxy-already-list = Ovaj izlazni proxy već je na popisu.
core-network-keep-one-outproxy-turn = Ostavi uključen barem jedan izlazni proxy ili uključi samo I2P.
core-network-save-applies-until-vector = Ovo se nije moglo spremiti. Vrijedi do ponovnog pokretanja Vectora.
core-network-vector-still-connecting = Vector se još spaja.
core-network-still-connecting = { $network } se još spaja.
core-network-cant-reach-tor = Ne mogu doći do Tora na 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Ovo I2P ime nije u adresaru tvog routera. Koristi njegovu .b32.i2p adresu.
core-network-i2p-address-online-right = Ova I2P adresa trenutačno nije na mreži.
core-network-outproxy-reach-server = Izlazni proxy { $name } nije mogao doseći ovaj poslužitelj.
core-network-no-outproxy-here-allows = Nijedan izlazni proxy ovdje ne dopušta port { $port }.
core-network-timed-out = Isteklo je vrijeme.
core-network-use-wss-ws-i2p = Koristi wss:// ili ws:// za .i2p ili .onion adresu.
core-network-relay-url-must-include = URL releja mora sadržavati host
core-network-server-only-reachable-over = Ovaj poslužitelj je dostupan samo preko { $network }.
core-network-vector-reach-addresses-yet = Vector još ne može doći do { $network } adresa.
core-network-i2p-only-server-off = Uključeno je samo I2P, pa je ovaj poslužitelj isključen.
core-network-i2p-reach-bare-ip = I2P ne može doći do same IP adrese.
core-network-local-addresses-reachable-over = Lokalne adrese nisu dostupne preko I2P-a.
core-network-blocked = Blokirano: { $detail }
core-network-inside = Unutar { $network }
core-network-through-onion-address = Preko njegove onion adrese
core-network-through-i2p-address = Preko njegove I2P adrese
core-network-through-tor = Preko Tora
core-network-through-outproxy = Preko izlaznog proxyja { $name }
core-network-through-an-outproxy = Preko izlaznog proxyja
core-network-build-include = Ova inačica ne uključuje { $network }.
core-network-look-up-i2p-only = Ne može se potražiti u načinu samo I2P.
core-network-relay-no-onion-address = Ovaj relej ne navodi onion adresu.
core-network-relay-no-i2p-address = Ovaj relej ne navodi I2P adresu.
core-network-relay-onion-address = Ovaj relej navodi onion adresu.
core-network-relay-i2p-address = Ovaj relej navodi I2P adresu.
core-network-checked-serves = Provjereno. Poslužuje { $host }.
core-network-address-serve-vector-use = Ova adresa ne poslužuje { $host }. Vector je neće koristiti.
core-network-connect-check-address = Spoji se na { $network } da provjeriš ovu adresu.
core-network-server-no-onion-address = Ovaj poslužitelj još nema onion adresu.
core-network-server-no-i2p-address = Ovaj poslužitelj još nema I2P adresu.
core-network-cancelled = Otkazano.

## Pozadine chata.

core-wallpaper-image-too-large-mb = Slika je prevelika ({ $size } MB). Pozadine mogu imati najviše { $max } MB.
core-wallpaper-wallpapers-must-image-files = Pozadine moraju biti slikovne datoteke.
core-wallpaper-svg-too-complex-use = Taj SVG je prekompliciran za pozadinu.
core-wallpaper-no-wallpaper-preview-publish = Nema pregleda pozadine za objavu. Prvo odaberi sliku.
core-wallpaper-upload-failed = Prijenos pozadine nije uspio: { $error }
core-wallpaper-send-wallpaper-check-relays = Pozadina se nije mogla poslati. Provjeri jesu li dostupni releji koje dijeliš sa svojim kontaktom pa pokušaj ponovo. ({ $error })
core-wallpaper-download-failed = Preuzimanje pozadine nije uspjelo: { $error }
core-wallpaper-remove-wallpaper-check-relays = Pozadina se nije mogla ukloniti. Provjeri jesu li dostupni releji koje dijeliš sa svojim kontaktom pa pokušaj ponovo. ({ $error })

## Što Mini App može tražiti.

core-permission-read-clipboard = Čitanje međuspremnika
core-permission-write-clipboard = Pisanje u međuspremnik
core-permission-autoplay-media = Automatska reprodukcija medija
core-permission-screen-capture = Snimanje zaslona
core-permission-midi-devices = MIDI uređaji
core-permission-keep-screen = Zadrži zaslon uključenim
core-permission-speaker-selection = Odabir zvučnika
core-permission-light-sensor = Senzor svjetla
core-permission-access-microphone-voice-chat = Pristup tvom mikrofonu za glasovni chat ili snimanje
core-permission-access-camera-video-calls = Pristup tvojoj kameri za video pozive ili fotografije
core-permission-access-device-location = Pristup lokaciji tvog uređaja
core-permission-read-text-from-clipboard = Čitanje teksta iz tvog međuspremnika
core-permission-copy-text-clipboard = Kopiranje teksta u tvoj međuspremnik
core-permission-enter-fullscreen-mode = Prelazak u prikaz preko cijelog zaslona
core-permission-automatically-play-audio-video = Automatska reprodukcija zvuka i videa
core-permission-capture-screen-window = Snimanje tvog zaslona ili prozora
core-permission-connect-midi-instruments-controllers = Spajanje na MIDI instrumente i kontrolere
core-permission-play-video-floating-window = Reprodukcija videa u plutajućem prozoru
core-permission-prevent-screen-from-sleeping = Sprječavanje gašenja tvog zaslona
core-permission-choose-which-speaker-use = Odabir zvučnika za reprodukciju zvuka
core-permission-detect-device-acceleration-movement = Otkrivanje ubrzanja i kretanja uređaja
core-permission-detect-device-rotation-orientation = Otkrivanje rotacije i orijentacije uređaja
core-permission-access-compass-magnetic-field = Pristup podacima kompasa i magnetskog polja
core-permission-detect-ambient-light-levels = Otkrivanje razine svjetla u okolini
core-permission-connect-bluetooth-devices = Spajanje na Bluetooth uređaje
core-permission-camera = Kamera
core-permission-location = Lokacija
core-permission-fullscreen = Cijeli zaslon
core-permission-accelerometer = Akcelerometar
core-permission-gyroscope = Žiroskop
core-permission-magnetometer = Magnetometar
core-permission-bluetooth = Bluetooth

## Mini Apps.

core-miniapp-listing-keeps-app-id = Unos zadržava svoj ID aplikacije
core-miniapp-only-publisher-edit-listing = Samo njegov izdavač može uređivati ovaj unos
core-miniapp-realtime-unavailable = Stvarno vrijeme nije dostupno: { $error }
core-miniapp-not-community-channel = Nije kanal zajednice
core-miniapp-invalid-mini-app = Neispravna mini aplikacija: { $error }
core-miniapp-invalid-manifest-too-large = Neispravan manifest: prevelik
core-miniapp-invalid-manifest = Neispravan manifest: { $error }
core-search-prepare-failed = Priprema upita za pretraživanje nije uspjela: { $error }
core-search-query-failed = Izvođenje upita za pretraživanje nije uspjelo: { $error }
core-signer-not-answering = Potpisnik se ne javlja. Provjeri je li otvoren i na mreži.
core-signer-undecided = Potpisnik nije na vrijeme dobio odgovor. Odobri zahtjev ondje pa pokušaj ponovno.
core-signer-relays-unreachable = Nijedan relej potpisnika nije dostupan. Provjeri vezu.
core-signer-declined = Potpisnik je odbio zahtjev.
core-signer-dismissed = Potpisnik je zatvoren prije nego što je odgovorio.
core-signer-needs-foreground = Potpisniku treba tvoje odobrenje. Otvori Vector i pokušaj ponovno.
core-signer-missing = Aplikacija potpisnika više nije instalirana. Instaliraj je ponovno pa pokušaj opet.
