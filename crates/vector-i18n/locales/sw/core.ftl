### sw: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Upakiaji umekwama: { $server } haikukubali chochote kwa sekunde { $seconds } (baiti { $sent } kati ya { $total } zimetumwa)
core-upload-stalled-received-all-bytes = Upakiaji umekwama: { $server } ilipokea baiti zote { $total } lakini haikujibu ndani ya sekunde { $seconds }
core-upload-request-failed = Ombi la kupakia limeshindwa: { $error }
core-upload-no-upload-attempts-were = Hakuna jaribio la kupakia lililofanywa
core-upload-accepted-upload-but-blob = { $server } ilikubali upakiaji lakini blob haiwezi kupatikana
core-upload-no-media-server-configured = Hakuna seva ya media iliyowekwa.
core-upload-accept-files = { $host } haikubali faili za { $kind }.
core-upload-refused-files-before = { $host } imewahi kukataa faili za { $size }.
core-upload-today-upload-allowance-used = Kiwango cha leo cha kupakia cha { $limit } kwenye { $host } kimeisha ({ $used } zimepakiwa hadi sasa). Kitawekwa upya usiku wa manane UTC.
core-upload-today-s-upload-allowance-on-is = Kiwango cha leo cha kupakia kwenye { $host } kimeisha. Kitawekwa upya usiku wa manane UTC.
core-upload-storage-full-delete-some = Hifadhi yako kwenye { $host } imejaa ({ $used } kati ya { $limit }). Futa baadhi ya faili huko, au tumia seva nyingine.
core-upload-storage-full = Hifadhi yako kwenye { $host } imejaa.
core-upload-allows-files-up-account = { $host } inaruhusu faili hadi { $limit } kwa akaunti yako.
core-upload-accept-file-large = { $host } haitakubali faili kubwa kiasi hiki.
core-upload-accept-kind-file = { $host } haikubali aina hii ya faili.
core-upload-only-takes-uploads-from = { $host } hupokea upakiaji kutoka kwa akaunti za Vector inazozitambua pekee. { $detail }
core-upload-rate-limiting-try-again = { $host } inakuwekea kikomo cha kasi; jaribu tena baada ya sekunde { $seconds }.
core-upload-is-rate-limiting-you-try-again = { $host } inakuwekea kikomo cha kasi; jaribu tena baadaye kidogo.
core-upload-out-space = { $host } haina nafasi tena.
core-upload-blocked-file = { $host } imezuia faili hii.
core-upload-vector-checking-time-relays = Vector inakagua saa kupitia relay zako; jaribu tena baada ya muda mfupi.
core-upload-turn-decentralised-clock-settings = Washa Saa Isiyo na Kituo katika Mipangilio, au weka saa ya kifaa hiki isasishwe kiotomatiki.
core-upload-rejected-upload-signature-timestamp = { $host } imekataa muhuri wa muda wa sahihi ya upakiaji — huenda saa ya kifaa hiki si sahihi.
core-upload-rejected-upload-authorization = { $host } imekataa idhini ya upakiaji ({ $detail }).
core-upload-hit-internal-error = { $host } imekumbwa na hitilafu ya ndani.
core-upload-refused-vector-upload-signature = { $host } imekataa sahihi ya upakiaji ya Vector ({ $detail }).
core-upload-having-trouble-http = { $host } ina tatizo (HTTP { $status }).
core-upload-request-failed-short = Ombi la kupakia limeshindwa
core-upload-cancelled = Upakiaji umeghairiwa
core-upload-stalled = Upakiaji umekwama
core-upload-stopped-accepting-file-mid = { $host } iliacha kukubali faili katikati.
core-upload-could-not-reached = { $host } haikuweza kufikiwa.
core-upload-altered-file-instead-storing = { $host } ilibadilisha faili badala ya kuihifadhi.
core-upload-no-media-server-is-configured-add = Hakuna seva ya media iliyowekwa. Ongeza moja katika Mipangilio → Mtandao.
core-upload-no-media-server-accepted = Hakuna seva ya media iliyokubali faili:
core-upload-i2p-only-media-servers = I2P Pekee imewashwa, kwa hiyo seva zako za media zimezimwa.
core-upload-take-uploads-from-account = { $host } haitapokea upakiaji kutoka kwa akaunti hii.
core-upload-allows-files-up = { $host } inaruhusu faili hadi { $bytes }.
core-upload-invalid-server-url = URL ya seva si sahihi: { $error }
core-upload-clock-slow = { $host } inasema saa ya kifaa hiki iko nyuma kwa takriban { $span }. { $hint }
core-upload-clock-fast = { $host } inasema saa ya kifaa hiki iko mbele kwa takriban { $span }. { $hint }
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

core-media-server-url-cannot-empty = URL haiwezi kuwa tupu
core-media-server-url-must-use-https = URL lazima itumie https:// au http://
core-media-server-url-must-include-host = URL lazima iwe na mwenyeji
core-media-server-invalid-url = URL si sahihi: { $error }

core-reaction-message-reached-reaction-limit = Ujumbe huu umefikia kikomo cha miitikio
core-reaction-used-all-new-reactions = Umetumia miitikio yako mipya yote kwenye ujumbe huu

core-call-calls-not-available = Simu hazipatikani
core-call-voice-available-platform-yet = Sauti haipatikani kwenye jukwaa hili bado
core-call-not-available-platform = Haipatikani kwenye jukwaa hili
core-call-not-valid-npub = Si npub sahihi
core-call-leave-voice-channel-first = Ondoka kwenye chaneli ya sauti kwanza
core-call-already-call = Tayari uko kwenye simu
core-call-no-incoming-call-accept = Hakuna simu inayoingia ya kupokea
core-call-no-call = Hakuna simu
core-call-they-cannot-receive-video = Hawawezi kupokea video
core-call-screen-recording-off-vector = Kurekodi skrini kumezimwa kwa Vector katika Mipangilio ya Mfumo

core-voice-not-call = Haupo kwenye simu hii
core-voice-unavailable = Sauti haipatikani: { $error }
core-voice-end-call-first = Maliza simu yako kwanza
core-voice-channel = Hiyo si chaneli ya sauti
core-voice-channel-key-hasn-arrived = Ufunguo wa chaneli hii haujafika bado
core-voice-connect-channel = Huwezi kuunganisha kwenye chaneli hii
core-voice-share-video-channel = Huwezi kushiriki video kwenye chaneli hii
core-voice-not-in-that-call = Haupo kwenye simu hiyo
core-voice-moderator-muted-call = Msimamizi amekunyamazisha kwenye simu hii
core-voice-moderator-deafened-call = Msimamizi amezima usikilizaji wako kwenye simu hii
core-voice-video-ready-call-yet = Video haijawa tayari kwenye simu hii bado
core-voice-they-share-video-here = Hawawezi kushiriki video hapa
core-voice-no-such-channel = Hakuna chaneli kama hiyo

core-preset-one-message = { $count ->
    [one] Kigonga { $count }
   *[other] Vigonga { $count }
} katika ujumbe mmoja
core-preset-window = { $count ->
    [one] Kigonga { $count }
   *[other] Vigonga { $count }
} ndani ya kipindi
core-preset-trips = Husababisha katika { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] Neno { $count }
   *[other] Maneno { $count }
} kwenye orodha, yanalinganishwa kama maneno kamili isipokuwa uyazungushe na *.
core-preset-link-domains = Vikoa vya viungo
core-preset-blocked-subdomains-included = { $count ->
    [one] Kikoa { $count }
   *[other] Vikoa { $count }
} vimezuiwa, pamoja na vikoa vidogo.
core-preset-same-message-repeated = Ujumbe uleule unaorudiwa
core-preset-one-account-posting-same = Akaunti moja ikichapisha kitu kilekile mara kwa mara ndani ya { $minutes ->
    [one] dakika { $minutes }
   *[other] dakika { $minutes }
}. Herufi kubwa na ndogo, vituo na tarakimu hupuuzwa, kwa hiyo kuvibadilisha hakusaidii.
core-preset-one-account-posting-the-same-thing = Akaunti moja ikichapisha kitu kilekile mara kwa mara. Herufi kubwa na ndogo, vituo na tarakimu hupuuzwa, kwa hiyo kuvibadilisha hakusaidii.
core-preset-posting-too-fast = Kuchapisha haraka mno
core-preset-one-account-messages-counted = Ujumbe wa akaunti moja unaohesabiwa ndani ya { $seconds ->
    [one] sekunde { $seconds }
   *[other] sekunde { $seconds }
} yoyote, bila kujali unasema nini.
core-preset-mass-tagging = Kutaja watu wengi
core-preset-how-many-distinct-people = Ni watu wangapi TOFAUTI ambao ujumbe mmoja unawataja. Kumtaja mtu yuleyule mara nyingi kunahesabiwa mara moja.
core-preset-many-accounts-one-line = Akaunti nyingi, mstari mmoja
core-preset-more-separate-accounts-posting = Akaunti { $count } au zaidi tofauti zikichapisha mstari uleule kwa wakati mmoja. Umbo la shambulio.
core-preset-join-flood = Wimbi la kujiunga
core-preset-more-joins-within-minutes = Kujiunga { $count } au zaidi ndani ya { $minutes ->
    [one] dakika { $minutes }
   *[other] dakika { $minutes }
}.
core-preset-new-account = Akaunti mpya
core-preset-joined-less-than-hours = Alijiunga chini ya { $hours ->
    [one] saa { $hours }
   *[other] saa { $hours }
} zilizopita.
core-preset-barely-posted = Amechapisha kidogo mno
core-preset-posted-most = Amechapisha ujumbe usiozidi { $count ->
    [one] { $count }
   *[other] { $count }
}.
core-preset-someone-posts-word-from = Mtu anachapisha neno kutoka kwenye orodha yako.
core-preset-words-catch = Maneno ya kunasa
core-preset-one-per-line-use = Moja kwa kila mstari. Tumia *neno* kulinganisha ndani ya maneno marefu zaidi.
core-preset-someone-posts-link-domain = Mtu anachapisha kiungo cha kikoa kilicho kwenye orodha yako.
core-preset-domains-block = Vikoa vya kuzuia
core-preset-one-per-line-matches = Moja kwa kila mstari. Hulinganisha kikoa na vikoa vyake vidogo.
core-preset-one-account-posting-same-thing-over-over = Akaunti moja ikichapisha kitu kilekile mara kwa mara ndani ya nusu saa. Herufi kubwa na ndogo, vituo na tarakimu hupuuzwa, kwa hiyo kuvibadilisha hakusaidii.
core-preset-one-message-naming-crowd = Ujumbe mmoja unaotaja kundi kubwa. Huhesabu watu tofauti, kwa hiyo kumtaja mtu mmoja mara ishirini ni mtu mmoja — kero, lakini si shambulio.
core-preset-one-account-posting-faster = Akaunti moja ikichapisha kwa kasi kuliko mtu anavyoweza kuandika kwa kawaida, bila kujali anachosema. Hunasa mtumaji taka anayebadilisha maandishi yake kidogo tu ili aonekane tofauti kila mara.
core-preset-over-how-many-seconds = Ndani ya sekunde ngapi
core-preset-span-counts-within-10 = Kipindi ambacho hesabu hufanyika. 10 hunasa mlipuko; 60 hunasa wimbi la muda mrefu.
core-preset-separate-accounts-posting-same = Akaunti tofauti zikichapisha mstari uleule kwa wakati mmoja. Umbo la shambulio.
core-preset-vector-defaults = Chaguomsingi za Vector
core-preset-raid-detection-running-here = Ugunduzi wa mashambulio, tayari unafanya kazi hapa. Ufungue usome kila kanuni, au uhifadhi toleo lako mwenyewe.
core-preset-swarm-fresh-accounts-posting = Kundi la akaunti mpya zikichapisha mstari mmoja
core-preset-built-anti-raid-policy = Sera Iliyojengewa Ndani ya Kupambana na Mashambulio: hugundua mashambulio mapema na kukuarifu kwa orodha ya washukiwa ili ushughulikie haraka.
core-preset-what-these-rules-do = Kanuni hizi zinafanya nini
core-preset-every-rule-runs-here = Kila kanuni inayofanya kazi hapa, kwa mpangilio.
core-preset-how-much-takes-trip = Kinachohitajika ili kanuni isababishwe, na jinsi matokeo yalivyo na uhakika.
core-preset-scam-links = Viungo vya Ulaghai
core-preset-blocks-link-shorteners-redirectors = Huzuia viungo vilivyofupishwa na vya kuelekeza upya ambavyo walaghai hujificha nyuma yake.
core-preset-claim-airdrop-bit-ly = Dai zawadi yako ya airdrop kwenye bit.ly/…
core-preset-only-catches-shorteners-bundled = Hunasa tu viungo vilivyofupishwa kwenye orodha iliyojumuishwa, pamoja na kikoa chochote unachoongeza.
core-preset-also-block-these-domains = Zuia pia vikoa hivi
core-preset-one-per-line-bundled = Moja kwa kila mstari. Orodha iliyojumuishwa ya viungo vilivyofupishwa huwa imejumuishwa daima.
core-preset-never-flag-these-domains = Usiweke alama vikoa hivi kamwe
core-preset-own-links-docs-anything = Viungo vyako mwenyewe, nyaraka, chochote unachokiamini.
core-preset-no-spam = Hakuna Taka
core-preset-same-message-over-over = Ujumbe uleule mara kwa mara, kutoka akaunti moja au nyingi.
core-preset-same-pitch-twelve-times = Tangazo lilelile, mara kumi na mbili
core-preset-counts-shapes-not-words = Huhesabu maumbo, si maneno: kubadilisha herufi kubwa na ndogo, vituo au tarakimu hakumsaidii mtumaji taka.
core-preset-word-filter = Kichujio cha Maneno
core-preset-any-list-words-choose = Orodha yoyote ya maneno unayochagua, yenye vighairi kwa kila chaneli.
core-preset-spoilers-slurs-scam-phrase = Viharibu-hadithi, matusi, au msemo wa ulaghai
core-preset-whole-words-default-filtering = Maneno kamili kwa chaguomsingi, kwa hiyo kuchuja "art" hakuathiri "start".
core-preset-allowed-these-channels = Inaruhusiwa kwenye chaneli hizi
core-preset-filter-ignores-these-channels = Kichujio hakizingatii chaneli hizi kabisa.
core-preset-mass-tagging-name = Kutaja Watu Wengi
core-preset-one-message-names-crowd = Ujumbe mmoja unaotaja kundi kubwa, badala ya mtu mmoja.
core-preset-post-tagging-twelve-people = Chapisho linalotaja watu kumi na wawili kwa wakati mmoja
core-preset-counts-distinct-people-per = Huhesabu watu tofauti kwa kila ujumbe: kumtaja mtu mmoja mara ishirini kunahesabiwa kama mmoja, kwa sababu ndivyo ilivyo.
core-preset-announcement-channels-where-tagging = Chaneli za matangazo ambapo kumtaja kila mtu ndilo lengo.
core-preset-rate-limit = Kikomo cha Kasi
core-preset-too-many-messages-too = Ujumbe mwingi mno kwa haraka kutoka akaunti moja, bila kujali unasema nini.
core-preset-twelve-messages-ten-seconds = Ujumbe kumi na miwili ndani ya sekunde kumi
core-preset-counts-messages-not-content = Huhesabu ujumbe, si maudhui: mwandishi wa haraka kwenye chaneli yenye shughuli nyingi anaweza kukisababisha, kwa hiyo hakiki kabla ya kuwasha.
core-preset-start-from-scratch = Anza kutoka mwanzo
core-preset-empty-policy-name-add = Sera tupu. Ipe jina, ongeza kanuni unazotaka, hakiki kabla ya chochote kuanza kufanya kazi.
core-preset-whatever-community-actually-needs = Chochote jumuiya hii inachohitaji hasa
core-preset-policy-no-rules-catches = Sera isiyo na kanuni haikamati chochote, na uhakiki utakuambia hivyo.
core-preset-policy-name = Jina la sera
core-preset-what-will-see-list = Kile utakachoona kwenye orodha.
core-preset-add-many-like-any = Ongeza nyingi upendavyo. Yoyote kati yake inaweza kuhukumu peke yake.
core-preset-these-channels-ignored-entirely = Chaneli hizi hazizingatiwi kabisa.
core-preset-new-policy = Sera mpya
core-preset-words = Maneno
core-preset-patterns = Mifumo
core-preset-rules = Kanuni
core-preset-expressions = { $count ->
    [one] Usemi { $count }
   *[other] Semi { $count }
} unaolinganishwa na kila ujumbe.
core-preset-hits = { $count ->
    [one] kigonga { $count }
   *[other] vigonga { $count }
}
core-preset-then = { $first }, kisha { $next }

core-policy-posted-same-message-other = Alichapisha ujumbe uleule kama wanachama wengine { $count } — “{ $quoted }”
core-policy-joined-burst = Alijiunga katika mlipuko wa { $count }
core-policy-barely-posted = Amechapisha kidogo mno
core-policy-repeated-one-message-times = Alirudia ujumbe mmoja { $count ->
    [one] mara moja
   *[other] mara { $count }
}
core-policy-posted-flagged-link = Alichapisha { $count ->
    [one] kiungo kimoja kilichowekwa alama
   *[other] viungo { $count } vilivyowekwa alama
}
core-policy-posted-flagged-link-s = Alichapisha { $count ->
    [one] kiungo kimoja kilichowekwa alama
   *[other] viungo { $count } vilivyowekwa alama
}: { $domains }
core-policy-used-time = Alitumia { $name } { $count ->
    [one] (mara moja)
   *[other] (mara { $count })
}
core-policy-matched-rule = Ililingana na kanuni { $rule }
core-policy-long-standing-member = Mwanachama wa muda mrefu
core-policy-sent-messages = Alituma { $count ->
    [one] ujumbe { $count }
   *[other] jumbe { $count }
} ndani ya sekunde { $seconds }

core-raid-community-owner = Mmiliki wa jumuiya
core-raid-holds-role = Ana jukumu
core-raid-posted-same-message-other = Alichapisha ujumbe uleule kama wanachama wengine { $count }
core-raid-joined-last-24h = Alijiunga ndani ya saa 24 zilizopita
core-raid-never-posted = Hajawahi kuchapisha
core-raid-only-message = Ujumbe { $count ->
    [one] { $count } pekee
   *[other] { $count } pekee
}
core-raid-repeats-one-message = Anarudia ujumbe mmoja
core-raid-long-standing-active-member = Mwanachama hai wa muda mrefu
core-raid-varied-conversation-history = Historia mbalimbali ya mazungumzo

core-community-svg-supported-community-icons = SVG haitumiki kwa aikoni au mabango ya jumuiya
core-community-relay-stopped-answering = Relay imeacha kujibu
core-community-still-connecting-wait-moment = { $network } bado inaunganisha. Subiri kidogo kisha ujaribu tena.
core-community-none-community-relays-reachable = Hakuna relay ya jumuiya hii inayoweza kufikiwa kwenye { $network }.
core-community-no-relay-accepted-event = Hakuna relay iliyokubali tukio
core-community-no-relay-accepted-the-event-within = Hakuna relay iliyokubali tukio ndani ya sekunde { $seconds }
core-community-only-community-staff-hold = Ni wafanyakazi wa jumuiya pekee wanaoshikilia ufunguo wa kuandika wa jumuiya hii; mwombe msimamizi atume tena upandishaji wako cheo
core-community-already-invite-link-labeled = Tayari una kiungo cha mwaliko chenye lebo “{ $label }”. Chagua lebo tofauti.
core-community-needs-permission = { $action } kunahitaji ruhusa ya { $permission }
core-community-category-needs-name = Kategoria inahitaji jina
core-community-holds-most-categories = Jumuiya ina kategoria zisizozidi { $max }
core-community-no-room-another-category = Hakuna nafasi ya kategoria nyingine
core-community-no-room-between-those = Hakuna nafasi kati ya kategoria hizo
core-community-no-room-between-those-channels = Hakuna nafasi kati ya chaneli hizo
core-community-category-sets-own-permissions = Kategoria hii huweka ruhusa zake yenyewe, kwa hiyo chaneli iliyomo inahitaji Simamia Majukumu ili kuzibadilisha
core-community-duplicate-private-channel-read = Huwezi kunakili chaneli ya faragha ambayo huwezi kuisoma
core-community-channel-permissions-set-above = Chaneli hii ina ruhusa zilizowekwa juu ya majukumu yako, kwa hiyo ni mtu aliye juu yako pekee anayeweza kuinakili
core-community-channel-made-but-not = Chaneli iliundwa, lakini si kila kitu kilinakiliwa kwake: { $error }
core-community-no-room-order-these = Hakuna nafasi ya kupanga hizi
core-community-making-channel-private-needs = Kufanya chaneli kuwa ya faragha kunahitaji jumuiya iwe kwenye majukumu mapya
core-community-only-edit-private-channel = Unaweza kuhariri tu chaneli ya faragha unayoweza kuisoma
core-community-channel-public-every-member = Chaneli ni ya umma: kila mwanachama tayari anaisoma
core-community-channel-is-public-every-member-already = Chaneli ni ya umma — kila mwanachama tayari anaisoma
core-community-not-authorized-manage-channel = Huna idhini ya kusimamia ufikiaji wa chaneli hii
core-community-channel-no-permission-less = Chaneli haina jukumu la ufikiaji lisilo na ruhusa la kutoa
core-community-channel-public-there-no = Chaneli ni ya umma — hakuna ufikiaji wa kubatilisha
core-community-owner-supreme-cannot-removed = Mmiliki ndiye mkuu na hawezi kuondolewa
core-community-channel-access-role-not = Jukumu la ufikiaji la chaneli hii bado halijakunjwa — jaribu tena Control Plane itakapolitoa
core-community-we-hold-no-key = Hatuna ufunguo wa chaneli hii, kwa hiyo hatuwezi kuuzungusha
core-community-roster-read-whole-no = Orodha ya wanachama haikuweza kusomwa yote, kwa hiyo hakuna chaneli iliyozungushwa bado
core-community-the-roster-couldn-t-be-read = Orodha ya wanachama haikuweza kusomwa yote, kwa hiyo hakuna chaneli iliyozungushwa bado; itajaribu tena kwenye ufuatiliaji unaofuata
core-community-too-many-invite-links = Viungo vya mwaliko ni vingi mno kusawazisha: batilisha baadhi, au viache vikatike muda kwanza
core-community-private-channel-key-not = Ufunguo wa chaneli hii ya faragha haujafika bado
core-community-copy-invite-list-read = Nakala ya orodha yako ya mialiko haikuweza kusomwa, kwa hiyo haijaandikiwa juu: { $error }
core-community-channel-pins-sealed-under = Vilivyobandikwa vya chaneli hii vimefungwa kwa ufunguo ambao huna; kubandika kungevifuta
core-community-channel-already-holds-pins = Chaneli hii tayari ina vilivyobandikwa { $max }; ondoa kimoja kwanza
core-community-message-not-found-device = Ujumbe haujapatikana kwenye historia ya kifaa hiki
core-community-message-wrap-no-longer = Kifungashio cha ujumbe hakitolewi tena na relay za jumuiya hii
core-community-message-from-key-epoch = Ujumbe huo ni wa enzi ya ufunguo ambayo kifaa hiki hakina tena
core-community-message-seal-form-cannot = Aina ya muhuri ya ujumbe huu haiwezi kubandikwa
core-community-message-proof-did-not = Uthibitisho wa ujumbe huu haukuthibitika
core-community-message-from-root-epoch = Ujumbe huo ni wa enzi ya mzizi ambayo kifaa hiki hakina tena
core-community-no-invite-list-found = Hakuna orodha ya mialiko iliyopatikana ya kubatilisha kutoka kwake
core-community-control-plane-read-whole = Control Plane haikuweza kusomwa yote
core-community-invite-expired = Mwaliko huu umekwisha muda
core-community-invite-link-been-revoked = Kiungo hiki cha mwaliko kimebatilishwa
core-community-invite-bundle-not-found = Kifurushi cha mwaliko hakijapatikana kwenye relay
core-community-timed-out-here-until = Umezuiwa kwa muda hapa hadi { $time }
core-community-not-authorized-kick-member = Huna idhini ya kumwondoa mwanachama huyu
core-community-only-time-out-members = Unaweza kuwazuia kwa muda tu wanachama walio chini yako, ukiwa na Zuia Wanachama kwa Muda
core-community-nickname-hold-line-breaks = Jina la utani haliwezi kuwa na mistari mipya au herufi za kudhibiti
core-community-nickname-most-characters = Jina la utani lina herufi zisizozidi { $max }
core-community-change-nickname-here = Huwezi kubadilisha jina lako la utani hapa
core-community-only-change-nicknames-members = Unaweza kubadilisha tu majina ya utani ya wanachama walio chini yako, ukiwa na Simamia Majina ya Utani
core-community-do-not-outrank-member = Huna cheo cha juu kuliko mwanachama huyu
core-community-rescuing-stranded-members-requires = Kuwaokoa wanachama waliokwama kunahitaji mamlaka ya kuzungusha (mmiliki au ruhusa ya Piga Marufuku Wanachama)
core-community-rescue-requires-split-community = Uokoaji unahitaji jumuiya iliyogawanyika (hakuna control pk iliyoshikiliwa)
core-community-dissolved-accepts-no-new = Jumuiya hii imevunjwa — haikubali hatua mpya za usimamizi
core-community-hide-message-channel = Huwezi kuficha ujumbe huo kwenye chaneli hii
core-community-only-owner-dissolve-community = Ni mmiliki pekee anayeweza kuvunja jumuiya
core-community-been-dissolved-cannot-founded = Jumuiya hii imevunjwa; haiwezi kuanzishwa upya
core-community-founding-requires-ban-permission = Kuanzisha upya kunahitaji ruhusa ya Piga Marufuku Wanachama na cheo cha juu kuliko kila mwanachama aliyeondolewa
core-community-control-plane-too-deep = Control plane ya jumuiya ni ya kina mno kusomwa yote kwa sasa; kuanzisha upya kumesimamishwa ili mwanachama yeyote asiachwe nyuma.
core-community-do-member = Huwezi kumfanyia mwanachama huyu hivyo
core-community-move-them-voice-channel = Wahamishie kwenye chaneli ya sauti
core-community-banned-from-community = Umepigwa marufuku kwenye jumuiya hii
core-community-fragment-would-not-open = Kipande kimoja hakikufunguka, na huenda ndiyo nakala mpya zaidi — kuandika kumekataliwa
core-community-no-relay-we-write = Hakuna relay tunayoandika kwake iliyojibu usomaji
core-community-hold-fragments-refusing-rewrite = Tunashikilia vipande { $count } kati ya { $total } — kuandika upya seti ambayo hatujaisoma yote kumekataliwa
core-community-tombstone-published-but-relays = Tombstone ilichapishwa lakini haipo kwenye relay
core-community-admin-rights-synced-device = Haki zako za msimamizi hazijasawazishwa kwenye kifaa hiki bado — fungua jumuiya upya kisha ujaribu tena
core-community-founded-mid-action-epoch = Jumuiya ilianzishwa upya katikati ya kitendo (enzi { $old } -> { $new }); jaribu tena
core-community-hold-community-staff-write = Huna ufunguo wa kuandika wa wafanyakazi wa jumuiya hii, kwa hiyo huwezi kupandisha cheo kuwa mfanyakazi bado
core-community-held-staff-write-key = Ufunguo wa kuandika wa wafanyakazi wa jumuiya hii ulioshikiliwa umeharibika; sawazisha upya kabla ya kupandisha cheo
core-community-only-community-owner-grant = Ni mmiliki wa jumuiya pekee anayeweza kutoa @admin
core-community-only-community-owner-revoke = Ni mmiliki wa jumuiya pekee anayeweza kubatilisha @admin
core-community-managing-roles-needs-manage = Kusimamia majukumu kunahitaji ruhusa ya Simamia Majukumu
core-community-role-current-state-could = Hali ya sasa ya jukumu hili haikuweza kupatikana; jaribu tena relay zitakapotoa control plane
core-community-holds-most-roles = Jumuiya ina majukumu yasiyozidi { $max }
core-community-there-no-room-beneath = Hakuna nafasi chini ya jukumu lako kwa jipya; panga upya majukumu kwanza
core-community-give-role-permissions-hold = Huwezi kulipa jukumu ruhusa ambazo huna
core-community-only-edit-roles-beneath = Unaweza kuhariri tu majukumu yaliyo chini ya lako
core-community-role-channel-changed-once = Chaneli ya jukumu haiwezi kubadilishwa baada ya kuundwa
core-community-move-permissions-hold = Huwezi kuhamisha "{ $role }": lina ruhusa ambazo huna
core-community-still-uses-legacy-roster = Jumuiya hii bado inatumia orodha ya zamani ya wanachama
core-community-roles-read-try-again = Majukumu ya jumuiya hayakuweza kusomwa; jaribu tena
core-community-no-room-left-bottom = Hakuna nafasi iliyobaki chini; panga upya majukumu kwanza
core-community-only-move-roles-beneath = Unaweza kuhamisha tu majukumu yaliyo chini ya lako, hadi mahali chini ya lako
core-community-no-room-between-those-roles-move = Hakuna nafasi kati ya majukumu hayo; hamisha jirani kwanza
core-community-moving-there-would-take = Kuhamisha "{ $role }" huko kungeliondoa kwa wanachama ambao huwezi kuwapa
core-community-only-delete-roles-beneath = Unaweza kufuta tu majukumu yaliyo chini ya lako
core-community-give-everyone-permissions-hold = Huwezi kumpa kila mtu ruhusa ambazo huna
core-community-only-channel-permissions-set = Ni ruhusa za chaneli pekee zinazoweza kuwekwa kwa kila chaneli
core-community-no-such-channel-category = Hakuna chaneli au kategoria kama hiyo
core-community-owner-holds-every-permission = Mmiliki ana kila ruhusa kila mahali
core-community-only-set-permissions-hold = Unaweza kuweka tu ruhusa ulizo nazo, kwa majukumu na wanachama walio chini yako
core-community-syncing-swaps-permissions-set = Usawazishaji unabadilisha ruhusa ambazo huwezi kuweka; mwombe mtu anayeweza
core-community-change-who-see-private = Huwezi kubadilisha nani anaweza kuona chaneli hii ya faragha: wewe mwenyewe huna ufikiaji wake.
core-community-device-hold-channel-key = Kifaa hiki hakina ufunguo wa chaneli hiyo
core-community-active-signer-account = Mtia saini aliyetumika si akaunti hii
core-community-roster-read-whole-no-key-delivered = Orodha ya wanachama haikuweza kusomwa yote; hakuna ufunguo uliotolewa
core-community-only-owner-moves-community = Ni mmiliki pekee anayehamisha jumuiya kwenda majukumu mapya
core-community-already-uses-new-roles = Jumuiya hii tayari inatumia majukumu mapya
core-community-moves-new-roles-most = Jumuiya inahamia majukumu mapya ikiwa na chaneli zisizozidi { $max }
core-community-too-many-roles-carry = Majukumu ni mengi mno kuhamishwa
core-community-the-control-plane-couldn-t-be = Control plane haikuweza kusomwa yote; hakuna kilichobadilishwa
core-community-member-holds-permissions-their = Mwanachama huyu ana ruhusa ambazo huna, kwa hiyo maamuzi yake hayawezi kuhifadhiwa; mwombe mtu anayezo
core-community-member-decided-more-than = Mwanachama huyu ameamua zaidi ya rekodi moja inavyoweza kuhifadhi; hakuna kilichobadilishwa
core-community-member-earlier-record-being = Rekodi ya awali ya mwanachama huyu haitolewi; hakuna kilichobadilishwa, jaribu tena baada ya muda mfupi
core-community-only-owner-sets-owner = Ni mmiliki pekee anayeweka majukumu ya mmiliki
core-community-owner-holds-roles-only = Mmiliki ana majukumu tu kwenye majukumu mapya
core-community-only-change-roles-members = Unaweza kubadilisha tu majukumu ya wanachama walio chini yako
core-community-grant-beneath-own-role = Huwezi kutoa "{ $role }": haliko chini ya jukumu lako
core-community-remove-beneath-own-role = Huwezi kuondoa "{ $role }": haliko chini ya jukumu lako
core-community-member-holds-most-roles = Mwanachama ana majukumu yasiyozidi { $max }
core-community-give-opens-access-someone = Huwezi kutoa { $what }: kunafungua { $channels } ambazo huna ufikiaji wake. Mtu mwenye ufikiaji lazima afanye hivyo, au pata ufikiaji kwanza.
core-community-member-current-grant-could = Ruhusa ya sasa ya mwanachama huyu haikuweza kupatikana; jaribu tena relay zitakapotoa control plane
core-community-editing-banlist-needs-ban = Kuhariri orodha ya marufuku kunahitaji ruhusa ya Piga Marufuku Wanachama
core-community-you-do-not-outrank-a-member = Huna cheo cha juu kuliko mwanachama anayelengwa na marufuku hii
core-community-private-channel-details-sealed = Maelezo ya chaneli hii ya faragha yamefungwa kwa ufunguo ambao kifaa hiki hakina
core-community-history-read-full-try = Historia ya jumuiya hii haikuweza kusomwa yote; jaribu tena baada ya muda mfupi

core-move-relay-address = { $address } si anwani ya relay
core-move-community-needs-least-one = Jumuiya inahitaji angalau relay moja
core-move-community-lists-most-relays = Jumuiya inaorodhesha relay zisizozidi { $max }
core-move-answer = { $relay } haikujibu
core-move-account-changed-during-move = Akaunti ilibadilika wakati wa kuhamisha
core-move-accept-which-concord-community = { $relay } haikubali { $what }, ambayo jumuiya ya Concord inahitaji, kwa hiyo hakuna kilichobadilishwa. Ilisema: { $error }
core-move-rate-limiting-check-relay = Ilikuwa ikiwekea ukaguzi kikomo cha kasi, na relay inayodondosha inachokubali ikiwa na mzigo ingepoteza machapisho ya jumuiya hii ikiwa na shughuli nyingi.
core-move-said-saved-test-but = { $relay } ilisema imehifadhi { $what } ya majaribio lakini haiirudishi, kwa hiyo hakuna kilichobadilishwa.{ $load }
core-move-only-reached-over-device = { $relay } inaweza kufikiwa kupitia { $kind } pekee, na kifaa hiki hakitumii { $kind } kwa sasa, kwa hiyo haikuweza kukaguliwa na hakuna kilichobadilishwa.
core-move-checking = Inakagua { $relay }
core-move-checking-relays = Inakagua { $count ->
    [one] relay { $count }
   *[other] relay { $count }
}
core-move-copying-message-history-far = Inanakili historia ya ujumbe ({ $count } hadi sasa)
core-move-refused-some-message-history = { $relay } ilikataa baadhi ya historia ya ujumbe ({ $error })
core-move-catching-up-anything-posted = Inafuatilia chochote kilichochapishwa wakati huo
core-move-channel-histories-read-whole = { $count ->
    [one] Historia ya chaneli { $count }
   *[other] Historia za chaneli { $count }
} haikuweza kusomwa yote kutoka relay za zamani, kwa hiyo baadhi ya machapisho ya zamani yanaweza kukosekana kwenye mpya
core-move-reading-community-from-relays = Inasoma jumuiya kutoka kwenye relay zake
core-move-none-relays-could-read = Hakuna relay zake zilizoweza kusomwa
core-move-read-end = { $relay } haikuweza kusomwa hadi mwisho
core-move-read-whole = Haikuweza kusomwa yote
core-move-community-rules-read-full = Kanuni za jumuiya hii hazikuweza kusomwa zote ({ $error }), kwa hiyo hakuna kilichobadilishwa.
core-move-parts-community-history-read = { $count ->
    [one] Sehemu { $count }
   *[other] Sehemu { $count }
} za historia ya jumuiya hazikuweza kusomwa zote kutoka relay zake za zamani
core-move-copying-community-structure = Inanakili muundo wa jumuiya
core-move-accept-all-community-events = { $relay } haikukubali matukio yote ya jumuiya, kwa hiyo hakuna kilichobadilishwa. Ilisema: { $error }
core-move-confirming-holds = Inathibitisha { $relay } inayo
core-move-accepted-community-events-but = { $relay } ilikubali matukio ya jumuiya lakini haiyarudishi yote, kwa hiyo hakuna kilichobadilishwa.
core-move-announcing-move = Inatangaza uhamisho
core-move-community-no-longer-held = Jumuiya hii haishikiliwi tena
core-move-community-relays-changed-while = Relay za jumuiya zilibadilika wakati uhamisho huu ukiendelea, kwa hiyo hakuna kilichotangazwa; jaribu tena
core-move-none-current-relays-took = Hakuna relay za sasa zilizopokea tangazo, kwa hiyo wanachama hawakuweza kujua kuhusu uhamisho na hakuna kilichobadilishwa ({ $error })
core-move-take-announcement = { $relay } haikupokea tangazo ({ $error })
core-move-updating-community-list = Inasasisha orodha yako ya jumuiya

core-channel-join-calls-channel = Huwezi kujiunga na simu kwenye chaneli hii
core-channel-only-channel-writers-post = Ni waandishi wa chaneli hii pekee wanaoweza kuchapisha hapa

core-crypto-account-changed-before-write = Akaunti ilibadilika kabla ya uandishi huu; ufunguo wake haujafunguliwa tena
core-crypto-decryption-failed-wrong-key = Kusimbua kumeshindwa (ufunguo usio sahihi au data iliyoharibika)
core-crypto-account-key-derivation-from = Uzalishaji wa ufunguo wa akaunti hii unatoka kwenye Vector mpya zaidi; sasisha ili kuifungua
core-crypto-account-key-derivation-record = Rekodi ya uzalishaji wa ufunguo wa akaunti hii imeharibika
core-crypto-account-encryption-changed-while = Usimbaji wa akaunti hii ulibadilika wakati wa kufungua; weka PIN yako tena
core-crypto-incorrect-password = Nenosiri si sahihi
core-crypto-encryption-failed = Kusimba kumeshindwa: { $error }
core-crypto-file-too-large-encrypt = Faili ni kubwa mno kusimbwa kama kiambatisho kimoja (zaidi ya GiB 64)
core-crypto-refusing-download-name-outside = Jina la upakuaji lililo nje ya folda ya upakuaji limekataliwa
core-crypto-file-changed-while-being = Faili ilibadilika wakati ikitumwa. Iambatishe tena ili kuituma.

core-delete-account-changed-before-deletion = Akaunti ilibadilika kabla ya ufutaji kutiwa saini

core-emoji-pack-not-found-any = Kifurushi hakijapatikana kwenye relay yoyote
core-emoji-equip-most-packs-remove = Unaweza kuweka vifurushi visivyozidi { $max }. Ondoa kimoja ili kuongeza kingine.
core-emoji-pack-hold-most-emojis = Kifurushi kinaweza kuwa na emoji zisizozidi { $max }.
core-emoji-cannot-delete-pack-own = Huwezi kufuta kifurushi ambacho si chako
core-emoji-account-swapped-during-reorder = Akaunti ilibadilishwa wakati wa kupanga upya — imesitishwa

core-send-too-large-send-once = Ni kubwa mno kutuma: { $size } baada ya kusimbwa, relay hupokea hadi KB 64
core-send-read-file = Haikuweza kusoma faili: { $error }
core-send-upload-failed = Kupakia kumeshindwa:
core-send-upload-failed-error = Kupakia kumeshindwa: { $error }
core-send-no-relay-accepted-message = Hakuna relay iliyokubali ujumbe.
core-send-failed-send-dm-after = Imeshindwa kutuma ujumbe wa moja kwa moja baada ya majaribio { $max } (hakuna relay iliyokubali gift-wrap)
core-send-invalid-npub = npub si sahihi: { $error }

core-i2p-service-port-i2p-sam = Huduma iliyo kwenye mlango { $port } si daraja la I2P SAM.
core-i2p-sam-port = SAM { $version } kwenye mlango { $port }
core-i2p-not-answering = Haijibu
core-i2p-building = Inajenga… sekunde { $seconds }
core-i2p-off-i2p-only = Imezimwa (I2P Pekee)
core-i2p-no-outproxy-answering = Hakuna outproxy inayojibu
core-i2p-through = Kupitia { $name }
core-i2p-not-used-yet = Haijatumika bado
core-i2p-reach-i2p-router-127 = Haiwezi kufikia kipanga njia chako cha I2P kwenye 127.0.0.1:{ $port }.
core-i2p-router-open-session = Kipanga njia chako hakikuweza kufungua kipindi: { $error }
core-i2p-lost-i2p-session-reconnecting = Kipindi cha I2P kimepotea. Inaunganisha tena.
core-i2p-refused-port = Mlango { $port } umekataliwa ({ $code })
core-i2p-busy = Una shughuli ({ $code })
core-i2p-router-closed-session = Kipanga njia kilifunga kipindi
core-i2p-router-closed-connection = Kipanga njia kilifunga muunganisho
core-i2p-no-router-answered-port = Hakuna kipanga njia kilichojibu kwenye mlango { $port }
core-i2p-found-router-sam = Kipanga njia kimepatikana. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Hakuna kipanga njia kilichojibu kwenye mlango huu.
core-i2p-port-sam-bridge = Mlango huu si daraja la SAM.
core-i2p-router-asks-sam-username = Kipanga njia chako kinaomba jina la mtumiaji na nenosiri la SAM.
core-i2p-router-turned-down-sam = Kipanga njia chako kimekataa jina la mtumiaji au nenosiri la SAM.
core-i2p-router-sam-too-old = SAM ya kipanga njia chako ni ya zamani mno. Vector inahitaji 3.2 au mpya zaidi.
core-i2p-router-speaks-sam-vector = Kipanga njia chako kinatumia SAM { $version }. Vector inahitaji 3.2 au mpya zaidi.
core-i2p-looking = Inatafuta…
core-i2p-tunnels = Mifereji
core-i2p-ready = Tayari
core-i2p-waiting = Inasubiri…

core-image-svg-images-supported-use = Picha za SVG hazitumiki; tumia PNG, JPEG, GIF au WebP
core-image-not-image-vector-read = Si picha ambayo Vector inaweza kuisoma (PNG, JPEG, GIF au WebP)
core-image-read-strip-metadata = { $format } hii haikuweza kusomwa ili kuondoa metadata yake
core-image-x-too-many-pixels = Picha hii ni { $width }x{ $height }: pikseli ni nyingi mno kusimbwa upya
core-image-brought-under-kb = Picha hii haiwezi kupunguzwa chini ya KB { $size }
core-image-gif-declares-x-canvas = GIF hii inatangaza turubai ya { $width }x{ $height }; upeo ni 4096x4096

core-inbox-i2p-only-their-inbox = I2P Pekee imewashwa, kwa hiyo relay zao za kikasha zimezimwa.
core-inbox-their-inbox-relays-only = Relay zao za kikasha zinaweza kufikiwa kupitia { $network } pekee.
core-inbox-none-their-inbox-relays = Hakuna relay zao za kikasha zinazoweza kufikiwa kwenye mtandao huu.
core-inbox-i2p-only-vector-find = I2P Pekee imewashwa, kwa hiyo Vector haiwezi kupata relay zao za kikasha.
core-inbox-vector-find-their-inbox = Vector haiwezi kupata relay zao za kikasha kwenye mtandao huu.

core-app-dms-no-per-message = Jumbe za moja kwa moja hazina muda wa kuisha kwa kila ujumbe
core-app-only-own-author-withdraw = Ni mwandishi wake pekee anayeweza kuondoa mwitikio
core-app-empty-image-file = Faili ya picha tupu
core-app-no-blossom-servers-configured = Hakuna seva za Blossom zilizowekwa
core-app-not-vector-invite-link = Si kiungo cha mwaliko cha Vector
core-app-community-been-dissolved-invite = Jumuiya hii imevunjwa — mwaliko uliondolewa
core-app-npub-hex-pubkey = { $bot } si npub wala pubkey ya hex
core-app-empty-file = Faili tupu
core-app-community-been-dissolved = Jumuiya hii imevunjwa
core-app-reacted-message-not-found = Ujumbe uliotolewa mwitikio haujapatikana
core-app-message-not-found-already = Ujumbe haujapatikana (huenda umeshafutwa?)
core-app-no-such-channel-community = Hakuna chaneli kama hiyo katika jumuiya hii
core-app-private-channel-no-key = Chaneli hii ya faragha haina ufunguo bado (inasubiri utoaji wa ufunguo mpya)
core-app-moderation-tools-require-concord = Zana za usimamizi zinahitaji jumuiya ya Concord v2
core-app-policies-require-concord-v2 = Sera zinahitaji jumuiya ya Concord v2
core-app-policy-exceeds-maximum-document = Sera inazidi ukubwa wa juu wa hati
core-app-none-relays-answered = Hakuna relay zako zilizojibu
core-app-founding-requires-concord-v2 = Kuanzisha upya kunahitaji jumuiya ya Concord v2
core-app-kicking-requires-concord-v2 = Kuondoa mwanachama kunahitaji jumuiya ya Concord v2
core-app-pins-only-available-concord = Vilivyobandikwa vinapatikana tu kwenye jumuiya za Concord v2
core-app-message-not-pinned = Ujumbe huo haujabandikwa
core-app-pin-carries-no-attachment = Kilichobandikwa hiki hakina kiambatisho
core-app-roles-need-concord-v2 = Majukumu yanahitaji jumuiya ya Concord v2
core-app-new-roles-channel-access = Kwenye majukumu mapya, ufikiaji wa chaneli huwekwa kwenye chaneli
core-app-needs-concord-v2-community = Hili linahitaji jumuiya ya Concord v2
core-app-rescuing-requires-concord-v2 = Kuokoa kunahitaji jumuiya ya Concord v2
core-app-community-image-url-refused = URL ya picha ya jumuiya imekataliwa: { $error }
core-app-community-image-too-large = Picha ya jumuiya ni kubwa mno
core-app-community-image-failed-integrity = Picha ya jumuiya imeshindwa ukaguzi wa uadilifu
core-app-relay-address = { $relay } si anwani ya relay
core-app-voice-relay-https-address = { $relay }: relay ya sauti ni anwani ya https://
core-app-most-voice-relays = Relay za sauti zisizozidi { $max }
core-app-join-leave-messages-go = Ujumbe wa kujiunga na kuondoka huenda kwenye chaneli ya mazungumzo
core-app-new-members-start-public = Wanachama wapya huanzia kwenye chaneli ya maandishi au jukwaa ya umma
core-app-send-uncompressed-share = { $error }; itume bila kubanwa ili kuishiriki kama ilivyo
core-app-invalid-nsec = nsec si sahihi: { $error }

core-media-file-changed-while-being = Faili ilibadilika wakati ikihamishiwa ndani
core-media-keep-file = Haikuweza kuhifadhi faili: { $error }

core-net-only-http-urls-allowed = URL za HTTP(S) pekee ndizo zinazoruhusiwa
core-net-private-internal-ip-addresses = Anwani za IP za faragha/ndani haziruhusiwi
core-net-local-hostnames-not-allowed = Majina ya wenyeji wa ndani hayaruhusiwi
core-net-vector-open-local-proxy = Vector haikuweza kufungua proksi yake ya ndani.
core-net-network-changed = Mtandao ulibadilika.

core-embed-not-post-article-video = Si rejeleo la chapisho, makala au video
core-embed-not-found-any-relay = Haijapatikana kwenye relay yoyote
core-embed-repost-say-what-reposted = Uchapishaji huu upya hauonyeshi ulichapisha upya nini
core-embed-reposted-post-wasn-found = Chapisho lililochapishwa upya halikupatikana
core-embed-unsupported-nostr-event-kind = Tukio la Nostr lisilotumika (aina { $kind })

core-notify-sent-message = Ametuma ujumbe
core-notify-sent-you-a-message = Amekutumia ujumbe
core-notify-new-message = Ujumbe mpya
core-notify-received-message = Umepokea ujumbe

core-pins-pin-up-chats-unpin = Unaweza kubandika mazungumzo hadi { $max } — ondoa kubandika moja kwanza
core-pins-chat-not-pinned = Mazungumzo hayo hayajabandikwa

core-profile-relays-one-vector-read = Wasifu wako kwenye relay si ule ambao Vector inaweza kuusoma, kwa hiyo uliachwa kama ulivyo
core-profile-find-profile-relays = Haikuweza kupata wasifu wako kwenye relay zako
core-profile-read-profile-from-relays = Haikuweza kusoma wasifu wako kutoka kwenye relay zako

core-rail-arranged-newer-version-vector = Mpangilio huu wa safu ulifanywa na toleo jipya zaidi la Vector
core-rail-holds-most-folders = Safu ina folda zisizozidi { $max }
core-rail-no-such-folder = Hakuna folda kama hiyo
core-rail-no-such-row = Hakuna safu mlalo kama hiyo
core-rail-no-such-community = Hakuna jumuiya kama hiyo

core-download-file-exceeds-maximum-download = Faili inazidi ukubwa wa juu wa upakuaji
core-download-cancelled = Upakuaji umeghairiwa
core-download-failed-prepare-download = Imeshindwa kuandaa upakuaji
core-download-failed-save-download = Imeshindwa kuhifadhi upakuaji

core-expiry-message-already-expired = Ujumbe huo tayari umekwisha muda

core-signer-network-changed-try-again = Mtandao ulibadilika. Jaribu tena.
core-signer-connected-yet = Mtia saini wako hajaunganishwa bado.
core-signer-invalid-bunker-url = URL ya bunker si sahihi: { $error }

core-start-pinned = Hicho hakiwezi kubandikwa
core-start-pins-were-arranged-newer = Vilivyobandikwa vyako vilipangwa na Vector mpya zaidi; sasisha ili kuvibadilisha
core-start-holds-up-pins = Anza inaweza kuwa na vilivyobandikwa hadi { $max }

core-sync-archive-full-chats = Kumbukumbu imejaa (mazungumzo { $max })
core-sync-still-syncing-settings-try = Bado inasawazisha mipangilio yako, jaribu tena baada ya muda mfupi
core-sync-list-full-would-no = Orodha hii imejaa: isingetosha tena kwenye tukio moja

core-tor-exit-timed-out-reaching = Njia ya kutokea ya Tor ilizidiwa na muda ikifikia seva hii.
core-tor-timed-out-building-path = Tor ilizidiwa na muda ikijenga njia. Jaribu tena.
core-tor-server-refused-connection-from = Seva hii ilikataa muunganisho kutoka Tor.
core-tor-no-tor-exit-allows = Hakuna njia ya kutokea ya Tor inayoruhusu mlango huu.
core-tor-exit-find-server = Njia ya kutokea ya Tor haikuweza kupata seva hii.
core-tor-exit-reach-server = Njia ya kutokea ya Tor haikuweza kufikia seva hii.
core-tor-server-closed-connection = Seva hii ilifunga muunganisho.
core-tor-relays-busy-try-again = Relay za Tor zina shughuli nyingi. Jaribu tena.
core-tor-onion-service-found = Huduma hii ya onion haipatikani.
core-tor-onion-service-online-right = Huduma hii ya onion haipo mtandaoni kwa sasa.
core-tor-reach-onion-service = Haikuweza kufikia huduma hii ya onion.
core-tor-onion-service-answered-incorrectly = Huduma hii ya onion ilijibu vibaya.
core-tor-onion-service-needs-key = Huduma hii ya onion inahitaji ufunguo ambao Vector haina.
core-tor-onion-address-valid = Anwani hiyo ya onion si sahihi.
core-tor-reach-server = Tor haikuweza kufikia seva hii.
core-tor-needs-data-directories = Tor inahitaji folda zake za data.
core-tor-timed-out-after = Tor ilizidiwa na muda baada ya sekunde { $seconds }.
core-tor-closed-connection = Tor ilifunga muunganisho.
core-tor-program-port-tor = Programu iliyo kwenye mlango huu si Tor.
core-tor-refused-vector-connection = Tor ilikataa muunganisho wa Vector.
core-tor-answered-incorrectly = Tor ilijibu vibaya.
core-tor-exit-policy-refused-connection = Sera ya njia ya kutokea ya Tor ilikataa muunganisho huu.
core-tor-exit-reach-server-network = Njia ya kutokea ya Tor haikuweza kufikia mtandao wa seva hii.
core-tor-onion-service-descriptor-invalid = Kielezo cha huduma hii ya onion si sahihi.
core-tor-waiting-tor-port-open = Inasubiri Tor kwenye mlango { $port }. Fungua Tor Browser au anzisha tor.
core-tor-waiting-tor-open-tor = Inasubiri Tor. Fungua Tor Browser au anzisha tor.
core-tor-vector-built-without-tor = Vector ilijengwa bila kipengele cha `tor`.
core-tor-install-via-brew-install = Sakinisha kwa `brew install obfs4proxy`.
core-tor-install-via-apt-install = Sakinisha kwa `apt install obfs4proxy` (au kidhibiti cha vifurushi cha distro yako).
core-tor-download-obfs4proxy-exe-from = Pakua `obfs4proxy.exe` kutoka torproject.org kisha uiongeze kwenye PATH.
core-tor-obfs4-supported-android-yet = Obfs4 haitumiki kwenye Android bado.
core-tor-install-obfs4proxy-platform-add = Sakinisha `obfs4proxy` kwa jukwaa lako kisha uiongeze kwenye PATH.
core-tor-obfs4-bridges-configured-but = Madaraja ya Obfs4 yamewekwa lakini `obfs4proxy` (au `lyrebird`) haikupatikana. { $hint }
core-tor-not-running = Tor haifanyi kazi

core-transfer-code-look-right-number = Msimbo huo hauonekani sahihi. Ni nambari na maneno matatu, kama 7-orbit-lemon-stage.
core-transfer-one-code-words-check = "{ $word }" si moja ya maneno ya msimbo. Angalia tahajia.
core-transfer-account-no-key-device = Akaunti hii haina ufunguo kwenye kifaa hiki wa kuhamisha
core-transfer-newer-transfer-replaced-one = Uhamisho mpya zaidi umechukua nafasi ya huu
core-transfer-no-transfer-running = Hakuna uhamisho unaoendelea
core-transfer-codes-match-check-code = Misimbo haikulingana. Angalia msimbo kisha ujaribu tena.
core-transfer-another-device-tried-use = Kifaa kingine kilijaribu kutumia msimbo huu, kwa hiyo uhamisho ulisimama. Anza tena kwa msimbo mpya.
core-transfer-both-devices-signed-new = Vifaa vyote viwili vimeingia. Kwenye kifaa kipya, chagua Ingia kwa kifaa kingine kwenye skrini ya kuingia.
core-transfer-neither-device-signed-signed = Hakuna kifaa kilichoingia. Kwenye kifaa chako kilichoingia, fungua Mipangilio kisha uchague Ingia kwenye kifaa kingine.
core-transfer-other-device-running-different = Kifaa kingine kinatumia toleo tofauti la Vector. Sasisha vyote viwili kisha ujaribu tena.
core-transfer-declined-other-device = Uhamisho ulikataliwa kwenye kifaa chako kingine.
core-transfer-account-arrive-intact-nothing = Akaunti haikufika ikiwa salama, kwa hiyo hakuna kilichohifadhiwa. Jaribu tena.
core-transfer-number-entered-wrong-too = Nambari iliwekwa vibaya mara nyingi mno. Anza tena.
core-transfer-something-went-wrong-between = Kuna hitilafu imetokea kati ya vifaa. Jaribu tena.
core-transfer-both-devices-same-side = Vifaa vyote viwili viko upande mmoja wa uhamisho. Kimoja lazima kiwe kimeingia na kingine kiwe kipya.
core-transfer-the-number-was-entered-wrong-too = Nambari iliwekwa vibaya mara nyingi mno kwenye kifaa chako kingine. Anza tena.
core-transfer-other-device-stopped-waiting = Kifaa chako kingine kiliacha kusubiri. Anza tena.
core-transfer-cancelled-other-device = Uhamisho uliaghairiwa kwenye kifaa chako kingine.
core-transfer-lost-connection-relays-check = Muunganisho na relay umepotea. Angalia muunganisho wako na kwamba saa ya kifaa ni sahihi.
core-transfer-nothing-happened-while-transfer = Hakuna kilichotokea kwa muda, kwa hiyo uhamisho ulisimama. Anza tena ukiwa tayari.
core-transfer-code-expired-start-again = Msimbo umekwisha muda. Anza tena upate mpya.
core-transfer-reach-relays-check-connection = Haikuweza kufikia relay. Angalia muunganisho wako kisha ujaribu tena.

core-network-valid-server-address = Hiyo si anwani sahihi ya seva.
core-network-enter-b32-i2p-address = Weka anwani ya .b32.i2p.
core-network-enter-onion-address = Weka anwani ya .onion.
core-network-addresses-supported-yet = Anwani za { $kind } hazitumiki bado.
core-network-already-running = Mtandao tayari unafanya kazi.
core-network-add-up-8-outproxies = Unaweza kuongeza hadi outproxy 8.
core-network-enter-name-up-32 = Weka jina lenye hadi herufi 32.
core-network-enter-b32-i2p-i2p = Weka anwani ya .b32.i2p au .i2p.
core-network-outproxy-already-list = Outproxy hii tayari ipo kwenye orodha.
core-network-keep-one-outproxy-turn = Weka outproxy moja ikiwa imewashwa, au washa I2P Pekee.
core-network-save-applies-until-vector = Haikuweza kuhifadhi hili. Linatumika hadi Vector ianze upya.
core-network-i2p-address = Anwani ya I2P
core-network-vector-still-connecting = Vector bado inaunganisha.
core-network-still-connecting = { $network } bado inaunganisha.
core-network-cant-reach-tor = Haiwezi kufikia Tor kwenye 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Jina hili la I2P halipo kwenye kitabu cha anwani cha kipanga njia chako. Tumia anwani yake ya .b32.i2p.
core-network-i2p-address-online-right = Anwani hii ya I2P haipo mtandaoni kwa sasa.
core-network-outproxy-reach-server = Outproxy ya { $name } haikuweza kufikia seva hii.
core-network-no-outproxy-here-allows = Hakuna outproxy hapa inayoruhusu mlango { $port }.
core-network-timed-out = Muda umeisha.
core-network-use-wss-ws-i2p = Tumia wss://, au ws:// kwa anwani ya .i2p au .onion.
core-network-relay-url-must-include = URL ya relay lazima iwe na mwenyeji
core-network-server-only-reachable-over = Seva hii inaweza kufikiwa kupitia { $network } pekee.
core-network-vector-reach-addresses-yet = Vector haiwezi kufikia anwani za { $network } bado.
core-network-i2p-only-server-off = I2P Pekee imewashwa, kwa hiyo seva hii imezimwa.
core-network-i2p-reach-bare-ip = I2P haiwezi kufikia anwani ya IP tupu.
core-network-local-addresses-reachable-over = Anwani za ndani haziwezi kufikiwa kupitia I2P.
core-network-blocked = Imezuiwa: { $detail }
core-network-inside = Ndani ya { $network }
core-network-through = Kupitia { $address } yake
core-network-through-tor = Kupitia Tor
core-network-through-outproxy = Kupitia outproxy ya { $name }
core-network-through-an-outproxy = Kupitia outproxy
core-network-build-include = Toleo hili halijumuishi { $network }.
core-network-look-up-i2p-only = Haiwezi kuitafuta katika hali ya I2P Pekee.
core-network-relay-list = Relay hii haiorodheshi { $noun }.
core-network-relay-lists = Relay hii inaorodhesha { $noun }.
core-network-checked-serves = Imekaguliwa. Inahudumia { $host }.
core-network-address-serve-vector-use = Anwani hii haihudumii { $host }. Vector haitaitumia.
core-network-connect-check-address = Unganisha kwenye { $network } ili kukagua anwani hii.
core-network-server-no-yet = Seva hii haina { $address } bado.
core-network-cancelled = Imeghairiwa.

core-wallpaper-image-too-large-mb = Picha ni kubwa mno (MB { $size }). Mandhari zina upeo wa MB { $max }.
core-wallpaper-wallpapers-must-image-files = Mandhari lazima ziwe faili za picha.
core-wallpaper-svg-too-complex-use = SVG hiyo ni changamano mno kutumika kama mandhari.
core-wallpaper-no-wallpaper-preview-publish = Hakuna hakikisho la mandhari la kuchapisha. Chagua picha kwanza.
core-wallpaper-upload-failed = Kupakia mandhari kumeshindwa: { $error }
core-wallpaper-send-wallpaper-check-relays = Haikuweza kutuma mandhari. Hakikisha relay mnazoshiriki wewe na mwasiliani wako zinafikika, kisha ujaribu tena. ({ $error })
core-wallpaper-download-failed = Kupakua mandhari kumeshindwa: { $error }
core-wallpaper-remove-wallpaper-check-relays = Haikuweza kuondoa mandhari. Hakikisha relay mnazoshiriki wewe na mwasiliani wako zinafikika, kisha ujaribu tena. ({ $error })

core-permission-read-clipboard = Kusoma Ubao wa Kunakili
core-permission-write-clipboard = Kuandika Ubao wa Kunakili
core-permission-autoplay-media = Kucheza Media Kiotomatiki
core-permission-screen-capture = Kunasa Skrini
core-permission-midi-devices = Vifaa vya MIDI
core-permission-keep-screen = Kuweka Skrini Ikiwa Imewashwa
core-permission-speaker-selection = Kuchagua Spika
core-permission-light-sensor = Kihisi cha Mwanga
core-permission-access-microphone-voice-chat = Kufikia maikrofoni yako kwa mazungumzo ya sauti au kurekodi
core-permission-access-camera-video-calls = Kufikia kamera yako kwa simu za video au picha
core-permission-access-device-location = Kufikia mahali kifaa chako kilipo
core-permission-read-text-from-clipboard = Kusoma maandishi kutoka kwenye ubao wako wa kunakili
core-permission-copy-text-clipboard = Kunakili maandishi kwenye ubao wako wa kunakili
core-permission-enter-fullscreen-mode = Kuingia kwenye hali ya skrini nzima
core-permission-automatically-play-audio-video = Kucheza sauti na video kiotomatiki
core-permission-capture-screen-window = Kunasa skrini au dirisha lako
core-permission-connect-midi-instruments-controllers = Kuunganisha kwenye ala na vidhibiti vya MIDI
core-permission-play-video-floating-window = Kucheza video kwenye dirisha linaloelea
core-permission-prevent-screen-from-sleeping = Kuzuia skrini yako isizime
core-permission-choose-which-speaker-use = Kuchagua spika ya kutumia kwa sauti
core-permission-detect-device-acceleration-movement = Kutambua kasi na mwendo wa kifaa
core-permission-detect-device-rotation-orientation = Kutambua mzunguko na mwelekeo wa kifaa
core-permission-access-compass-magnetic-field = Kufikia data ya dira na uga wa sumaku
core-permission-detect-ambient-light-levels = Kutambua viwango vya mwanga wa mazingira
core-permission-connect-bluetooth-devices = Kuunganisha kwenye vifaa vya Bluetooth
core-permission-camera = Kamera
core-permission-location = Mahali
core-permission-fullscreen = Skrini nzima
core-permission-accelerometer = Kipima kasi
core-permission-gyroscope = Jairoskopu
core-permission-magnetometer = Kipima sumaku
core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Orodha huhifadhi App ID yake
core-miniapp-only-publisher-edit-listing = Ni mchapishaji wake pekee anayeweza kuhariri orodha hii
core-miniapp-realtime-unavailable = Wakati halisi haupatikani: { $error }
core-miniapp-not-community-channel = Si chaneli ya Jumuiya
core-miniapp-invalid-mini-app = Programu ndogo si sahihi: { $error }
core-miniapp-invalid-manifest-too-large = Manifesti si sahihi: ni kubwa mno
core-miniapp-invalid-manifest = Manifesti si sahihi: { $error }
core-search-prepare-failed = Imeshindwa kuandaa hoja ya utafutaji: { $error }
core-search-query-failed = Imeshindwa kuendesha hoja ya utafutaji: { $error }
