### et: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Üleslaadimine jäi seisma: { $server } pole { $seconds } sekundi jooksul midagi vastu võtnud (saadetud { $sent } baiti { $total } baidist)

core-upload-stalled-received-all-bytes = Üleslaadimine jäi seisma: { $server } sai kõik { $total } baiti kätte, kuid pole { $seconds } sekundi jooksul vastanud

core-upload-request-failed = Üleslaadimispäring ebaõnnestus: { $error }

core-upload-no-upload-attempts-were = Üleslaadimist ei proovitudki

core-upload-accepted-upload-but-blob = { $server } võttis faili vastu, kuid seda ei saa sealt kätte

core-upload-no-media-server-configured = Ühtegi meediaserverit pole lisatud.

core-upload-accept-files = { $host } ei võta vastu seda tüüpi faile: { $kind }.

core-upload-refused-files-before = { $host } on varem sellise suurusega failidest keeldunud ({ $size }).

core-upload-today-upload-allowance-used = Serveri { $host } tänane üleslaadimislimiit { $limit } on täis (seni üles laaditud { $used }). Uus päev algab keskööl UTC aja järgi.

core-upload-today-s-upload-allowance-on-is = Serveri { $host } tänane üleslaadimislimiit on täis. Uus päev algab keskööl UTC aja järgi.

core-upload-storage-full-delete-some = Sinu ruum serveris { $host } on täis ({ $used } / { $limit }). Kustuta sealt mõni fail või kasuta teist serverit.

core-upload-storage-full = Sinu ruum serveris { $host } on täis.

core-upload-allows-files-up-account = { $host } lubab sinu kontol üles laadida kuni { $limit } suuruseid faile.

core-upload-accept-file-large = { $host } ei võta nii suurt faili vastu.

core-upload-accept-kind-file = { $host } ei võta seda tüüpi faile vastu.

core-upload-only-takes-uploads-from = { $host } võtab faile vastu ainult Vectori kontodelt, mida ta tunneb. { $detail }

core-upload-rate-limiting-try-again = { $host } piirab sinu päringuid. Proovi uuesti { $seconds } s pärast.

core-upload-is-rate-limiting-you-try-again = { $host } piirab sinu päringuid. Proovi varsti uuesti.

core-upload-out-space = Serveris { $host } on ruum otsas.

core-upload-blocked-file = { $host } on selle faili blokeerinud.

core-upload-vector-checking-time-relays = Vector kontrollib kellaaega sinu releede järgi. Proovi hetke pärast uuesti.

core-upload-turn-decentralised-clock-settings = Lülita seadetes sisse „Detsentraliseeritud kell“ või lase seadmel kellaaeg automaatselt määrata.

core-upload-rejected-upload-signature-timestamp = { $host } ei aktsepteerinud üleslaadimise allkirja kellaaega. Võib-olla on selle seadme kell vale.

core-upload-rejected-upload-authorization = { $host } ei andnud luba faili üles laadida ({ $detail }).

core-upload-hit-internal-error = Serveris { $host } tekkis sisemine viga.

core-upload-refused-vector-upload-signature = { $host } ei aktsepteerinud Vectori allkirja üleslaadimisel ({ $detail }).

core-upload-having-trouble-http = Serveril { $host } on probleeme (HTTP { $status }).

core-upload-request-failed-short = Üleslaadimispäring ebaõnnestus

core-upload-cancelled = Üleslaadimine tühistatud

core-upload-stalled = Üleslaadimine jäi seisma

core-upload-stopped-accepting-file-mid = { $host } katkestas faili vastuvõtmise poole pealt.

core-upload-could-not-reached = Serveriga { $host } ei õnnestunud ühendust saada.

core-upload-altered-file-instead-storing = { $host } muutis faili, selle asemel et see muutmata kujul salvestada.

core-upload-no-media-server-is-configured-add = Ühtegi meediaserverit pole lisatud. Lisa mõni jaotises Seaded → Võrk.

core-upload-no-media-server-accepted = Ükski meediaserver ei võtnud faili vastu:

core-upload-i2p-only-media-servers = „Ainult I2P“ on sees, seega on sinu meediaserverid välja lülitatud.

core-upload-take-uploads-from-account = { $host } ei võta sellelt kontolt faile vastu.

core-upload-allows-files-up = { $host } lubab üles laadida kuni { $bytes } suuruseid faile.

core-upload-invalid-server-url = Vigane serveri URL: { $error }

core-upload-clock-slow = Serveri { $host } järgi on selle seadme kell umbes { $span } taga. { $hint }

core-upload-clock-fast = Serveri { $host } järgi on selle seadme kell umbes { $span } ees. { $hint }

core-span-seconds = { $count ->
    [one] { $count } sekund
   *[other] { $count } sekundit
}

core-span-minutes = { $count ->
    [one] { $count } minut
   *[other] { $count } minutit
}

core-span-hours = { $count ->
    [one] { $count } tund
   *[other] { $count } tundi
}

core-span-days = { $count ->
    [one] { $count } päev
   *[other] { $count } päeva
}

core-media-server-url-cannot-empty = URL ei saa olla tühi

core-media-server-url-must-use-https = URL peab algama https:// või http://

core-media-server-url-must-include-host = URL-is peab olema serveri aadress

core-media-server-invalid-url = Vigane URL: { $error }

core-reaction-message-reached-reaction-limit = Sellele sõnumile ei mahu rohkem reaktsioone

core-reaction-used-all-new-reactions = Sa ei saa sellele sõnumile enam uusi reaktsioone lisada

core-call-calls-not-available = Kõned pole saadaval

core-call-voice-available-platform-yet = Häälkõned pole sellel platvormil veel saadaval

core-call-not-available-platform = Pole sellel platvormil saadaval

core-call-not-valid-npub = See pole kehtiv npub

core-call-leave-voice-channel-first = Lahku enne häälkanalist

core-call-already-call = Sa oled juba kõnes

core-call-no-incoming-call-accept = Vastu võtta pole ühtegi kõnet

core-call-no-call = Kõnet pole

core-call-they-cannot-receive-video = Teine osaline ei saa videot vastu võtta

core-call-their-vector-cannot-play = Teise osalise Vector ei suuda sinu videot näidata. Uuem versioon suudab.

core-call-screen-recording-off-vector = Süsteemi seadetes pole Vectoril lubatud ekraani salvestada

core-voice-not-call = Sa pole selles kõnes

core-voice-unavailable = Häälkõne pole saadaval: { $error }

core-voice-end-call-first = Lõpeta enne oma kõne

core-voice-channel = See pole häälkanal

core-voice-channel-key-hasn-arrived = Selle kanali võti pole veel kohale jõudnud

core-voice-connect-channel = Sa ei saa selle kanaliga ühendust luua

core-voice-share-video-channel = Sa ei saa selles kanalis videot jagada

core-voice-not-in-that-call = Sa pole selles kõnes

core-voice-moderator-muted-call = Moderaator vaigistas sinu mikrofoni selles kõnes

core-voice-moderator-deafened-call = Moderaator lülitas sinul selles kõnes heli välja

core-voice-video-ready-call-yet = Video pole selles kõnes veel valmis

core-voice-they-share-video-here = See liige ei saa siin videot jagada

core-voice-no-such-channel = Sellist kanalit pole

core-preset-one-message = { $count ->
    [one] { $count } tabamus ühes sõnumis
   *[other] { $count } tabamust ühes sõnumis
}

core-preset-window = { $count ->
    [one] { $count } tabamus ajavahemiku jooksul
   *[other] { $count } tabamust ajavahemiku jooksul
}

core-preset-trips = Rakendub: { $thresholds }.

core-preset-list-matched-whole-words = Loendis on { $count } sõna. Otsitakse ainult terviksõnu, kui sõna pole tärnide vahel (*).

core-preset-link-domains = Linkide domeenid

core-preset-blocked-subdomains-included = { $count ->
    [one] Blokeeritud on { $count } domeen koos alamdomeenidega.
   *[other] Blokeeritud on { $count } domeeni koos alamdomeenidega.
}

core-preset-same-message-repeated = Sama sõnum ikka ja jälle

core-preset-one-account-posting-same = Üks konto postitab { $minutes } minuti jooksul korduvalt üht ja sama. Suur- ja väiketähti, kirjavahemärke ega numbreid ei arvestata, nii et nende muutmisest pole kasu.

core-preset-one-account-posting-the-same-thing = Üks konto postitab korduvalt üht ja sama. Suur- ja väiketähti, kirjavahemärke ega numbreid ei arvestata, nii et nende muutmisest pole kasu.

core-preset-posting-too-fast = Liiga kiire postitamine

core-preset-one-account-messages-counted = Loeb kokku ühe konto sõnumid iga { $seconds } sekundi jooksul, olenemata nende sisust.

core-preset-mass-tagging = Massiline märkimine

core-preset-how-many-distinct-people = Mitut ERI inimest üks sõnum mainib. Sama inimese korduv märkimine läheb arvesse ühe korra.

core-preset-many-accounts-one-line = Palju kontosid, üks tekst

core-preset-more-separate-accounts-posting = { $count } või enam eri kontot postitab korraga sama teksti. Nii näeb välja reid.

core-preset-join-flood = Liitumiste laine

core-preset-more-joins-within-minutes = { $count } või enam liitumist { $minutes } minuti jooksul.

core-preset-new-account = Uus konto

core-preset-joined-less-than-hours = { $hours ->
    [one] Liitus vähem kui { $hours } tund tagasi.
   *[other] Liitus vähem kui { $hours } tundi tagasi.
}

core-preset-barely-posted = Peaaegu pole postitanud

core-preset-posted-most = { $count ->
    [one] On postitanud kõige rohkem { $count } sõnumi.
   *[other] On postitanud kõige rohkem { $count } sõnumit.
}

core-preset-someone-posts-word-from = Keegi postitab sõna, mis on sinu loendis.

core-preset-words-catch = Otsitavad sõnad

core-preset-one-per-line-use = Iga sõna eraldi reale. Kirjuta *sõna*, kui see tuleb leida ka pikemate sõnade seest.

core-preset-someone-posts-link-domain = Keegi postitab lingi domeenile, mis on sinu loendis.

core-preset-domains-block = Blokeeritavad domeenid

core-preset-one-per-line-matches = Iga domeen eraldi reale. Kehtib ka alamdomeenidele.

core-preset-one-account-posting-same-thing-over-over = Üks konto postitab poole tunni jooksul korduvalt üht ja sama. Suur- ja väiketähti, kirjavahemärke ega numbreid ei arvestata, nii et nende muutmisest pole kasu.

core-preset-one-message-naming-crowd = Üks sõnum mainib tervet hulka rahvast. Loeb eri inimesi: kui sama inimest märgitakse kakskümmend korda, on see ikka üks inimene. Tüütu küll, aga mitte reid.

core-preset-one-account-posting-faster = Üks konto postitab kiiremini, kui inimene tavaliselt trükkida jõuab, olenemata sisust. Tabab ka spämmija, kes muudab teksti iga kord natuke, et see uus paistaks.

core-preset-over-how-many-seconds = Mitme sekundi jooksul

core-preset-span-counts-within-10 = Ajavahemik, mille jooksul sõnumeid loetakse. 10 tabab lühikese sõnumirahe, 60 pikema üleujutuse.

core-preset-separate-accounts-posting-same = Eri kontod postitavad korraga sama teksti. Nii näeb välja reid.

core-preset-vector-defaults = Vectori vaikereeglid

core-preset-raid-detection-running-here = Siin juba töötav reidide tuvastus. Ava, et kõiki reegleid lugeda või oma versioon salvestada.

core-preset-swarm-fresh-accounts-posting = Parv värskeid kontosid postitab sama teksti

core-preset-built-anti-raid-policy = Sisseehitatud reidivastane reeglistik: avastab reidid varakult ja saadab sulle kahtlusaluste nimekirja, et saaksid kiiresti tegutseda.

core-preset-what-these-rules-do = Mida need reeglid teevad

core-preset-every-rule-runs-here = Kõik siin töötavad reeglid järjekorras.

core-preset-how-much-takes-trip = Mis reegli käivitab ja kui kindel tulemus on.

core-preset-scam-links = Petulingid

core-preset-blocks-link-shorteners-redirectors = Blokeerib lingilühendajad ja ümbersuunajad, mille taha petturid end peidavad.

core-preset-claim-airdrop-bit-ly = Võta oma airdrop vastu: bit.ly/…

core-preset-only-catches-shorteners-bundled = Tabab ainult kaasasolevas loendis olevaid lühendajaid ja sinu lisatud domeene.

core-preset-also-block-these-domains = Blokeeri ka need domeenid

core-preset-one-per-line-bundled = Iga domeen eraldi reale. Kaasasolev lühendajate loend kehtib alati.

core-preset-never-flag-these-domains = Ära märgi kunagi neid domeene

core-preset-own-links-docs-anything = Sinu enda lingid, dokumendid, kõik, mida usaldad.

core-preset-no-spam = Spämm välja

core-preset-same-message-over-over = Sama sõnum ikka ja jälle, ühelt kontolt või paljudelt.

core-preset-same-pitch-twelve-times = Sama reklaam, kaksteist korda

core-preset-counts-shapes-not-words = Vaatab sõnumi kuju, mitte sõnu: suur- ja väiketähtede, kirjavahemärkide või numbrite muutmisest pole spämmijal kasu.

core-preset-word-filter = Sõnafilter

core-preset-any-list-words-choose = Sinu valitud sõnade loend, vajadusel kanalipõhiste eranditega.

core-preset-spoilers-slurs-scam-phrase = Spoilerid, solvangud või petukirja fraas

core-preset-whole-words-default-filtering = Vaikimisi otsitakse terviksõnu, nii et sõna „arst“ filtreerimine jätab „arstiteaduse“ rahule.

core-preset-allowed-these-channels = Nendes kanalites lubatud

core-preset-filter-ignores-these-channels = Filter jätab need kanalid täielikult vahele.

core-preset-mass-tagging-name = Massiline märkimine

core-preset-one-message-names-crowd = Üks sõnum, mis mainib ühe inimese asemel tervet hulka.

core-preset-post-tagging-twelve-people = Postitus, mis märgib korraga kaksteist inimest

core-preset-counts-distinct-people-per = Loeb igas sõnumis eri inimesi: kui sama inimest märgitakse kakskümmend korda, on see üks inimene, sest nii see ongi.

core-preset-announcement-channels-where-tagging = Teadaannete kanalid, kus kõigi märkimine ongi eesmärk.

core-preset-rate-limit = Sõnumite sageduspiirang

core-preset-too-many-messages-too = Liiga palju sõnumeid liiga kiiresti ühelt kontolt, olenemata sisust.

core-preset-twelve-messages-ten-seconds = Kaksteist sõnumit kümne sekundiga

core-preset-counts-messages-not-content = Loeb sõnumeid, mitte nende sisu. Elavas kanalis võib ka kiire trükkija vahele jääda, seega vaata enne sisselülitamist eelvaadet.

core-preset-start-from-scratch = Alusta tühjalt lehelt

core-preset-empty-policy-name-add = Tühi reeglistik. Pane sellele nimi, lisa soovitud reeglid ja vaata eelvaadet, enne kui midagi tööle hakkab.

core-preset-whatever-community-actually-needs = Mida iganes see kogukond päriselt vajab

core-preset-policy-no-rules-catches = Reegliteta reeglistik ei taba midagi ja eelvaade ütleb sulle sama.

core-preset-policy-name = Reeglistiku nimi

core-preset-what-will-see-list = Seda nime näed loendis.

core-preset-add-many-like-any = Lisa nii palju, kui soovid. Piisab ühestainsast, et keegi vahele jääks.

core-preset-these-channels-ignored-entirely = Need kanalid jäetakse täielikult vahele.

core-preset-new-policy = Uus reeglistik

core-preset-words = Sõnad

core-preset-patterns = Mustrid

core-preset-rules = Reeglid

core-preset-expressions = { $count ->
    [one] Igat sõnumit võrreldakse { $count } avaldisega.
   *[other] Igat sõnumit võrreldakse { $count } avaldisega.
}

core-preset-hits = { $count ->
    [one] { $count } tabamus
   *[other] { $count } tabamust
}

core-preset-then = { $first }, siis { $next }

core-policy-posted-same-message-other = { $count ->
    [one] Postitas sama sõnumi mis { $count } teine liige – „{ $quoted }“
   *[other] Postitas sama sõnumi mis { $count } teist liiget – „{ $quoted }“
}

core-policy-joined-burst = Liitus koos suure hulgaga (kokku { $count })

core-policy-barely-posted = Peaaegu pole postitanud

core-policy-repeated-one-message-times = { $count ->
    [one] Kordas sama sõnumit ühe korra
   *[other] Kordas sama sõnumit { $count } korda
}

core-policy-posted-flagged-link = { $count ->
    [one] Postitas { $count } kahtlase lingi
   *[other] Postitas { $count } kahtlast linki
}

core-policy-posted-flagged-link-s = { $count ->
    [one] Postitas { $count } kahtlase lingi: { $domains }
   *[other] Postitas { $count } kahtlast linki: { $domains }
}

core-policy-used-time = { $count ->
    [one] Kasutas „{ $name }“ (ühe korra)
   *[other] Kasutas „{ $name }“ ({ $count } korda)
}

core-policy-matched-rule = Vastas reeglile { $rule }

core-policy-long-standing-member = Pikaaegne liige

core-policy-sent-messages = { $count ->
    [one] Saatis { $seconds } sekundi jooksul { $count } sõnumi
   *[other] Saatis { $seconds } sekundi jooksul { $count } sõnumit
}

core-raid-community-owner = Kogukonna omanik

core-raid-holds-role = On mõnes rollis

core-raid-posted-same-message-other = { $count ->
    [one] Postitas sama sõnumi mis { $count } teine liige
   *[other] Postitas sama sõnumi mis { $count } teist liiget
}

core-raid-joined-last-24h = Liitus viimase 24 tunni jooksul

core-raid-never-posted = Pole kunagi postitanud

core-raid-only-message = { $count ->
    [one] Ainult { $count } sõnum
   *[other] Ainult { $count } sõnumit
}

core-raid-repeats-one-message = Kordab üht ja sama sõnumit

core-raid-long-standing-active-member = Pikaaegne aktiivne liige

core-raid-varied-conversation-history = Varasemad vestlused on mitmekesised

core-community-svg-supported-community-icons = Kogukonna ikooni ega päisepildina ei saa SVG-faili kasutada

core-community-relay-stopped-answering = Relee ei vasta enam

core-community-still-connecting-wait-moment = { $network } alles ühendub. Oota hetk ja proovi uuesti.

core-community-none-community-relays-reachable = Ükski selle kogukonna relee pole võrgus { $network } kättesaadav.

core-community-no-relay-accepted-event = Ükski relee ei võtnud sündmust vastu

core-community-no-relay-accepted-the-event-within = Ükski relee ei võtnud sündmust { $seconds } sekundi jooksul vastu

core-community-only-community-staff-hold = Selle kogukonna kirjutusvõti on ainult meeskonnal. Palu administraatoril sulle roll uuesti anda

core-community-already-invite-link-labeled = Sul on juba kutselink sildiga „{ $label }“. Vali mõni teine silt.

core-community-needs-permission = { $action }: selleks on vaja õigust „{ $permission }“

core-community-category-needs-name = Kategoorial peab olema nimi

core-community-holds-most-categories = Kogukonnas saab olla kuni { $max } kategooriat

core-community-no-room-another-category = Rohkem kategooriaid ei mahu

core-community-no-room-between-those = Nende kategooriate vahele ei mahu

core-community-no-room-between-those-channels = Nende kanalite vahele ei mahu

core-community-category-sets-own-permissions = Sellel kategoorial on oma õigused, seega on kanali siia tõstmiseks vaja õigust „Halda rolle“

core-community-duplicate-private-channel-read = Sa ei saa teha koopiat privaatsest kanalist, mida sa ei näe

core-community-channel-permissions-set-above = Selle kanali õigused on määratud sinu rollidest kõrgemal, seega saab sellest koopia teha ainult keegi sinust kõrgemal

core-community-channel-made-but-not = Kanal loodi, kuid kõike ei õnnestunud sinna kopeerida: { $error }

core-community-no-room-order-these = Nende järjestamiseks pole ruumi

core-community-making-channel-private-needs = Kanali privaatseks muutmiseks peab kogukond kasutama uusi rolle

core-community-only-edit-private-channel = Muuta saad ainult privaatset kanalit, mida sa ise näed
core-community-turn-view-channel-back = Enne selle kanali avalikuks tegemist lülita „Vaata kanalit“ kõigile uuesti sisse

core-community-channel-public-every-member = Kanal on avalik: kõik liikmed näevad seda niigi

core-community-channel-is-public-every-member-already = Kanal on avalik – kõik liikmed näevad seda niigi

core-community-not-authorized-manage-channel = Sul pole õigust hallata, kes sellele kanalile ligi pääseb

core-community-channel-no-permission-less = Kanalil pole ilma õigusteta ligipääsurolli, mida anda

core-community-channel-public-there-no = Kanal on avalik – ligipääsu pole võimalik ära võtta

core-community-owner-supreme-cannot-removed = Omanik on kõigist kõrgemal ja teda ei saa eemaldada

core-community-channel-access-role-not = Selle kanali ligipääsuroll pole veel kohale jõudnud. Proovi uuesti, kui releed on kogukonna juhtandmed edastanud

core-community-we-hold-no-key = Selle kanali võtit siin seadmes pole, seega ei saa seda välja vahetada

core-community-roster-read-whole-no = Liikmete ja rollide nimekirja ei õnnestunud tervikuna lugeda, seega ei vahetatud veel ühegi kanali võtmeid

core-community-the-roster-couldn-t-be-read = Liikmete ja rollide nimekirja ei õnnestunud tervikuna lugeda, seega ei vahetatud veel ühegi kanali võtmeid. Järgmisel sünkroonimisel proovitakse uuesti

core-community-too-many-invite-links = Sünkroonimiseks on kutselinke liiga palju. Tühista enne mõned või oota, kuni need aeguvad

core-community-private-channel-key-not = Selle privaatse kanali võti pole veel kohale jõudnud

core-community-copy-invite-list-read = Üht sinu kutsete nimekirja koopiat ei õnnestunud lugeda, seega ei kirjutata seda üle: { $error }

core-community-channel-pins-sealed-under = Selle kanali kinnitatud sõnumid on krüptitud võtmega, mida sul pole. Uue kinnitamine kustutaks need

core-community-channel-already-holds-pins = Selles kanalis on juba { $max } kinnitatud sõnumit. Vabasta enne mõni neist
core-dm-already-holds-pins = Selles vestluses on juba { $max } kinnitatud sõnumit. Vabasta enne mõni neist.

core-community-message-not-found-device = Selle seadme ajaloost sõnumit ei leitud

core-community-message-wrap-no-longer = Selle kogukonna releedel pole seda sõnumit enam

core-community-message-from-key-epoch = See sõnum on krüptitud vanema võtmega, mida selles seadmes enam pole

core-community-message-seal-form-cannot = Seda tüüpi sõnumit ei saa kinnitada

core-community-message-proof-did-not = Selle sõnumi ehtsust ei õnnestunud kontrollida

core-community-message-from-root-epoch = See sõnum on krüptitud kogukonna vanema võtmega, mida selles seadmes enam pole

core-community-no-invite-list-found = Kutsete nimekirja, kust kutse tühistada, ei leitud

core-community-control-plane-read-whole = Kogukonna juhtandmeid ei õnnestunud tervikuna lugeda

core-community-invite-expired = See kutse on aegunud

core-community-invite-link-been-revoked = See kutselink on tühistatud

core-community-invite-bundle-not-found = Kutse andmeid ei leitud releedelt

core-community-timed-out-here-until = Sa oled siin ajutiselt vaigistatud kuni { $time }

core-community-not-authorized-kick-member = Sul pole õigust seda liiget välja visata

core-community-only-time-out-members = Ajutiselt vaigistada saad ainult endast madalamal olevaid liikmeid ja selleks on vaja õigust „Vaigista liikmeid ajutiselt“

core-community-nickname-hold-line-breaks = Hüüdnimes ei tohi olla reavahetusi ega juhtmärke

core-community-nickname-most-characters = Hüüdnimi võib olla kuni { $max } märki pikk

core-community-change-nickname-here = Sa ei saa siin oma hüüdnime muuta

core-community-only-change-nicknames-members = Muuta saad ainult endast madalamal olevate liikmete hüüdnimesid ja selleks on vaja õigust „Halda hüüdnimesid“

core-community-do-not-outrank-member = Sa pole sellest liikmest kõrgemal

core-community-rescuing-stranded-members-requires = Maha jäänud liikmeid saab tagasi tuua ainult omanik või see, kellel on liikmete bännimise õigus

core-community-rescue-requires-split-community = Liikmeid saab tagasi tuua ainult siis, kui kogukond on lõhenenud (juhtvõtit pole)

core-community-dissolved-accepts-no-new = See kogukond on laiali saadetud – siin ei saa enam modereerida

core-community-hide-message-channel = Sa ei saa selles kanalis seda sõnumit peita

core-community-hide-system-channel = Sa ei saa selles kanalis süsteemisõnumeid peita

core-community-only-owner-dissolve-community = Kogukonna saab laiali saata ainult omanik

core-community-been-dissolved-cannot-founded = See kogukond on laiali saadetud ja seda ei saa uuesti luua

core-community-founding-requires-ban-permission = Kogukonna uuesti loomiseks on vaja liikmete bännimise õigust ja sa pead olema igast eemaldatavast liikmest kõrgemal

core-community-control-plane-too-deep = Kogukonna juhtandmeid on praegu liiga palju, et neid tervikuna lugeda. Uuesti loomine peatati, et ükski liige maha ei jääks.

core-community-do-member = Selle liikmega ei saa sa seda teha

core-community-move-them-voice-channel = Vali häälkanal, kuhu ta viia

core-community-banned-from-community = Sul on selles kogukonnas bänn

core-community-fragment-would-not-open = Üht andmeosa ei õnnestunud avada ja see võib olla kõige uuem, seega ei kirjutata midagi üle

core-community-no-relay-we-write = Ükski relee, kuhu me kirjutame, ei vastanud lugemispäringule

core-community-hold-fragments-refusing-rewrite = Olemas on { $count } osa { $total }-st – kogumit, mida pole lõpuni loetud, üle ei kirjutata

core-community-tombstone-published-but-relays = Teade laialisaatmise kohta avaldati, kuid releedel seda pole

core-community-admin-rights-synced-device = Sinu administraatoriõigused pole selles seadmes veel sünkroonitud. Ava kogukond uuesti ja proovi siis

core-community-founded-mid-action-epoch = Kogukond loodi samal ajal uuesti (võtmed { $old } -> { $new }). Proovi uuesti

core-community-hold-community-staff-write = Sul pole selle kogukonna meeskonna kirjutusvõtit, seega ei saa sa veel kedagi meeskonda lisada

core-community-held-staff-write-key = Selle kogukonna meeskonna kirjutusvõti on rikutud. Sünkrooni uuesti, enne kui kellegi meeskonda lisad

core-community-only-community-owner-grant = Rolli @admin saab anda ainult kogukonna omanik

core-community-only-community-owner-revoke = Rolli @admin saab ära võtta ainult kogukonna omanik

core-community-managing-roles-needs-manage = Rollide haldamiseks on vaja õigust „Halda rolle“

core-community-role-current-state-could = Selle rolli hetkeseisu ei õnnestunud laadida. Proovi uuesti, kui releed kogukonna juhtandmeid jälle edastavad

core-community-holds-most-roles = Kogukonnas saab olla kuni { $max } rolli

core-community-there-no-room-beneath = Sinu rolli alla uus roll ei mahu. Muuda enne rollide järjekorda

core-community-give-role-permissions-hold = Sa ei saa rollile anda õigusi, mida sul endal pole

core-community-only-edit-roles-beneath = Muuta saad ainult enda omast madalamaid rolle

core-community-role-channel-changed-once = Rolli kanalit ei saa pärast loomist muuta

core-community-move-permissions-hold = Rolli „{ $role }“ ei saa sa liigutada: sellel on õigusi, mida sul pole

core-community-still-uses-legacy-roster = See kogukond kasutab veel vanu rolle

core-community-roles-read-try-again = Kogukonna rolle ei õnnestunud lugeda. Proovi uuesti

core-community-no-room-left-bottom = Allpool pole enam ruumi. Muuda enne rollide järjekorda

core-community-only-move-roles-beneath = Liigutada saad ainult enda omast madalamaid rolle ja ainult enda omast allapoole

core-community-no-room-between-those-roles-move = Nende rollide vahele ei mahu. Liiguta enne mõnd naaberrolli

core-community-moving-there-would-take = Kui roll „{ $role }“ sinna viia, kaotaksid selle liikmed, kellele sa ei saa seda tagasi anda

core-community-only-delete-roles-beneath = Kustutada saad ainult enda omast madalamaid rolle

core-community-give-everyone-permissions-hold = Sa ei saa kõigile anda õigusi, mida sul endal pole

core-community-only-channel-permissions-set = Kanalipõhiselt saab määrata ainult kanaliõigusi

core-community-no-such-channel-category = Sellist kanalit ega kategooriat pole

core-community-owner-holds-every-permission = Omanikul on kõikjal kõik õigused

core-community-only-set-permissions-hold = Määrata saad ainult õigusi, mis sul endal on, ning ainult endast madalamal olevatele rollidele ja liikmetele

core-community-syncing-swaps-permissions-set = Sünkroonimine muudaks õigusi, mida sina määrata ei saa. Palu abi kelleltki, kes saab

core-community-change-who-see-private = Sa ei saa muuta, kes seda privaatset kanalit näevad, sest sul endal pole sellele ligipääsu.

core-community-device-hold-channel-key = Selles seadmes pole selle kanali võtit

core-community-active-signer-account = Aktiivne allkirjastaja ei kuulu sellele kontole

core-community-roster-read-whole-no-key-delivered = Liikmete ja rollide nimekirja ei õnnestunud tervikuna lugeda, ühtegi võtit ei saadetud

core-community-only-owner-moves-community = Uutele rollidele saab kogukonna üle viia ainult omanik

core-community-already-uses-new-roles = See kogukond juba kasutab uusi rolle

core-community-moves-new-roles-most = Uutele rollidele saab üle viia kogukonna, kus on kuni { $max } kanalit

core-community-too-many-roles-carry = Ületoomiseks on rolle liiga palju

core-community-the-control-plane-couldn-t-be = Kogukonna juhtandmeid ei õnnestunud tervikuna lugeda, midagi ei muudetud

core-community-member-holds-permissions-their = Sellel liikmel on õigusi, mida sinul pole, seega ei saa tema otsuseid alles jätta. Palu abi kelleltki, kellel need õigused on

core-community-member-decided-more-than = See liige on teinud rohkem otsuseid, kui ühte kirjesse mahub. Midagi ei muudetud

core-community-member-earlier-record-being = Releed ei edasta praegu selle liikme varasemat kirjet. Midagi ei muudetud, proovi varsti uuesti

core-community-only-owner-sets-owner = Omaniku rolle saab määrata ainult omanik ise

core-community-owner-holds-roles-only = Omanikul saab rolle olla ainult uute rollide puhul

core-community-only-change-roles-members = Muuta saad ainult endast madalamal olevate liikmete rolle

core-community-grant-beneath-own-role = Sa ei saa anda rolli „{ $role }“: see pole sinu omast madalamal

core-community-remove-beneath-own-role = Sa ei saa eemaldada rolli „{ $role }“: see pole sinu omast madalamal

core-community-member-holds-most-roles = Liikmel saab olla kuni { $max } rolli

core-community-give-opens-access-someone = Sa ei saa seda anda ({ $what }): see avab kanaleid, millele sul ligipääsu pole ({ $channels }). Seda peab tegema keegi, kellel on ligipääs, või hangi see enne endale.

core-community-member-current-grant-could = Selle liikme praegusi rolle ei õnnestunud laadida. Proovi uuesti, kui releed kogukonna juhtandmeid jälle edastavad

core-community-editing-banlist-needs-ban = Bännide nimekirja muutmiseks on vaja liikmete bännimise õigust

core-community-you-do-not-outrank-a-member = Sa pole kõrgemal liikmest, keda soovid bännida

core-community-private-channel-details-sealed = Selle privaatse kanali andmed on krüptitud võtmega, mida selles seadmes pole

core-community-history-read-full-try = Selle kogukonna ajalugu ei õnnestunud tervikuna lugeda. Proovi hetke pärast uuesti

core-move-relay-address = { $address } pole relee aadress

core-move-community-needs-least-one = Kogukonnal peab olema vähemalt üks relee

core-move-community-lists-most-relays = Kogukonnal saab olla kuni { $max } releed

core-move-answer = { $relay } ei vastanud

core-move-account-changed-during-move = Konto vahetus kolimise ajal

core-move-accept-which-concord-community = { $relay } ei võta vastu kõike, mida Concordi kogukond vajab ({ $what }), seega ei muudetud midagi. Relee vastus: { $error }

core-move-rate-limiting-check-relay = Relee piiras kontrolli ajal päringuid. Kui relee koormuse all vastu võetud sõnumeid kaotab, läheksid kiirel ajal selle kogukonna postitused kaduma.

core-move-said-saved-test-but = { $relay } teatas, et salvestas proovisündmuse ({ $what }), kuid ei anna seda tagasi, seega ei muudetud midagi.{ $load }

core-move-only-reached-over-device = { $relay } on kättesaadav ainult võrgu { $kind } kaudu, aga see seade praegu seda võrku ei kasuta. Releed ei saanud kontrollida ja midagi ei muudetud.

core-move-checking = Relee { $relay } kontrollimine

core-move-checking-relays = { $count ->
    [one] { $count } relee kontrollimine
   *[other] { $count } relee kontrollimine
}

core-move-copying-message-history-far = Sõnumiajaloo kopeerimine (seni { $count })

core-move-refused-some-message-history = { $relay } keeldus osast sõnumiajaloost ({ $error })

core-move-catching-up-anything-posted = Vahepeal lisandunud postituste toomine

core-move-channel-histories-read-whole = { $count ->
    [one] { $count } kanali ajalugu ei õnnestunud vanadelt releedelt tervikuna lugeda, seega võivad mõned vanad postitused uutelt puududa
   *[other] { $count } kanali ajalugu ei õnnestunud vanadelt releedelt tervikuna lugeda, seega võivad mõned vanad postitused uutelt puududa
}

core-move-reading-community-from-relays = Kogukonna lugemine releedelt

core-move-none-relays-could-read = Ühtegi selle releed ei õnnestunud lugeda

core-move-read-end = Releed { $relay } ei õnnestunud lõpuni lugeda

core-move-read-whole = Seda ei õnnestunud tervikuna lugeda

core-move-community-rules-read-full = Selle kogukonna reegleid ei õnnestunud tervikuna lugeda ({ $error }), seega ei muudetud midagi.

core-move-parts-community-history-read = { $count ->
    [one] { $count } osa kogukonna ajaloost ei õnnestunud vanadelt releedelt tervikuna lugeda
   *[other] { $count } osa kogukonna ajaloost ei õnnestunud vanadelt releedelt tervikuna lugeda
}

core-move-copying-community-structure = Kogukonna ülesehituse kopeerimine

core-move-accept-all-community-events = { $relay } ei võtnud kõiki kogukonna sündmusi vastu, seega ei muudetud midagi. Relee vastus: { $error }

core-move-confirming-holds = Kontrollimine, kas kõik on releel { $relay } olemas

core-move-accepted-community-events-but = { $relay } võttis kogukonna sündmused vastu, kuid ei anna neid kõiki tagasi, seega ei muudetud midagi.

core-move-announcing-move = Kolimisest teatamine

core-move-community-no-longer-held = Seda kogukonda pole siin seadmes enam

core-move-community-relays-changed-while = Kogukonna releed muutusid kolimise ajal, seega ei teatatud midagi. Proovi uuesti

core-move-none-current-relays-took = Ükski praegune relee ei võtnud teadet vastu. Liikmed poleks kolimisest teada saanud, seega ei muudetud midagi ({ $error })

core-move-take-announcement = { $relay } ei võtnud teadet vastu ({ $error })

core-move-updating-community-list = Sinu kogukondade loendi uuendamine

core-channel-join-calls-channel = Sa ei saa selles kanalis kõnedega liituda

core-channel-only-channel-writers-post = Siia saavad postitada ainult need, kellel on selles kanalis kirjutamisõigus

core-crypto-account-changed-before-write = Konto vahetus enne salvestamist ja selle võti on nüüd lukus

core-crypto-decryption-failed-wrong-key = Dekrüptimine ebaõnnestus (vale võti või rikutud andmed)

core-crypto-account-key-derivation-from = Selle konto võti on loodud Vectori uuema versiooniga. Avamiseks uuenda Vectorit

core-crypto-account-key-derivation-record = Selle konto võtme loomise andmed on kahjustatud

core-crypto-account-encryption-changed-while = Selle konto krüptimine muutus avamise ajal. Sisesta PIN-kood uuesti

core-crypto-incorrect-password = Vale parool

core-crypto-encryption-failed = Krüptimine ebaõnnestus: { $error }

core-crypto-file-too-large-encrypt = Fail on ühe manusena krüptimiseks liiga suur (üle 64 GiB)

core-crypto-refusing-download-name-outside = Allalaaditava faili nimi viitab allalaadimiskaustast väljapoole, seega seda ei salvestata

core-crypto-file-changed-while-being = Fail muutus saatmise ajal. Saatmiseks lisa see uuesti.

core-delete-account-changed-before-deletion = Konto vahetus enne, kui kustutamine jõuti allkirjastada

core-emoji-pack-not-found-any = Pakki ei leitud ühestki releest

core-emoji-equip-most-packs-remove = Sul saab korraga kasutusel olla kuni { $max } pakki. Uue lisamiseks eemalda mõni.

core-emoji-pack-hold-most-emojis = Pakis saab olla kuni { $max } emojit.

core-emoji-cannot-delete-pack-own = Sa ei saa kustutada pakki, mis pole sinu oma

core-emoji-account-swapped-during-reorder = Konto vahetus järjestamise ajal – toiming katkestati

core-send-too-large-send-once = Saatmiseks liiga suur: krüptituna { $size }, kuid releed võtavad vastu kuni 64 KB

core-send-read-file = Faili ei õnnestunud lugeda: { $error }

core-send-upload-failed = Üleslaadimine ebaõnnestus:

core-send-upload-failed-error = Üleslaadimine ebaõnnestus: { $error }

core-send-no-relay-accepted-message = Ükski relee ei võtnud sõnumit vastu.

core-send-failed-send-dm-after = Privaatsõnumit ei õnnestunud saata ka { $max } katsega (ükski relee ei võtnud seda vastu)

core-send-invalid-npub = Vigane npub: { $error }

core-i2p-service-port-i2p-sam = Pordil { $port } olev teenus pole I2P SAM-sild.

core-i2p-sam-port = SAM { $version } pordil { $port }

core-i2p-not-answering = Ei vasta

core-i2p-building = Loomine… { $seconds } s

core-i2p-off-i2p-only = Väljas („Ainult I2P“)

core-i2p-no-outproxy-answering = Ükski väljundproksi ei vasta

core-i2p-through = Väljundproksi { $name } kaudu

core-i2p-not-used-yet = Pole veel kasutatud

core-i2p-reach-i2p-router-127 = Sinu I2P-ruuteriga aadressil 127.0.0.1:{ $port } ei saa ühendust.

core-i2p-router-open-session = Sinu ruuter ei saanud seanssi avada: { $error }

core-i2p-lost-i2p-session-reconnecting = I2P seanss katkes. Ühendamine uuesti.

core-i2p-refused-port = Keeldus pordist { $port } ({ $code })

core-i2p-busy = Hõivatud ({ $code })

core-i2p-router-closed-session = Ruuter sulges seansi

core-i2p-router-closed-connection = Ruuter sulges ühenduse

core-i2p-no-router-answered-port = Pordil { $port } ei vastanud ükski ruuter

core-i2p-found-router-sam = Ruuter leitud. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Sellel pordil ei vastanud ükski ruuter.

core-i2p-port-sam-bridge = Sellel pordil pole SAM-silda.

core-i2p-router-asks-sam-username = Sinu ruuter küsib SAM-i kasutajanime ja parooli.

core-i2p-router-turned-down-sam = Sinu ruuter ei aktsepteerinud SAM-i kasutajanime või parooli.

core-i2p-router-sam-too-old = Sinu ruuteri SAM on liiga vana. Vector vajab versiooni 3.2 või uuemat.

core-i2p-router-speaks-sam-vector = Sinu ruuteris on SAM { $version }. Vector vajab versiooni 3.2 või uuemat.

core-i2p-looking = Otsimine…

core-i2p-tunnels = Tunnelid

core-i2p-ready = Valmis

core-i2p-waiting = Ootamine…

core-image-svg-images-supported-use = SVG-pilte ei saa kasutada, vali PNG, JPEG, GIF või WebP

core-image-not-image-vector-read = Vector ei saa seda pilti avada (sobivad PNG, JPEG, GIF ja WebP)

core-image-read-strip-metadata = Seda pilti ({ $format }) ei õnnestunud lugeda, et metaandmed eemaldada

core-image-x-too-many-pixels = Selle pildi mõõdud on { $width }x{ $height }: ümberkodeerimiseks on piksleid liiga palju

core-image-brought-under-kb = Seda pilti ei õnnestu alla { $size } KB vähendada

core-image-gif-declares-x-canvas = Selle GIF-i mõõdud on { $width }x{ $height }, lubatud on kuni 4096x4096

core-inbox-i2p-only-their-inbox = „Ainult I2P“ on sees, seega on saaja postkastireleed välja lülitatud.

core-inbox-their-inbox-relays-only = Saaja postkastireleed on kättesaadavad ainult võrgu { $network } kaudu.

core-inbox-none-their-inbox-relays = Ükski saaja postkastirelee pole selles võrgus kättesaadav.

core-inbox-i2p-only-vector-find = „Ainult I2P“ on sees, seega ei leia Vector saaja postkastireleesid.

core-inbox-vector-find-their-inbox = Vector ei leia selles võrgus saaja postkastireleesid.

core-app-dms-no-per-message = Privaatsõnumitele ei saa kadumisaega ükshaaval määrata

core-app-only-own-author-withdraw = Reaktsiooni saab tagasi võtta ainult see, kes selle lisas

core-app-empty-image-file = Pildifail on tühi

core-app-no-blossom-servers-configured = Ühtegi Blossomi serverit pole lisatud

core-app-not-vector-invite-link = See pole Vectori kutselink

core-app-community-been-dissolved-invite = See kogukond on laiali saadetud – kutse eemaldati

core-app-npub-hex-pubkey = { $bot } pole npub ega hex-kujul avalik võti

core-app-empty-file = Fail on tühi

core-app-community-been-dissolved = See kogukond on laiali saadetud

core-app-reacted-message-not-found = Sõnumit, millele reageeriti, ei leitud

core-app-message-not-found-already = Sõnumit ei leitud (võib-olla juba kustutatud?)

core-app-no-such-channel-community = Selles kogukonnas pole sellist kanalit

core-app-private-channel-no-key = Sellel privaatsel kanalil pole veel võtit (uue võtme ootel)

core-app-moderation-tools-require-concord = Modereerimistööriistad töötavad ainult Concord v2 kogukonnas

core-app-policies-require-concord-v2 = Reeglistikud töötavad ainult Concord v2 kogukonnas

core-app-policy-exceeds-maximum-document = Reeglistik on liiga mahukas

core-app-none-relays-answered = Ükski sinu relee ei vastanud

core-app-founding-requires-concord-v2 = Uuesti luua saab ainult Concord v2 kogukonda

core-app-kicking-requires-concord-v2 = Välja visata saab ainult Concord v2 kogukonnast

core-app-pins-only-available-concord = Sõnumeid saab kinnitada ainult Concord v2 kogukondades

core-app-message-not-pinned = See sõnum pole kinnitatud

core-app-pin-carries-no-attachment = Sellel kinnitatud sõnumil pole manust

core-app-roles-need-concord-v2 = Rollid töötavad ainult Concord v2 kogukonnas

core-app-new-roles-channel-access = Uute rollide puhul määratakse kanali ligipääs kanali enda juures

core-app-needs-concord-v2-community = See töötab ainult Concord v2 kogukonnas

core-app-rescuing-requires-concord-v2 = Liikmeid saab tagasi tuua ainult Concord v2 kogukonnas

core-app-community-image-url-refused = Kogukonna pildi URL ei sobi: { $error }

core-app-community-image-too-large = Kogukonna pilt on liiga suur

core-app-community-image-failed-integrity = Kogukonna pilt on rikutud või seda on muudetud

core-app-relay-address = { $relay } pole relee aadress

core-app-voice-relay-https-address = { $relay }: häälrelee aadress algab https://

core-app-most-voice-relays = Kuni { $max } häälreleed

core-app-join-leave-messages-go = Liitumis- ja lahkumisteated saab suunata ainult vestluskanalisse

core-app-new-members-start-public = Uued liikmed alustavad avalikus teksti- või foorumikanalis

core-app-send-uncompressed-share = { $error }. Muutmata kujul jagamiseks saada tihendamata

core-app-invalid-nsec = Vigane nsec: { $error }

core-media-file-changed-while-being = Fail muutus teisaldamise ajal

core-media-keep-file = Faili ei õnnestunud alles hoida: { $error }

core-net-only-http-urls-allowed = Lubatud on ainult HTTP(S)-aadressid

core-net-private-internal-ip-addresses = Privaatsed ja sisevõrgu IP-aadressid pole lubatud

core-net-local-hostnames-not-allowed = Kohalikud hostinimed pole lubatud

core-net-vector-open-local-proxy = Vectoril ei õnnestunud oma kohalikku proksit avada.

core-net-network-changed = Võrk muutus.

core-embed-not-post-article-video = See ei viita postitusele, artiklile ega videole

core-embed-not-found-any-relay = Ei leitud ühestki releest

core-embed-repost-say-what-reposted = Jagatud postitusest ei selgu, mida täpselt jagati

core-embed-reposted-post-wasn-found = Jagatud postitust ei leitud

core-embed-unsupported-nostr-event-kind = Tundmatut tüüpi Nostri sündmus (tüüp { $kind })

core-notify-sent-message = Saatis sõnumi

core-notify-sent-you-a-message = Saatis sulle sõnumi

core-notify-new-message = Uus sõnum

core-notify-received-message = Sulle saabus sõnum

core-pins-pin-up-chats-unpin = Kinnitada saab kuni { $max } vestlust – vabasta enne mõni

core-pins-chat-not-pinned = See vestlus pole kinnitatud

core-profile-relays-one-vector-read = Vector ei suuda releedes olevat sinu profiili lugeda, seega jäeti see muutmata

core-profile-find-profile-relays = Sinu releedest ei leitud sinu profiili

core-profile-read-profile-from-relays = Sinu profiili ei õnnestunud releedest lugeda

core-rail-arranged-newer-version-vector = Selle riba järjestas Vectori uuem versioon

core-rail-holds-most-folders = Ribal saab olla kuni { $max } kausta

core-rail-no-such-folder = Sellist kausta pole

core-rail-no-such-row = Sellist rida pole

core-rail-no-such-community = Sellist kogukonda pole

core-download-file-exceeds-maximum-download = Fail on allalaadimiseks liiga suur

core-download-cancelled = Allalaadimine tühistatud

core-download-failed-prepare-download = Allalaadimist ei õnnestunud ette valmistada

core-download-failed-save-download = Allalaaditud faili ei õnnestunud salvestada

core-expiry-message-already-expired = See sõnum on juba kadunud

core-signer-network-changed-try-again = Võrk muutus. Proovi uuesti.

core-signer-connected-yet = Sinu allkirjastaja pole veel ühendatud.

core-signer-invalid-bunker-url = Vigane bunkeri URL: { $error }

core-start-pinned = Seda ei saa kinnitada

core-start-pins-were-arranged-newer = Sinu kinnitatud üksused järjestas Vectori uuem versioon. Nende muutmiseks uuenda Vectorit

core-start-holds-up-pins = Peamenüüsse saab kinnitada kuni { $max } üksust

core-sync-archive-full-chats = Arhiiv on täis ({ $max } vestlust)

core-sync-still-syncing-settings-try = Sinu seadeid alles sünkroonitakse, proovi hetke pärast uuesti

core-sync-list-full-would-no = See loend on täis: rohkem ühte sündmusse ei mahu

core-tor-exit-timed-out-reaching = Tori väljundsõlm ei saanud selle serveriga õigel ajal ühendust.

core-tor-timed-out-building-path = Toril ei õnnestunud õigel ajal ahelat luua. Proovi uuesti.

core-tor-server-refused-connection-from = See server keeldus Tori kaudu tulnud ühendusest.

core-tor-no-tor-exit-allows = Ükski Tori väljundsõlm ei luba seda porti.

core-tor-exit-find-server = Tori väljundsõlm ei leidnud seda serverit.

core-tor-exit-reach-server = Tori väljundsõlm ei saanud selle serveriga ühendust.

core-tor-server-closed-connection = See server sulges ühenduse.

core-tor-relays-busy-try-again = Tori releed on ülekoormatud. Proovi uuesti.

core-tor-onion-service-found = Seda onion-teenust ei leitud.

core-tor-onion-service-online-right = See onion-teenus pole praegu võrgus.

core-tor-reach-onion-service = Selle onion-teenusega ei õnnestunud ühendust saada.

core-tor-onion-service-answered-incorrectly = See onion-teenus vastas valesti.

core-tor-onion-service-needs-key = See onion-teenus nõuab võtit, mida Vectoril pole.

core-tor-onion-address-valid = See onion-aadress ei kehti.

core-tor-reach-server = Tor ei saanud selle serveriga ühendust.

core-tor-needs-data-directories = Tor vajab oma andmekaustu.

core-tor-timed-out-after = Tor ei vastanud { $seconds } sekundi jooksul.

core-tor-closed-connection = Tor sulges ühenduse.

core-tor-program-port-tor = Sellel pordil töötav programm pole Tor.

core-tor-refused-vector-connection = Tor keeldus Vectori ühendusest.

core-tor-answered-incorrectly = Tor vastas valesti.

core-tor-exit-policy-refused-connection = Tori väljundsõlme reeglid ei luba seda ühendust.

core-tor-exit-reach-server-network = Tori väljundsõlm ei saanud selle serveri võrguga ühendust.

core-tor-onion-service-descriptor-invalid = Selle onion-teenuse kirjeldus on vigane.

core-tor-waiting-tor-port-open = Tori ootamine pordil { $port }. Ava Tor Browser või käivita tor.

core-tor-waiting-tor-open-tor = Tori ootamine. Ava Tor Browser või käivita tor.

core-tor-vector-built-without-tor = See Vectori versioon on tehtud ilma `tor`-i toeta.

core-tor-install-via-brew-install = Paigalda käsuga `brew install obfs4proxy`.

core-tor-install-via-apt-install = Paigalda käsuga `apt install obfs4proxy` (või oma distributsiooni paketihalduriga).

core-tor-download-obfs4proxy-exe-from = Laadi `obfs4proxy.exe` alla lehelt torproject.org ja lisa see PATH-i.

core-tor-obfs4-supported-android-yet = Obfs4 ei tööta Androidis veel.

core-tor-install-obfs4proxy-platform-add = Paigalda oma platvormi `obfs4proxy` ja lisa see PATH-i.

core-tor-obfs4-bridges-configured-but = Obfs4 sillad on seadistatud, kuid programmi `obfs4proxy` (või `lyrebird`) ei leitud. { $hint }

core-tor-not-running = Tor ei tööta

core-transfer-code-look-right-number = See kood ei tundu õige. Kood koosneb numbrist ja kolmest sõnast, näiteks 7-orbit-lemon-stage.

core-transfer-one-code-words-check = „{ $word }“ pole koodisõnade seas. Kontrolli õigekirja.

core-transfer-account-no-key-device = Selle konto võtit pole siin seadmes, seega pole midagi üle kanda

core-transfer-newer-transfer-replaced-one = Uuem ülekanne asendas selle

core-transfer-no-transfer-running = Ühtegi ülekannet pole käimas

core-transfer-codes-match-check-code = Koodid ei klapi. Kontrolli koodi ja proovi uuesti.

core-transfer-another-device-tried-use = Mõni muu seade üritas seda koodi kasutada, seega ülekanne peatati. Alusta uuesti uue koodiga.

core-transfer-both-devices-signed-new = Mõlemad seadmed on juba sisse logitud. Vali uue seadme sisselogimiskuval „Logi sisse teise seadme abil“.

core-transfer-neither-device-signed-signed = Kumbki seade pole sisse logitud. Ava seadmes, kuhu oled sisse logitud, Seaded ja vali „Logi sisse teises seadmes“.

core-transfer-other-device-running-different = Teises seadmes on Vectori teine versioon. Uuenda mõlemat ja proovi uuesti.

core-transfer-declined-other-device = Teises seadmes keelduti ülekandest.

core-transfer-account-arrive-intact-nothing = Konto ei jõudnud tervena kohale, seega ei salvestatud midagi. Proovi uuesti.

core-transfer-number-entered-wrong-too = Number sisestati liiga palju kordi valesti. Alusta uuesti.

core-transfer-something-went-wrong-between = Seadmete vahel läks midagi valesti. Proovi uuesti.

core-transfer-both-devices-same-side = Mõlemad seadmed on ülekande samal poolel. Üks peab olema sisse logitud ja teine uus.

core-transfer-the-number-was-entered-wrong-too = Teises seadmes sisestati number liiga palju kordi valesti. Alusta uuesti.

core-transfer-other-device-stopped-waiting = Teine seade ei oodanud enam. Alusta uuesti.

core-transfer-cancelled-other-device = Ülekanne tühistati teises seadmes.

core-transfer-lost-connection-relays-check = Ühendus releedega katkes. Kontrolli internetiühendust ja seda, kas seadme kell on õige.

core-transfer-nothing-happened-while-transfer = Mõnda aega ei toimunud midagi, seega ülekanne peatati. Alusta uuesti, kui oled valmis.

core-transfer-code-expired-start-again = Kood aegus. Uue koodi saamiseks alusta uuesti.

core-transfer-reach-relays-check-connection = Releedega ei õnnestunud ühendust saada. Kontrolli internetiühendust ja proovi uuesti.

core-network-valid-server-address = See pole kehtiv serveriaadress.

core-network-enter-b32-i2p-address = Sisesta .b32.i2p aadress.

core-network-enter-onion-address = Sisesta .onion-aadress.

core-network-addresses-supported-yet = Seda tüüpi aadresse veel ei toetata: { $kind }.

core-network-already-running = Üks võrk juba töötab.

core-network-add-up-8-outproxies = Lisada saab kuni 8 väljundproksit.

core-network-enter-name-up-32 = Sisesta kuni 32 märgi pikkune nimi.

core-network-enter-b32-i2p-i2p = Sisesta .b32.i2p või .i2p aadress.

core-network-outproxy-already-list = See väljundproksi on juba loendis.

core-network-keep-one-outproxy-turn = Jäta vähemalt üks väljundproksi sisse või lülita sisse „Ainult I2P“.

core-network-save-applies-until-vector = Seda ei õnnestunud salvestada. See kehtib, kuni Vector taaskäivitub.


core-network-vector-still-connecting = Vector alles ühendub.

core-network-still-connecting = { $network } alles ühendub.

core-network-cant-reach-tor = Tor ei vasta aadressil 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Seda I2P nime pole sinu ruuteri aadressiraamatus. Kasuta selle .b32.i2p aadressi.

core-network-i2p-address-online-right = See I2P-aadress pole praegu võrgus.

core-network-outproxy-reach-server = Väljundproksi { $name } ei saanud selle serveriga ühendust.

core-network-no-outproxy-here-allows = Ükski siinne väljundproksi ei luba porti { $port }.

core-network-timed-out = Aeg sai otsa.

core-network-use-wss-ws-i2p = Aadress peab algama wss://; .i2p ja .onion-aadressi puhul sobib ka ws://.

core-network-relay-url-must-include = Relee URL-is peab olema serveri aadress

core-network-server-only-reachable-over = See server on kättesaadav ainult võrgu { $network } kaudu.

core-network-vector-reach-addresses-yet = Vector ei pääse veel võrgu { $network } aadressidele ligi.

core-network-i2p-only-server-off = „Ainult I2P“ on sees, seega on see server välja lülitatud.

core-network-i2p-reach-bare-ip = I2P ei saa ühendust pelga IP-aadressiga.

core-network-local-addresses-reachable-over = Kohalikud aadressid pole I2P kaudu kättesaadavad.

core-network-blocked = Blokeeritud: { $detail }

core-network-inside = Võrgu { $network } sees

core-network-through-onion-address = Selle onion-aadressi kaudu
core-network-through-i2p-address = Selle I2P-aadressi kaudu

core-network-through-tor = Tori kaudu

core-network-through-outproxy = Väljundproksi { $name } kaudu

core-network-through-an-outproxy = Väljundproksi kaudu

core-network-build-include = Selles versioonis pole võrgu { $network } tuge.

core-network-look-up-i2p-only = Režiimis „Ainult I2P“ ei saa seda otsida.

core-network-relay-no-onion-address = Relee andmetes pole onion-aadressi.
core-network-relay-no-i2p-address = Relee andmetes pole I2P-aadressi.

core-network-relay-onion-address = Relee andmetes on onion-aadress.
core-network-relay-i2p-address = Relee andmetes on I2P-aadress.

core-network-checked-serves = Kontrollitud. Sellel aadressil töötab { $host }.

core-network-address-serve-vector-use = Sellel aadressil ei tööta { $host }. Vector seda ei kasuta.

core-network-connect-check-address = Aadressi kontrollimiseks ühendu võrguga { $network }.

core-network-server-no-onion-address = Sellel serveril pole veel onion-aadressi.
core-network-server-no-i2p-address = Sellel serveril pole veel I2P-aadressi.

core-network-cancelled = Tühistatud.

core-wallpaper-image-too-large-mb = Pilt on liiga suur ({ $size } MB). Taustapilt võib olla kuni { $max } MB.

core-wallpaper-wallpapers-must-image-files = Taustapilt peab olema pildifail.

core-wallpaper-svg-too-complex-use = See SVG on taustapildiks liiga keeruline.

core-wallpaper-no-wallpaper-preview-publish = Pole taustapilti, mida avaldada. Vali enne pilt.

core-wallpaper-upload-failed = Taustapildi üleslaadimine ebaõnnestus: { $error }

core-wallpaper-send-wallpaper-check-relays = Taustapilti ei õnnestunud saata. Kontrolli, kas sinu ja su vestluskaaslase ühised releed on kättesaadavad, ja proovi uuesti. ({ $error })

core-wallpaper-download-failed = Taustapildi allalaadimine ebaõnnestus: { $error }

core-wallpaper-remove-wallpaper-check-relays = Taustapilti ei õnnestunud eemaldada. Kontrolli, kas sinu ja su vestluskaaslase ühised releed on kättesaadavad, ja proovi uuesti. ({ $error })

core-permission-read-clipboard = Lõikelaua lugemine

core-permission-write-clipboard = Lõikelauale kopeerimine

core-permission-autoplay-media = Meedia automaatesitus

core-permission-screen-capture = Ekraani salvestamine

core-permission-midi-devices = MIDI-seadmed

core-permission-keep-screen = Ekraani sees hoidmine

core-permission-speaker-selection = Kõlari valimine

core-permission-light-sensor = Valgusandur

core-permission-access-microphone-voice-chat = Kasutab mikrofoni häälvestluseks või salvestamiseks

core-permission-access-camera-video-calls = Kasutab kaamerat videokõnedeks või pildistamiseks

core-permission-access-device-location = Näeb sinu seadme asukohta

core-permission-read-text-from-clipboard = Loeb lõikelaual olevat teksti

core-permission-copy-text-clipboard = Kopeerib teksti lõikelauale

core-permission-enter-fullscreen-mode = Avab end täisekraanil

core-permission-automatically-play-audio-video = Esitab heli ja videot automaatselt

core-permission-capture-screen-window = Salvestab sinu ekraani või akna pilti

core-permission-connect-midi-instruments-controllers = Ühendub MIDI-pillide ja -kontrolleritega

core-permission-play-video-floating-window = Näitab videot ujuvas aknas

core-permission-prevent-screen-from-sleeping = Ei lase ekraanil kustuda

core-permission-choose-which-speaker-use = Valib, millisest kõlarist heli kostab

core-permission-detect-device-acceleration-movement = Tuvastab seadme kiirenduse ja liikumise

core-permission-detect-device-rotation-orientation = Tuvastab seadme pöörlemise ja asendi

core-permission-access-compass-magnetic-field = Loeb kompassi ja magnetvälja andmeid

core-permission-detect-ambient-light-levels = Tuvastab ümbritseva valguse heleduse

core-permission-connect-bluetooth-devices = Ühendub Bluetoothi seadmetega

core-permission-camera = Kaamera

core-permission-location = Asukoht

core-permission-fullscreen = Täisekraan

core-permission-accelerometer = Kiirendusandur

core-permission-gyroscope = Güroskoop

core-permission-magnetometer = Magnetomeeter

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Avaldatud rakenduse ID-d ei saa muuta

core-miniapp-only-publisher-edit-listing = Rakenduse lehte saab muuta ainult selle avaldaja

core-miniapp-realtime-unavailable = Reaalajas ühendus pole saadaval: { $error }

core-miniapp-not-community-channel = See pole kogukonna kanal

core-miniapp-invalid-mini-app = Vigane minirakendus: { $error }

core-miniapp-invalid-manifest-too-large = Vigane manifest: liiga suur

core-miniapp-invalid-manifest = Vigane manifest: { $error }

core-search-prepare-failed = Otsingut ei õnnestunud ette valmistada: { $error }

core-search-query-failed = Otsing ebaõnnestus: { $error }
core-signer-not-answering = Sinu allkirjastaja ei vasta. Kontrolli, kas see on avatud ja võrgus.
core-signer-undecided = Sinu allkirjastaja ei saanud õigel ajal vastust. Kinnita taotlus seal ja proovi uuesti.
core-signer-relays-unreachable = Ühtki allkirjastaja releed ei õnnestunud kätte saada. Kontrolli ühendust.
core-signer-declined = Sinu allkirjastaja keeldus.
core-signer-dismissed = Sinu allkirjastaja suleti enne, kui see vastas.
core-signer-needs-foreground = Sinu allkirjastaja vajab sinu kinnitust. Ava Vector ja proovi uuesti.
core-signer-missing = Sinu allkirjastamisrakendus pole enam paigaldatud. Paigalda see uuesti ja proovi veel kord.
