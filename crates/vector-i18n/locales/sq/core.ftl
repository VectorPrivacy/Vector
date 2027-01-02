### sq: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Ngarkimi ngeci: { $server } nuk pranoi asgjë për { $seconds } s (u dërguan { $sent } nga { $total } bajt)

core-upload-stalled-received-all-bytes = Ngarkimi ngeci: { $server } i mori të gjithë { $total } bajtët, por nuk u përgjigj për { $seconds } s

core-upload-request-failed = Kërkesa për ngarkim dështoi: { $error }

core-upload-no-upload-attempts-were = Nuk u bë asnjë përpjekje për ngarkim

core-upload-accepted-upload-but-blob = { $server } e pranoi ngarkimin, por skedari nuk merret dot prej andej

core-upload-no-media-server-configured = Nuk ke vendosur asnjë server media.

core-upload-accept-files = { $host } nuk pranon skedarë { $kind }.

core-upload-refused-files-before = { $host } ka refuzuar edhe më parë skedarë me madhësi { $size }.

core-upload-today-upload-allowance-used = E ke arritur kufirin e sotëm prej { $limit } për ngarkime në { $host } (deri tani ke ngarkuar { $used }). Kufiri rifillon në mesnatë sipas UTC.

core-upload-today-s-upload-allowance-on-is = E ke arritur kufirin e sotëm të ngarkimeve në { $host }. Kufiri rifillon në mesnatë sipas UTC.

core-upload-storage-full-delete-some = Hapësira jote në { $host } është plot ({ $used } nga { $limit }). Fshi disa skedarë atje ose përdor një server tjetër.

core-upload-storage-full = Hapësira jote në { $host } është plot.

core-upload-allows-files-up-account = { $host } lejon skedarë deri në { $limit } për llogarinë tënde.

core-upload-accept-file-large = { $host } nuk pranon skedarë kaq të mëdhenj.

core-upload-accept-kind-file = { $host } nuk e pranon këtë lloj skedari.

core-upload-only-takes-uploads-from = { $host } pranon ngarkime vetëm nga llogaritë Vector që njeh. { $detail }

core-upload-rate-limiting-try-again = { $host } po të kufizon përkohësisht; provo përsëri pas { $seconds } s.

core-upload-is-rate-limiting-you-try-again = { $host } po të kufizon përkohësisht; provo përsëri pas pak.

core-upload-out-space = { $host } nuk ka më hapësirë.

core-upload-blocked-file = { $host } e ka bllokuar këtë skedar.

core-upload-vector-checking-time-relays = Vector po e kontrollon orën me reletë e tua; provo përsëri pas pak.

core-upload-turn-decentralised-clock-settings = Aktivizo “Ora e decentralizuar” te Cilësimet ose lejo që ora e pajisjes të përditësohet automatikisht.

core-upload-rejected-upload-signature-timestamp = { $host } nuk e pranoi kohën në nënshkrimin e ngarkimit: ora e kësaj pajisjeje mund të jetë gabim.

core-upload-rejected-upload-authorization = { $host } nuk e pranoi autorizimin e ngarkimit ({ $detail }).

core-upload-hit-internal-error = { $host } pati një gabim të brendshëm.

core-upload-refused-vector-upload-signature = { $host } nuk e pranoi nënshkrimin e Vector për ngarkimin ({ $detail }).

core-upload-having-trouble-http = { $host } ka probleme (HTTP { $status }).

core-upload-request-failed-short = Kërkesa për ngarkim dështoi

core-upload-cancelled = Ngarkimi u anulua

core-upload-stalled = Ngarkimi ngeci

core-upload-stopped-accepting-file-mid = { $host } e ndërpreu marrjen e skedarit në mes.

core-upload-could-not-reached = Lidhja me { $host } nuk u arrit.

core-upload-altered-file-instead-storing = { $host } e ndryshoi skedarin në vend që ta ruante siç ishte.

core-upload-no-media-server-is-configured-add = Nuk ke vendosur asnjë server media. Shto një te Cilësimet → Rrjeti.

core-upload-no-media-server-accepted = Asnjë server media nuk e pranoi skedarin:

core-upload-i2p-only-media-servers = “Vetëm I2P” është aktiv, ndaj serverët e tu të medias janë çaktivizuar.

core-upload-take-uploads-from-account = { $host } nuk pranon ngarkime nga kjo llogari.

core-upload-allows-files-up = { $host } lejon skedarë deri në { $bytes }.

core-upload-invalid-server-url = URL e pavlefshme e serverit: { $error }

core-upload-clock-slow = Sipas { $host }, ora e kësaj pajisjeje është rreth { $span } mbrapa. { $hint }

core-upload-clock-fast = Sipas { $host }, ora e kësaj pajisjeje është rreth { $span } përpara. { $hint }

core-span-seconds = { $count ->
    [one] { $count } sekondë
   *[other] { $count } sekonda
}

core-span-minutes = { $count ->
    [one] { $count } minutë
   *[other] { $count } minuta
}

core-span-hours = { $count ->
    [one] { $count } orë
   *[other] { $count } orë
}

core-span-days = { $count ->
    [one] { $count } ditë
   *[other] { $count } ditë
}

core-media-server-url-cannot-empty = URL-ja nuk mund të jetë bosh

core-media-server-url-must-use-https = URL-ja duhet të fillojë me https:// ose http://

core-media-server-url-must-include-host = URL-ja duhet të përmbajë emrin e serverit

core-media-server-invalid-url = URL e pavlefshme: { $error }

core-reaction-message-reached-reaction-limit = Ky mesazh e ka arritur kufirin e reagimeve

core-reaction-used-all-new-reactions = I ke përdorur të gjitha reagimet e reja që mund të shtosh në këtë mesazh

core-call-calls-not-available = Telefonatat nuk janë të disponueshme

core-call-voice-available-platform-yet = Zëri nuk është ende i disponueshëm në këtë platformë

core-call-not-available-platform = Nuk është e disponueshme në këtë platformë

core-call-not-valid-npub = Ky npub nuk është i vlefshëm

core-call-leave-voice-channel-first = Dil së pari nga kanali zanor

core-call-already-call = Je tashmë në një telefonatë

core-call-no-incoming-call-accept = Nuk ka asnjë telefonatë hyrëse për t’iu përgjigjur

core-call-no-call = Nuk ka telefonatë

core-call-they-cannot-receive-video = Personi tjetër nuk mund të marrë video

core-call-their-vector-cannot-play = Versioni i Vector që ka personi tjetër nuk e luan dot videon tënde. Një version më i ri mundet.

core-call-screen-recording-off-vector = Regjistrimi i ekranit për Vector është çaktivizuar te System Settings

core-voice-not-call = Nuk je në këtë telefonatë

core-voice-unavailable = Zëri nuk është i disponueshëm: { $error }

core-voice-end-call-first = Mbylle së pari telefonatën

core-voice-channel = Ky nuk është kanal zanor

core-voice-channel-key-hasn-arrived = Çelësi i këtij kanali nuk ka mbërritur ende

core-voice-connect-channel = Nuk mund të lidhesh me këtë kanal

core-voice-share-video-channel = Nuk mund të ndash video në këtë kanal

core-voice-not-in-that-call = Nuk je në atë telefonatë

core-voice-moderator-muted-call = Një moderator ta çaktivizoi mikrofonin në këtë telefonatë

core-voice-moderator-deafened-call = Një moderator ta çaktivizoi zërin në këtë telefonatë

core-voice-video-ready-call-yet = Videoja nuk është ende gati në këtë telefonatë

core-voice-they-share-video-here = Ky person nuk mund të ndajë video këtu

core-voice-no-such-channel = Ky kanal nuk ekziston

core-preset-one-message = { $count ->
    [one] { $count } përputhje në një mesazh
   *[other] { $count } përputhje në një mesazh
}

core-preset-window = { $count ->
    [one] { $count } përputhje brenda intervalit
   *[other] { $count } përputhje brenda intervalit
}

core-preset-trips = Aktivizohet me { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] { $count } fjalë në listë; kërkohet si fjalë e plotë, përveç kur e vendos mes *.
   *[other] { $count } fjalë në listë; kërkohen si fjalë të plota, përveç kur i vendos mes *.
}

core-preset-link-domains = Domenet e lidhjeve

core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } domen i bllokuar, bashkë me nëndomenet.
   *[other] { $count } domene të bllokuara, bashkë me nëndomenet.
}

core-preset-same-message-repeated = I njëjti mesazh i përsëritur

core-preset-one-account-posting-same = { $minutes ->
    [one] Një llogari që poston vazhdimisht të njëjtën gjë brenda { $minutes } minute. Shkronjat e mëdha, pikësimi dhe shifrat nuk merren parasysh, ndaj ndryshimi i tyre nuk ndihmon.
   *[other] Një llogari që poston vazhdimisht të njëjtën gjë brenda { $minutes } minutash. Shkronjat e mëdha, pikësimi dhe shifrat nuk merren parasysh, ndaj ndryshimi i tyre nuk ndihmon.
}

core-preset-one-account-posting-the-same-thing = Një llogari që poston vazhdimisht të njëjtën gjë. Shkronjat e mëdha, pikësimi dhe shifrat nuk merren parasysh, ndaj ndryshimi i tyre nuk ndihmon.

core-preset-posting-too-fast = Postim tepër i shpejtë

core-preset-one-account-messages-counted = { $seconds ->
    [one] Mesazhet e një llogarie të numëruara brenda çdo { $seconds } sekonde, pavarësisht çfarë thonë.
   *[other] Mesazhet e një llogarie të numëruara brenda çdo { $seconds } sekondash, pavarësisht çfarë thonë.
}

core-preset-mass-tagging = Përmendje në masë

core-preset-how-many-distinct-people = Sa persona TË NDRYSHËM përmend një mesazh. I njëjti person, sado herë të përmendet, numërohet një herë.

core-preset-many-accounts-one-line = Shumë llogari, një tekst

core-preset-more-separate-accounts-posting = { $count } ose më shumë llogari të ndryshme që postojnë të njëjtin tekst në të njëjtën kohë. Kështu duket një sulm masiv.

core-preset-join-flood = Valë hyrjesh

core-preset-more-joins-within-minutes = { $minutes ->
    [one] { $count } ose më shumë hyrje brenda { $minutes } minute.
   *[other] { $count } ose më shumë hyrje brenda { $minutes } minutash.
}

core-preset-new-account = Llogari e re

core-preset-joined-less-than-hours = { $hours ->
    [one] Hyri në komunitet më pak se { $hours } orë më parë.
   *[other] Hyri në komunitet më pak se { $hours } orë më parë.
}

core-preset-barely-posted = Mezi ka postuar

core-preset-posted-most = { $count ->
    [one] Ka postuar jo më shumë se { $count } mesazh.
   *[other] Ka postuar jo më shumë se { $count } mesazhe.
}

core-preset-someone-posts-word-from = Dikush poston një fjalë nga lista jote.

core-preset-words-catch = Fjalët që duhen kapur

core-preset-one-per-line-use = Një për rresht. Përdor *fjala* për ta gjetur edhe brenda fjalëve më të gjata.

core-preset-someone-posts-link-domain = Dikush poston një lidhje drejt një domeni nga lista jote.

core-preset-domains-block = Domenet që duhen bllokuar

core-preset-one-per-line-matches = Një për rresht. Përfshin domenin dhe nëndomenet e tij.

core-preset-one-account-posting-same-thing-over-over = Një llogari që poston vazhdimisht të njëjtën gjë brenda gjysmë ore. Shkronjat e mëdha, pikësimi dhe shifrat nuk merren parasysh, ndaj ndryshimi i tyre nuk ndihmon.

core-preset-one-message-naming-crowd = Një mesazh që përmend një turmë. Numërohen personat e ndryshëm, ndaj njëzet përmendje të të njëjtit person janë një person: bezdisëse, por jo sulm masiv.

core-preset-one-account-posting-faster = Një llogari që poston më shpejt nga sa shkruan zakonisht një njeri, pavarësisht çfarë thotë. Kap edhe ata që e ndryshojnë pak tekstin çdo herë për t’u dukur ndryshe.

core-preset-over-how-many-seconds = Në sa sekonda

core-preset-span-counts-within-10 = Intervali brenda të cilit numërohet. Me 10 kap një shpërthim të shkurtër; me 60 kap një valë që zgjat.

core-preset-separate-accounts-posting-same = Llogari të ndryshme që postojnë të njëjtin tekst në të njëjtën kohë. Kështu duket një sulm masiv.

core-preset-vector-defaults = Të parazgjedhurat e Vector

core-preset-raid-detection-running-here = Zbulimi i sulmeve masive, tashmë aktiv këtu. Hape për të lexuar çdo kusht ose ruaj versionin tënd.

core-preset-swarm-fresh-accounts-posting = Një mori llogarish të reja që postojnë të njëjtin tekst

core-preset-built-anti-raid-policy = Rregull i integruar kundër sulmeve masive: i zbulon ato që në fillim dhe të njofton me listën e të dyshuarve, që të veprosh shpejt.

core-preset-what-these-rules-do = Çfarë bëjnë këto kushte

core-preset-every-rule-runs-here = Të gjitha kushtet që zbatohen këtu, me radhë.

core-preset-how-much-takes-trip = Sa duhet që një kusht të aktivizohet dhe sa i sigurt është rezultati.

core-preset-scam-links = Lidhje mashtruese

core-preset-blocks-link-shorteners-redirectors = Bllokon shkurtuesit e lidhjeve dhe ridrejtimet pas të cilave fshihen mashtrimet.

core-preset-claim-airdrop-bit-ly = Merr airdrop-in tënd te bit.ly/…

core-preset-only-catches-shorteners-bundled = Kap vetëm shkurtuesit në listën e gatshme, plus çdo domen që shton ti.

core-preset-also-block-these-domains = Blloko edhe këto domene

core-preset-one-per-line-bundled = Një për rresht. Lista e gatshme e shkurtuesve përfshihet gjithmonë.

core-preset-never-flag-these-domains = Mos i sinjalizo kurrë këto domene

core-preset-own-links-docs-anything = Lidhjet e tua, dokumentet, gjithçka që i beson.

core-preset-no-spam = Pa spam

core-preset-same-message-over-over = I njëjti mesazh pa pushim, nga një llogari ose nga shumë.

core-preset-same-pitch-twelve-times = E njëjta reklamë, dymbëdhjetë herë

core-preset-counts-shapes-not-words = Shikon formën, jo fjalët: ndryshimi i shkronjave të mëdha, i pikësimit ose i shifrave nuk i ndihmon atij që bën spam.

core-preset-word-filter = Filtër fjalësh

core-preset-any-list-words-choose = Çdo listë fjalësh që zgjedh ti, me përjashtime sipas kanalit.

core-preset-spoilers-slurs-scam-phrase = Spoilera, fyerje ose një frazë mashtruese

core-preset-whole-words-default-filtering = Si parazgjedhje kërkon fjalë të plota, ndaj filtrimi i “art” nuk e prek “start”.

core-preset-allowed-these-channels = Lejohet në këto kanale

core-preset-filter-ignores-these-channels = Filtri i shpërfill plotësisht këto kanale.

core-preset-mass-tagging-name = Përmendje në masë

core-preset-one-message-names-crowd = Një mesazh që përmend një turmë, jo një person.

core-preset-post-tagging-twelve-people = Një postim që përmend dymbëdhjetë veta njëherësh

core-preset-counts-distinct-people-per = Numëron personat e ndryshëm për mesazh: kush përmend të njëjtin person njëzet herë, ka përmendur vetëm një.

core-preset-announcement-channels-where-tagging = Kanalet e njoftimeve, ku përmendja e të gjithëve është pikërisht qëllimi.

core-preset-rate-limit = Kufi shpejtësie

core-preset-too-many-messages-too = Tepër mesazhe tepër shpejt nga një llogari, pavarësisht çfarë thonë.

core-preset-twelve-messages-ten-seconds = Dymbëdhjetë mesazhe në dhjetë sekonda

core-preset-counts-messages-not-content = Numëron mesazhet, jo përmbajtjen: mund ta aktivizojë edhe dikush që shkruan shpejt në një kanal të gjallë, ndaj shihe paraprakisht para se ta aktivizosh.

core-preset-start-from-scratch = Fillo nga zeroja

core-preset-empty-policy-name-add = Një rregull bosh. Vëri emër, shto kushtet që do dhe shihe paraprakisht para se të hyjë në punë.

core-preset-whatever-community-actually-needs = Çfarëdo që i duhet vërtet këtij komuniteti

core-preset-policy-no-rules-catches = Një rregull pa kushte nuk kap asgjë, dhe pamja paraprake do të ta thotë këtë.

core-preset-policy-name = Emri i rregullit

core-preset-what-will-see-list = Ajo që do të shohësh në listë.

core-preset-add-many-like-any = Shto sa të duash. Mjafton vetëm njëri prej tyre për të sinjalizuar dikë.

core-preset-these-channels-ignored-entirely = Këto kanale shpërfillen plotësisht.

core-preset-new-policy = Rregull i ri

core-preset-words = Fjalë

core-preset-patterns = Modele

core-preset-rules = Kushte

core-preset-expressions = { $count ->
    [one] { $count } shprehje e krahasuar me çdo mesazh.
   *[other] { $count } shprehje të krahasuara me çdo mesazh.
}

core-preset-hits = { $count ->
    [one] { $count } përputhje
   *[other] { $count } përputhje
}

core-preset-then = { $first }, pastaj { $next }

core-policy-posted-same-message-other = { $count ->
    [one] Postoi të njëjtin mesazh si { $count } anëtar tjetër: “{ $quoted }”
   *[other] Postoi të njëjtin mesazh si { $count } anëtarë të tjerë: “{ $quoted }”
}

core-policy-joined-burst = Hyri në një valë prej { $count }

core-policy-barely-posted = Mezi ka postuar

core-policy-repeated-one-message-times = { $count ->
    [one] E përsëriti një mesazh një herë
   *[other] E përsëriti një mesazh { $count } herë
}

core-policy-posted-flagged-link = { $count ->
    [one] Postoi { $count } lidhje të sinjalizuar
   *[other] Postoi { $count } lidhje të sinjalizuara
}

core-policy-posted-flagged-link-s = { $count ->
    [one] Postoi { $count } lidhje të sinjalizuar: { $domains }
   *[other] Postoi { $count } lidhje të sinjalizuara: { $domains }
}

core-policy-used-time = { $count ->
    [one] Përdori { $name } (një herë)
   *[other] Përdori { $name } ({ $count } herë)
}

core-policy-matched-rule = U aktivizua kushti { $rule }

core-policy-long-standing-member = Prej kohësh në komunitet

core-policy-sent-messages = { $count ->
    [one] Dërgoi { $count } mesazh në { $seconds } s
   *[other] Dërgoi { $count } mesazhe në { $seconds } s
}

core-raid-community-owner = Pronari i komunitetit

core-raid-holds-role = Ka një rol

core-raid-posted-same-message-other = { $count ->
    [one] Postoi të njëjtin mesazh si { $count } anëtar tjetër
   *[other] Postoi të njëjtin mesazh si { $count } anëtarë të tjerë
}

core-raid-joined-last-24h = Hyri në 24 orët e fundit

core-raid-never-posted = Nuk ka postuar kurrë

core-raid-only-message = { $count ->
    [one] Vetëm { $count } mesazh
   *[other] Vetëm { $count } mesazhe
}

core-raid-repeats-one-message = Përsërit një mesazh

core-raid-long-standing-active-member = Prej kohësh në komunitet dhe merr pjesë rregullisht

core-raid-varied-conversation-history = Ka biseduar për gjëra të ndryshme

core-community-svg-supported-community-icons = SVG nuk mbështetet për ikonat dhe banderolat e komuniteteve

core-community-relay-stopped-answering = Releja nuk po përgjigjet më

core-community-still-connecting-wait-moment = { $network } po lidhet ende. Prit pak dhe provo përsëri.

core-community-none-community-relays-reachable = Asnjë nga reletë e këtij komuniteti nuk arrihet përmes { $network }.

core-community-no-relay-accepted-event = Asnjë rele nuk e pranoi veprimin

core-community-no-relay-accepted-the-event-within = Asnjë rele nuk e pranoi veprimin brenda { $seconds } s

core-community-only-community-staff-hold = Çelësin e shkrimit të këtij komuniteti e ka vetëm stafi; kërkoji një administratori ta ridërgojë ngritjen tënde në detyrë

core-community-already-invite-link-labeled = E ke tashmë një lidhje ftese me etiketën “{ $label }”. Zgjidh një etiketë tjetër.

core-community-needs-permission = { $action }: duhet leja “{ $permission }”

core-community-category-needs-name = Kategoria duhet të ketë një emër

core-community-holds-most-categories = Një komunitet mban deri në { $max } kategori

core-community-no-room-another-category = Nuk ka vend për një kategori tjetër

core-community-no-room-between-those = Nuk ka vend mes këtyre kategorive

core-community-no-room-between-those-channels = Nuk ka vend mes këtyre kanaleve

core-community-category-sets-own-permissions = Kjo kategori ka lejet e veta, ndaj për një kanal brenda saj duhet leja “Menaxho rolet”

core-community-duplicate-private-channel-read = Nuk mund të dyfishosh një kanal privat që nuk e lexon dot

core-community-channel-permissions-set-above = Ky kanal ka leje të vendosura mbi rolet e tua, ndaj mund ta dyfishojë vetëm dikush me rol më të lartë se ti

core-community-channel-made-but-not = Kanali u krijua, por nuk u kopjua gjithçka në të: { $error }

core-community-no-room-order-these = Nuk ka vend për t’i renditur këto

core-community-making-channel-private-needs = Që një kanal të bëhet privat, komuniteti duhet të përdorë rolet e reja

core-community-only-edit-private-channel = Mund të ndryshosh vetëm kanale private që mund t’i lexosh
core-community-turn-view-channel-back = Aktivizo sërish “Shiko kanalin” për të gjithë para se ta bësh publik këtë kanal

core-community-channel-public-every-member = Kanali është publik: e lexojnë tashmë të gjithë anëtarët

core-community-channel-is-public-every-member-already = Kanali është publik: e lexojnë tashmë të gjithë anëtarët

core-community-not-authorized-manage-channel = Nuk ke të drejtë ta menaxhosh qasjen në këtë kanal

core-community-channel-no-permission-less = Kanali nuk ka asnjë rol që jep vetëm qasje, pa leje të tjera

core-community-channel-public-there-no = Kanali është publik: nuk ka qasje për të hequr

core-community-owner-supreme-cannot-removed = Pronari është mbi të gjithë dhe nuk mund të hiqet

core-community-channel-access-role-not = Roli i qasjes në këtë kanal nuk ka mbërritur ende; provo përsëri sapo reletë ta sjellin

core-community-we-hold-no-key = Nuk e kemi çelësin e këtij kanali, ndaj nuk mund ta rinovojmë

core-community-roster-read-whole-no = Lista e roleve nuk u lexua dot e plotë, ndaj nuk u rinovua ende çelësi i asnjë kanali

core-community-the-roster-couldn-t-be-read = Lista e roleve nuk u lexua dot e plotë, ndaj nuk u rinovua ende çelësi i asnjë kanali; do të provohet sërish në sinkronizimin tjetër

core-community-too-many-invite-links = Ka tepër lidhje ftesash për t’u sinkronizuar: anulo së pari disa ose prit t’u kalojë afati

core-community-private-channel-key-not = Çelësi i këtij kanali privat nuk ka mbërritur ende

core-community-copy-invite-list-read = Një kopje e listës sate të ftesave nuk u lexua dot, ndaj nuk do të mbishkruhet: { $error }

core-community-channel-pins-sealed-under = Mesazhet e fiksuara të këtij kanali janë mbyllur me një çelës që ti nuk e ke; po të fiksosh diçka, ato do të fshiheshin

core-community-channel-already-holds-pins = Ky kanal ka tashmë { $max } mesazhe të fiksuara; hiqi fiksimin njërit së pari
core-dm-already-holds-pins = Kjo bisedë ka tashmë { $max } mesazhe të fiksuara. Hiqi fiksimin njërit së pari.

core-community-message-not-found-device = Mesazhi nuk u gjet në historikun e kësaj pajisjeje

core-community-message-wrap-no-longer = Reletë e këtij komuniteti nuk e kanë më origjinalin e mesazhit

core-community-message-from-key-epoch = Ai mesazh përdor një çelës të vjetër që kjo pajisje nuk e ka më

core-community-message-seal-form-cannot = Ky mesazh ka një format që nuk mund të fiksohet

core-community-message-proof-did-not = Vërtetësia e këtij mesazhi nuk u konfirmua dot

core-community-message-from-root-epoch = Ai mesazh përdor një çelës të vjetër të komunitetit që kjo pajisje nuk e ka më

core-community-no-invite-list-found = Nuk u gjet asnjë listë ftesash nga e cila të anulohet

core-community-control-plane-read-whole = Të dhënat e administrimit të komunitetit nuk u lexuan dot të plota

core-community-invite-expired = Kësaj ftese i ka kaluar afati

core-community-invite-link-been-revoked = Kjo lidhje ftese është anuluar

core-community-invite-bundle-not-found = Ftesa nuk u gjet në rele

core-community-timed-out-here-until = Je në pezullim këtu deri më { $time }

core-community-not-authorized-kick-member = Nuk ke të drejtë ta nxjerrësh këtë anëtar

core-community-only-time-out-members = Mund të pezullosh vetëm anëtarë me rol më të ulët se ti dhe vetëm me lejen “Pezullo anëtarë”

core-community-nickname-hold-line-breaks = Nofka nuk mund të ketë rreshta të rinj ose karaktere kontrolli

core-community-nickname-most-characters = Nofka mund të ketë deri në { $max } karaktere

core-community-change-nickname-here = Këtu nuk mund ta ndryshosh nofkën tënde

core-community-only-change-nicknames-members = Mund t’u ndryshosh nofkën vetëm anëtarëve me rol më të ulët se ti dhe vetëm me lejen “Menaxho nofkat”

core-community-do-not-outrank-member = Roli yt nuk është më i lartë se i këtij anëtari

core-community-rescuing-stranded-members-requires = Për të rikthyer anëtarët e mbetur jashtë duhet e drejta për të rinovuar çelësat (pronari ose leja “Përjashto anëtarë”)

core-community-rescue-requires-split-community = Rikthimi bëhet vetëm kur komuniteti është ndarë dysh (mungon çelësi i administrimit)

core-community-dissolved-accepts-no-new = Ky komunitet është shpërbërë dhe nuk pranon më veprime moderimi

core-community-hide-message-channel = Nuk mund ta fshehësh atë mesazh në këtë kanal

core-community-hide-system-channel = Nuk mund t’i fshehësh mesazhet e sistemit në këtë kanal

core-community-only-owner-dissolve-community = Vetëm pronari mund ta shpërbëjë komunitetin

core-community-been-dissolved-cannot-founded = Ky komunitet është shpërbërë dhe nuk mund të rithemelohet

core-community-founding-requires-ban-permission = Për rithemelimin duhet leja “Përjashto anëtarë” dhe një rol më i lartë se i çdo anëtari që hiqet

core-community-control-plane-too-deep = Të dhënat e administrimit të komunitetit janë tepër të gjata për t’u lexuar të plota tani; rithemelimi u ndal që të mos mbetet askush jashtë.

core-community-do-member = Nuk mund t’ia bësh këtë këtij anëtari

core-community-move-them-voice-channel = Zhvendose në një kanal zanor

core-community-banned-from-community = Je përjashtuar nga ky komunitet

core-community-fragment-would-not-open = Një pjesë nuk u hap dot dhe mund të jetë kopja më e re, ndaj nuk do të shkruhet asgjë mbi të

core-community-no-relay-we-write = Asnjë nga reletë ku shkruajmë nuk iu përgjigj leximit

core-community-hold-fragments-refusing-rewrite = Kemi { $count } nga { $total } pjesë; nuk do të rishkruhet diçka që nuk është lexuar e plotë

core-community-tombstone-published-but-relays = Njoftimi i shpërbërjes u publikua, por nuk gjendet në rele

core-community-admin-rights-synced-device = Të drejtat e tua si administrator nuk janë sinkronizuar ende në këtë pajisje; hape sërish komunitetin dhe provo përsëri

core-community-founded-mid-action-epoch = Komuniteti u rithemelua gjatë veprimit (epoka { $old } → { $new }); provo përsëri

core-community-hold-community-staff-write = Nuk e ke çelësin e shkrimit të stafit të këtij komuniteti, ndaj nuk mund të caktosh ende staf

core-community-held-staff-write-key = Çelësi i shkrimit të stafit të këtij komuniteti është i dëmtuar; sinkronizoje sërish para se të caktosh staf

core-community-only-community-owner-grant = Vetëm pronari i komunitetit mund ta japë @admin

core-community-only-community-owner-revoke = Vetëm pronari i komunitetit mund ta heqë @admin

core-community-managing-roles-needs-manage = Për të menaxhuar rolet duhet leja “Menaxho rolet”

core-community-role-current-state-could = Gjendja aktuale e këtij roli nuk u mor dot; provo përsëri kur reletë t’i kenë të dhënat e komunitetit

core-community-holds-most-roles = Një komunitet mban deri në { $max } role

core-community-there-no-room-beneath = Nuk ka vend nën rolin tënd për një rol të ri; ndryshoje së pari renditjen e roleve

core-community-give-role-permissions-hold = Nuk mund t’i japësh një roli leje që nuk i ke vetë

core-community-only-edit-roles-beneath = Mund të ndryshosh vetëm role më të ulëta se yti

core-community-role-channel-changed-once = Kanali i një roli nuk mund të ndryshohet pasi roli është krijuar

core-community-move-permissions-hold = Nuk mund ta zhvendosësh rolin “{ $role }”: ka leje që ti nuk i ke

core-community-still-uses-legacy-roster = Ky komunitet përdor ende sistemin e vjetër të roleve

core-community-roles-read-try-again = Rolet e komunitetit nuk u lexuan dot; provo përsëri

core-community-no-room-left-bottom = Nuk ka më vend në fund; ndryshoje së pari renditjen e roleve

core-community-only-move-roles-beneath = Mund të zhvendosësh vetëm role më të ulëta se yti, dhe vetëm nën rolin tënd

core-community-no-room-between-those-roles-move = Nuk ka vend mes këtyre roleve; zhvendos së pari një rol pranë tyre

core-community-moving-there-would-take = Po ta zhvendosësh atje rolin “{ $role }”, do ta humbnin anëtarë të cilëve nuk mund t’ua japësh

core-community-only-delete-roles-beneath = Mund të fshish vetëm role më të ulëta se yti

core-community-give-everyone-permissions-hold = Nuk mund t’u japësh të gjithëve leje që nuk i ke vetë

core-community-only-channel-permissions-set = Për një kanal mund të vendosen vetëm lejet e kanalit

core-community-no-such-channel-category = Ky kanal ose kjo kategori nuk ekziston

core-community-owner-holds-every-permission = Pronari i ka të gjitha lejet kudo

core-community-only-set-permissions-hold = Mund të vendosësh vetëm leje që i ke vetë, për role dhe anëtarë nën ty

core-community-syncing-swaps-permissions-set = Sinkronizimi ndryshon leje që ti nuk mund t’i vendosësh; kërkoja dikujt që mundet

core-community-change-who-see-private = Nuk mund të ndryshosh se kush e sheh këtë kanal privat, sepse nuk ke qasje në të as vetë.

core-community-device-hold-channel-key = Kjo pajisje nuk e ka çelësin e atij kanali

core-community-active-signer-account = Nënshkruesi aktiv nuk i përket kësaj llogarie

core-community-roster-read-whole-no-key-delivered = Lista e roleve nuk u lexua dot e plotë; nuk u dërgua asnjë çelës

core-community-only-owner-moves-community = Vetëm pronari mund ta kalojë komunitetin te rolet e reja

core-community-already-uses-new-roles = Ky komunitet i përdor tashmë rolet e reja

core-community-moves-new-roles-most = Një komunitet mund të kalojë te rolet e reja me deri në { $max } kanale

core-community-too-many-roles-carry = Ka tepër role për t’u kaluar

core-community-the-control-plane-couldn-t-be = Të dhënat e administrimit të komunitetit nuk u lexuan dot të plota; nuk u ndryshua asgjë

core-community-member-holds-permissions-their = Ky anëtar ka leje që ti nuk i ke, ndaj vendimet e marra më parë nuk ruhen dot; kërkoja dikujt që i ka ato leje

core-community-member-decided-more-than = Ky anëtar ka marrë më shumë vendime nga sa mban një regjistër; nuk u ndryshua asgjë

core-community-member-earlier-record-being = Regjistri i mëparshëm i këtij anëtari nuk gjendet në rele; nuk u ndryshua asgjë, provo përsëri pas pak

core-community-only-owner-sets-owner = Vetëm pronari i cakton rolet e veta

core-community-owner-holds-roles-only = Pronari mund të ketë role vetëm në sistemin e ri të roleve

core-community-only-change-roles-members = Mund t’u ndryshosh rolet vetëm anëtarëve me rol më të ulët se ti

core-community-grant-beneath-own-role = Nuk mund ta japësh rolin “{ $role }”: nuk është më i ulët se roli yt

core-community-remove-beneath-own-role = Nuk mund ta heqësh rolin “{ $role }”: nuk është më i ulët se roli yt

core-community-member-holds-most-roles = Një anëtar mund të ketë deri në { $max } role

core-community-give-opens-access-someone = Nuk mund të japësh { $what }, sepse hap { $channels } ku ti nuk ke qasje. Le ta bëjë dikush që ka qasje, ose merr qasje vetë së pari.

core-community-member-current-grant-could = Rolet aktuale të këtij anëtari nuk u morën dot; provo përsëri kur reletë t’i kenë të dhënat e komunitetit

core-community-editing-banlist-needs-ban = Për të ndryshuar listën e përjashtimeve duhet leja “Përjashto anëtarë”

core-community-you-do-not-outrank-a-member = Ky përjashtim prek një anëtar që nuk ka rol më të ulët se ti

core-community-private-channel-details-sealed = Detajet e këtij kanali privat janë mbyllur me një çelës që kjo pajisje nuk e ka

core-community-history-read-full-try = Historiku i këtij komuniteti nuk u lexua dot i plotë; provo përsëri pas pak

core-move-relay-address = { $address } nuk është adresë releje

core-move-community-needs-least-one = Një komunitet ka nevojë për të paktën një rele

core-move-community-lists-most-relays = Një komunitet mund të ketë deri në { $max } rele

core-move-answer = { $relay } nuk u përgjigj

core-move-account-changed-during-move = Llogaria u ndërrua gjatë zhvendosjes

core-move-accept-which-concord-community = { $relay } nuk pranon { $what }, që i duhet një komuniteti Concord, ndaj nuk u ndryshua asgjë. Përgjigjja ishte: { $error }

core-move-rate-limiting-check-relay = Releja po e kufizonte kontrollin, dhe një rele që nën ngarkesë humb atë që ka pranuar, do t’i humbte postimet e këtij komuniteti kur ka shumë lëvizje.

core-move-said-saved-test-but = { $relay } tha se e ruajti provën ({ $what }), por nuk e kthen, ndaj nuk u ndryshua asgjë.{ $load }

core-move-only-reached-over-device = { $relay } arrihet vetëm përmes { $kind }, dhe kjo pajisje nuk po përdor { $kind } tani, ndaj nuk u kontrollua dot dhe nuk u ndryshua asgjë.

core-move-checking = Po kontrollohet { $relay }

core-move-checking-relays = { $count ->
    [one] Po kontrollohet { $count } rele
   *[other] Po kontrollohen { $count } rele
}

core-move-copying-message-history-far = Po kopjohet historiku i mesazheve ({ $count } deri tani)

core-move-refused-some-message-history = { $relay } nuk pranoi një pjesë të historikut të mesazheve ({ $error })

core-move-catching-up-anything-posted = Po merret ajo që u postua ndërkohë

core-move-channel-histories-read-whole = { $count ->
    [one] Historiku i { $count } kanali nuk u lexua dot i plotë nga reletë e vjetra, ndaj te të rejat mund të mungojnë disa postime të vjetra
   *[other] Historiku i { $count } kanaleve nuk u lexua dot i plotë nga reletë e vjetra, ndaj te të rejat mund të mungojnë disa postime të vjetra
}

core-move-reading-community-from-relays = Po lexohet komuniteti nga reletë e tij

core-move-none-relays-could-read = Asnjë nga reletë e tij nuk u lexua dot

core-move-read-end = { $relay } nuk u lexua dot deri në fund

core-move-read-whole = Nuk u lexua dot i plotë

core-move-community-rules-read-full = Rregullat e këtij komuniteti nuk u lexuan dot të plota ({ $error }), ndaj nuk u ndryshua asgjë.

core-move-parts-community-history-read = { $count ->
    [one] { $count } pjesë e historikut të komunitetit nuk u lexua dot e plotë nga reletë e vjetra
   *[other] { $count } pjesë të historikut të komunitetit nuk u lexuan dot të plota nga reletë e vjetra
}

core-move-copying-community-structure = Po kopjohet struktura e komunitetit

core-move-accept-all-community-events = { $relay } nuk i pranoi të gjitha të dhënat e komunitetit, ndaj nuk u ndryshua asgjë. Përgjigjja ishte: { $error }

core-move-confirming-holds = Po verifikohet që { $relay } e ka

core-move-accepted-community-events-but = { $relay } i pranoi të dhënat e komunitetit, por nuk i kthen të gjitha, ndaj nuk u ndryshua asgjë.

core-move-announcing-move = Po njoftohet zhvendosja

core-move-community-no-longer-held = Ky komunitet nuk gjendet më në këtë llogari

core-move-community-relays-changed-while = Reletë e komunitetit ndryshuan gjatë zhvendosjes, ndaj nuk u njoftua asgjë; provo përsëri

core-move-none-current-relays-took = Asnjë nga reletë aktuale nuk e pranoi njoftimin, ndaj anëtarët nuk do ta merrnin vesh zhvendosjen dhe nuk u ndryshua asgjë ({ $error })

core-move-take-announcement = { $relay } nuk e pranoi njoftimin ({ $error })

core-move-updating-community-list = Po përditësohet lista e komuniteteve të tua

core-channel-join-calls-channel = Nuk mund të hysh në telefonata në këtë kanal

core-channel-only-channel-writers-post = Këtu mund të postojnë vetëm ata që kanë të drejtë shkrimi në kanal

core-crypto-account-changed-before-write = Llogaria u ndërrua para këtij ndryshimi; çelësi i saj nuk është më i shkyçur

core-crypto-decryption-failed-wrong-key = Dekriptimi dështoi (çelës i gabuar ose të dhëna të dëmtuara)

core-crypto-account-key-derivation-from = Kjo llogari është mbrojtur nga një version më i ri i Vector; përditësoje aplikacionin për ta shkyçur

core-crypto-account-key-derivation-record = Të dhënat e nevojshme për ta shkyçur këtë llogari janë dëmtuar

core-crypto-account-encryption-changed-while = Enkriptimi i kësaj llogarie ndryshoi gjatë shkyçjes; shkruaje sërish PIN-in

core-crypto-incorrect-password = Fjalëkalim i gabuar

core-crypto-encryption-failed = Enkriptimi dështoi: { $error }

core-crypto-file-too-large-encrypt = Skedari është tepër i madh për t’u enkriptuar si një bashkëngjitje e vetme (mbi 64 GiB)

core-crypto-refusing-download-name-outside = Emri i skedarit të çon jashtë dosjes së shkarkimeve, ndaj u refuzua

core-crypto-file-changed-while-being = Skedari ndryshoi ndërsa po dërgohej. Bashkëngjite sërish për ta dërguar.

core-delete-account-changed-before-deletion = Llogaria u ndërrua para se të nënshkruhej fshirja

core-emoji-pack-not-found-any = Paketa nuk u gjet në asnjë rele

core-emoji-equip-most-packs-remove = Mund të kesh deri në { $max } paketa njëherësh. Hiq një për të shtuar një tjetër.

core-emoji-pack-hold-most-emojis = Një paketë mund të ketë deri në { $max } emoji.

core-emoji-cannot-delete-pack-own = Nuk mund të fshish një paketë që nuk është e jotja

core-emoji-account-swapped-during-reorder = Llogaria u ndërrua gjatë rirenditjes, ndaj ajo u ndërpre

core-send-too-large-send-once = Tepër i madh për t’u dërguar: { $size } pas enkriptimit, ndërsa reletë pranojnë deri në 64 KB

core-send-read-file = Skedari nuk u lexua dot: { $error }

core-send-upload-failed = Ngarkimi dështoi:

core-send-upload-failed-error = Ngarkimi dështoi: { $error }

core-send-no-relay-accepted-message = Asnjë rele nuk e pranoi mesazhin.

core-send-failed-send-dm-after = Mesazhi i drejtpërdrejtë nuk u dërgua dot pas { $max } përpjekjesh (asnjë rele nuk e pranoi)

core-send-invalid-npub = npub i pavlefshëm: { $error }

core-i2p-service-port-i2p-sam = Shërbimi në portën { $port } nuk është urë SAM e I2P.

core-i2p-sam-port = SAM { $version } në portën { $port }

core-i2p-not-answering = Nuk përgjigjet

core-i2p-building = Po ndërtohet… { $seconds } s

core-i2p-off-i2p-only = Joaktiv (Vetëm I2P)

core-i2p-no-outproxy-answering = Asnjë outproxy nuk përgjigjet

core-i2p-through = Përmes { $name }

core-i2p-not-used-yet = Ende pa u përdorur

core-i2p-reach-i2p-router-127 = Ruteri yt I2P nuk arrihet dot në 127.0.0.1:{ $port }.

core-i2p-router-open-session = Ruteri yt nuk hapi dot një sesion: { $error }

core-i2p-lost-i2p-session-reconnecting = Sesioni I2P u shkëput. Po rilidhet.

core-i2p-refused-port = Refuzoi portën { $port } ({ $code })

core-i2p-busy = I zënë ({ $code })

core-i2p-router-closed-session = Ruteri e mbylli sesionin

core-i2p-router-closed-connection = Ruteri e mbylli lidhjen

core-i2p-no-router-answered-port = Asnjë ruter nuk u përgjigj në portën { $port }

core-i2p-found-router-sam = U gjet një ruter. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Asnjë ruter nuk u përgjigj në këtë portë.

core-i2p-port-sam-bridge = Kjo portë nuk është urë SAM.

core-i2p-router-asks-sam-username = Ruteri yt kërkon emër përdoruesi dhe fjalëkalim për SAM.

core-i2p-router-turned-down-sam = Ruteri yt nuk e pranoi emrin e përdoruesit ose fjalëkalimin për SAM.

core-i2p-router-sam-too-old = SAM i ruterit tënd është tepër i vjetër. Vector ka nevojë për 3.2 ose më të ri.

core-i2p-router-speaks-sam-vector = Ruteri yt përdor SAM { $version }. Vector ka nevojë për 3.2 ose më të ri.

core-i2p-looking = Po kërkohet…

core-i2p-tunnels = Tunelet

core-i2p-ready = Gati

core-i2p-waiting = Në pritje…

core-image-svg-images-supported-use = Imazhet SVG nuk mbështeten; përdor PNG, JPEG, GIF ose WebP

core-image-not-image-vector-read = Vector nuk e lexon dot këtë imazh (duhet PNG, JPEG, GIF ose WebP)

core-image-read-strip-metadata = Ky skedar { $format } nuk u lexua dot për t’i hequr metadatat

core-image-x-too-many-pixels = Ky imazh është { $width }x{ $height }: ka tepër piksela për t’u rikoduar

core-image-brought-under-kb = Ky imazh nuk zvogëlohet dot nën { $size } KB

core-image-gif-declares-x-canvas = Ky GIF ka përmasa { $width }x{ $height }; lejohet deri në 4096x4096

core-inbox-i2p-only-their-inbox = “Vetëm I2P” është aktiv, ndaj reletë ku ky person merr mesazhe janë çaktivizuar.

core-inbox-their-inbox-relays-only = Reletë ku ky person merr mesazhe arrihen vetëm përmes { $network }.

core-inbox-none-their-inbox-relays = Asnjë nga reletë ku ky person merr mesazhe nuk arrihet në këtë rrjet.

core-inbox-i2p-only-vector-find = “Vetëm I2P” është aktiv, ndaj Vector nuk i gjen dot reletë ku ky person merr mesazhe.

core-inbox-vector-find-their-inbox = Vector nuk i gjen dot në këtë rrjet reletë ku ky person merr mesazhe.

core-app-dms-no-per-message = Në mesazhet e drejtpërdrejta nuk mund të caktohet afat për një mesazh të vetëm

core-app-only-own-author-withdraw = Reagimin mund ta heqë vetëm kush e ka vënë

core-app-empty-image-file = Skedari i imazhit është bosh

core-app-no-blossom-servers-configured = Nuk ke vendosur asnjë server Blossom

core-app-not-vector-invite-link = Kjo nuk është lidhje ftese e Vector

core-app-community-been-dissolved-invite = Ky komunitet është shpërbërë, ndaj ftesa u hoq

core-app-npub-hex-pubkey = { $bot } nuk është npub apo çelës publik hex

core-app-empty-file = Skedari është bosh

core-app-community-been-dissolved = Ky komunitet është shpërbërë

core-app-reacted-message-not-found = Mesazhi ku u reagua nuk u gjet

core-app-message-not-found-already = Mesazhi nuk u gjet (mos është fshirë tashmë?)

core-app-no-such-channel-community = Ky kanal nuk ekziston në këtë komunitet

core-app-private-channel-no-key = Ky kanal privat nuk ka ende çelës (pritet të mbërrijë çelësi i ri)

core-app-moderation-tools-require-concord = Mjetet e moderimit punojnë vetëm në komunitete Concord v2

core-app-policies-require-concord-v2 = Rregullat punojnë vetëm në komunitete Concord v2

core-app-policy-exceeds-maximum-document = Rregulli e kalon madhësinë maksimale të dokumentit

core-app-none-relays-answered = Asnjë nga reletë e tua nuk u përgjigj

core-app-founding-requires-concord-v2 = Rithemelimi bëhet vetëm në komunitete Concord v2

core-app-kicking-requires-concord-v2 = Nxjerrja e anëtarëve bëhet vetëm në komunitete Concord v2

core-app-pins-only-available-concord = Mesazhet mund të fiksohen vetëm në komunitete Concord v2

core-app-message-not-pinned = Ai mesazh nuk është i fiksuar

core-app-pin-carries-no-attachment = Ky mesazh i fiksuar nuk ka bashkëngjitje

core-app-roles-need-concord-v2 = Rolet punojnë vetëm në komunitete Concord v2

core-app-new-roles-channel-access = Me rolet e reja, qasja në kanal caktohet te vetë kanali

core-app-needs-concord-v2-community = Kjo punon vetëm në komunitete Concord v2

core-app-rescuing-requires-concord-v2 = Rikthimi i anëtarëve bëhet vetëm në komunitete Concord v2

core-app-community-image-url-refused = URL-ja e imazhit të komunitetit nuk u pranua: { $error }

core-app-community-image-too-large = Imazhi i komunitetit është tepër i madh

core-app-community-image-failed-integrity = Imazhi i komunitetit nuk e kaloi kontrollin e integritetit

core-app-relay-address = { $relay } nuk është adresë releje

core-app-voice-relay-https-address = { $relay }: adresa e një releje zëri fillon me https://

core-app-most-voice-relays = Deri në { $max } rele zëri

core-app-join-leave-messages-go = Mesazhet për hyrjet dhe daljet shkojnë në një kanal bisede

core-app-new-members-start-public = Anëtarët e rinj fillojnë në një kanal publik teksti ose forumi

core-app-send-uncompressed-share = { $error }; dërgoje pa e ngjeshur për ta ndarë siç është

core-app-invalid-nsec = nsec i pavlefshëm: { $error }

core-media-file-changed-while-being = Skedari ndryshoi ndërsa po zhvendosej këtu

core-media-keep-file = Skedari nuk u ruajt dot: { $error }

core-net-only-http-urls-allowed = Lejohen vetëm URL HTTP(S)

core-net-private-internal-ip-addresses = Adresat IP private ose të brendshme nuk lejohen

core-net-local-hostnames-not-allowed = Emrat e serverëve lokalë nuk lejohen

core-net-vector-open-local-proxy = Vector nuk e hapi dot proxy-n e vet lokal.

core-net-network-changed = Rrjeti ndryshoi.

core-embed-not-post-article-video = Kjo nuk të çon te një postim, artikull ose video

core-embed-not-found-any-relay = Nuk u gjet në asnjë rele

core-embed-repost-say-what-reposted = Ky ripostim nuk tregon çfarë riposton

core-embed-reposted-post-wasn-found = Postimi i ripostuar nuk u gjet

core-embed-unsupported-nostr-event-kind = Ky lloj ngjarjeje Nostr nuk mbështetet (lloji { $kind })

core-notify-sent-message = Dërgoi një mesazh

core-notify-sent-you-a-message = Të dërgoi një mesazh

core-notify-new-message = Mesazh i ri

core-notify-received-message = More një mesazh

core-pins-pin-up-chats-unpin = Mund të fiksosh deri në { $max } biseda; hiqi fiksimin njërës së pari

core-pins-chat-not-pinned = Ajo bisedë nuk është e fiksuar

core-profile-relays-one-vector-read = Vector nuk e lexon dot profilin tënd në rele, ndaj e la siç ishte

core-profile-find-profile-relays = Profili yt nuk u gjet në reletë e tua

core-profile-read-profile-from-relays = Profili yt nuk u lexua dot nga reletë e tua

core-rail-arranged-newer-version-vector = Ky shirit është renditur nga një version më i ri i Vector

core-rail-holds-most-folders = Shiriti mban deri në { $max } dosje

core-rail-no-such-folder = Kjo dosje nuk ekziston

core-rail-no-such-row = Ky rresht nuk ekziston

core-rail-no-such-community = Ky komunitet nuk ekziston

core-download-file-exceeds-maximum-download = Skedari e kalon madhësinë maksimale të shkarkimit

core-download-cancelled = Shkarkimi u anulua

core-download-failed-prepare-download = Shkarkimi nuk u përgatit dot

core-download-failed-save-download = Shkarkimi nuk u ruajt dot

core-expiry-message-already-expired = Atij mesazhi i ka kaluar tashmë afati

core-signer-network-changed-try-again = Rrjeti ndryshoi. Provo përsëri.

core-signer-connected-yet = Nënshkruesi yt nuk është lidhur ende.

core-signer-invalid-bunker-url = URL bunker e pavlefshme: { $error }

core-start-pinned = Kjo nuk mund të fiksohet

core-start-pins-were-arranged-newer = Gjërat e tua të fiksuara janë renditur nga një version më i ri i Vector; përditësoje për t’i ndryshuar

core-start-holds-up-pins = Në menynë kryesore mund të fiksosh deri në { $max } gjëra

core-sync-archive-full-chats = Arkivi është plot ({ $max } biseda)

core-sync-still-syncing-settings-try = Cilësimet e tua po sinkronizohen ende, provo përsëri pas pak

core-sync-list-full-would-no = Kjo listë është plot: me një element më shumë nuk do të ruhej dot

core-tor-exit-timed-out-reaching = Nyjës dalëse të Tor i kaloi koha duke u lidhur me këtë server.

core-tor-timed-out-building-path = Tor nuk ndërtoi dot një shteg në kohë. Provo përsëri.

core-tor-server-refused-connection-from = Ky server e refuzoi lidhjen nga Tor.

core-tor-no-tor-exit-allows = Asnjë nyjë dalëse e Tor nuk e lejon këtë portë.

core-tor-exit-find-server = Nyja dalëse e Tor nuk e gjeti dot këtë server.

core-tor-exit-reach-server = Nyja dalëse e Tor nuk u lidh dot me këtë server.

core-tor-server-closed-connection = Ky server e mbylli lidhjen.

core-tor-relays-busy-try-again = Reletë e Tor janë të zëna. Provo përsëri.

core-tor-onion-service-found = Ky shërbim onion nuk gjendet.

core-tor-onion-service-online-right = Ky shërbim onion nuk është në linjë tani.

core-tor-reach-onion-service = Lidhja me këtë shërbim onion nuk u arrit.

core-tor-onion-service-answered-incorrectly = Ky shërbim onion dha një përgjigje të gabuar.

core-tor-onion-service-needs-key = Ky shërbim onion kërkon një çelës që Vector nuk e ka.

core-tor-onion-address-valid = Ajo adresë onion nuk është e vlefshme.

core-tor-reach-server = Tor nuk u lidh dot me këtë server.

core-tor-needs-data-directories = Tor ka nevojë për dosjet e veta të të dhënave.

core-tor-timed-out-after = Tor nuk u përgjigj brenda { $seconds } s.

core-tor-closed-connection = Tor e mbylli lidhjen.

core-tor-program-port-tor = Programi në këtë portë nuk është Tor.

core-tor-refused-vector-connection = Tor e refuzoi lidhjen e Vector.

core-tor-answered-incorrectly = Tor dha një përgjigje të gabuar.

core-tor-exit-policy-refused-connection = Rregullat e nyjës dalëse të Tor nuk e lejuan këtë lidhje.

core-tor-exit-reach-server-network = Nyja dalëse e Tor nuk u lidh dot me rrjetin e këtij serveri.

core-tor-onion-service-descriptor-invalid = Përshkruesi i këtij shërbimi onion është i pavlefshëm.

core-tor-waiting-tor-port-open = Po pritet Tor në portën { $port }. Hap Tor Browser ose nis tor.

core-tor-waiting-tor-open-tor = Po pritet Tor. Hap Tor Browser ose nis tor.

core-tor-vector-built-without-tor = Ky version i Vector është ndërtuar pa funksionin `tor`.

core-tor-install-via-brew-install = Instaloje me `brew install obfs4proxy`.

core-tor-install-via-apt-install = Instaloje me `apt install obfs4proxy` (ose me menaxherin e paketave të distribucionit tënd).

core-tor-download-obfs4proxy-exe-from = Shkarko `obfs4proxy.exe` nga torproject.org dhe shtoje në PATH.

core-tor-obfs4-supported-android-yet = Obfs4 nuk mbështetet ende në Android.

core-tor-install-obfs4proxy-platform-add = Instalo `obfs4proxy` për platformën tënde dhe shtoje në PATH.

core-tor-obfs4-bridges-configured-but = Urat obfs4 janë vendosur, por `obfs4proxy` (ose `lyrebird`) nuk u gjet. { $hint }

core-tor-not-running = Tor nuk është nisur

core-transfer-code-look-right-number = Ai kod nuk duket i saktë. Është një numër dhe tri fjalë, si 7-orbit-lemon-stage.

core-transfer-one-code-words-check = “{ $word }” nuk është ndër fjalët e kodit. Kontrollo si e ke shkruar.

core-transfer-account-no-key-device = Kjo llogari nuk ka çelës në këtë pajisje për ta transferuar

core-transfer-newer-transfer-replaced-one = Ky transferim u zëvendësua nga një më i ri

core-transfer-no-transfer-running = Nuk ka asnjë transferim në vazhdim

core-transfer-codes-match-check-code = Kodet nuk përputheshin. Kontrollo kodin dhe provo përsëri.

core-transfer-another-device-tried-use = Një pajisje tjetër provoi ta përdorte këtë kod, ndaj transferimi u ndal. Fillo nga e para me një kod të ri.

core-transfer-both-devices-signed-new = Ke hyrë në llogari në të dyja pajisjet. Në pajisjen e re, zgjidh “Hyr me një pajisje tjetër” në ekranin e hyrjes.

core-transfer-neither-device-signed-signed = Nuk ke hyrë në llogari në asnjërën pajisje. Në pajisjen ku e ke llogarinë, hap Cilësimet dhe zgjidh “Hyr në një pajisje tjetër”.

core-transfer-other-device-running-different = Pajisja tjetër ka një version tjetër të Vector. Përditësoji të dyja dhe provo përsëri.

core-transfer-declined-other-device = Transferimi u refuzua në pajisjen tënde tjetër.

core-transfer-account-arrive-intact-nothing = Llogaria nuk mbërriti e plotë, ndaj nuk u ruajt asgjë. Provo përsëri.

core-transfer-number-entered-wrong-too = Numri u shkrua gabim tepër herë. Fillo nga e para.

core-transfer-something-went-wrong-between = Diçka shkoi keq mes pajisjeve. Provo përsëri.

core-transfer-both-devices-same-side = Të dyja pajisjet janë në të njëjtën anë të transferimit. Në njërën duhet të kesh hyrë në llogari, kurse tjetra duhet të jetë e re.

core-transfer-the-number-was-entered-wrong-too = Numri u shkrua gabim tepër herë në pajisjen tënde tjetër. Fillo nga e para.

core-transfer-other-device-stopped-waiting = Pajisja jote tjetër nuk po pret më. Fillo nga e para.

core-transfer-cancelled-other-device = Transferimi u anulua në pajisjen tënde tjetër.

core-transfer-lost-connection-relays-check = Lidhja me reletë u shkëput. Kontrollo internetin dhe nëse ora e pajisjes është e saktë.

core-transfer-nothing-happened-while-transfer = Për një farë kohe nuk ndodhi asgjë, ndaj transferimi u ndal. Fillo nga e para kur të jesh gati.

core-transfer-code-expired-start-again = Kodit i kaloi afati. Fillo nga e para për të marrë një të ri.

core-transfer-reach-relays-check-connection = Lidhja me reletë nuk u arrit. Kontrollo internetin dhe provo përsëri.

core-network-valid-server-address = Ajo adresë serveri nuk është e vlefshme.

core-network-enter-b32-i2p-address = Shkruaj një adresë .b32.i2p.

core-network-enter-onion-address = Shkruaj një adresë .onion.

core-network-addresses-supported-yet = Adresat { $kind } nuk mbështeten ende.

core-network-already-running = Një rrjet është tashmë në punë.

core-network-add-up-8-outproxies = Mund të shtosh deri në 8 outproxy.

core-network-enter-name-up-32 = Shkruaj një emër me deri në 32 karaktere.

core-network-enter-b32-i2p-i2p = Shkruaj një adresë .b32.i2p ose .i2p.

core-network-outproxy-already-list = Ky outproxy është tashmë në listë.

core-network-keep-one-outproxy-turn = Lër aktiv të paktën një outproxy ose aktivizo “Vetëm I2P”.

core-network-save-applies-until-vector = Kjo nuk u ruajt dot. Vlen derisa të riniset Vector.


core-network-vector-still-connecting = Vector po lidhet ende.

core-network-still-connecting = { $network } po lidhet ende.

core-network-cant-reach-tor = Tor nuk arrihet dot në 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Ky emër I2P nuk është në librin e adresave të ruterit tënd. Përdor adresën e tij .b32.i2p.

core-network-i2p-address-online-right = Kjo adresë I2P nuk është në linjë tani.

core-network-outproxy-reach-server = Outproxy { $name } nuk u lidh dot me këtë server.

core-network-no-outproxy-here-allows = Këtu asnjë outproxy nuk e lejon portën { $port }.

core-network-timed-out = Koha mbaroi.

core-network-use-wss-ws-i2p = Përdor wss://, ose ws:// për një adresë .i2p ose .onion.

core-network-relay-url-must-include = URL-ja e relesë duhet të përmbajë emrin e serverit

core-network-server-only-reachable-over = Ky server arrihet vetëm përmes { $network }.

core-network-vector-reach-addresses-yet = Vector nuk lidhet dot ende me adresa { $network }.

core-network-i2p-only-server-off = “Vetëm I2P” është aktiv, ndaj ky server është çaktivizuar.

core-network-i2p-reach-bare-ip = I2P nuk lidhet dot drejtpërdrejt me një adresë IP.

core-network-local-addresses-reachable-over = Adresat lokale nuk arrihen dot përmes I2P.

core-network-blocked = Bllokuar: { $detail }

core-network-inside = Brenda { $network }

core-network-through-onion-address = Përmes adresës së vet onion
core-network-through-i2p-address = Përmes adresës së vet I2P

core-network-through-tor = Përmes Tor

core-network-through-outproxy = Përmes outproxy { $name }

core-network-through-an-outproxy = Përmes një outproxy

core-network-build-include = Ky version i aplikacionit nuk e përfshin { $network }.

core-network-look-up-i2p-only = Nuk mund të kërkohet në modalitetin “Vetëm I2P”.

core-network-relay-no-onion-address = Kjo rele nuk shënon një adresë onion.
core-network-relay-no-i2p-address = Kjo rele nuk shënon një adresë I2P.

core-network-relay-onion-address = Kjo rele shënon një adresë onion.
core-network-relay-i2p-address = Kjo rele shënon një adresë I2P.

core-network-checked-serves = U kontrollua. I përket { $host }.

core-network-address-serve-vector-use = Kjo adresë nuk i përket { $host }. Vector nuk do ta përdorë.

core-network-connect-check-address = Lidhu me { $network } për ta kontrolluar këtë adresë.

core-network-server-no-onion-address = Ky server nuk ka ende një adresë onion.
core-network-server-no-i2p-address = Ky server nuk ka ende një adresë I2P.

core-network-cancelled = U anulua.

core-wallpaper-image-too-large-mb = Imazhi është tepër i madh ({ $size } MB). Sfondet mund të jenë deri në { $max } MB.

core-wallpaper-wallpapers-must-image-files = Sfondi duhet të jetë një skedar imazhi.

core-wallpaper-svg-too-complex-use = Ky SVG është tepër i ndërlikuar për t’u përdorur si sfond.

core-wallpaper-no-wallpaper-preview-publish = Nuk ka sfond për të publikuar. Zgjidh një imazh së pari.

core-wallpaper-upload-failed = Ngarkimi i sfondit dështoi: { $error }

core-wallpaper-send-wallpaper-check-relays = Sfondi nuk u dërgua dot. Kontrollo nëse arrihen reletë që ke të përbashkëta me kontaktin, pastaj provo përsëri. ({ $error })

core-wallpaper-download-failed = Shkarkimi i sfondit dështoi: { $error }

core-wallpaper-remove-wallpaper-check-relays = Sfondi nuk u hoq dot. Kontrollo nëse arrihen reletë që ke të përbashkëta me kontaktin, pastaj provo përsëri. ({ $error })

core-permission-read-clipboard = Leximi i tekstit të kopjuar

core-permission-write-clipboard = Kopjimi i tekstit

core-permission-autoplay-media = Luajtja automatike e medias

core-permission-screen-capture = Kapja e ekranit

core-permission-midi-devices = Pajisjet MIDI

core-permission-keep-screen = Mbajtja e ekranit ndezur

core-permission-speaker-selection = Zgjedhja e altoparlantit

core-permission-light-sensor = Sensori i dritës

core-permission-access-microphone-voice-chat = Përdor mikrofonin për biseda me zë ose regjistrime

core-permission-access-camera-video-calls = Përdor kamerën për videotelefonata ose fotografi

core-permission-access-device-location = Sheh vendndodhjen e pajisjes

core-permission-read-text-from-clipboard = Lexon tekstin që ke kopjuar

core-permission-copy-text-clipboard = Kopjon tekst që ta ngjitësh diku tjetër

core-permission-enter-fullscreen-mode = Hapet në ekran të plotë

core-permission-automatically-play-audio-video = Luan automatikisht audio dhe video

core-permission-capture-screen-window = Kap ekranin ose një dritare

core-permission-connect-midi-instruments-controllers = Lidhet me instrumente dhe kontrollues MIDI

core-permission-play-video-floating-window = Luan video në një dritare pluskuese

core-permission-prevent-screen-from-sleeping = Nuk e lë ekranin të fiket

core-permission-choose-which-speaker-use = Zgjedh në cilin altoparlant del zëri

core-permission-detect-device-acceleration-movement = Dallon lëvizjen dhe përshpejtimin e pajisjes

core-permission-detect-device-rotation-orientation = Dallon rrotullimin dhe orientimin e pajisjes

core-permission-access-compass-magnetic-field = Lexon busullën dhe fushën magnetike

core-permission-detect-ambient-light-levels = Dallon sa dritë ka përreth

core-permission-connect-bluetooth-devices = Lidhet me pajisje Bluetooth

core-permission-camera = Kamera

core-permission-location = Vendndodhja

core-permission-fullscreen = Ekrani i plotë

core-permission-accelerometer = Akselerometri

core-permission-gyroscope = Xhiroskopi

core-permission-magnetometer = Magnetometri

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Një aplikacion i publikuar e ruan ID-në e vet

core-miniapp-only-publisher-edit-listing = Këtë aplikacion mund ta ndryshojë vetëm kush e ka publikuar

core-miniapp-realtime-unavailable = Lidhja në kohë reale nuk është e disponueshme: { $error }

core-miniapp-not-community-channel = Ky nuk është kanal komuniteti

core-miniapp-invalid-mini-app = Miniaplikacion i pavlefshëm: { $error }

core-miniapp-invalid-manifest-too-large = Manifest i pavlefshëm: tepër i madh

core-miniapp-invalid-manifest = Manifest i pavlefshëm: { $error }

core-search-prepare-failed = Kërkimi nuk u përgatit dot: { $error }

core-search-query-failed = Kërkimi dështoi: { $error }
core-signer-not-answering = Nënshkruesi yt nuk po përgjigjet. Kontrollo që është i hapur dhe në linjë.
core-signer-undecided = Nënshkruesi yt nuk mori përgjigje me kohë. Miratoje kërkesën atje, pastaj provo përsëri.
core-signer-relays-unreachable = Nuk u arrit asnjë nga reletë e nënshkruesit tënd. Kontrollo lidhjen.
core-signer-declined = Nënshkruesi yt e refuzoi.
core-signer-dismissed = Nënshkruesi yt u mbyll para se të përgjigjej.
core-signer-needs-foreground = Nënshkruesit tënd i duhet miratimi yt. Hap Vector dhe provo përsëri.
core-signer-missing = Aplikacioni yt nënshkrues nuk është më i instaluar. Riinstaloje, pastaj provo përsëri.
