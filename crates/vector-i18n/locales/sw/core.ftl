### sw: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Upakiaji umekwama: { $server } haijapokea chochote kwa sekunde { $seconds } (baiti { $sent } kati ya { $total } zimetumwa)
core-upload-stalled-received-all-bytes = Upakiaji umekwama: { $server } imepokea baiti zote { $total } lakini haikujibu kwa sekunde { $seconds }
core-upload-request-failed = Ombi la kupakia halikufika: { $error }
core-upload-no-upload-attempts-were = Upakiaji haukuanza kabisa
core-upload-accepted-upload-but-blob = { $server } ilipokea faili lakini haiirudishi
core-upload-no-media-server-configured = Hakuna seva ya media iliyowekwa.
core-upload-accept-files = { $host } haipokei faili za { $kind }.
core-upload-refused-files-before = { $host } imewahi kukataa faili za { $size }.
core-upload-today-upload-allowance-used = Umemaliza kiwango cha leo cha { $limit } cha kupakia kwenye { $host } (umepakia { $used }). Kitaanza upya saa sita usiku UTC.
core-upload-today-s-upload-allowance-on-is = Umemaliza kiwango cha leo cha kupakia kwenye { $host }. Kitaanza upya saa sita usiku UTC.
core-upload-storage-full-delete-some = Nafasi yako kwenye { $host } imejaa ({ $used } kati ya { $limit }). Futa baadhi ya faili huko, au tumia seva nyingine.
core-upload-storage-full = Nafasi yako kwenye { $host } imejaa.
core-upload-allows-files-up-account = { $host } inaruhusu faili hadi { $limit } kwa akaunti yako.
core-upload-accept-file-large = Faili hii ni kubwa mno kwa { $host }.
core-upload-accept-kind-file = { $host } haipokei faili za aina hii.
core-upload-only-takes-uploads-from = { $host } hupokea faili kutoka kwa akaunti za Vector inazozijua tu. { $detail }
core-upload-rate-limiting-try-again = Unapakia haraka mno kwa { $host }; jaribu tena baada ya sekunde { $seconds }.
core-upload-is-rate-limiting-you-try-again = Unapakia haraka mno kwa { $host }; jaribu tena baada ya muda mfupi.
core-upload-out-space = { $host } haina nafasi tena.
core-upload-blocked-file = { $host } imezuia faili hii.
core-upload-vector-checking-time-relays = Vector inakagua saa kupitia relay zako; jaribu tena baada ya muda mfupi.
core-upload-turn-decentralised-clock-settings = Washa Saa ya Relay kwenye Mipangilio, au weka saa ya kifaa hiki ijirekebishe yenyewe.
core-upload-rejected-upload-signature-timestamp = { $host } imekataa kwa sababu ya saa ya upakiaji. Huenda saa ya kifaa hiki si sahihi.
core-upload-rejected-upload-authorization = { $host } imekataa ruhusa ya kupakia ({ $detail }).
core-upload-hit-internal-error = { $host } imekumbwa na hitilafu ya ndani.
core-upload-refused-vector-upload-signature = { $host } imekataa saini ya Vector ({ $detail }).
core-upload-having-trouble-http = { $host } ina tatizo (HTTP { $status }).
core-upload-request-failed-short = Ombi la kupakia halikufika
core-upload-cancelled = Upakiaji umeghairiwa
core-upload-stalled = Upakiaji umekwama
core-upload-stopped-accepting-file-mid = { $host } iliacha kupokea faili katikati.
core-upload-could-not-reached = { $host } haipatikani.
core-upload-altered-file-instead-storing = { $host } ilibadilisha faili badala ya kuihifadhi.
core-upload-no-media-server-is-configured-add = Hakuna seva ya media iliyowekwa. Ongeza moja katika Mipangilio → Mtandao.
core-upload-no-media-server-accepted = Hakuna seva ya media iliyokubali faili:
core-upload-i2p-only-media-servers = "I2P Tu" imewashwa, kwa hiyo seva zako za media zimezimwa.
core-upload-take-uploads-from-account = { $host } haipokei faili kutoka akaunti hii.
core-upload-allows-files-up = { $host } inaruhusu faili hadi { $bytes }.
core-upload-invalid-server-url = Anwani ya seva si sahihi: { $error }
core-upload-clock-slow = { $host } inasema saa ya kifaa hiki iko nyuma kwa { $span } hivi. { $hint }
core-upload-clock-fast = { $host } inasema saa ya kifaa hiki iko mbele kwa { $span } hivi. { $hint }
core-span-seconds = { $count ->
    [one] sekunde { $count }
   *[other] sekunde { $count }
}
core-span-minutes = { $count ->
    [one] dakika { $count }
   *[other] dakika { $count }
}
core-span-hours = { $count ->
    [one] saa { $count }
   *[other] saa { $count }
}
core-span-days = { $count ->
    [one] siku { $count }
   *[other] siku { $count }
}

core-media-server-url-cannot-empty = Andika anwani
core-media-server-url-must-use-https = Anwani lazima ianze na https:// au http://
core-media-server-url-must-include-host = Anwani haina jina la seva
core-media-server-invalid-url = Anwani si sahihi: { $error }

core-reaction-message-reached-reaction-limit = Ujumbe huu umejaa miitikio
core-reaction-used-all-new-reactions = Umemaliza miitikio yako mipya kwenye ujumbe huu

core-call-calls-not-available = Simu hazipatikani
core-call-voice-available-platform-yet = Simu za sauti bado hazipatikani hapa
core-call-not-available-platform = Haipatikani kwenye mfumo huu
core-call-not-valid-npub = Si npub sahihi
core-call-leave-voice-channel-first = Ondoka kwenye chaneli ya sauti kwanza
core-call-already-call = Tayari uko kwenye simu
core-call-no-incoming-call-accept = Hakuna simu inayoingia
core-call-no-call = Hakuna simu
core-call-they-cannot-receive-video = Hawezi kupokea video
core-call-their-vector-cannot-play = Vector yake haiwezi kucheza video yako. Ya toleo jipya inaweza.
core-call-screen-recording-off-vector = Kurekodi skrini kumezimwa kwa Vector kwenye System Settings

core-voice-not-call = Huko kwenye simu hii
core-voice-unavailable = Sauti haipatikani: { $error }
core-voice-end-call-first = Maliza simu yako kwanza
core-voice-channel = Hiyo si chaneli ya sauti
core-voice-channel-key-hasn-arrived = Ufunguo wa chaneli hii haujafika bado
core-voice-connect-channel = Huwezi kuingia kwenye simu ya chaneli hii
core-voice-share-video-channel = Huwezi kushiriki video kwenye chaneli hii
core-voice-not-in-that-call = Huko kwenye simu hiyo
core-voice-moderator-muted-call = Msimamizi amezima maikrofoni yako kwenye simu hii
core-voice-moderator-deafened-call = Msimamizi amekuzimia sauti ya simu hii
core-voice-video-ready-call-yet = Video haijawa tayari kwenye simu hii bado
core-voice-they-share-video-here = Hawezi kushiriki video hapa
core-voice-no-such-channel = Hakuna chaneli kama hiyo

core-preset-one-message = { $count ->
    [one] mara { $count }
   *[other] mara { $count }
} katika ujumbe mmoja
core-preset-window = { $count ->
    [one] mara { $count }
   *[other] mara { $count }
} ndani ya muda huo
core-preset-trips = Hushtuka ikifika { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] Neno { $count }
   *[other] Maneno { $count }
} kwenye orodha. Hutafutwa kama neno zima, isipokuwa ukiliweka kati ya *.
core-preset-link-domains = Tovuti za viungo
core-preset-blocked-subdomains-included = { $count ->
    [one] Tovuti { $count } imezuiwa
   *[other] Tovuti { $count } zimezuiwa
}, pamoja na vikoa vyake vidogo.
core-preset-same-message-repeated = Ujumbe uleule unaorudiwa
core-preset-one-account-posting-same = Akaunti moja ikirudia ujumbe uleule ndani ya { $minutes ->
    [one] dakika { $minutes }
   *[other] dakika { $minutes }
}. Kubadilisha herufi kubwa, alama au namba hakusaidii.
core-preset-one-account-posting-the-same-thing = Akaunti moja ikirudia ujumbe uleule mara kwa mara. Kubadilisha herufi kubwa, alama au namba hakusaidii.
core-preset-posting-too-fast = Kuandika haraka mno
core-preset-one-account-messages-counted = Jumbe za akaunti moja ndani ya { $seconds ->
    [one] sekunde { $seconds }
   *[other] sekunde { $seconds }
}, hata zikisema nini.
core-preset-mass-tagging = Kutaja watu wengi
core-preset-how-many-distinct-people = Ujumbe mmoja unataja watu wangapi TOFAUTI. Kumtaja mtu yuleyule mara nyingi huhesabiwa mara moja.
core-preset-many-accounts-one-line = Akaunti nyingi, ujumbe mmoja
core-preset-more-separate-accounts-posting = Akaunti { $count } au zaidi zikiandika ujumbe uleule kwa wakati mmoja. Hivyo ndivyo uvamizi huonekana.
core-preset-join-flood = Wimbi la wanaojiunga
core-preset-more-joins-within-minutes = Watu { $count } au zaidi wakijiunga ndani ya { $minutes ->
    [one] dakika { $minutes }
   *[other] dakika { $minutes }
}.
core-preset-new-account = Akaunti mpya
core-preset-joined-less-than-hours = Amejiunga ndani ya { $hours ->
    [one] saa { $hours } iliyopita
   *[other] saa { $hours } zilizopita
}.
core-preset-barely-posted = Hajaandika sana
core-preset-posted-most = Ameandika jumbe zisizozidi { $count ->
    [one] { $count }
   *[other] { $count }
}.
core-preset-someone-posts-word-from = Mtu akiandika neno lililo kwenye orodha yako.
core-preset-words-catch = Maneno ya kunasa
core-preset-one-per-line-use = Moja kwa kila mstari. Tumia *neno* ili ulipate hata ndani ya maneno marefu.
core-preset-someone-posts-link-domain = Mtu akituma kiungo cha tovuti iliyo kwenye orodha yako.
core-preset-domains-block = Tovuti za kuzuia
core-preset-one-per-line-matches = Moja kwa kila mstari. Vikoa vyake vidogo huhesabiwa pia.
core-preset-one-account-posting-same-thing-over-over = Akaunti moja ikirudia ujumbe uleule ndani ya nusu saa. Kubadilisha herufi kubwa, alama au namba hakusaidii.
core-preset-one-message-naming-crowd = Ujumbe mmoja unaotaja watu wengi. Huhesabu watu tofauti, kwa hiyo kumtaja mtu mmoja mara ishirini ni mtu mmoja: inaudhi, lakini si uvamizi.
core-preset-one-account-posting-faster = Akaunti moja ikiandika haraka kuliko mtu wa kawaida, hata ikisema nini. Hunasa mtuma taka anayebadilisha maneno kidogo kila mara.
core-preset-over-how-many-seconds = Ndani ya sekunde ngapi
core-preset-span-counts-within-10 = Muda wa kuhesabia. 10 hunasa mlipuko wa ghafla; 60 hunasa wimbi la muda mrefu.
core-preset-separate-accounts-posting-same = Akaunti tofauti zikiandika ujumbe uleule kwa wakati mmoja. Hivyo ndivyo uvamizi huonekana.
core-preset-vector-defaults = Ulinzi wa Vector
core-preset-raid-detection-running-here = Hugundua uvamizi, na tayari inafanya kazi hapa. Ifungue usome kila kanuni, au uhifadhi toleo lako.
core-preset-swarm-fresh-accounts-posting = Kundi la akaunti mpya zikiandika ujumbe mmoja
core-preset-built-anti-raid-policy = Sera ya Vector dhidi ya uvamizi: hugundua uvamizi mapema na kukupa orodha ya wanaoshukiwa ili uchukue hatua haraka.
core-preset-what-these-rules-do = Kanuni hizi zinafanya nini
core-preset-every-rule-runs-here = Kila kanuni inayofanya kazi hapa, kwa mpangilio.
core-preset-how-much-takes-trip = Nini kinashtua kanuni, na ina uhakika kiasi gani.
core-preset-scam-links = Viungo vya Utapeli
core-preset-blocks-link-shorteners-redirectors = Huzuia viungo vilivyofupishwa na vya kupitisha ambavyo matapeli hujificha nyuma yake.
core-preset-claim-airdrop-bit-ly = Pata airdrop yako bit.ly/…
core-preset-only-catches-shorteners-bundled = Hunasa tu huduma za kufupisha viungo zilizo kwenye orodha, pamoja na tovuti unazoongeza.
core-preset-also-block-these-domains = Zuia pia tovuti hizi
core-preset-one-per-line-bundled = Moja kwa kila mstari. Orodha ya huduma za kufupisha viungo ipo ndani tayari.
core-preset-never-flag-these-domains = Usizizuie kamwe tovuti hizi
core-preset-own-links-docs-anything = Viungo vyako, nyaraka, chochote unachokiamini.
core-preset-no-spam = Kuzuia Taka
core-preset-same-message-over-over = Ujumbe uleule tena na tena, kutoka akaunti moja au nyingi.
core-preset-same-pitch-twelve-times = Tangazo lilelile, mara kumi na mbili
core-preset-counts-shapes-not-words = Huangalia muundo, si maneno: kubadilisha herufi kubwa, alama au namba hakumsaidii mtuma taka.
core-preset-word-filter = Kichujio cha Maneno
core-preset-any-list-words-choose = Orodha yoyote ya maneno, na unaweza kuacha chaneli fulani.
core-preset-spoilers-slurs-scam-phrase = Spoiler, matusi, au maneno ya utapeli
core-preset-whole-words-default-filtering = Hutafuta neno zima, kwa hiyo kuchuja "art" hakugusi "start".
core-preset-allowed-these-channels = Inaruhusiwa kwenye chaneli hizi
core-preset-filter-ignores-these-channels = Kichujio hakiangalii chaneli hizi kabisa.
core-preset-mass-tagging-name = Kutaja Watu Wengi
core-preset-one-message-names-crowd = Ujumbe mmoja unaotaja umati, si mtu mmoja.
core-preset-post-tagging-twelve-people = Ujumbe unaotaja watu kumi na wawili kwa mara moja
core-preset-counts-distinct-people-per = Huhesabu watu tofauti kwa kila ujumbe: kumtaja mtu mmoja mara ishirini huhesabiwa mara moja.
core-preset-announcement-channels-where-tagging = Chaneli za matangazo, ambako kumtaja kila mtu ndiyo lengo.
core-preset-rate-limit = Kikomo cha Kasi
core-preset-too-many-messages-too = Jumbe nyingi mno kwa haraka kutoka akaunti moja, hata zikisema nini.
core-preset-twelve-messages-ten-seconds = Jumbe kumi na mbili ndani ya sekunde kumi
core-preset-counts-messages-not-content = Huhesabu jumbe, si maneno: mtu anayeandika haraka kwenye chaneli yenye shughuli anaweza kunaswa, kwa hiyo ijaribu kabla ya kuiwasha.
core-preset-start-from-scratch = Anza upya
core-preset-empty-policy-name-add = Sera tupu. Ipe jina, ongeza kanuni unazotaka, na uijaribu kabla haijaanza kazi.
core-preset-whatever-community-actually-needs = Chochote ambacho jumuiya hii inahitaji
core-preset-policy-no-rules-catches = Sera isiyo na kanuni hainasi chochote, na jaribio litakuonyesha hivyo.
core-preset-policy-name = Jina la sera
core-preset-what-will-see-list = Jina utakaloliona kwenye orodha.
core-preset-add-many-like-any = Ongeza nyingi upendavyo. Yoyote kati yao inatosha kumnasa mtu.
core-preset-these-channels-ignored-entirely = Chaneli hizi haziangaliwi kabisa.
core-preset-new-policy = Sera mpya
core-preset-words = Maneno
core-preset-patterns = Mifumo
core-preset-rules = Kanuni
core-preset-expressions = { $count ->
    [one] Mfumo { $count } hulinganishwa
   *[other] Mifumo { $count } hulinganishwa
} na kila ujumbe.
core-preset-hits = { $count ->
    [one] mara { $count }
   *[other] mara { $count }
}
core-preset-then = { $first }, kisha { $next }

core-policy-posted-same-message-other = Ameandika ujumbe uleule kama { $count ->
    [one] mwanachama mwingine { $count }
   *[other] wanachama wengine { $count }
}: “{ $quoted }”
core-policy-joined-burst = Amejiunga na kundi la watu { $count } kwa mara moja
core-policy-barely-posted = Hajaandika sana
core-policy-repeated-one-message-times = Amerudia ujumbe mmoja { $count ->
    [one] mara moja
   *[other] mara { $count }
}
core-policy-posted-flagged-link = Ametuma { $count ->
    [one] kiungo { $count } chenye shaka
   *[other] viungo { $count } vyenye shaka
}
core-policy-posted-flagged-link-s = Ametuma { $count ->
    [one] kiungo { $count } chenye shaka
   *[other] viungo { $count } vyenye shaka
}: { $domains }
core-policy-used-time = Ametumia { $name } { $count ->
    [one] (mara moja)
   *[other] (mara { $count })
}
core-policy-matched-rule = Amenaswa na kanuni { $rule }
core-policy-long-standing-member = Mwanachama wa muda mrefu
core-policy-sent-messages = Ametuma { $count ->
    [one] ujumbe { $count }
   *[other] jumbe { $count }
} ndani ya sekunde { $seconds }

core-raid-community-owner = Mmiliki wa jumuiya
core-raid-holds-role = Ana jukumu
core-raid-posted-same-message-other = Ameandika ujumbe uleule kama { $count ->
    [one] mwanachama mwingine { $count }
   *[other] wanachama wengine { $count }
}
core-raid-joined-last-24h = Amejiunga ndani ya saa 24 zilizopita
core-raid-never-posted = Hajawahi kuandika
core-raid-only-message = { $count ->
    [one] Ujumbe { $count } tu
   *[other] Jumbe { $count } tu
}
core-raid-repeats-one-message = Anarudia ujumbe mmoja
core-raid-long-standing-active-member = Mwanachama hai wa muda mrefu
core-raid-varied-conversation-history = Huandika mambo mbalimbali

core-community-svg-supported-community-icons = SVG haiwezi kuwa aikoni au bango la jumuiya
core-community-relay-stopped-answering = Relay imeacha kujibu
core-community-still-connecting-wait-moment = { $network } bado inaunganisha. Subiri kidogo kisha ujaribu tena.
core-community-none-community-relays-reachable = Hakuna relay ya jumuiya hii inayopatikana kwa { $network }.
core-community-no-relay-accepted-event = Hakuna relay iliyopokea
core-community-no-relay-accepted-the-event-within = Hakuna relay iliyopokea ndani ya sekunde { $seconds }
core-community-only-community-staff-hold = Ufunguo wa kuandika wa jumuiya hii uko kwa timu ya usimamizi tu; mwombe msimamizi akutumie tena jukumu lako
core-community-already-invite-link-labeled = Tayari una kiungo cha mwaliko kinachoitwa “{ $label }”. Chagua jina lingine.
core-community-needs-permission = Unahitaji ruhusa ya "{ $permission }" kwa hili: { $action }
core-community-category-needs-name = Kategoria inahitaji jina
core-community-holds-most-categories = Jumuiya haiwezi kuzidi kategoria { $max }
core-community-no-room-another-category = Hakuna nafasi ya kategoria nyingine
core-community-no-room-between-those = Hakuna nafasi kati ya kategoria hizo
core-community-no-room-between-those-channels = Hakuna nafasi kati ya chaneli hizo
core-community-category-sets-own-permissions = Kategoria hii ina ruhusa zake, kwa hiyo unahitaji ruhusa ya Kusimamia Majukumu ili kuweka chaneli ndani yake
core-community-duplicate-private-channel-read = Huwezi kutengeneza nakala ya chaneli ya faragha usiyoweza kuisoma
core-community-channel-permissions-set-above = Ruhusa za chaneli hii ziko juu ya majukumu yako, kwa hiyo ni aliye juu yako tu anayeweza kutengeneza nakala yake
core-community-channel-made-but-not = Chaneli imefunguliwa, lakini si kila kitu kilinakiliwa: { $error }
core-community-no-room-order-these = Hakuna nafasi ya kupanga hizi
core-community-making-channel-private-needs = Ili chaneli iwe ya faragha, jumuiya lazima iwe kwenye majukumu mapya
core-community-only-edit-private-channel = Unaweza kuhariri tu chaneli ya faragha unayoweza kuisoma
core-community-turn-view-channel-back = Washa tena “Kuona Chaneli” kwa kila mtu kabla ya kuifanya chaneli hii ya umma
core-community-channel-public-every-member = Chaneli ni ya umma: kila mwanachama tayari anaisoma
core-community-channel-is-public-every-member-already = Chaneli ni ya umma: kila mwanachama tayari anaisoma
core-community-not-authorized-manage-channel = Huna ruhusa ya kuamua nani aingie kwenye chaneli hii
core-community-channel-no-permission-less = Chaneli haina jukumu la kuingilia la kumpa mtu
core-community-channel-public-there-no = Chaneli ni ya umma: hakuna ruhusa ya kuondoa
core-community-owner-supreme-cannot-removed = Mmiliki hawezi kuondolewa
core-community-channel-access-role-not = Jukumu la kuingia kwenye chaneli hii halijafika bado; jaribu tena baada ya muda mfupi
core-community-we-hold-no-key = Hatuna ufunguo wa chaneli hii, kwa hiyo hatuwezi kuubadilisha
core-community-roster-read-whole-no = Orodha ya wanachama haikusomeka yote, kwa hiyo bado hakuna ufunguo wa chaneli uliobadilishwa
core-community-the-roster-couldn-t-be-read = Orodha ya wanachama haikusomeka yote, kwa hiyo bado hakuna ufunguo wa chaneli uliobadilishwa; Vector itajaribu tena yenyewe
core-community-too-many-invite-links = Viungo vyako vya mwaliko ni vingi mno kusawazishwa: batilisha baadhi, au subiri muda wake uishe
core-community-private-channel-key-not = Ufunguo wa chaneli hii ya faragha haujafika bado
core-community-copy-invite-list-read = Nakala moja ya orodha ya mialiko yako haikusomeka, kwa hiyo haijabadilishwa: { $error }
core-community-channel-pins-sealed-under = Jumbe zilizobandikwa kwenye chaneli hii zimefungwa kwa ufunguo ambao huna; ukibandika zitafutika
core-community-channel-already-holds-pins = Chaneli hii tayari ina jumbe { $max } zilizobandikwa; bandua mmoja kwanza
core-dm-already-holds-pins = Gumzo hili tayari lina jumbe { $max } zilizobandikwa. Bandua mmoja kwanza.
core-community-message-not-found-device = Ujumbe haupo kwenye historia ya kifaa hiki
core-community-message-wrap-no-longer = Ujumbe huu haupo tena kwenye relay za jumuiya hii
core-community-message-from-key-epoch = Ujumbe huo ni wa ufunguo wa zamani ambao kifaa hiki hakina tena
core-community-message-seal-form-cannot = Ujumbe wa aina hii hauwezi kubandikwa
core-community-message-proof-did-not = Uhalisi wa ujumbe huu haukuthibitika
core-community-message-from-root-epoch = Ujumbe huo ni wa ufunguo mkuu wa zamani ambao kifaa hiki hakina tena
core-community-no-invite-list-found = Hakuna orodha ya mialiko ya kubatilisha
core-community-control-plane-read-whole = Mipangilio ya jumuiya haikusomeka yote
core-community-invite-expired = Muda wa mwaliko huu umeisha
core-community-invite-link-been-revoked = Kiungo hiki cha mwaliko kimebatilishwa
core-community-invite-bundle-not-found = Mwaliko haupo kwenye relay
core-community-timed-out-here-until = Umezuiwa kwa muda hapa hadi { $time }
core-community-not-authorized-kick-member = Huna ruhusa ya kumtoa mwanachama huyu
core-community-only-time-out-members = Ukiwa na ruhusa ya "Kuwazuia Wanachama kwa Muda", unaweza kuwazuia tu walio chini yako
core-community-nickname-hold-line-breaks = Jina la utani haliwezi kuwa na mistari mipya au herufi za kudhibiti
core-community-nickname-most-characters = Jina la utani haliwezi kuzidi herufi { $max }
core-community-change-nickname-here = Huwezi kubadilisha jina lako la utani hapa
core-community-only-change-nicknames-members = Ukiwa na ruhusa ya "Kusimamia Majina ya Utani", unaweza kubadilisha tu majina ya walio chini yako
core-community-do-not-outrank-member = Huna cheo cha juu kuliko mwanachama huyu
core-community-rescuing-stranded-members-requires = Ili uwarudishe wanachama waliokwama, lazima uweze kubadilisha funguo (mmiliki au "Kupiga Marufuku Wanachama")
core-community-rescue-requires-split-community = Jumuiya hii haiko tayari kurudisha wanachama (huna ufunguo wake wa udhibiti)
core-community-dissolved-accepts-no-new = Jumuiya hii imevunjwa: hakuna hatua mpya za usimamizi zinazowezekana
core-community-hide-message-channel = Huwezi kuficha ujumbe huo kwenye chaneli hii
core-community-hide-system-channel = Huwezi kuficha jumbe za mfumo kwenye chaneli hii
core-community-only-owner-dissolve-community = Ni mmiliki tu anayeweza kuvunja jumuiya
core-community-been-dissolved-cannot-founded = Jumuiya hii imevunjwa; haiwezi kuanzishwa upya
core-community-founding-requires-ban-permission = Unahitaji ruhusa ya "Kupiga Marufuku Wanachama" na cheo cha juu kuliko kila anayeondolewa
core-community-control-plane-too-deep = Mipangilio ya jumuiya ni mirefu mno kusomwa yote sasa; tumesimama ili mwanachama yeyote asiachwe nyuma.
core-community-do-member = Huwezi kumfanyia mwanachama huyu hivyo
core-community-move-them-voice-channel = Mhamishie kwenye chaneli ya sauti
core-community-banned-from-community = Umepigwa marufuku kwenye jumuiya hii
core-community-fragment-would-not-open = Kipande kimoja hakikufunguka na huenda ndicho kipya zaidi, kwa hiyo hakuna kilichoandikwa
core-community-no-relay-we-write = Hakuna relay yako iliyojibu
core-community-hold-fragments-refusing-rewrite = Vimefika vipande { $count } tu kati ya { $total }, kwa hiyo orodha isiyosomwa yote haitaandikwa upya
core-community-tombstone-published-but-relays = Taarifa ya kuvunjwa ilitumwa lakini haipo kwenye relay
core-community-admin-rights-synced-device = Haki zako za usimamizi hazijafika kwenye kifaa hiki bado; fungua jumuiya upya kisha ujaribu tena
core-community-founded-mid-action-epoch = Funguo za jumuiya zilibadilishwa katikati ({ $old } -> { $new }); jaribu tena
core-community-hold-community-staff-write = Huna ufunguo wa kuandika wa timu ya usimamizi, kwa hiyo bado huwezi kumwingiza mtu kwenye timu
core-community-held-staff-write-key = Ufunguo wa kuandika wa timu ya usimamizi umeharibika; sawazisha upya kwanza
core-community-only-community-owner-grant = Ni mmiliki wa jumuiya tu anayeweza kutoa @admin
core-community-only-community-owner-revoke = Ni mmiliki wa jumuiya tu anayeweza kuondoa @admin
core-community-managing-roles-needs-manage = Unahitaji ruhusa ya "Kusimamia Majukumu"
core-community-role-current-state-could = Hali ya sasa ya jukumu hili haikupatikana; jaribu tena baada ya muda mfupi
core-community-holds-most-roles = Jumuiya haiwezi kuzidi majukumu { $max }
core-community-there-no-room-beneath = Hakuna nafasi ya jukumu jipya chini ya lako; panga majukumu upya kwanza
core-community-give-role-permissions-hold = Huwezi kulipa jukumu ruhusa ambazo huna
core-community-only-edit-roles-beneath = Unaweza kuhariri tu majukumu yaliyo chini ya lako
core-community-role-channel-changed-once = Chaneli ya jukumu haiwezi kubadilishwa jukumu likishaundwa
core-community-move-permissions-hold = Huwezi kuhamisha "{ $role }": lina ruhusa ambazo huna
core-community-still-uses-legacy-roster = Jumuiya hii bado inatumia majukumu ya zamani
core-community-roles-read-try-again = Majukumu ya jumuiya hayakusomeka; jaribu tena
core-community-no-room-left-bottom = Hakuna nafasi iliyobaki chini; panga upya majukumu kwanza
core-community-only-move-roles-beneath = Unaweza kuhamisha tu majukumu yaliyo chini ya lako, hadi mahali chini ya lako
core-community-no-room-between-those-roles-move = Hakuna nafasi kati ya majukumu hayo; sogeza la jirani kwanza
core-community-moving-there-would-take = "{ $role }" likienda huko, litaondolewa kwa wanachama ambao huwezi kuwarudishia
core-community-only-delete-roles-beneath = Unaweza kufuta tu majukumu yaliyo chini ya lako
core-community-give-everyone-permissions-hold = Huwezi kumpa kila mtu ruhusa ambazo huna
core-community-only-channel-permissions-set = Ni ruhusa za chaneli tu zinazoweza kuwekwa chaneli kwa chaneli
core-community-no-such-channel-category = Hakuna chaneli au kategoria kama hiyo
core-community-owner-holds-every-permission = Mmiliki ana kila ruhusa kila mahali
core-community-only-set-permissions-hold = Unaweza kuweka tu ruhusa ulizo nazo, kwa majukumu na wanachama walio chini yako
core-community-syncing-swaps-permissions-set = Kusawazisha kutabadilisha ruhusa ambazo huwezi kuweka; mwombe anayeweza
core-community-change-who-see-private = Huwezi kubadilisha nani aione chaneli hii ya faragha: wewe mwenyewe huwezi kuingia.
core-community-device-hold-channel-key = Kifaa hiki hakina ufunguo wa chaneli hiyo
core-community-active-signer-account = Programu ya kutia saini iliyopo si ya akaunti hii
core-community-roster-read-whole-no-key-delivered = Orodha ya wanachama haikusomeka yote; hakuna ufunguo uliotumwa
core-community-only-owner-moves-community = Ni mmiliki tu anayeweza kuhamishia jumuiya kwenye majukumu mapya
core-community-already-uses-new-roles = Jumuiya hii tayari inatumia majukumu mapya
core-community-moves-new-roles-most = Ili ihamie majukumu mapya, jumuiya isizidi chaneli { $max }
core-community-too-many-roles-carry = Majukumu ni mengi mno kuhamishwa
core-community-the-control-plane-couldn-t-be = Mipangilio ya jumuiya haikusomeka yote; hakuna kilichobadilika
core-community-member-holds-permissions-their = Mwanachama huyu ana ruhusa ambazo huna, kwa hiyo maamuzi yake hayawezi kuhifadhiwa; mwombe aliye nazo
core-community-member-decided-more-than = Maamuzi ya mwanachama huyu ni mengi mno kwa rekodi moja; hakuna kilichobadilika
core-community-member-earlier-record-being = Rekodi ya awali ya mwanachama huyu haipatikani; hakuna kilichobadilika, jaribu tena baada ya muda mfupi
core-community-only-owner-sets-owner = Ni mmiliki tu anayeweza kuweka majukumu ya mmiliki
core-community-owner-holds-roles-only = Mmiliki huwa na majukumu kwenye mfumo mpya wa majukumu tu
core-community-only-change-roles-members = Unaweza kubadilisha tu majukumu ya wanachama walio chini yako
core-community-grant-beneath-own-role = Huwezi kutoa "{ $role }": haliko chini ya jukumu lako
core-community-remove-beneath-own-role = Huwezi kuondoa "{ $role }": haliko chini ya jukumu lako
core-community-member-holds-most-roles = Mwanachama hawezi kuzidi majukumu { $max }
core-community-give-opens-access-someone = Huwezi kutoa { $what }: inafungua { $channels } ambako wewe huwezi kuingia. Mwombe anayeweza, au pata ruhusa kwanza.
core-community-member-current-grant-could = Majukumu ya sasa ya mwanachama huyu hayakupatikana; jaribu tena baada ya muda mfupi
core-community-editing-banlist-needs-ban = Unahitaji ruhusa ya "Kupiga Marufuku Wanachama" ili ubadilishe orodha ya marufuku
core-community-you-do-not-outrank-a-member = Kuna mwanachama kwenye marufuku hii ambaye huna cheo cha juu kumliko
core-community-private-channel-details-sealed = Maelezo ya chaneli hii ya faragha yamefungwa kwa ufunguo ambao kifaa hiki hakina
core-community-history-read-full-try = Historia ya jumuiya hii haikusomeka yote; jaribu tena baada ya muda mfupi

core-move-relay-address = { $address } si anwani ya relay
core-move-community-needs-least-one = Jumuiya inahitaji angalau relay moja
core-move-community-lists-most-relays = Jumuiya haiwezi kuzidi relay { $max }
core-move-answer = { $relay } haikujibu
core-move-account-changed-during-move = Akaunti ilibadilishwa wakati wa kuhama
core-move-accept-which-concord-community = { $relay } haikubali { $what }, ambayo jumuiya ya Concord inahitaji, kwa hiyo hakuna kilichobadilika. Ilisema: { $error }
core-move-rate-limiting-check-relay = Relay iliwekea ukaguzi kikomo cha kasi. Relay inayotupa ilichokipokea ikielemewa ingepoteza jumbe za jumuiya hii.
core-move-said-saved-test-but = { $relay } ilisema imehifadhi { $what } ya majaribio lakini haiirudishi, kwa hiyo hakuna kilichobadilika.{ $load }
core-move-only-reached-over-device = { $relay } hufikiwa kwa { $kind } tu, na kifaa hiki hakitumii { $kind } sasa. Haikuweza kukaguliwa, kwa hiyo hakuna kilichobadilika.
core-move-checking = Inakagua { $relay }
core-move-checking-relays = Inakagua { $count ->
    [one] relay { $count }
   *[other] relay { $count }
}
core-move-copying-message-history-far = Inanakili historia ya jumbe ({ $count } hadi sasa)
core-move-refused-some-message-history = { $relay } ilikataa sehemu ya historia ya jumbe ({ $error })
core-move-catching-up-anything-posted = Inachukua yaliyoandikwa wakati huo
core-move-channel-histories-read-whole = { $count ->
    [one] Historia ya chaneli { $count }
   *[other] Historia za chaneli { $count }
} haikusomeka yote kutoka relay za zamani, kwa hiyo baadhi ya jumbe za zamani zinaweza kukosekana kwenye mpya
core-move-reading-community-from-relays = Inasoma jumuiya kutoka kwenye relay zake
core-move-none-relays-could-read = Hakuna relay yake iliyosomeka
core-move-read-end = { $relay } haikusomeka hadi mwisho
core-move-read-whole = Haikusomeka yote
core-move-community-rules-read-full = Kanuni za jumuiya hii hazikusomeka zote ({ $error }), kwa hiyo hakuna kilichobadilika.
core-move-parts-community-history-read = { $count ->
    [one] Sehemu { $count } ya historia ya jumuiya haikusomeka
   *[other] Sehemu { $count } za historia ya jumuiya hazikusomeka
} kutoka relay zake za zamani
core-move-copying-community-structure = Inanakili muundo wa jumuiya
core-move-accept-all-community-events = { $relay } haikupokea vyote vya jumuiya, kwa hiyo hakuna kilichobadilika. Ilisema: { $error }
core-move-confirming-holds = Inahakikisha { $relay } inavyo vyote
core-move-accepted-community-events-but = { $relay } ilipokea vyote vya jumuiya lakini hairudishi vyote, kwa hiyo hakuna kilichobadilika.
core-move-announcing-move = Inatangaza kuhama
core-move-community-no-longer-held = Jumuiya hii haipo tena kwenye kifaa hiki
core-move-community-relays-changed-while = Relay za jumuiya zilibadilika wakati wa kuhama, kwa hiyo hakuna kilichotangazwa; jaribu tena
core-move-none-current-relays-took = Hakuna relay ya sasa iliyopokea tangazo. Wanachama wasingejua kuhusu kuhama, kwa hiyo hakuna kilichobadilika ({ $error })
core-move-take-announcement = { $relay } haikupokea tangazo ({ $error })
core-move-updating-community-list = Inasasisha orodha ya jumuiya zako

core-channel-join-calls-channel = Huwezi kujiunga na simu kwenye chaneli hii
core-channel-only-channel-writers-post = Ni wanaoruhusiwa kuandika tu wanaoweza kuandika kwenye chaneli hii

core-crypto-account-changed-before-write = Akaunti ilibadilika kabla ya kuhifadhi; ufunguo wake umeshafungwa
core-crypto-decryption-failed-wrong-key = Imeshindwa kufumbua (ufunguo si sahihi au data imeharibika)
core-crypto-account-key-derivation-from = Ufunguo wa akaunti hii umetengenezwa na Vector mpya zaidi; sasisha ili uifungue
core-crypto-account-key-derivation-record = Rekodi ya ufunguo wa akaunti hii imeharibika
core-crypto-account-encryption-changed-while = Usimbaji fiche wa akaunti hii ulibadilika wakati wa kufungua; weka PIN yako tena
core-crypto-incorrect-password = Nenosiri si sahihi
core-crypto-encryption-failed = Imeshindwa kusimba: { $error }
core-crypto-file-too-large-encrypt = Faili ni kubwa mno kwa kiambatisho kimoja (zaidi ya GiB 64)
core-crypto-refusing-download-name-outside = Jina la faili linaelekea nje ya folda ya vipakuliwa, kwa hiyo limekataliwa
core-crypto-file-changed-while-being = Faili ilibadilika wakati ikitumwa. Iambatishe tena ili kuituma.

core-delete-account-changed-before-deletion = Akaunti ilibadilika kabla ya kufuta kutiwa saini

core-emoji-pack-not-found-any = Pakiti haipo kwenye relay yoyote
core-emoji-equip-most-packs-remove = Unaweza kuwa na pakiti { $max } mwisho. Ondoa moja ili uongeze nyingine.
core-emoji-pack-hold-most-emojis = Pakiti haiwezi kuzidi emoji { $max }.
core-emoji-cannot-delete-pack-own = Huwezi kufuta pakiti isiyo yako
core-emoji-account-swapped-during-reorder = Akaunti ilibadilishwa wakati wa kupanga, kwa hiyo imesitishwa

core-send-too-large-send-once = Ni kubwa mno kutumwa: { $size } baada ya kusimbwa, na relay hupokea hadi KB 64
core-send-read-file = Faili haikusomeka: { $error }
core-send-upload-failed = Imeshindwa kupakia:
core-send-upload-failed-error = Imeshindwa kupakia: { $error }
core-send-no-relay-accepted-message = Hakuna relay iliyopokea ujumbe.
core-send-failed-send-dm-after = Ujumbe wa faragha haukutumwa baada ya majaribio { $max } (hakuna relay iliyoupokea)
core-send-invalid-npub = npub si sahihi: { $error }

core-i2p-service-port-i2p-sam = Huduma kwenye mlango { $port } si SAM ya I2P.
core-i2p-sam-port = SAM { $version } kwenye mlango { $port }
core-i2p-not-answering = Haijibu
core-i2p-building = Inajenga… sekunde { $seconds }
core-i2p-off-i2p-only = Imezimwa (I2P Tu)
core-i2p-no-outproxy-answering = Hakuna outproxy inayojibu
core-i2p-through = Kupitia { $name }
core-i2p-not-used-yet = Haijatumika bado
core-i2p-reach-i2p-router-127 = Kipanga njia chako cha I2P hakipatikani kwenye 127.0.0.1:{ $port }.
core-i2p-router-open-session = Kipanga njia chako hakikufungua kipindi: { $error }
core-i2p-lost-i2p-session-reconnecting = Kipindi cha I2P kimepotea. Inaunganisha tena.
core-i2p-refused-port = Imekataa mlango { $port } ({ $code })
core-i2p-busy = Ina shughuli ({ $code })
core-i2p-router-closed-session = Kipanga njia kilifunga kipindi
core-i2p-router-closed-connection = Kipanga njia kilifunga muunganisho
core-i2p-no-router-answered-port = Hakuna kipanga njia kilichojibu kwenye mlango { $port }
core-i2p-found-router-sam = Kipanga njia kimepatikana. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Hakuna kipanga njia kilichojibu kwenye mlango huu.
core-i2p-port-sam-bridge = Mlango huu si wa SAM.
core-i2p-router-asks-sam-username = Kipanga njia chako kinaomba jina la mtumiaji na nenosiri la SAM.
core-i2p-router-turned-down-sam = Kipanga njia chako kimekataa jina la mtumiaji au nenosiri la SAM.
core-i2p-router-sam-too-old = SAM ya kipanga njia chako ni ya zamani mno. Vector inahitaji 3.2 au mpya zaidi.
core-i2p-router-speaks-sam-vector = Kipanga njia chako kinatumia SAM { $version }. Vector inahitaji 3.2 au mpya zaidi.
core-i2p-looking = Inatafuta…
core-i2p-tunnels = Vichuguu
core-i2p-ready = Tayari
core-i2p-waiting = Inasubiri…

core-image-svg-images-supported-use = Picha za SVG hazitumiki; tumia PNG, JPEG, GIF au WebP
core-image-not-image-vector-read = Si picha ambayo Vector inaweza kuisoma (PNG, JPEG, GIF au WebP)
core-image-read-strip-metadata = { $format } hii haikusomeka ili kuondoa maelezo yaliyofichwa ndani yake
core-image-x-too-many-pixels = Picha hii ni { $width }x{ $height }: pikseli ni nyingi mno kuiandaa upya
core-image-brought-under-kb = Picha hii haiwezi kupunguzwa chini ya KB { $size }
core-image-gif-declares-x-canvas = GIF hii ina ukubwa wa { $width }x{ $height }; mwisho ni 4096x4096

core-inbox-i2p-only-their-inbox = "I2P Tu" imewashwa, kwa hiyo relay zake za kikasha zimezimwa.
core-inbox-their-inbox-relays-only = Relay zake za kikasha hufikiwa kwa { $network } tu.
core-inbox-none-their-inbox-relays = Hakuna relay yake ya kikasha inayopatikana kwenye mtandao huu.
core-inbox-i2p-only-vector-find = "I2P Tu" imewashwa, kwa hiyo Vector haiwezi kupata relay zake za kikasha.
core-inbox-vector-find-their-inbox = Vector haiwezi kupata relay zake za kikasha kwenye mtandao huu.

core-app-dms-no-per-message = Jumbe za faragha haziwezi kuwekewa muda mmoja mmoja
core-app-only-own-author-withdraw = Ni aliyeitikia tu anayeweza kuondoa mwitikio wake
core-app-empty-image-file = Faili ya picha ni tupu
core-app-no-blossom-servers-configured = Hakuna seva za Blossom zilizowekwa
core-app-not-vector-invite-link = Si kiungo cha mwaliko cha Vector
core-app-community-been-dissolved-invite = Jumuiya hii imevunjwa: mwaliko umeondolewa
core-app-npub-hex-pubkey = { $bot } si npub wala pubkey ya hex
core-app-empty-file = Faili ni tupu
core-app-community-been-dissolved = Jumuiya hii imevunjwa
core-app-reacted-message-not-found = Ujumbe ulioitikiwa haupo
core-app-message-not-found-already = Ujumbe haupo (huenda umefutwa?)
core-app-no-such-channel-community = Hakuna chaneli kama hiyo katika jumuiya hii
core-app-private-channel-no-key = Chaneli hii ya faragha bado haina ufunguo (unasubiriwa)
core-app-moderation-tools-require-concord = Zana za usimamizi zinahitaji jumuiya ya Concord v2
core-app-policies-require-concord-v2 = Sera zinahitaji jumuiya ya Concord v2
core-app-policy-exceeds-maximum-document = Sera ni ndefu mno
core-app-none-relays-answered = Hakuna relay yako iliyojibu
core-app-founding-requires-concord-v2 = Kuanzisha upya kunahitaji jumuiya ya Concord v2
core-app-kicking-requires-concord-v2 = Kuondoa mwanachama kunahitaji jumuiya ya Concord v2
core-app-pins-only-available-concord = Kubandika kunapatikana tu kwenye jumuiya za Concord v2
core-app-message-not-pinned = Ujumbe huo haujabandikwa
core-app-pin-carries-no-attachment = Kilichobandikwa hiki hakina kiambatisho
core-app-roles-need-concord-v2 = Majukumu yanahitaji jumuiya ya Concord v2
core-app-new-roles-channel-access = Kwenye majukumu mapya, nani aingie huwekwa kwenye chaneli yenyewe
core-app-needs-concord-v2-community = Hili linahitaji jumuiya ya Concord v2
core-app-rescuing-requires-concord-v2 = Kuokoa kunahitaji jumuiya ya Concord v2
core-app-community-image-url-refused = Anwani ya picha ya jumuiya imekataliwa: { $error }
core-app-community-image-too-large = Picha ya jumuiya ni kubwa mno
core-app-community-image-failed-integrity = Picha ya jumuiya imeharibika au imebadilishwa
core-app-relay-address = { $relay } si anwani ya relay
core-app-voice-relay-https-address = { $relay }: relay ya sauti ni anwani ya https://
core-app-most-voice-relays = Mwisho relay { $max } za sauti
core-app-join-leave-messages-go = Jumbe za wanaojiunga na kuondoka huenda kwenye chaneli ya gumzo
core-app-new-members-start-public = Wanachama wapya huanzia kwenye chaneli ya umma ya gumzo au jukwaa
core-app-send-uncompressed-share = { $error }; itume bila kubana ili iende kama ilivyo
core-app-invalid-nsec = nsec si sahihi: { $error }

core-media-file-changed-while-being = Faili ilibadilika wakati ikihamishiwa ndani
core-media-keep-file = Imeshindwa kuweka faili: { $error }

core-net-only-http-urls-allowed = Ni viungo vya HTTP(S) tu vinavyoruhusiwa
core-net-private-internal-ip-addresses = Anwani za IP za mtandao wa ndani haziruhusiwi
core-net-local-hostnames-not-allowed = Majina ya mtandao wa ndani hayaruhusiwi
core-net-vector-open-local-proxy = Vector haikuweza kufungua proksi yake ya ndani.
core-net-network-changed = Mtandao ulibadilika.

core-embed-not-post-article-video = Hiki si chapisho, makala wala video
core-embed-not-found-any-relay = Haijapatikana kwenye relay yoyote
core-embed-repost-say-what-reposted = Hili limesambaza chapisho, lakini halisemi lipi
core-embed-reposted-post-wasn-found = Chapisho lililosambazwa halikupatikana
core-embed-unsupported-nostr-event-kind = Aina hii ya Nostr haitumiki (aina { $kind })

core-notify-sent-message = Ametuma ujumbe
core-notify-sent-you-a-message = Amekutumia ujumbe
core-notify-new-message = Ujumbe mpya
core-notify-received-message = Umepokea ujumbe

core-pins-pin-up-chats-unpin = Unaweza kubandika gumzo { $max } mwisho; bandua moja kwanza
core-pins-chat-not-pinned = Gumzo hilo halijabandikwa

core-profile-relays-one-vector-read = Vector haikuweza kusoma wasifu wako kwenye relay, kwa hiyo umeachwa kama ulivyo
core-profile-find-profile-relays = Imeshindwa kupata wasifu wako kwenye relay zako
core-profile-read-profile-from-relays = Imeshindwa kusoma wasifu wako kutoka kwenye relay zako

core-rail-arranged-newer-version-vector = Safu hii ilipangwa na Vector mpya zaidi
core-rail-holds-most-folders = Safu haiwezi kuzidi folda { $max }
core-rail-no-such-folder = Hakuna folda kama hiyo
core-rail-no-such-row = Hakuna mstari kama huo
core-rail-no-such-community = Hakuna jumuiya kama hiyo

core-download-file-exceeds-maximum-download = Faili inazidi ukubwa unaoruhusiwa kupakua
core-download-cancelled = Upakuaji umeghairiwa
core-download-failed-prepare-download = Imeshindwa kuandaa upakuaji
core-download-failed-save-download = Imeshindwa kuhifadhi upakuaji

core-expiry-message-already-expired = Muda wa ujumbe huo tayari umeisha

core-signer-network-changed-try-again = Mtandao ulibadilika. Jaribu tena.
core-signer-connected-yet = Programu yako ya kutia saini bado haijaunganishwa.
core-signer-invalid-bunker-url = Anwani ya bunker si sahihi: { $error }

core-start-pinned = Hicho hakiwezi kubandikwa
core-start-pins-were-arranged-newer = Ulivyobandika vilipangwa na Vector mpya zaidi; sasisha ili uvibadilishe
core-start-holds-up-pins = Menyu Kuu haiwezi kuzidi vitu { $max }

core-sync-archive-full-chats = Kumbukumbu imejaa (gumzo { $max })
core-sync-still-syncing-settings-try = Bado inasawazisha mipangilio yako, jaribu tena baada ya muda mfupi
core-sync-list-full-would-no = Orodha hii imejaa

core-tor-exit-timed-out-reaching = Njia ya kutokea ya Tor ilichelewa kufikia seva hii.
core-tor-timed-out-building-path = Tor ilichelewa kujenga njia. Jaribu tena.
core-tor-server-refused-connection-from = Seva hii ilikataa muunganisho kutoka Tor.
core-tor-no-tor-exit-allows = Hakuna njia ya kutokea ya Tor inayoruhusu mlango huu.
core-tor-exit-find-server = Njia ya kutokea ya Tor haikuweza kupata seva hii.
core-tor-exit-reach-server = Njia ya kutokea ya Tor haikuweza kufikia seva hii.
core-tor-server-closed-connection = Seva hii ilifunga muunganisho.
core-tor-relays-busy-try-again = Relay za Tor zina shughuli nyingi. Jaribu tena.
core-tor-onion-service-found = Huduma hii ya onion haijulikani.
core-tor-onion-service-online-right = Huduma hii ya onion haipo hewani sasa.
core-tor-reach-onion-service = Imeshindwa kufikia huduma hii ya onion.
core-tor-onion-service-answered-incorrectly = Huduma hii ya onion ilijibu vibaya.
core-tor-onion-service-needs-key = Huduma hii ya onion inahitaji ufunguo ambao Vector haina.
core-tor-onion-address-valid = Anwani hiyo ya onion si sahihi.
core-tor-reach-server = Tor haikuweza kufikia seva hii.
core-tor-needs-data-directories = Tor inahitaji folda zake za data.
core-tor-timed-out-after = Tor haikujibu ndani ya sekunde { $seconds }.
core-tor-closed-connection = Tor ilifunga muunganisho.
core-tor-program-port-tor = Programu iliyo kwenye mlango huu si Tor.
core-tor-refused-vector-connection = Tor ilikataa muunganisho wa Vector.
core-tor-answered-incorrectly = Tor ilijibu vibaya.
core-tor-exit-policy-refused-connection = Njia ya kutokea ya Tor hairuhusu muunganisho huu.
core-tor-exit-reach-server-network = Njia ya kutokea ya Tor haikuweza kufikia mtandao wa seva hii.
core-tor-onion-service-descriptor-invalid = Maelezo ya huduma hii ya onion si sahihi.
core-tor-waiting-tor-port-open = Inasubiri Tor kwenye mlango { $port }. Fungua Tor Browser au anzisha tor.
core-tor-waiting-tor-open-tor = Inasubiri Tor. Fungua Tor Browser au anzisha tor.
core-tor-vector-built-without-tor = Toleo hili la Vector halina Tor (`tor`).
core-tor-install-via-brew-install = Sakinisha kwa `brew install obfs4proxy`.
core-tor-install-via-apt-install = Sakinisha kwa `apt install obfs4proxy` (au programu ya kusakinisha ya distro yako).
core-tor-download-obfs4proxy-exe-from = Pakua `obfs4proxy.exe` kutoka torproject.org kisha uiongeze kwenye PATH.
core-tor-obfs4-supported-android-yet = Obfs4 bado haifanyi kazi kwenye Android.
core-tor-install-obfs4proxy-platform-add = Sakinisha `obfs4proxy` ya mfumo wako kisha uiongeze kwenye PATH.
core-tor-obfs4-bridges-configured-but = Umeweka madaraja ya obfs4 lakini `obfs4proxy` (au `lyrebird`) haipo. { $hint }
core-tor-not-running = Tor haifanyi kazi

core-transfer-code-look-right-number = Msimbo huo si sahihi. Ni namba na maneno matatu, kama 7-orbit-lemon-stage.
core-transfer-one-code-words-check = "{ $word }" si moja ya maneno ya msimbo. Angalia tahajia.
core-transfer-account-no-key-device = Kifaa hiki hakina ufunguo wa akaunti hii wa kuhamisha
core-transfer-newer-transfer-replaced-one = Uhamisho mpya zaidi umechukua nafasi ya huu
core-transfer-no-transfer-running = Hakuna uhamisho unaoendelea
core-transfer-codes-match-check-code = Misimbo haikulingana. Angalia msimbo kisha ujaribu tena.
core-transfer-another-device-tried-use = Kifaa kingine kilijaribu kutumia msimbo huu, kwa hiyo uhamisho ulisimama. Anza tena kwa msimbo mpya.
core-transfer-both-devices-signed-new = Vifaa vyote viwili tayari vina akaunti. Kwenye kifaa kipya, chagua Ingia kwa Kifaa Kingine kwenye skrini ya kuingia.
core-transfer-neither-device-signed-signed = Hakuna kifaa chenye akaunti kati ya hivi viwili. Kwenye kifaa chenye akaunti yako, fungua Mipangilio kisha uchague Ingia Kwenye Kifaa Kingine.
core-transfer-other-device-running-different = Kifaa kingine kinatumia toleo tofauti la Vector. Sasisha vyote viwili kisha ujaribu tena.
core-transfer-declined-other-device = Umekataa uhamisho kwenye kifaa chako kingine.
core-transfer-account-arrive-intact-nothing = Akaunti haikufika ikiwa kamili, kwa hiyo hakuna kilichohifadhiwa. Jaribu tena.
core-transfer-number-entered-wrong-too = Namba imekosewa mara nyingi mno. Anza upya.
core-transfer-something-went-wrong-between = Kuna tatizo kati ya vifaa hivi viwili. Jaribu tena.
core-transfer-both-devices-same-side = Vifaa vyote viwili viko upande mmoja. Kimoja kiwe na akaunti, na kingine kiwe kipya.
core-transfer-the-number-was-entered-wrong-too = Namba imekosewa mara nyingi mno kwenye kifaa chako kingine. Anza upya.
core-transfer-other-device-stopped-waiting = Kifaa chako kingine kimeacha kusubiri. Anza upya.
core-transfer-cancelled-other-device = Uhamisho umeghairiwa kwenye kifaa chako kingine.
core-transfer-lost-connection-relays-check = Muunganisho na relay umekatika. Angalia mtandao wako na uhakikishe saa ya kifaa iko sahihi.
core-transfer-nothing-happened-while-transfer = Hakuna kilichoendelea kwa muda, kwa hiyo uhamisho umesimama. Anza upya ukiwa tayari.
core-transfer-code-expired-start-again = Muda wa msimbo umeisha. Anza upya upate mwingine.
core-transfer-reach-relays-check-connection = Relay hazipatikani. Angalia mtandao wako kisha ujaribu tena.

core-network-valid-server-address = Anwani hiyo ya seva si sahihi.
core-network-enter-b32-i2p-address = Andika anwani ya .b32.i2p.
core-network-enter-onion-address = Andika anwani ya .onion.
core-network-addresses-supported-yet = Anwani za { $kind } bado hazitumiki.
core-network-already-running = Kuna mtandao unaoendelea tayari.
core-network-add-up-8-outproxies = Mwisho outproxy 8.
core-network-enter-name-up-32 = Andika jina lisilozidi herufi 32.
core-network-enter-b32-i2p-i2p = Andika anwani ya .b32.i2p au .i2p.
core-network-outproxy-already-list = Outproxy hii tayari ipo kwenye orodha.
core-network-keep-one-outproxy-turn = Acha angalau outproxy moja ikiwa imewashwa, au washa I2P Tu.
core-network-save-applies-until-vector = Haikuhifadhiwa. Itatumika hadi Vector ianze upya.
core-network-vector-still-connecting = Vector bado inaunganisha.
core-network-still-connecting = { $network } bado inaunganisha.
core-network-cant-reach-tor = Tor haipatikani kwenye 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Jina hili la I2P halipo kwenye kitabu cha anwani cha kipanga njia chako. Tumia anwani yake ya .b32.i2p.
core-network-i2p-address-online-right = Anwani hii ya I2P haipo hewani kwa sasa.
core-network-outproxy-reach-server = Outproxy ya { $name } imeshindwa kufikia seva hii.
core-network-no-outproxy-here-allows = Hakuna outproxy hapa inayoruhusu mlango { $port }.
core-network-timed-out = Muda umeisha.
core-network-use-wss-ws-i2p = Tumia wss://, au ws:// kwa anwani ya .i2p au .onion.
core-network-relay-url-must-include = Anwani ya relay lazima iwe na jina la seva
core-network-server-only-reachable-over = Seva hii hufikiwa kwa { $network } tu.
core-network-vector-reach-addresses-yet = Vector bado haiwezi kufikia anwani za { $network }.
core-network-i2p-only-server-off = "I2P Tu" imewashwa, kwa hiyo seva hii imezimwa.
core-network-i2p-reach-bare-ip = I2P haiwezi kufikia anwani ya IP.
core-network-local-addresses-reachable-over = Anwani za mtandao wa ndani hazifikiwi kwa I2P.
core-network-blocked = Imezuiwa: { $detail }
core-network-inside = Ndani ya { $network }
core-network-through-onion-address = Kupitia anwani yake ya onion
core-network-through-i2p-address = Kupitia anwani yake ya I2P
core-network-through-tor = Kupitia Tor
core-network-through-outproxy = Kupitia outproxy ya { $name }
core-network-through-an-outproxy = Kupitia outproxy
core-network-build-include = Toleo hili la Vector halina { $network }.
core-network-look-up-i2p-only = Haiwezi kutafutwa wakati "I2P Tu" imewashwa.
core-network-relay-no-onion-address = Relay hii haijataja anwani ya onion.
core-network-relay-no-i2p-address = Relay hii haijataja anwani ya I2P.
core-network-relay-onion-address = Relay hii imetaja anwani ya onion.
core-network-relay-i2p-address = Relay hii imetaja anwani ya I2P.
core-network-checked-serves = Imekaguliwa. Ni ya { $host }.
core-network-address-serve-vector-use = Anwani hii si ya { $host }. Vector haitaitumia.
core-network-connect-check-address = Unganisha { $network } ili ukague anwani hii.
core-network-server-no-onion-address = Seva hii bado haina anwani ya onion.
core-network-server-no-i2p-address = Seva hii bado haina anwani ya I2P.
core-network-cancelled = Imeghairiwa.

core-wallpaper-image-too-large-mb = Picha ni kubwa mno (MB { $size }). Mandhari haiwezi kuzidi MB { $max }.
core-wallpaper-wallpapers-must-image-files = Mandhari lazima iwe faili ya picha.
core-wallpaper-svg-too-complex-use = SVG hiyo ina mengi mno, haifai kuwa mandhari.
core-wallpaper-no-wallpaper-preview-publish = Hakuna mandhari ya kutuma. Chagua picha kwanza.
core-wallpaper-upload-failed = Imeshindwa kupakia mandhari: { $error }
core-wallpaper-send-wallpaper-check-relays = Mandhari haijatumwa. Hakikisha relay mnazotumia wote wawili zinapatikana, kisha ujaribu tena. ({ $error })
core-wallpaper-download-failed = Imeshindwa kupakua mandhari: { $error }
core-wallpaper-remove-wallpaper-check-relays = Mandhari haijaondolewa. Hakikisha relay mnazotumia wote wawili zinapatikana, kisha ujaribu tena. ({ $error })

core-permission-read-clipboard = Kusoma Ulichonakili
core-permission-write-clipboard = Kunakili Maandishi
core-permission-autoplay-media = Kucheza Media Yenyewe
core-permission-screen-capture = Kurekodi Skrini
core-permission-midi-devices = Vifaa vya MIDI
core-permission-keep-screen = Kuzuia Skrini Isizime
core-permission-speaker-selection = Kuchagua Spika
core-permission-light-sensor = Kihisi Mwanga
core-permission-access-microphone-voice-chat = Kutumia maikrofoni yako kwa mazungumzo ya sauti au kurekodi
core-permission-access-camera-video-calls = Kutumia kamera yako kwa simu za video au picha
core-permission-access-device-location = Kujua kifaa chako kiko wapi
core-permission-read-text-from-clipboard = Kusoma maandishi uliyonakili
core-permission-copy-text-clipboard = Kukunakilia maandishi
core-permission-enter-fullscreen-mode = Kujaza skrini nzima
core-permission-automatically-play-audio-video = Kucheza sauti na video bila kukuuliza
core-permission-capture-screen-window = Kurekodi skrini au dirisha lako
core-permission-connect-midi-instruments-controllers = Kuunganisha ala na vifaa vya MIDI
core-permission-play-video-floating-window = Kucheza video kwenye dirisha linaloelea
core-permission-prevent-screen-from-sleeping = Kuzuia skrini yako isijizime
core-permission-choose-which-speaker-use = Kuchagua spika ya kutoa sauti
core-permission-detect-device-acceleration-movement = Kutambua mwendo wa kifaa
core-permission-detect-device-rotation-orientation = Kutambua kifaa kimeelekea wapi
core-permission-access-compass-magnetic-field = Kusoma dira na usumaku
core-permission-detect-ambient-light-levels = Kutambua kiasi cha mwanga uliopo
core-permission-connect-bluetooth-devices = Kuunganisha vifaa vya Bluetooth
core-permission-camera = Kamera
core-permission-location = Mahali Ulipo
core-permission-fullscreen = Skrini Nzima
core-permission-accelerometer = Kipima kasi
core-permission-gyroscope = Kihisi mzunguko
core-permission-magnetometer = Kihisi sumaku
core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = App ID ya programu haibadiliki
core-miniapp-only-publisher-edit-listing = Ni aliyechapisha programu hii tu anayeweza kuihariri
core-miniapp-realtime-unavailable = Muunganisho wa papo hapo haupatikani: { $error }
core-miniapp-not-community-channel = Si chaneli ya Jumuiya
core-miniapp-invalid-mini-app = Programu Ndogo si sahihi: { $error }
core-miniapp-invalid-manifest-too-large = Manifest si sahihi: ni kubwa mno
core-miniapp-invalid-manifest = Manifest si sahihi: { $error }
core-search-prepare-failed = Imeshindwa kuandaa utafutaji: { $error }
core-search-query-failed = Imeshindwa kutafuta: { $error }
core-signer-not-answering = Programu yako ya kutia saini haijibu. Hakikisha imefunguliwa na iko mtandaoni.
core-signer-undecided = Programu yako ya kutia saini haikupata jibu kwa wakati. Idhinisha ombi humo, kisha ujaribu tena.
core-signer-relays-unreachable = Imeshindikana kufikia relay yoyote ya programu yako ya kutia saini. Angalia muunganisho wako.
core-signer-declined = Programu yako ya kutia saini imekataa hili.
core-signer-dismissed = Programu yako ya kutia saini ilifungwa kabla haijajibu.
core-signer-needs-foreground = Programu yako ya kutia saini inahitaji idhini yako. Fungua Vector ujaribu tena.
core-signer-missing = Programu yako ya kutia saini haijasakinishwa tena. Isakinishe upya, kisha ujaribu tena.
