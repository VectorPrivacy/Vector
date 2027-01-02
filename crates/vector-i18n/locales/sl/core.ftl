### sl: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Nalaganje je zastalo: { $server } že { $seconds } s ne sprejema podatkov (poslano { $sent } od { $total } bajtov)

core-upload-stalled-received-all-bytes = Nalaganje je zastalo: { $server } je sprejel vseh { $total } bajtov, a po { $seconds } s še ni odgovoril

core-upload-request-failed = Zahteva za nalaganje ni uspela: { $error }

core-upload-no-upload-attempts-were = Poskusov nalaganja ni bilo

core-upload-accepted-upload-but-blob = { $server } je sprejel nalaganje, a datoteke ni mogoče pridobiti nazaj

core-upload-no-media-server-configured = Nastavljen ni noben predstavnostni strežnik.

core-upload-accept-files = { $host } ne sprejema datotek vrste { $kind }.

core-upload-refused-files-before = { $host } je že zavračal datoteke velikosti { $size }.

core-upload-today-upload-allowance-used = Današnja količina nalaganja na { $host } ({ $limit }) je porabljena (doslej naloženo: { $used }). Ponastavi se opolnoči po UTC.

core-upload-today-s-upload-allowance-on-is = Današnja količina nalaganja na { $host } je porabljena. Ponastavi se opolnoči po UTC.

core-upload-storage-full-delete-some = Tvoja shramba na { $host } je polna ({ $used } od { $limit }). Izbriši nekaj datotek ali uporabi drug strežnik.

core-upload-storage-full = Tvoja shramba na { $host } je polna.

core-upload-allows-files-up-account = { $host } tvojemu računu dovoljuje datoteke do velikosti { $limit }.

core-upload-accept-file-large = { $host } ne sprejema tako velikih datotek.

core-upload-accept-kind-file = { $host } ne sprejema takih datotek.

core-upload-only-takes-uploads-from = { $host } sprejema datoteke samo od računov Vector, ki jih pozna. { $detail }

core-upload-rate-limiting-try-again = { $host } omejuje število tvojih zahtev; poskusi znova čez { $seconds } s.

core-upload-is-rate-limiting-you-try-again = { $host } omejuje število tvojih zahtev; poskusi znova malo pozneje.

core-upload-out-space = { $host } nima več prostora.

core-upload-blocked-file = { $host } je blokiral to datoteko.

core-upload-vector-checking-time-relays = Vector preverja čas pri tvojih relejih; poskusi znova čez trenutek.

core-upload-turn-decentralised-clock-settings = V nastavitvah vklopi možnost Decentralizirana ura ali pa v tej napravi nastavi samodejno posodabljanje ure.

core-upload-rejected-upload-signature-timestamp = { $host } je zavrnil časovni žig podpisa – ura te naprave je morda napačna.

core-upload-rejected-upload-authorization = { $host } je zavrnil pooblastilo za nalaganje ({ $detail }).

core-upload-hit-internal-error = Notranja napaka na { $host }.

core-upload-refused-vector-upload-signature = { $host } je zavrnil Vectorjev podpis za nalaganje ({ $detail }).

core-upload-having-trouble-http = { $host } ima težave (HTTP { $status }).

core-upload-request-failed-short = Zahteva za nalaganje ni uspela

core-upload-cancelled = Nalaganje preklicano

core-upload-stalled = Nalaganje je zastalo

core-upload-stopped-accepting-file-mid = { $host } je sredi prenosa nehal sprejemati datoteko.

core-upload-could-not-reached = { $host } ni dosegljiv.

core-upload-altered-file-instead-storing = { $host } je datoteko spremenil, namesto da bi jo shranil.

core-upload-no-media-server-is-configured-add = Nastavljen ni noben predstavnostni strežnik. Dodaj ga v Nastavitve → Omrežje.

core-upload-no-media-server-accepted = Datoteke ni sprejel noben predstavnostni strežnik:

core-upload-i2p-only-media-servers = Nastavitev Samo I2P je vklopljena, zato so tvoji predstavnostni strežniki izklopljeni.

core-upload-take-uploads-from-account = { $host } ne sprejema datotek s tega računa.

core-upload-allows-files-up = { $host } dovoljuje datoteke do velikosti { $bytes }.

core-upload-invalid-server-url = Neveljaven naslov URL strežnika: { $error }

core-upload-clock-slow = { $host } sporoča, da ura te naprave zaostaja za približno toliko: { $span }. { $hint }

core-upload-clock-fast = { $host } sporoča, da ura te naprave prehiteva za približno toliko: { $span }. { $hint }

core-span-seconds = { $count ->
    [one] { $count } sekunda
    [two] { $count } sekundi
    [few] { $count } sekunde
   *[other] { $count } sekund
}

core-span-minutes = { $count ->
    [one] { $count } minuta
    [two] { $count } minuti
    [few] { $count } minute
   *[other] { $count } minut
}

core-span-hours = { $count ->
    [one] { $count } ura
    [two] { $count } uri
    [few] { $count } ure
   *[other] { $count } ur
}

core-span-days = { $count ->
    [one] { $count } dan
    [two] { $count } dneva
    [few] { $count } dnevi
   *[other] { $count } dni
}

core-media-server-url-cannot-empty = Naslov URL ne sme biti prazen

core-media-server-url-must-use-https = Naslov URL se mora začeti s https:// ali http://

core-media-server-url-must-include-host = Naslov URL mora vsebovati gostitelja

core-media-server-invalid-url = Neveljaven naslov URL: { $error }

core-reaction-message-reached-reaction-limit = To sporočilo je doseglo omejitev odzivov

core-reaction-used-all-new-reactions = Za to sporočilo nimaš več novih odzivov

core-call-calls-not-available = Klici niso na voljo

core-call-voice-available-platform-yet = Glas v tem sistemu še ni na voljo

core-call-not-available-platform = V tem sistemu ni na voljo

core-call-not-valid-npub = Neveljaven npub

core-call-leave-voice-channel-first = Najprej zapusti glasovni kanal

core-call-already-call = Klic že poteka

core-call-no-incoming-call-accept = Ni dohodnega klica

core-call-no-call = Ni klica

core-call-they-cannot-receive-video = Sogovornik ne more prejemati videa

core-call-their-vector-cannot-play = Sogovornikov Vector ne more predvajati tvojega videa. Novejša različica ga lahko.

core-call-screen-recording-off-vector = Snemanje zaslona je za Vector izklopljeno v sistemskih nastavitvah

core-voice-not-call = Nisi v tem klicu

core-voice-unavailable = Glas ni na voljo: { $error }

core-voice-end-call-first = Najprej končaj svoj klic

core-voice-channel = To ni glasovni kanal

core-voice-channel-key-hasn-arrived = Ključ tega kanala še ni prispel

core-voice-connect-channel = V ta kanal se ne moreš povezati

core-voice-share-video-channel = V tem kanalu ne moreš deliti videa

core-voice-not-in-that-call = Nisi v tem klicu

core-voice-moderator-muted-call = Moderator ti je v tem klicu izklopil mikrofon

core-voice-moderator-deafened-call = Moderator ti je v tem klicu izklopil zvok

core-voice-video-ready-call-yet = Video v tem klicu še ni pripravljen

core-voice-they-share-video-here = Ta oseba tukaj ne more deliti videa

core-voice-no-such-channel = Tega kanala ni

core-preset-one-message = { $count ->
    [one] { $count } zadetek
    [two] { $count } zadetka
    [few] { $count } zadetki
   *[other] { $count } zadetkov
} v enem sporočilu

core-preset-window = { $count ->
    [one] { $count } zadetek
    [two] { $count } zadetka
    [few] { $count } zadetki
   *[other] { $count } zadetkov
} v časovnem oknu

core-preset-trips = Sproži se pri: { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] { $count } beseda
    [two] { $count } besedi
    [few] { $count } besede
   *[other] { $count } besed
} na seznamu. Ujemajo se cele besede, razen če jih daš med znaka *.

core-preset-link-domains = Domene povezav

core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } blokirana domena
    [two] { $count } blokirani domeni
    [few] { $count } blokirane domene
   *[other] { $count } blokiranih domen
}, skupaj s poddomenami.

core-preset-same-message-repeated = Ponavljanje istega sporočila

core-preset-one-account-posting-same = En račun znova in znova objavlja isto v obdobju, ki traja { $minutes ->
    [one] { $minutes } minuto
    [two] { $minutes } minuti
    [few] { $minutes } minute
   *[other] { $minutes } minut
}. Velikost črk, ločila in številke se ne upoštevajo, zato njihovo spreminjanje ne pomaga.

core-preset-one-account-posting-the-same-thing = En račun znova in znova objavlja isto. Velikost črk, ločila in številke se ne upoštevajo, zato njihovo spreminjanje ne pomaga.

core-preset-posting-too-fast = Prehitro objavljanje

core-preset-one-account-messages-counted = Število sporočil enega računa v obdobju, ki traja { $seconds ->
    [one] { $seconds } sekundo
    [two] { $seconds } sekundi
    [few] { $seconds } sekunde
   *[other] { $seconds } sekund
}, ne glede na vsebino.

core-preset-mass-tagging = Množično omenjanje

core-preset-how-many-distinct-people = Koliko RAZLIČNIH ljudi je omenjenih v enem sporočilu. Večkratna omemba iste osebe šteje enkrat.

core-preset-many-accounts-one-line = Veliko računov, isto sporočilo

core-preset-more-separate-accounts-posting = { $count } ali več različnih računov hkrati objavi isto vrstico. Tako je videti množični napad.

core-preset-join-flood = Val pridružitev

core-preset-more-joins-within-minutes = { $count } ali več pridružitev v obdobju, ki traja { $minutes ->
    [one] { $minutes } minuto
    [two] { $minutes } minuti
    [few] { $minutes } minute
   *[other] { $minutes } minut
}.

core-preset-new-account = Nov račun

core-preset-joined-less-than-hours = Od pridružitve { $hours ->
    [one] še ni minila { $hours } ura
    [two] še nista minili { $hours } uri
    [few] še niso minile { $hours } ure
   *[other] še ni minilo { $hours } ur
}.

core-preset-barely-posted = Skoraj brez objav

core-preset-posted-most = Največ { $count ->
    [one] { $count } objavljeno sporočilo
    [two] { $count } objavljeni sporočili
    [few] { $count } objavljena sporočila
   *[other] { $count } objavljenih sporočil
}.

core-preset-someone-posts-word-from = Nekdo objavi besedo s tvojega seznama.

core-preset-words-catch = Besede, ki naj sprožijo pravilo

core-preset-one-per-line-use = Ena na vrstico. Z *beseda* se ujema tudi znotraj daljših besed.

core-preset-someone-posts-link-domain = Nekdo objavi povezavo do domene s tvojega seznama.

core-preset-domains-block = Blokirane domene

core-preset-one-per-line-matches = Ena na vrstico. Velja za domeno in njene poddomene.

core-preset-one-account-posting-same-thing-over-over = En račun v pol ure znova in znova objavlja isto. Velikost črk, ločila in številke se ne upoštevajo, zato njihovo spreminjanje ne pomaga.

core-preset-one-message-naming-crowd = Eno sporočilo, ki omenja množico ljudi. Štejejo različni ljudje, zato je dvajset omemb iste osebe ena oseba – nadležno, a ne napad.

core-preset-one-account-posting-faster = En račun objavlja hitreje, kot lahko človek razumno tipka, ne glede na vsebino. Ujame pošiljatelje neželenih sporočil, ki besedilo vsakič malo spremenijo.

core-preset-over-how-many-seconds = V koliko sekundah

core-preset-span-counts-within-10 = Obdobje, v katerem se šteje. 10 ujame izbruh, 60 pa dolgotrajen val.

core-preset-separate-accounts-posting-same = Različni računi hkrati objavljajo isto vrstico. Tako je videti množični napad.

core-preset-vector-defaults = Vectorjeve privzete nastavitve

core-preset-raid-detection-running-here = Zaznavanje množičnih napadov, ki tu že deluje. Odpri ga, če želiš prebrati vsa pravila, ali pa shrani svojo različico.

core-preset-swarm-fresh-accounts-posting = Roj svežih računov, ki objavljajo isto vrstico

core-preset-built-anti-raid-policy = Vgrajen pravilnik proti množičnim napadom: napade zazna vnaprej in te opozori s seznamom osumljencev, da lahko hitro ukrepaš.

core-preset-what-these-rules-do = Kaj počnejo ta pravila

core-preset-every-rule-runs-here = Vsa pravila, ki tu delujejo, po vrsti.

core-preset-how-much-takes-trip = Koliko je potrebno, da se pravilo sproži, in kako zanesljiv je rezultat.

core-preset-scam-links = Prevarantske povezave

core-preset-blocks-link-shorteners-redirectors = Blokira krajšalnike povezav in preusmeritve, za katerimi se skrivajo prevare.

core-preset-claim-airdrop-bit-ly = Prevzemi svoj airdrop na bit.ly/…

core-preset-only-catches-shorteners-bundled = Ujame samo krajšalnike s priloženega seznama in domene, ki jih dodaš.

core-preset-also-block-these-domains = Blokiraj tudi te domene

core-preset-one-per-line-bundled = Ena na vrstico. Priloženi seznam krajšalnikov je vedno vključen.

core-preset-never-flag-these-domains = Nikoli ne označi teh domen

core-preset-own-links-docs-anything = Tvoje povezave, dokumentacija, vse, čemur zaupaš.

core-preset-no-spam = Brez neželenih sporočil

core-preset-same-message-over-over = Isto sporočilo znova in znova, z enega ali več računov.

core-preset-same-pitch-twelve-times = Isti oglas, dvanajstkrat

core-preset-counts-shapes-not-words = Šteje obliko, ne besed: menjavanje velikosti črk, ločil ali številk pošiljatelju ne pomaga.

core-preset-word-filter = Filter besed

core-preset-any-list-words-choose = Poljuben seznam besed, z izjemami za posamezne kanale.

core-preset-spoilers-slurs-scam-phrase = Razkritja vsebine, žaljivke ali prevarantska besedna zveza

core-preset-whole-words-default-filtering = Privzeto velja za cele besede, zato filter za »rak« pusti »zrak« pri miru.

core-preset-allowed-these-channels = Dovoljeno v teh kanalih

core-preset-filter-ignores-these-channels = Filter te kanale povsem prezre.

core-preset-mass-tagging-name = Množično omenjanje

core-preset-one-message-names-crowd = Eno sporočilo, ki omenja množico namesto osebe.

core-preset-post-tagging-twelve-people = Objava, ki hkrati omenja dvanajst ljudi

core-preset-counts-distinct-people-per = Šteje različne ljudi v sporočilu: dvajset omemb iste osebe je ena omemba, ker to tudi je.

core-preset-announcement-channels-where-tagging = Kanali za obvestila, kjer je omenjanje vseh ravno namen.

core-preset-rate-limit = Omejitev hitrosti

core-preset-too-many-messages-too = Preveč sporočil prehitro z enega računa, ne glede na vsebino.

core-preset-twelve-messages-ten-seconds = Dvanajst sporočil v desetih sekundah

core-preset-counts-messages-not-content = Šteje sporočila, ne vsebine: v živahnem kanalu ga lahko sproži že kdo, ki hitro tipka, zato pred vklopom preveri predogled.

core-preset-start-from-scratch = Začni od začetka

core-preset-empty-policy-name-add = Prazen pravilnik. Poimenuj ga, dodaj želena pravila in si oglej predogled, preden začne veljati.

core-preset-whatever-community-actually-needs = Kar ta skupnost res potrebuje

core-preset-policy-no-rules-catches = Pravilnik brez pravil ne ujame ničesar in predogled ti bo to povedal.

core-preset-policy-name = Ime pravilnika

core-preset-what-will-see-list = Kaj bo prikazano na seznamu.

core-preset-add-many-like-any = Dodaj jih, kolikor želiš. Za ukrepanje zadošča že eno samo.

core-preset-these-channels-ignored-entirely = Ti kanali so povsem prezrti.

core-preset-new-policy = Nov pravilnik

core-preset-words = Besede

core-preset-patterns = Vzorci

core-preset-rules = Pravila

core-preset-expressions = { $count ->
    [one] { $count } izraz
    [two] { $count } izraza
    [few] { $count } izrazi
   *[other] { $count } izrazov
} za primerjavo z vsakim sporočilom.

core-preset-hits = { $count ->
    [one] { $count } zadetek
    [two] { $count } zadetka
    [few] { $count } zadetki
   *[other] { $count } zadetkov
}

core-preset-then = { $first }, nato { $next }

core-policy-posted-same-message-other = Isto sporočilo še pri { $count ->
    [one] { $count } članu
    [two] { $count } članih
    [few] { $count } članih
   *[other] { $count } članih
} – »{ $quoted }«

core-policy-joined-burst = Pridružitev v valu ({ $count })

core-policy-barely-posted = Skoraj brez objav

core-policy-repeated-one-message-times = Ponavljanje istega sporočila { $count ->
    [one] ({ $count }-krat)
    [two] ({ $count }-krat)
    [few] ({ $count }-krat)
   *[other] ({ $count }-krat)
}

core-policy-posted-flagged-link = { $count ->
    [one] { $count } objavljena označena povezava
    [two] { $count } objavljeni označeni povezavi
    [few] { $count } objavljene označene povezave
   *[other] { $count } objavljenih označenih povezav
}

core-policy-posted-flagged-link-s = { $count ->
    [one] { $count } objavljena označena povezava
    [two] { $count } objavljeni označeni povezavi
    [few] { $count } objavljene označene povezave
   *[other] { $count } objavljenih označenih povezav
}: { $domains }

core-policy-used-time = Uporaba izraza { $name } { $count ->
    [one] ({ $count }-krat)
    [two] ({ $count }-krat)
    [few] ({ $count }-krat)
   *[other] ({ $count }-krat)
}

core-policy-matched-rule = Ujemanje s pravilom { $rule }

core-policy-long-standing-member = Dolgoletni član

core-policy-sent-messages = { $count ->
    [one] { $count } poslano sporočilo
    [two] { $count } poslani sporočili
    [few] { $count } poslana sporočila
   *[other] { $count } poslanih sporočil
} v { $seconds } s

core-raid-community-owner = Lastnik skupnosti

core-raid-holds-role = Ima vlogo

core-raid-posted-same-message-other = Isto sporočilo še pri { $count ->
    [one] { $count } članu
    [two] { $count } članih
    [few] { $count } članih
   *[other] { $count } članih
}

core-raid-joined-last-24h = Pridružitev v zadnjih 24 urah

core-raid-never-posted = Nikoli nič objavljeno

core-raid-only-message = Samo { $count ->
    [one] { $count } sporočilo
    [two] { $count } sporočili
    [few] { $count } sporočila
   *[other] { $count } sporočil
}

core-raid-repeats-one-message = Ponavlja isto sporočilo

core-raid-long-standing-active-member = Dolgoletni, dejaven član

core-raid-varied-conversation-history = Raznolika zgodovina pogovorov

core-community-svg-supported-community-icons = SVG za ikone in pasice skupnosti ni podprt

core-community-relay-stopped-answering = Rele se je nehal odzivati

core-community-still-connecting-wait-moment = { $network } se še povezuje. Počakaj trenutek in poskusi znova.

core-community-none-community-relays-reachable = Prek omrežja { $network } ni dosegljiv noben rele te skupnosti.

core-community-no-relay-accepted-event = Dogodka ni sprejel noben rele

core-community-no-relay-accepted-the-event-within = V { $seconds } s dogodka ni sprejel noben rele

core-community-only-community-staff-hold = Pisalni ključ te skupnosti ima samo ekipa skupnosti; prosi skrbnika, naj te znova poviša

core-community-already-invite-link-labeled = Povabilno povezavo z oznako »{ $label }« že imaš. Izberi drugo oznako.

core-community-needs-permission = { $action }: potrebno je dovoljenje { $permission }

core-community-category-needs-name = Kategorija potrebuje ime

core-community-holds-most-categories = Največje število kategorij v skupnosti: { $max }

core-community-no-room-another-category = Prostora za novo kategorijo ni

core-community-no-room-between-those = Med tema kategorijama ni prostora

core-community-no-room-between-those-channels = Med tema kanaloma ni prostora

core-community-category-sets-own-permissions = Ta kategorija ima svoja dovoljenja, zato za kanal v njej potrebuješ dovoljenje Upravljanje vlog v tej kategoriji

core-community-duplicate-private-channel-read = Zasebnega kanala, ki ga ne moreš brati, ne moreš podvojiti

core-community-channel-permissions-set-above = Dovoljenja tega kanala so nastavljena nad tvojimi vlogami, zato ga lahko podvoji samo nekdo na višjem položaju

core-community-channel-made-but-not = Kanal je ustvarjen, a vanj ni bilo vse kopirano: { $error }

core-community-no-room-order-these = Za to razporeditev ni prostora

core-community-making-channel-private-needs = Kanal je lahko zaseben šele, ko skupnost uporablja nove vloge

core-community-only-edit-private-channel = Urejaš lahko samo zasebne kanale, ki jih lahko bereš
core-community-turn-view-channel-back = Preden ta kanal objaviš kot javni, vsem znova vklopi »Ogled kanala«

core-community-channel-public-every-member = Kanal je javen: vsi člani ga že berejo

core-community-channel-is-public-every-member-already = Kanal je javen – vsi člani ga že berejo

core-community-not-authorized-manage-channel = Za upravljanje dostopa do tega kanala nimaš pooblastila

core-community-channel-no-permission-less = Kanal nima vloge samo za dostop, ki bi jo bilo mogoče dodeliti

core-community-channel-public-there-no = Kanal je javen – dostopa ni mogoče odvzeti

core-community-owner-supreme-cannot-removed = Lastnik je nad vsemi in ga ni mogoče odstraniti

core-community-channel-access-role-not = Vloga za dostop do tega kanala še ni pripravljena – poskusi znova, ko bodo prispeli nadzorni podatki skupnosti

core-community-we-hold-no-key = Ključa tega kanala nimaš, zato ga ni mogoče zamenjati

core-community-roster-read-whole-no = Seznama vlog ni bilo mogoče v celoti prebrati, zato ključ še ni bil zamenjan v nobenem kanalu

core-community-the-roster-couldn-t-be-read = Seznama vlog ni bilo mogoče v celoti prebrati, zato ključ še ni bil zamenjan v nobenem kanalu; nov poskus bo ob naslednji sinhronizaciji

core-community-too-many-invite-links = Povabilnih povezav za sinhronizacijo je preveč: najprej jih nekaj prekliči ali počakaj, da potečejo

core-community-private-channel-key-not = Ključ tega zasebnega kanala še ni prispel

core-community-copy-invite-list-read = Kopije tvojega seznama povabil ni bilo mogoče prebrati, zato ne bo prepisana: { $error }

core-community-channel-pins-sealed-under = Pripeta sporočila tega kanala so zaklenjena s ključem, ki ga nimaš; pripenjanje bi jih izbrisalo

core-community-channel-already-holds-pins = V tem kanalu je že doseženo največje število pripetih sporočil ({ $max }); najprej katero odpni

core-community-message-not-found-device = Sporočila ni v zgodovini te naprave

core-community-message-wrap-no-longer = Releji te skupnosti ovoja tega sporočila ne ponujajo več

core-community-message-from-key-epoch = To sporočilo je iz obdobja ključa, ki ga ta naprava nima več

core-community-message-seal-form-cannot = Sporočila s takim pečatom ni mogoče pripeti

core-community-message-proof-did-not = Dokaza tega sporočila ni bilo mogoče potrditi

core-community-message-from-root-epoch = To sporočilo je iz obdobja korenskega ključa, ki ga ta naprava nima več

core-community-no-invite-list-found = Seznama povabil za preklic ni mogoče najti

core-community-control-plane-read-whole = Nadzornih podatkov skupnosti ni bilo mogoče v celoti prebrati

core-community-invite-expired = To povabilo je poteklo

core-community-invite-link-been-revoked = Ta povabilna povezava je bila preklicana

core-community-invite-bundle-not-found = Povabila ni na relejih

core-community-timed-out-here-until = Tukaj začasno ne moreš pisati, do { $time }

core-community-not-authorized-kick-member = Za izključitev tega člana nimaš pooblastila

core-community-only-time-out-members = Začasno utišaš lahko samo člane na nižjem položaju, z dovoljenjem Začasno utišanje članov

core-community-nickname-hold-line-breaks = Vzdevek ne sme vsebovati prelomov vrstic ali kontrolnih znakov

core-community-nickname-most-characters = Največja dolžina vzdevka v znakih: { $max }

core-community-change-nickname-here = Svojega vzdevka tukaj ne moreš spremeniti

core-community-only-change-nicknames-members = Spremeniš lahko samo vzdevke članov na nižjem položaju, z dovoljenjem Upravljanje vzdevkov

core-community-do-not-outrank-member = Nisi na višjem položaju od tega člana

core-community-rescuing-stranded-members-requires = Reševanje odrezanih članov zahteva pravico do zamenjave ključev (lastnik ali dovoljenje Izobčanje članov)

core-community-rescue-requires-split-community = Reševanje je mogoče samo v razcepljeni skupnosti (nadzornega ključa ni)

core-community-dissolved-accepts-no-new = Ta skupnost je razpuščena – novih moderatorskih ukrepov ne sprejema

core-community-hide-message-channel = Tega sporočila v tem kanalu ne moreš skriti

core-community-hide-system-channel = V tem kanalu ne moreš skrivati sistemskih sporočil

core-community-only-owner-dissolve-community = Skupnost lahko razpusti samo lastnik

core-community-been-dissolved-cannot-founded = Ta skupnost je bila razpuščena; ni je mogoče ponovno ustanoviti

core-community-founding-requires-ban-permission = Za ponovno ustanovitev potrebuješ dovoljenje Izobčanje članov in višji položaj od vseh odstranjenih članov

core-community-control-plane-too-deep = Nadzornih podatkov skupnosti je trenutno preveč, da bi jih prebrali v celoti; ponovna ustanovitev se je ustavila, da ne bi bil kdo izpuščen.

core-community-do-member = Tega pri tem članu ne moreš storiti

core-community-move-them-voice-channel = Premakni člana v glasovni kanal

core-community-banned-from-community = Ta skupnost te je izobčila

core-community-fragment-would-not-open = Enega dela ni bilo mogoče odpreti in morda je prav ta najnovejši – zapisovanje je ustavljeno

core-community-no-relay-we-write = Na branje ni odgovoril noben rele, na katerega pišeš

core-community-hold-fragments-refusing-rewrite = Na voljo je { $count } od { $total } delov – nepopolno prebranega sklopa ni mogoče prepisati

core-community-tombstone-published-but-relays = Oznaka o razpustitvi je objavljena, a je ni na relejih

core-community-admin-rights-synced-device = Tvoje skrbniške pravice v tej napravi še niso sinhronizirane – znova odpri skupnost in poskusi še enkrat

core-community-founded-mid-action-epoch = Skupnost je bila med dejanjem ponovno ustanovljena (obdobje { $old } -> { $new }); poskusi znova

core-community-hold-community-staff-write = Nimaš pisalnega ključa ekipe te skupnosti, zato vanjo še ne moreš povišati drugih

core-community-held-staff-write-key = Shranjeni pisalni ključ ekipe te skupnosti je poškodovan; pred povišanjem znova sinhroniziraj

core-community-only-community-owner-grant = @admin lahko dodeli samo lastnik skupnosti

core-community-only-community-owner-revoke = @admin lahko odvzame samo lastnik skupnosti

core-community-managing-roles-needs-manage = Za upravljanje vlog potrebuješ dovoljenje Upravljanje vlog

core-community-role-current-state-could = Trenutnega stanja te vloge ni bilo mogoče pridobiti; poskusi znova, ko bodo releji ponudili nadzorne podatke

core-community-holds-most-roles = Največje število vlog v skupnosti: { $max }

core-community-there-no-room-beneath = Pod tvojo vlogo ni prostora za novo; najprej prerazporedi vloge

core-community-give-role-permissions-hold = Vlogi ne moreš dati dovoljenj, ki jih nimaš

core-community-only-edit-roles-beneath = Urejaš lahko samo vloge pod svojo

core-community-role-channel-changed-once = Kanala vloge po ustvarjanju ni več mogoče spremeniti

core-community-move-permissions-hold = Vloge »{ $role }« ne moreš premakniti: ima dovoljenja, ki jih nimaš

core-community-still-uses-legacy-roster = Ta skupnost še uporablja star seznam vlog

core-community-roles-read-try-again = Vlog skupnosti ni bilo mogoče prebrati; poskusi znova

core-community-no-room-left-bottom = Na dnu ni več prostora; najprej prerazporedi vloge

core-community-only-move-roles-beneath = Premikaš lahko samo vloge pod svojo, in to na mesto pod svojo

core-community-no-room-between-those-roles-move = Med tema vlogama ni prostora; najprej premakni sosednjo

core-community-moving-there-would-take = S premikom vloge »{ $role }« na to mesto bi jo izgubili člani, ki jim je ti ne moreš dodeliti

core-community-only-delete-roles-beneath = Brišeš lahko samo vloge pod svojo

core-community-give-everyone-permissions-hold = Vsem ne moreš dati dovoljenj, ki jih nimaš

core-community-only-channel-permissions-set = Za posamezen kanal je mogoče nastaviti samo dovoljenja kanala

core-community-no-such-channel-category = Tega kanala ali kategorije ni

core-community-owner-holds-every-permission = Lastnik ima povsod vsa dovoljenja

core-community-only-set-permissions-hold = Nastaviš lahko samo dovoljenja, ki jih imaš, za vloge in člane na nižjem položaju

core-community-syncing-swaps-permissions-set = Sinhronizacija bi zamenjala dovoljenja, ki jih ne moreš nastaviti; prosi nekoga, ki jih lahko

core-community-change-who-see-private = Ne moreš spremeniti, kdo vidi ta zasebni kanal, ker do njega nimaš dostopa.

core-community-device-hold-channel-key = Ta naprava nima ključa tega kanala

core-community-active-signer-account = Dejavni podpisnik ne pripada temu računu

core-community-roster-read-whole-no-key-delivered = Seznama vlog ni bilo mogoče v celoti prebrati; poslan ni bil noben ključ

core-community-only-owner-moves-community = Skupnost lahko na nove vloge preklopi samo lastnik

core-community-already-uses-new-roles = Ta skupnost že uporablja nove vloge

core-community-moves-new-roles-most = Za prehod na nove vloge ima lahko skupnost največ toliko kanalov: { $max }

core-community-too-many-roles-carry = Vlog za prenos je preveč

core-community-the-control-plane-couldn-t-be = Nadzornih podatkov ni bilo mogoče v celoti prebrati; nič ni bilo spremenjeno

core-community-member-holds-permissions-their = Ta član ima dovoljenja, ki jih ti nimaš, zato njegovih odločitev ni mogoče ohraniti; prosi nekoga, ki jih ima

core-community-member-decided-more-than = Odločitev tega člana je več, kot jih lahko hrani en zapis; nič ni bilo spremenjeno

core-community-member-earlier-record-being = Prejšnji zapis tega člana ni na voljo; nič ni bilo spremenjeno, poskusi znova malo pozneje

core-community-only-owner-sets-owner = Lastnikove vloge lahko nastavi samo lastnik

core-community-owner-holds-roles-only = Lastnik ima lahko vloge samo v sistemu novih vlog

core-community-only-change-roles-members = Spremeniš lahko samo vloge članov na nižjem položaju

core-community-grant-beneath-own-role = Vloge »{ $role }« ne moreš dodeliti: ni pod tvojo vlogo

core-community-remove-beneath-own-role = Vloge »{ $role }« ne moreš odvzeti: ni pod tvojo vlogo

core-community-member-holds-most-roles = Največje število vlog enega člana: { $max }

core-community-give-opens-access-someone = Tega ne moreš dodeliti: { $what }. Odpre dostop do kanalov, do katerih ga ti nimaš ({ $channels }). To lahko stori nekdo, ki ima dostop, ali pa ga najprej pridobi.

core-community-member-current-grant-could = Trenutnih vlog tega člana ni bilo mogoče pridobiti; poskusi znova, ko bodo releji ponudili nadzorne podatke

core-community-editing-banlist-needs-ban = Za urejanje seznama izobčenih potrebuješ dovoljenje Izobčanje članov

core-community-you-do-not-outrank-a-member = Med izobčenimi je član, od katerega nisi na višjem položaju

core-community-private-channel-details-sealed = Podatki tega zasebnega kanala so zaklenjeni s ključem, ki ga ta naprava nima

core-community-history-read-full-try = Zgodovine te skupnosti ni bilo mogoče v celoti prebrati; poskusi znova čez trenutek

core-move-relay-address = { $address } ni naslov releja

core-move-community-needs-least-one = Skupnost potrebuje vsaj en rele

core-move-community-lists-most-relays = Največje število relejev skupnosti: { $max }

core-move-answer = { $relay } ni odgovoril

core-move-account-changed-during-move = Račun se je med selitvijo zamenjal

core-move-accept-which-concord-community = { $relay } ne sprejema tega, kar skupnost Concord potrebuje ({ $what }), zato ni bilo nič spremenjeno. Odgovor releja: { $error }

core-move-rate-limiting-check-relay = Med preverjanjem je omejeval število zahtev, rele, ki pod obremenitvijo zavrže, kar je sprejel, pa bi ob večji gneči izgubljal objave te skupnosti.

core-move-said-saved-test-but = { $relay } je javil, da je preizkusni zapis ({ $what }) shranjen, a ga ne vrne, zato ni bilo nič spremenjeno.{ $load }

core-move-only-reached-over-device = { $relay } je dosegljiv samo prek omrežja { $kind }, ki ga ta naprava trenutno ne uporablja, zato ga ni bilo mogoče preveriti in nič ni bilo spremenjeno.

core-move-checking = Preverjanje: { $relay }

core-move-checking-relays = Preverjanje: { $count ->
    [one] { $count } rele
    [two] { $count } releja
    [few] { $count } releji
   *[other] { $count } relejev
}

core-move-copying-message-history-far = Kopiranje zgodovine sporočil (doslej { $count })

core-move-refused-some-message-history = { $relay } je zavrnil del zgodovine sporočil ({ $error })

core-move-catching-up-anything-posted = Prenašanje vmesnih objav

core-move-channel-histories-read-whole = { $count ->
    [one] Zgodovine { $count } kanala
    [two] Zgodovin { $count } kanalov
    [few] Zgodovin { $count } kanalov
   *[other] Zgodovin { $count } kanalov
} ni bilo mogoče v celoti prebrati s starih relejev, zato na novih morda manjka nekaj starih objav

core-move-reading-community-from-relays = Branje skupnosti z njenih relejev

core-move-none-relays-could-read = Z nobenega od njenih relejev ni bilo mogoče brati

core-move-read-end = { $relay }: branja ni bilo mogoče dokončati

core-move-read-whole = Ni je bilo mogoče v celoti prebrati

core-move-community-rules-read-full = Pravil te skupnosti ni bilo mogoče v celoti prebrati ({ $error }), zato ni bilo nič spremenjeno.

core-move-parts-community-history-read = { $count ->
    [one] { $count } dela
    [two] { $count } delov
    [few] { $count } delov
   *[other] { $count } delov
} zgodovine skupnosti ni bilo mogoče v celoti prebrati z njenih starih relejev

core-move-copying-community-structure = Kopiranje zgradbe skupnosti

core-move-accept-all-community-events = { $relay } ni sprejel vseh dogodkov skupnosti, zato ni bilo nič spremenjeno. Odgovor releja: { $error }

core-move-confirming-holds = Preverjanje, ali ima { $relay } vse

core-move-accepted-community-events-but = { $relay } je sprejel dogodke skupnosti, a ne vrne vseh, zato ni bilo nič spremenjeno.

core-move-announcing-move = Objavljanje selitve

core-move-community-no-longer-held = Te skupnosti v napravi ni več

core-move-community-relays-changed-while = Releji skupnosti so se med selitvijo spremenili, zato ni bilo nič objavljeno; poskusi znova

core-move-none-current-relays-took = Objave o selitvi ni sprejel noben od trenutnih relejev, zato člani zanjo ne bi izvedeli in nič ni bilo spremenjeno ({ $error })

core-move-take-announcement = { $relay } ni sprejel objave o selitvi ({ $error })

core-move-updating-community-list = Posodabljanje seznama skupnosti

core-channel-join-calls-channel = V tem kanalu se ne moreš pridružiti klicem

core-channel-only-channel-writers-post = Tu lahko objavljajo samo tisti s pravico do pisanja v kanalu

core-crypto-account-changed-before-write = Račun se je pred tem zapisom zamenjal; njegov ključ ni več odklenjen

core-crypto-decryption-failed-wrong-key = Dešifriranje ni uspelo (napačen ključ ali poškodovani podatki)

core-crypto-account-key-derivation-from = Izpeljava ključa tega računa je iz novejšega Vectorja; za odklepanje ga posodobi

core-crypto-account-key-derivation-record = Zapis o izpeljavi ključa tega računa je poškodovan

core-crypto-account-encryption-changed-while = Šifriranje tega računa se je med odklepanjem spremenilo; znova vpiši PIN

core-crypto-incorrect-password = Napačno geslo

core-crypto-encryption-failed = Šifriranje ni uspelo: { $error }

core-crypto-file-too-large-encrypt = Datoteka je prevelika za šifriranje v eni prilogi (več kot 64 GiB)

core-crypto-refusing-download-name-outside = Ime prenosa kaže zunaj mape za prenose, zato je zavrnjeno

core-crypto-file-changed-while-being = Datoteka se je med pošiljanjem spremenila. Če jo želiš poslati, jo znova priloži.

core-delete-account-changed-before-deletion = Račun se je zamenjal, preden je bil izbris podpisan

core-emoji-pack-not-found-any = Paketa ni na nobenem releju

core-emoji-equip-most-packs-remove = Uporabljaš lahko največ toliko paketov: { $max }. Če želiš dodati novega, katerega odstrani.

core-emoji-pack-hold-most-emojis = Največje število emodžijev v paketu: { $max }.

core-emoji-cannot-delete-pack-own = Paketa, ki ni tvoj, ne moreš izbrisati

core-emoji-account-swapped-during-reorder = Račun se je med razvrščanjem zamenjal – prekinjeno

core-send-too-large-send-once = Preveliko za pošiljanje: šifrirano { $size }, releji pa sprejmejo največ 64 KB

core-send-read-file = Datoteke ni bilo mogoče prebrati: { $error }

core-send-upload-failed = Nalaganje ni uspelo:

core-send-upload-failed-error = Nalaganje ni uspelo: { $error }

core-send-no-relay-accepted-message = Sporočila ni sprejel noben rele.

core-send-failed-send-dm-after = Zasebnega sporočila ni bilo mogoče poslati, število poskusov: { $max } (šifriranega ovoja ni sprejel noben rele)

core-send-invalid-npub = Neveljaven npub: { $error }

core-i2p-service-port-i2p-sam = Storitev na vratih { $port } ni most I2P SAM.

core-i2p-sam-port = SAM { $version } na vratih { $port }

core-i2p-not-answering = Se ne odziva

core-i2p-building = Vzpostavljanje … { $seconds } s

core-i2p-off-i2p-only = Izklopljeno (Samo I2P)

core-i2p-no-outproxy-answering = Ne odziva se noben izhodni posrednik

core-i2p-through = Prek { $name }

core-i2p-not-used-yet = Še ni uporabljeno

core-i2p-reach-i2p-router-127 = Usmerjevalnika I2P na 127.0.0.1:{ $port } ni mogoče doseči.

core-i2p-router-open-session = Usmerjevalnik ni mogel odpreti seje: { $error }

core-i2p-lost-i2p-session-reconnecting = Seja I2P je prekinjena. Vnovično povezovanje.

core-i2p-refused-port = Vrata { $port } zavrnjena ({ $code })

core-i2p-busy = Zasedeno ({ $code })

core-i2p-router-closed-session = Usmerjevalnik je zaprl sejo

core-i2p-router-closed-connection = Usmerjevalnik je zaprl povezavo

core-i2p-no-router-answered-port = Na vratih { $port } se ni odzval noben usmerjevalnik

core-i2p-found-router-sam = Usmerjevalnik najden. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Na teh vratih se ni odzval noben usmerjevalnik.

core-i2p-port-sam-bridge = Na teh vratih ni mostu SAM.

core-i2p-router-asks-sam-username = Usmerjevalnik zahteva uporabniško ime in geslo za SAM.

core-i2p-router-turned-down-sam = Usmerjevalnik je zavrnil uporabniško ime ali geslo za SAM.

core-i2p-router-sam-too-old = SAM tvojega usmerjevalnika je prestar. Vector potrebuje 3.2 ali novejšega.

core-i2p-router-speaks-sam-vector = Usmerjevalnik uporablja SAM { $version }. Vector potrebuje 3.2 ali novejšega.

core-i2p-looking = Iskanje …

core-i2p-tunnels = Tuneli

core-i2p-ready = Pripravljeno

core-i2p-waiting = Čakanje …

core-image-svg-images-supported-use = Slike SVG niso podprte; uporabi PNG, JPEG, GIF ali WebP

core-image-not-image-vector-read = To ni slika, ki bi jo Vector znal prebrati (PNG, JPEG, GIF ali WebP)

core-image-read-strip-metadata = Te datoteke { $format } ni bilo mogoče prebrati za odstranitev metapodatkov

core-image-x-too-many-pixels = Velikost te slike je { $width }x{ $height }: to je preveč slikovnih pik za ponovno kodiranje

core-image-brought-under-kb = Te slike ni mogoče zmanjšati pod { $size } KB

core-image-gif-declares-x-canvas = Ta GIF ima platno { $width }x{ $height }; največ je 4096x4096

core-inbox-i2p-only-their-inbox = Nastavitev Samo I2P je vklopljena, zato so releji nabiralnika te osebe izklopljeni.

core-inbox-their-inbox-relays-only = Releji nabiralnika te osebe so dosegljivi samo prek omrežja { $network }.

core-inbox-none-their-inbox-relays = V tem omrežju ni dosegljiv noben rele nabiralnika te osebe.

core-inbox-i2p-only-vector-find = Nastavitev Samo I2P je vklopljena, zato Vector ne more najti relejev nabiralnika te osebe.

core-inbox-vector-find-their-inbox = Vector v tem omrežju ne more najti relejev nabiralnika te osebe.

core-app-dms-no-per-message = Zasebnim sporočilom ni mogoče posamično nastaviti poteka

core-app-only-own-author-withdraw = Odziv lahko umakne samo njegov avtor

core-app-empty-image-file = Prazna slikovna datoteka

core-app-no-blossom-servers-configured = Nastavljen ni noben strežnik Blossom

core-app-not-vector-invite-link = To ni povabilna povezava Vector

core-app-community-been-dissolved-invite = Ta skupnost je bila razpuščena – povabilo je bilo odstranjeno

core-app-npub-hex-pubkey = { $bot } ni npub ali javni ključ v obliki hex

core-app-empty-file = Prazna datoteka

core-app-community-been-dissolved = Ta skupnost je bila razpuščena

core-app-reacted-message-not-found = Sporočila, na katero se nanaša odziv, ni mogoče najti

core-app-message-not-found-already = Sporočila ni mogoče najti (je morda že izbrisano?)

core-app-no-such-channel-community = V tej skupnosti ni takega kanala

core-app-private-channel-no-key = Ta zasebni kanal še nima ključa (čaka se na dostavo novega)

core-app-moderation-tools-require-concord = Orodja za moderiranje delujejo samo v skupnostih Concord v2

core-app-policies-require-concord-v2 = Pravilniki delujejo samo v skupnostih Concord v2

core-app-policy-exceeds-maximum-document = Pravilnik presega največjo velikost dokumenta

core-app-none-relays-answered = Odzval se ni noben od tvojih relejev

core-app-founding-requires-concord-v2 = Ponovna ustanovitev je mogoča samo v skupnostih Concord v2

core-app-kicking-requires-concord-v2 = Izključitev je mogoča samo v skupnostih Concord v2

core-app-pins-only-available-concord = Pripeta sporočila so na voljo samo v skupnostih Concord v2

core-app-message-not-pinned = To sporočilo ni pripeto

core-app-pin-carries-no-attachment = To pripeto sporočilo nima priloge

core-app-roles-need-concord-v2 = Vloge so na voljo samo v skupnostih Concord v2

core-app-new-roles-channel-access = Pri novih vlogah se dostop do kanala nastavi v kanalu

core-app-needs-concord-v2-community = To je mogoče samo v skupnosti Concord v2

core-app-rescuing-requires-concord-v2 = Reševanje je mogoče samo v skupnostih Concord v2

core-app-community-image-url-refused = Naslov URL slike skupnosti je zavrnjen: { $error }

core-app-community-image-too-large = Slika skupnosti je prevelika

core-app-community-image-failed-integrity = Preverjanje celovitosti slike skupnosti ni uspelo

core-app-relay-address = { $relay } ni naslov releja

core-app-voice-relay-https-address = { $relay }: glasovni rele mora imeti naslov https://

core-app-most-voice-relays = Največje število glasovnih relejev: { $max }

core-app-join-leave-messages-go = Sporočila o prihodih in odhodih gredo v klepetalni kanal

core-app-new-members-start-public = Novi člani začnejo v javnem besedilnem kanalu ali forumu

core-app-send-uncompressed-share = { $error }; če želiš deliti izvirnik, pošlji brez stiskanja

core-app-invalid-nsec = Neveljaven nsec: { $error }

core-media-file-changed-while-being = Datoteka se je med premikanjem spremenila

core-media-keep-file = Datoteke ni bilo mogoče ohraniti: { $error }

core-net-only-http-urls-allowed = Dovoljeni so samo naslovi URL HTTP(S)

core-net-private-internal-ip-addresses = Zasebni in notranji naslovi IP niso dovoljeni

core-net-local-hostnames-not-allowed = Lokalna imena gostiteljev niso dovoljena

core-net-vector-open-local-proxy = Vector ni mogel odpreti lokalnega posrednika.

core-net-network-changed = Omrežje se je spremenilo.

core-embed-not-post-article-video = To ni sklic na objavo, članek ali videoposnetek

core-embed-not-found-any-relay = Ni najdeno na nobenem releju

core-embed-repost-say-what-reposted = Ta vnovična objava ne pove, kaj objavlja

core-embed-reposted-post-wasn-found = Vnovič objavljene objave ni mogoče najti

core-embed-unsupported-nostr-event-kind = Nepodprt dogodek Nostr (vrsta { $kind })

core-notify-sent-message = Poslano sporočilo

core-notify-sent-you-a-message = Novo sporočilo zate

core-notify-new-message = Novo sporočilo

core-notify-received-message = Imaš novo sporočilo

core-pins-pin-up-chats-unpin = Pripneš lahko največ toliko klepetov: { $max } – najprej katerega odpni

core-pins-chat-not-pinned = Ta klepet ni pripet

core-profile-relays-one-vector-read = Tvojega profila na relejih Vector ne zna prebrati, zato ga je pustil pri miru

core-profile-find-profile-relays = Tvojega profila na tvojih relejih ni mogoče najti

core-profile-read-profile-from-relays = Tvojega profila ni bilo mogoče prebrati s tvojih relejev

core-rail-arranged-newer-version-vector = To vrstico je uredila novejša različica Vectorja

core-rail-holds-most-folders = Največje število map v vrstici: { $max }

core-rail-no-such-folder = Te mape ni

core-rail-no-such-row = Te vrstice ni

core-rail-no-such-community = Te skupnosti ni

core-download-file-exceeds-maximum-download = Datoteka presega največjo velikost prenosa

core-download-cancelled = Prenos preklican

core-download-failed-prepare-download = Prenosa ni bilo mogoče pripraviti

core-download-failed-save-download = Prenosa ni bilo mogoče shraniti

core-expiry-message-already-expired = To sporočilo je že poteklo

core-signer-network-changed-try-again = Omrežje se je spremenilo. Poskusi znova.

core-signer-connected-yet = Tvoj podpisnik še ni povezan.

core-signer-invalid-bunker-url = Neveljaven naslov URL bunker: { $error }

core-start-pinned = Tega ni mogoče pripeti

core-start-pins-were-arranged-newer = Pripete elemente je razporedil novejši Vector; če jih želiš spremeniti, ga posodobi

core-start-holds-up-pins = Največje število pripetih elementov v glavnem meniju: { $max }

core-sync-archive-full-chats = Arhiv je poln (klepetov: { $max })

core-sync-still-syncing-settings-try = Nastavitve se še sinhronizirajo, poskusi znova čez trenutek

core-sync-list-full-would-no = Ta seznam je poln: v en dogodek ne bi več šel

core-tor-exit-timed-out-reaching = Izhodnemu vozlišču Tor je pri povezovanju s tem strežnikom potekel čas.

core-tor-timed-out-building-path = Omrežju Tor je pri vzpostavljanju poti potekel čas. Poskusi znova.

core-tor-server-refused-connection-from = Ta strežnik je zavrnil povezavo iz omrežja Tor.

core-tor-no-tor-exit-allows = Teh vrat ne dovoljuje nobeno izhodno vozlišče Tor.

core-tor-exit-find-server = Izhodno vozlišče Tor ni našlo tega strežnika.

core-tor-exit-reach-server = Izhodno vozlišče Tor ni moglo doseči tega strežnika.

core-tor-server-closed-connection = Ta strežnik je zaprl povezavo.

core-tor-relays-busy-try-again = Releji omrežja Tor so zasedeni. Poskusi znova.

core-tor-onion-service-found = Te storitve onion ni mogoče najti.

core-tor-onion-service-online-right = Ta storitev onion trenutno ne deluje.

core-tor-reach-onion-service = Te storitve onion ni bilo mogoče doseči.

core-tor-onion-service-answered-incorrectly = Ta storitev onion je odgovorila nepravilno.

core-tor-onion-service-needs-key = Ta storitev onion zahteva ključ, ki ga Vector nima.

core-tor-onion-address-valid = Ta naslov onion ni veljaven.

core-tor-reach-server = Tor ni mogel doseči tega strežnika.

core-tor-needs-data-directories = Tor potrebuje svoje podatkovne mape.

core-tor-timed-out-after = Omrežju Tor je po { $seconds } s potekel čas.

core-tor-closed-connection = Tor je zaprl povezavo.

core-tor-program-port-tor = Program na teh vratih ni Tor.

core-tor-refused-vector-connection = Tor je zavrnil Vectorjevo povezavo.

core-tor-answered-incorrectly = Tor je odgovoril nepravilno.

core-tor-exit-policy-refused-connection = Pravilnik izhodnega vozlišča Tor je zavrnil to povezavo.

core-tor-exit-reach-server-network = Izhodno vozlišče Tor ni moglo doseči omrežja tega strežnika.

core-tor-onion-service-descriptor-invalid = Opis te storitve onion je neveljaven.

core-tor-waiting-tor-port-open = Čakanje na Tor na vratih { $port }. Odpri Tor Browser ali zaženi tor.

core-tor-waiting-tor-open-tor = Čakanje na Tor. Odpri Tor Browser ali zaženi tor.

core-tor-vector-built-without-tor = Ta Vector je bil zgrajen brez funkcije `tor`.

core-tor-install-via-brew-install = Namesti z ukazom `brew install obfs4proxy`.

core-tor-install-via-apt-install = Namesti z ukazom `apt install obfs4proxy` (ali z upravljalnikom paketov svoje distribucije).

core-tor-download-obfs4proxy-exe-from = Prenesi `obfs4proxy.exe` s torproject.org in ga dodaj v PATH.

core-tor-obfs4-supported-android-yet = Obfs4 v sistemu Android še ni podprt.

core-tor-install-obfs4proxy-platform-add = Namesti `obfs4proxy` za svoj sistem in ga dodaj v PATH.

core-tor-obfs4-bridges-configured-but = Mostovi obfs4 so nastavljeni, vendar `obfs4proxy` (ali `lyrebird`) ni najden. { $hint }

core-tor-not-running = Tor ne deluje

core-transfer-code-look-right-number = Ta koda ni prava. Sestavljajo jo številka in tri besede, na primer 7-orbit-lemon-stage.

core-transfer-one-code-words-check = »{ $word }« ni med besedami za kode. Preveri zapis.

core-transfer-account-no-key-device = V tej napravi ta račun nima ključa, ki bi ga lahko prenesli

core-transfer-newer-transfer-replaced-one = Ta prenos je zamenjal novejši

core-transfer-no-transfer-running = Noben prenos ne poteka

core-transfer-codes-match-check-code = Kodi se nista ujemali. Preveri kodo in poskusi znova.

core-transfer-another-device-tried-use = To kodo je poskusila uporabiti druga naprava, zato se je prenos ustavil. Začni znova z novo kodo.

core-transfer-both-devices-signed-new = Obe napravi sta že prijavljeni. V novi napravi na zaslonu za prijavo izberi Prijava z drugo napravo.

core-transfer-neither-device-signed-signed = Nobena naprava ni prijavljena. V prijavljeni napravi odpri nastavitve in izberi Prijava v drugi napravi.

core-transfer-other-device-running-different = Druga naprava uporablja drugačno različico Vectorja. Posodobi obe in poskusi znova.

core-transfer-declined-other-device = Prenos je bil zavrnjen v tvoji drugi napravi.

core-transfer-account-arrive-intact-nothing = Račun ni prispel nepoškodovan, zato ni bilo nič shranjeno. Poskusi znova.

core-transfer-number-entered-wrong-too = Številka je bila prevečkrat napačno vpisana. Začni znova.

core-transfer-something-went-wrong-between = Med napravama je šlo nekaj narobe. Poskusi znova.

core-transfer-both-devices-same-side = Obe napravi sta na isti strani prenosa. Ena mora biti prijavljena, druga pa nova.

core-transfer-the-number-was-entered-wrong-too = V tvoji drugi napravi je bila številka prevečkrat napačno vpisana. Začni znova.

core-transfer-other-device-stopped-waiting = Tvoja druga naprava je nehala čakati. Začni znova.

core-transfer-cancelled-other-device = Prenos je bil preklican v tvoji drugi napravi.

core-transfer-lost-connection-relays-check = Povezava z releji je prekinjena. Preveri povezavo in ali je ura v napravi pravilna.

core-transfer-nothing-happened-while-transfer = Nekaj časa se ni nič zgodilo, zato se je prenos ustavil. Ko bo vse nared, začni znova.

core-transfer-code-expired-start-again = Koda je potekla. Začni znova, da dobiš novo.

core-transfer-reach-relays-check-connection = Relejev ni bilo mogoče doseči. Preveri povezavo in poskusi znova.

core-network-valid-server-address = To ni veljaven naslov strežnika.

core-network-enter-b32-i2p-address = Vpiši naslov .b32.i2p.

core-network-enter-onion-address = Vpiši naslov .onion.

core-network-addresses-supported-yet = Naslovi vrste { $kind } še niso podprti.

core-network-already-running = Eno omrežje že deluje.

core-network-add-up-8-outproxies = Dodaš lahko največ 8 izhodnih posrednikov.

core-network-enter-name-up-32 = Vpiši ime z največ 32 znaki.

core-network-enter-b32-i2p-i2p = Vpiši naslov .b32.i2p ali .i2p.

core-network-outproxy-already-list = Ta izhodni posrednik je že na seznamu.

core-network-keep-one-outproxy-turn = Pusti vklopljen vsaj en izhodni posrednik ali pa vklopi Samo I2P.

core-network-save-applies-until-vector = Tega ni bilo mogoče shraniti. Velja do ponovnega zagona Vectorja.


core-network-vector-still-connecting = Vector se še povezuje.

core-network-still-connecting = { $network } se še povezuje.

core-network-cant-reach-tor = Tora na 127.0.0.1:{ $port } ni mogoče doseči.

core-network-i2p-name-router-address = Tega imena I2P ni v imeniku tvojega usmerjevalnika. Uporabi njegov naslov .b32.i2p.

core-network-i2p-address-online-right = Ta naslov I2P trenutno ni na spletu.

core-network-outproxy-reach-server = Izhodni posrednik { $name } ni mogel doseči tega strežnika.

core-network-no-outproxy-here-allows = Vrat { $port } ne dovoljuje noben izhodni posrednik.

core-network-timed-out = Čas je potekel.

core-network-use-wss-ws-i2p = Uporabi wss://, za naslove .i2p in .onion pa ws://.

core-network-relay-url-must-include = Naslov URL releja mora vsebovati gostitelja

core-network-server-only-reachable-over = Ta strežnik je dosegljiv samo prek omrežja { $network }.

core-network-vector-reach-addresses-yet = Vector naslovov { $network } še ne doseže.

core-network-i2p-only-server-off = Nastavitev Samo I2P je vklopljena, zato je ta strežnik izklopljen.

core-network-i2p-reach-bare-ip = I2P ne more doseči golega naslova IP.

core-network-local-addresses-reachable-over = Lokalni naslovi prek I2P niso dosegljivi.

core-network-blocked = Blokirano: { $detail }

core-network-inside = Znotraj omrežja { $network }

core-network-through-onion-address = Prek svojega naslova onion
core-network-through-i2p-address = Prek svojega naslova I2P

core-network-through-tor = Prek Tora

core-network-through-outproxy = Prek izhodnega posrednika { $name }

core-network-through-an-outproxy = Prek izhodnega posrednika

core-network-build-include = Ta različica ne vključuje omrežja { $network }.

core-network-look-up-i2p-only = V načinu Samo I2P tega ni mogoče poiskati.

core-network-relay-no-onion-address = Ta rele ne navaja naslova onion.
core-network-relay-no-i2p-address = Ta rele ne navaja naslova I2P.

core-network-relay-onion-address = Ta rele navaja naslov onion.
core-network-relay-i2p-address = Ta rele navaja naslov I2P.

core-network-checked-serves = Preverjeno. Vodi do { $host }.

core-network-address-serve-vector-use = Ta naslov ne vodi do { $host }. Vector ga ne bo uporabljal.

core-network-connect-check-address = Za preverjanje tega naslova se poveži z omrežjem { $network }.

core-network-server-no-onion-address = Ta strežnik še nima naslova onion.
core-network-server-no-i2p-address = Ta strežnik še nima naslova I2P.

core-network-cancelled = Preklicano.

core-wallpaper-image-too-large-mb = Slika je prevelika ({ $size } MB). Ozadje ima lahko največ { $max } MB.

core-wallpaper-wallpapers-must-image-files = Ozadje mora biti slikovna datoteka.

core-wallpaper-svg-too-complex-use = Ta SVG je za ozadje preveč zapleten.

core-wallpaper-no-wallpaper-preview-publish = Ni predogleda ozadja za objavo. Najprej izberi sliko.

core-wallpaper-upload-failed = Nalaganje ozadja ni uspelo: { $error }

core-wallpaper-send-wallpaper-check-relays = Ozadja ni bilo mogoče poslati. Preveri, ali so dosegljivi releji, ki si jih deliš s sogovornikom, in poskusi znova. ({ $error })

core-wallpaper-download-failed = Prenos ozadja ni uspel: { $error }

core-wallpaper-remove-wallpaper-check-relays = Ozadja ni bilo mogoče odstraniti. Preveri, ali so dosegljivi releji, ki si jih deliš s sogovornikom, in poskusi znova. ({ $error })

core-permission-read-clipboard = Branje odložišča

core-permission-write-clipboard = Pisanje v odložišče

core-permission-autoplay-media = Samodejno predvajanje predstavnosti

core-permission-screen-capture = Zajem zaslona

core-permission-midi-devices = Naprave MIDI

core-permission-keep-screen = Vklopljen zaslon

core-permission-speaker-selection = Izbira zvočnika

core-permission-light-sensor = Svetlobni senzor

core-permission-access-microphone-voice-chat = Dostop do mikrofona za glasovni klepet ali snemanje

core-permission-access-camera-video-calls = Dostop do kamere za videoklice ali fotografije

core-permission-access-device-location = Dostop do lokacije naprave

core-permission-read-text-from-clipboard = Branje besedila iz odložišča

core-permission-copy-text-clipboard = Kopiranje besedila v odložišče

core-permission-enter-fullscreen-mode = Preklop v celozaslonski način

core-permission-automatically-play-audio-video = Samodejno predvajanje zvoka in videa

core-permission-capture-screen-window = Zajem zaslona ali okna

core-permission-connect-midi-instruments-controllers = Povezovanje z glasbili in krmilniki MIDI

core-permission-play-video-floating-window = Predvajanje videa v plavajočem oknu

core-permission-prevent-screen-from-sleeping = Preprečevanje izklopa zaslona

core-permission-choose-which-speaker-use = Izbira zvočnika za predvajanje

core-permission-detect-device-acceleration-movement = Zaznavanje pospeškov in gibanja naprave

core-permission-detect-device-rotation-orientation = Zaznavanje vrtenja in usmerjenosti naprave

core-permission-access-compass-magnetic-field = Dostop do podatkov kompasa in magnetnega polja

core-permission-detect-ambient-light-levels = Zaznavanje svetlobe v okolici

core-permission-connect-bluetooth-devices = Povezovanje z napravami Bluetooth

core-permission-camera = Kamera

core-permission-location = Lokacija

core-permission-fullscreen = Celozaslonski način

core-permission-accelerometer = Merilnik pospeška

core-permission-gyroscope = Žiroskop

core-permission-magnetometer = Magnetometer

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = ID aplikacije v objavi ostane enak

core-miniapp-only-publisher-edit-listing = To objavo lahko ureja samo njen izdajatelj

core-miniapp-realtime-unavailable = Sprotna povezava ni na voljo: { $error }

core-miniapp-not-community-channel = To ni kanal skupnosti

core-miniapp-invalid-mini-app = Neveljavna mini aplikacija: { $error }

core-miniapp-invalid-manifest-too-large = Neveljaven manifest: prevelik

core-miniapp-invalid-manifest = Neveljaven manifest: { $error }

core-search-prepare-failed = Iskanja ni bilo mogoče pripraviti: { $error }

core-search-query-failed = Iskanja ni bilo mogoče izvesti: { $error }
core-signer-not-answering = Tvoj podpisnik se ne odziva. Preveri, ali je odprt in povezan.
core-signer-undecided = Tvoj podpisnik ni pravočasno dobil odgovora. Odobri zahtevo v njem in poskusi znova.
core-signer-relays-unreachable = Noben rele tvojega podpisnika ni dosegljiv. Preveri povezavo.
core-signer-declined = Tvoj podpisnik je to zavrnil.
core-signer-dismissed = Tvoj podpisnik se je zaprl, preden je odgovoril.
core-signer-needs-foreground = Tvoj podpisnik čaka na tvojo odobritev. Odpri Vector in poskusi znova.
core-signer-missing = Aplikacija podpisnika ni več nameščena. Znova jo namesti in poskusi še enkrat.

core-dm-already-holds-pins = V tem klepetu je že pripetih sporočil: { $max }. Najprej katero odpni.
