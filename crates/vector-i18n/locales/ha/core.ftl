### ha: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Ɗorawa ta tsaya: { $server } bai karɓi komai ba tsawon { $seconds }s (an aika { $sent } cikin bytes { $total })

core-upload-stalled-received-all-bytes = Ɗorawa ta tsaya: { $server } ya karɓi dukan bytes { $total } amma bai amsa ba cikin { $seconds }s

core-upload-request-failed = Buƙatar ɗorawa ta gaza: { $error }

core-upload-no-upload-attempts-were = Ba a yi ƙoƙarin ɗorawa ba

core-upload-accepted-upload-but-blob = { $server } ya karɓi ɗorawar amma ba za a iya dawo da blob ɗin ba

core-upload-no-media-server-configured = Ba a saita sabar kafofin watsa labarai ba.

core-upload-accept-files = { $host } ba ya karɓar fayilolin { $kind }.

core-upload-refused-files-before = { $host } ya taɓa ƙin fayilolin { $size }.

core-upload-today-upload-allowance-used = Iyakar ɗorawar yau ta { $limit } a { $host } ta ƙare (an ɗora { $used } zuwa yanzu). Za ta sake farawa da tsakar dare UTC.

core-upload-today-s-upload-allowance-on-is = Iyakar ɗorawar yau a { $host } ta ƙare. Za ta sake farawa da tsakar dare UTC.

core-upload-storage-full-delete-some = Ajiyarka a { $host } ta cika ({ $used } cikin { $limit }). Goge wasu fayiloli a can, ko ka yi amfani da wata sabar.

core-upload-storage-full = Ajiyarka a { $host } ta cika.

core-upload-allows-files-up-account = { $host } yana ba da izinin fayiloli har { $limit } ga asusunka.

core-upload-accept-file-large = { $host } ba zai karɓi fayil mai girman wannan ba.

core-upload-accept-kind-file = { $host } ba ya karɓar wannan nau'in fayil.

core-upload-only-takes-uploads-from = { $host } yana karɓar ɗorawa ne kawai daga asusun Vector da ya gane. { $detail }

core-upload-rate-limiting-try-again = { $host } yana iyakance ka; sake gwadawa cikin { $seconds }s.

core-upload-is-rate-limiting-you-try-again = { $host } yana iyakance ka; sake gwadawa nan ba da jimawa ba.

core-upload-out-space = { $host } ya ƙare sarari.

core-upload-blocked-file = { $host } ya toshe wannan fayil.

core-upload-vector-checking-time-relays = Vector yana duba lokaci da relays ɗinka; sake gwadawa cikin ɗan lokaci.

core-upload-turn-decentralised-clock-settings = Kunna Agogo Mara Tsakiya a Saituna, ko ka saita agogon wannan na'ura ya sabunta kansa.

core-upload-rejected-upload-signature-timestamp = { $host } ya ƙi lokacin sa hannun ɗorawar — agogon wannan na'ura na iya zama kuskure.

core-upload-rejected-upload-authorization = { $host } ya ƙi izinin ɗorawar ({ $detail }).

core-upload-hit-internal-error = { $host } ya samu kuskuren ciki.

core-upload-refused-vector-upload-signature = { $host } ya ƙi sa hannun ɗorawa na Vector ({ $detail }).

core-upload-having-trouble-http = { $host } yana da matsala (HTTP { $status }).

core-upload-request-failed-short = Buƙatar ɗorawa ta gaza

core-upload-cancelled = An soke ɗorawa

core-upload-stalled = Ɗorawa ta tsaya

core-upload-stopped-accepting-file-mid = { $host } ya daina karɓar fayil ɗin a tsakiya.

core-upload-could-not-reached = Ba a iya isa ga { $host } ba.

core-upload-altered-file-instead-storing = { $host } ya canza fayil ɗin maimakon ya adana shi.

core-upload-no-media-server-is-configured-add = Ba a saita sabar kafofin watsa labarai ba. Ƙara ɗaya a Saituna → Hanyar Sadarwa.

core-upload-no-media-server-accepted = Babu sabar kafofin watsa labarai da ta karɓi fayil ɗin:

core-upload-i2p-only-media-servers = I2P Kawai a kunne yake, don haka sabobin kafofin watsa labarai a kashe suke.

core-upload-take-uploads-from-account = { $host } ba zai karɓi ɗorawa daga wannan asusu ba.

core-upload-allows-files-up = { $host } yana ba da izinin fayiloli har { $bytes }.

core-upload-invalid-server-url = URL na sabar mara inganci: { $error }

core-upload-clock-slow = { $host } ya ce agogon wannan na'ura yana jinkiri da kusan { $span }. { $hint }

core-upload-clock-fast = { $host } ya ce agogon wannan na'ura yana gaba da kusan { $span }. { $hint }

core-span-seconds = { $count ->
    [one] daƙiƙa { $count }
   *[other] daƙiƙu { $count }
}

core-span-minutes = { $count ->
    [one] minti { $count }
   *[other] mintuna { $count }
}

core-span-hours = { $count ->
    [one] awa { $count }
   *[other] awanni { $count }
}

core-span-days = { $count ->
    [one] kwana { $count }
   *[other] kwanaki { $count }
}

core-media-server-url-cannot-empty = URL ba zai zama babu komai ba

core-media-server-url-must-use-https = URL dole ya yi amfani da https:// ko http://

core-media-server-url-must-include-host = URL dole ya ƙunshi host

core-media-server-invalid-url = URL mara inganci: { $error }

core-reaction-message-reached-reaction-limit = Wannan saƙo ya kai iyakar martaninsa

core-reaction-used-all-new-reactions = Ka yi amfani da dukan sababbin martaninka a wannan saƙo

core-call-calls-not-available = Kira ba ya samuwa

core-call-voice-available-platform-yet = Murya ba ta samuwa a wannan dandamali tukuna

core-call-not-available-platform = Ba ya samuwa a wannan dandamali

core-call-not-valid-npub = Ba npub mai inganci ba

core-call-leave-voice-channel-first = Fita daga tashar murya tukuna

core-call-already-call = Kana cikin kira tuni

core-call-no-incoming-call-accept = Babu kira mai shigowa da za a karɓa

core-call-no-call = Babu kira

core-call-they-cannot-receive-video = Ba za su iya karɓar bidiyo ba
core-call-their-vector-cannot-play = Vector ɗinsu ba zai iya kunna bidiyonka ba. Sabon sigar zai iya.

core-call-screen-recording-off-vector = An kashe rikodin allo ga Vector a System Settings

core-voice-not-call = Ba ka cikin wannan kira

core-voice-unavailable = Murya ba ta samuwa: { $error }

core-voice-end-call-first = Kashe kiranka tukuna

core-voice-channel = Wannan ba tashar murya ba ce

core-voice-channel-key-hasn-arrived = Maɓallin wannan tasha bai iso ba tukuna

core-voice-connect-channel = Ba za ka iya haɗawa da wannan tasha ba

core-voice-share-video-channel = Ba za ka iya raba bidiyo a wannan tasha ba

core-voice-not-in-that-call = Ba ka cikin wannan kira

core-voice-moderator-muted-call = Mai sa ido ya yi maka shiru a wannan kira

core-voice-moderator-deafened-call = Mai sa ido ya kurumtar da kai a wannan kira

core-voice-video-ready-call-yet = Bidiyo bai shirya a wannan kira ba tukuna

core-voice-they-share-video-here = Ba za su iya raba bidiyo a nan ba

core-voice-no-such-channel = Babu irin wannan tasha

core-preset-one-message = { $count ->
    [one] bugu { $count }
   *[other] bugu { $count }
} a saƙo ɗaya

core-preset-window = { $count ->
    [one] bugu { $count }
   *[other] bugu { $count }
} a cikin taga

core-preset-trips = Yana aiki a { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] kalma { $count }
   *[other] kalmomi { $count }
} a jeri, ana daidaita su a matsayin cikakkun kalmomi sai dai idan ka kewaye su da *.

core-preset-link-domains = Yankunan mahaɗi

core-preset-blocked-subdomains-included = { $count ->
    [one] yanki { $count }
   *[other] yankuna { $count }
} an toshe, har da ƙananan yankuna.

core-preset-same-message-repeated = Saƙo ɗaya da aka maimaita

core-preset-one-account-posting-same = Asusu ɗaya yana wallafa abu ɗaya akai-akai cikin { $minutes ->
    [one] minti { $minutes }
   *[other] mintuna { $minutes }
}. Ana yin watsi da manyan haruffa, alamomin rubutu da lambobi, don haka canza su ba zai taimaka ba.

core-preset-one-account-posting-the-same-thing = Asusu ɗaya yana wallafa abu ɗaya akai-akai. Ana yin watsi da manyan haruffa, alamomin rubutu da lambobi, don haka canza su ba zai taimaka ba.

core-preset-posting-too-fast = Wallafawa da sauri

core-preset-one-account-messages-counted = Ana ƙirga saƙonnin asusu ɗaya cikin kowane { $seconds ->
    [one] daƙiƙa { $seconds }
   *[other] daƙiƙu { $seconds }
}, komai abin da suka ce.

core-preset-mass-tagging = Ambato da yawa

core-preset-how-many-distinct-people = Adadin MUTANE DABAN-DABAN da saƙo ɗaya ya ambata. Ambatar mutum ɗaya akai-akai ana ƙirga ta sau ɗaya.

core-preset-many-accounts-one-line = Asusu da yawa, layi ɗaya

core-preset-more-separate-accounts-posting = Asusu daban-daban { $count } ko fiye suna wallafa layi ɗaya a lokaci ɗaya. Siffar raid.

core-preset-join-flood = Ambaliyar shiga

core-preset-more-joins-within-minutes = Shiga { $count } ko fiye cikin { $minutes ->
    [one] minti { $minutes }
   *[other] mintuna { $minutes }
}.

core-preset-new-account = Sabon asusu

core-preset-joined-less-than-hours = Ya shiga ƙasa da { $hours ->
    [one] awa { $hours }
   *[other] awanni { $hours }
} da suka wuce.

core-preset-barely-posted = Da kyar ya wallafa

core-preset-posted-most = Ya wallafa saƙonni { $count ->
    [one] { $count }
   *[other] { $count }
} a mafi yawa.

core-preset-someone-posts-word-from = Wani ya wallafa kalma daga jerinka.

core-preset-words-catch = Kalmomin da za a kama

core-preset-one-per-line-use = Ɗaya a kowane layi. Yi amfani da *kalma* don daidaitawa a cikin dogayen kalmomi.

core-preset-someone-posts-link-domain = Wani ya wallafa mahaɗi zuwa yankin da ke jerinka.

core-preset-domains-block = Yankunan da za a toshe

core-preset-one-per-line-matches = Ɗaya a kowane layi. Yana daidaitawa da yankin da ƙananan yankunansa.

core-preset-one-account-posting-same-thing-over-over = Asusu ɗaya yana wallafa abu ɗaya akai-akai cikin rabin sa'a. Ana yin watsi da manyan haruffa, alamomin rubutu da lambobi, don haka canza su ba zai taimaka ba.

core-preset-one-message-naming-crowd = Saƙo ɗaya da ke ambatar taron jama'a. Yana ƙirga mutane daban-daban, don haka ping ashirin ga mutum ɗaya mutum ɗaya ne — abin damuwa, amma ba raid ba.

core-preset-one-account-posting-faster = Asusu ɗaya yana wallafa da sauri fiye da yadda mutum zai iya rubutawa, komai abin da yake faɗa. Yana kama mai spam da ke canza rubutunsa kaɗan don ya yi kama da daban kowane lokaci.

core-preset-over-how-many-seconds = Cikin daƙiƙu nawa

core-preset-span-counts-within-10 = Lokacin da yake ƙirga a ciki. 10 yana kama kai-tsaye; 60 yana kama ambaliya mai ɗorewa.

core-preset-separate-accounts-posting-same = Asusu daban-daban suna wallafa layi ɗaya a lokaci ɗaya. Siffar raid.

core-preset-vector-defaults = Tsoffin Vector

core-preset-raid-detection-running-here = Gano raid, yana aiki a nan tuni. Buɗe shi don karanta kowace doka, ko ka adana nau'inka.

core-preset-swarm-fresh-accounts-posting = Tarin sababbin asusu suna wallafa layi ɗaya

core-preset-built-anti-raid-policy = Manufar Hana Raid da aka Gina a Ciki: tana gano raid tun da wuri kuma tana faɗakar da kai da jerin waɗanda ake zargi don a magance da sauri.

core-preset-what-these-rules-do = Abin da waɗannan dokoki ke yi

core-preset-every-rule-runs-here = Kowace doka da ke aiki a nan, bi da bi.

core-preset-how-much-takes-trip = Nawa ake buƙata don doka ta yi aiki, da yadda sakamakon yake da tabbas.

core-preset-scam-links = Mahaɗan Zamba

core-preset-blocks-link-shorteners-redirectors = Yana toshe masu gajarta mahaɗi da masu karkatarwa da zamba ke ɓoyewa a bayansu.

core-preset-claim-airdrop-bit-ly = Karɓi airdrop ɗinka a bit.ly/…

core-preset-only-catches-shorteners-bundled = Yana kama masu gajarta da ke jerin da aka haɗa kawai, da kowane yankin da ka ƙara.

core-preset-also-block-these-domains = Toshe waɗannan yankuna kuma

core-preset-one-per-line-bundled = Ɗaya a kowane layi. Ana haɗa jerin masu gajarta da aka haɗa kullum.

core-preset-never-flag-these-domains = Kada a taɓa yi wa waɗannan yankuna alama

core-preset-own-links-docs-anything = Mahaɗanka, takardu, duk abin da ka amince da shi.

core-preset-no-spam = Babu Spam

core-preset-same-message-over-over = Saƙo ɗaya akai-akai, daga asusu ɗaya ko da yawa.

core-preset-same-pitch-twelve-times = Tallan nan guda, sau goma sha biyu

core-preset-counts-shapes-not-words = Yana ƙirga siffofi, ba kalmomi ba: canza manyan haruffa, alamomin rubutu ko lambobi ba zai taimaka wa mai spam ba.

core-preset-word-filter = Tace Kalmomi

core-preset-any-list-words-choose = Kowane jerin kalmomi da ka zaɓa, tare da keɓantattu na kowace tasha.

core-preset-spoilers-slurs-scam-phrase = Bayyana asiri, zagi, ko kalmar zamba

core-preset-whole-words-default-filtering = Cikakkun kalmomi ta tsohuwa, don haka tace "art" ba ta taɓa "start" ba.

core-preset-allowed-these-channels = An yarda a waɗannan tashoshi

core-preset-filter-ignores-these-channels = Tacen tana yin watsi da waɗannan tashoshi gaba ɗaya.

core-preset-mass-tagging-name = Ambato da Yawa

core-preset-one-message-names-crowd = Saƙo ɗaya da ke ambatar taron jama'a, ba mutum ɗaya ba.

core-preset-post-tagging-twelve-people = Wallafa da ke ambatar mutane goma sha biyu a lokaci ɗaya

core-preset-counts-distinct-people-per = Yana ƙirga mutane daban-daban a kowane saƙo: yin ping ga mutum ɗaya sau ashirin ana karanta shi a matsayin ɗaya, domin haka ne.

core-preset-announcement-channels-where-tagging = Tashoshin sanarwa inda ambatar kowa shi ne manufar.

core-preset-rate-limit = Iyakar Gudu

core-preset-too-many-messages-too = Saƙonni da yawa da sauri daga asusu ɗaya, komai abin da suka ce.

core-preset-twelve-messages-ten-seconds = Saƙonni goma sha biyu cikin daƙiƙu goma

core-preset-counts-messages-not-content = Yana ƙirga saƙonni, ba abun ciki ba: mai rubutu da sauri a tasha mai ɗumi na iya jawo shi, don haka yi samfoti kafin kunnawa.

core-preset-start-from-scratch = Fara daga farko

core-preset-empty-policy-name-add = Manufa maras komai. Ba ta suna, ƙara dokokin da kake so, yi samfoti kafin wani abu ya yi aiki.

core-preset-whatever-community-actually-needs = Duk abin da wannan al'umma take buƙata da gaske

core-preset-policy-no-rules-catches = Manufa marar dokoki ba ta kama komai, kuma samfotin zai gaya maka haka.

core-preset-policy-name = Sunan manufa

core-preset-what-will-see-list = Abin da za ka gani a jeri.

core-preset-add-many-like-any = Ƙara yawan da kake so. Kowanne a cikinsu na iya yanke hukunci shi kaɗai.

core-preset-these-channels-ignored-entirely = Ana yin watsi da waɗannan tashoshi gaba ɗaya.

core-preset-new-policy = Sabuwar manufa

core-preset-words = Kalmomi

core-preset-patterns = Tsare-tsare

core-preset-rules = Dokoki

core-preset-expressions = { $count ->
    [one] magana { $count }
   *[other] maganganu { $count }
} da ake daidaitawa da kowane saƙo.

core-preset-hits = { $count ->
    [one] bugu { $count }
   *[other] bugu { $count }
}

core-preset-then = { $first }, sannan { $next }

core-policy-posted-same-message-other = Ya wallafa saƙo ɗaya da na sauran { $count ->
    [one] memba { $count }
   *[other] membobi { $count }
} — “{ $quoted }”

core-policy-joined-burst = Ya shiga cikin tarin { $count }

core-policy-barely-posted = Da kyar ya wallafa

core-policy-repeated-one-message-times = Ya maimaita saƙo ɗaya { $count ->
    [one] sau ɗaya
   *[other] sau { $count }
}

core-policy-posted-flagged-link = Ya wallafa { $count ->
    [one] mahaɗi { $count } da aka yi wa alama
   *[other] mahaɗai { $count } da aka yi musu alama
}

core-policy-posted-flagged-link-s = Ya wallafa { $count ->
    [one] mahaɗi { $count } da aka yi wa alama
   *[other] mahaɗai { $count } da aka yi musu alama
}: { $domains }

core-policy-used-time = Ya yi amfani da { $name } { $count ->
    [one] (sau ɗaya)
   *[other] (sau { $count })
}

core-policy-matched-rule = Ya dace da doka { $rule }

core-policy-long-standing-member = Memba na dogon lokaci

core-policy-sent-messages = Ya aika { $count ->
    [one] saƙo { $count }
   *[other] saƙonni { $count }
} cikin { $seconds }s

core-raid-community-owner = Mamallakin al'umma

core-raid-holds-role = Yana da matsayi

core-raid-posted-same-message-other = Ya wallafa saƙo ɗaya da na sauran { $count ->
    [one] memba { $count }
   *[other] membobi { $count }
}

core-raid-joined-last-24h = Ya shiga cikin awanni 24 da suka wuce

core-raid-never-posted = Bai taɓa wallafawa ba

core-raid-only-message = Saƙo { $count ->
    [one] { $count }
   *[other] { $count }
} kawai

core-raid-repeats-one-message = Yana maimaita saƙo ɗaya

core-raid-long-standing-active-member = Memba mai aiki na dogon lokaci

core-raid-varied-conversation-history = Tarihin tattaunawa iri-iri

core-community-svg-supported-community-icons = Ba a goyi bayan SVG ga alamomi ko banners na al'umma ba

core-community-relay-stopped-answering = Relay ya daina amsawa

core-community-still-connecting-wait-moment = { $network } yana haɗawa har yanzu. Jira ɗan lokaci ka sake gwadawa.

core-community-none-community-relays-reachable = Babu ko ɗaya daga relays na wannan al'umma da za a iya isa gare shi a { $network }.

core-community-no-relay-accepted-event = Babu relay da ya karɓi abin da ya faru

core-community-no-relay-accepted-the-event-within = Babu relay da ya karɓi abin da ya faru cikin { $seconds }s

core-community-only-community-staff-hold = Ma'aikatan al'umma kawai ke riƙe da maɓallin rubutu na wannan al'umma; ka nemi admin ya sake aika ƙarin girmanka

core-community-already-invite-link-labeled = Kana da mahaɗin gayyata mai suna “{ $label }” tuni. Zaɓi wani suna daban.

core-community-needs-permission = { $action } yana buƙatar izinin { $permission }

core-community-category-needs-name = Rukuni yana buƙatar suna

core-community-holds-most-categories = Al'umma tana ɗaukar rukunoni { $max } a mafi yawa

core-community-no-room-another-category = Babu sarari ga wani rukuni

core-community-no-room-between-those = Babu sarari tsakanin waɗannan rukunoni

core-community-no-room-between-those-channels = Babu sarari tsakanin waɗannan tashoshi

core-community-category-sets-own-permissions = Wannan rukuni yana saita izininsa, don haka tasha a ciki tana buƙatar Sarrafa Matsayi a kansu

core-community-duplicate-private-channel-read = Ba za ka iya kwafar tasha ta sirri da ba za ka iya karantawa ba

core-community-channel-permissions-set-above = Wannan tasha tana da izini da aka saita sama da matsayinka, don haka wanda ya fi ka ne kaɗai zai iya kwafar ta

core-community-channel-made-but-not = An ƙirƙiri tashar, amma ba a kwafa komai a kanta ba: { $error }

core-community-no-room-order-these = Babu sarari don tsara waɗannan

core-community-making-channel-private-needs = Mayar da tasha ta sirri yana buƙatar al'umma ta kasance a kan sababbin matsayi

core-community-only-edit-private-channel = Za ka iya gyara tasha ta sirri da za ka iya karantawa kawai
core-community-turn-view-channel-back = Sake kunna “Duba Tasha” ga kowa kafin ka mai da wannan tashar ta jama’a

core-community-channel-public-every-member = Tashar ta jama'a ce: kowane memba yana karanta ta tuni

core-community-channel-is-public-every-member-already = Tashar ta jama'a ce — kowane memba yana karanta ta tuni

core-community-not-authorized-manage-channel = Ba ka da izinin sarrafa damar shiga wannan tasha

core-community-channel-no-permission-less = Tashar ba ta da matsayin shiga mara izini da za a bayar

core-community-channel-public-there-no = Tashar ta jama'a ce — babu damar shiga da za a soke

core-community-owner-supreme-cannot-removed = Mamallaki shi ne babba kuma ba za a iya cire shi ba

core-community-channel-access-role-not = Matsayin shiga na wannan tasha bai naɗu ba tukuna — sake gwadawa idan control plane ya ba da shi

core-community-we-hold-no-key = Ba mu da maɓalli na wannan tasha, don haka ba za mu iya sauya shi ba

core-community-roster-read-whole-no = Ba a iya karanta jerin gaba ɗaya ba, don haka ba a sauya maɓallin kowace tasha ba tukuna

core-community-the-roster-couldn-t-be-read = Ba a iya karanta jerin gaba ɗaya ba, don haka ba a sauya maɓallin kowace tasha ba tukuna; ana sake gwadawa a bi na gaba

core-community-too-many-invite-links = Mahaɗan gayyata sun yi yawa da za a daidaita: soke wasu, ko ka bar su su ƙare, tukuna

core-community-private-channel-key-not = Maɓallin wannan tasha ta sirri bai iso ba tukuna

core-community-copy-invite-list-read = Ba a iya karanta kwafin jerin gayyatarka ba, don haka ba a rubuta a kansa ba: { $error }

core-community-channel-pins-sealed-under = Maƙallan wannan tasha an rufe su da maɓallin da ba ka da shi; maƙalawa zai share su

core-community-channel-already-holds-pins = Wannan tasha tana ɗauke da maƙallai { $max } tuni; cire ɗaya tukuna
core-dm-already-holds-pins = Wannan hirar tana da maƙalallun saƙonni { $max } tuni. Cire ɗaya tukuna.

core-community-message-not-found-device = Ba a sami saƙon a tarihin wannan na'ura ba

core-community-message-wrap-no-longer = Relays na wannan al'umma ba sa ba da wrap na saƙon kuma

core-community-message-from-key-epoch = Wannan saƙo daga zamanin maɓalli ne da wannan na'ura ba ta da shi kuma

core-community-message-seal-form-cannot = Ba za a iya maƙala siffar seal na wannan saƙo ba

core-community-message-proof-did-not = Hujjar wannan saƙo ba ta tabbata ba

core-community-message-from-root-epoch = Wannan saƙo daga zamanin tushe ne da wannan na'ura ba ta da shi kuma

core-community-no-invite-list-found = Ba a sami jerin gayyata da za a soke daga gare shi ba

core-community-control-plane-read-whole = Ba a iya karanta Control Plane gaba ɗaya ba

core-community-invite-expired = Wannan gayyata ta ƙare

core-community-invite-link-been-revoked = An soke wannan mahaɗin gayyata

core-community-invite-bundle-not-found = Ba a sami fakitin gayyata a relays ba

core-community-timed-out-here-until = An dakatar da kai a nan har zuwa { $time }

core-community-not-authorized-kick-member = Ba ka da izinin fitar da wannan memba

core-community-only-time-out-members = Za ka iya dakatar da membobin da ke ƙasa da kai kawai, da izinin Dakatar da Membobi

core-community-nickname-hold-line-breaks = Laƙabi ba zai ƙunshi karyewar layi ko haruffan sarrafawa ba

core-community-nickname-most-characters = Laƙabi haruffa { $max } ne a mafi yawa

core-community-change-nickname-here = Ba za ka iya canza laƙabinka a nan ba

core-community-only-change-nicknames-members = Za ka iya canza laƙabin membobin da ke ƙasa da kai kawai, da izinin Sarrafa Sunayen Laƙabi

core-community-do-not-outrank-member = Ba ka fi wannan memba matsayi ba

core-community-rescuing-stranded-members-requires = Ceton membobin da suka maƙale yana buƙatar ikon sauya maɓalli (mamallaki ko BAN)

core-community-rescue-requires-split-community = Ceto yana buƙatar al'umma da aka raba (ba a riƙe control pk ba)

core-community-dissolved-accepts-no-new = An rushe wannan al'umma — ba ta karɓar sababbin ayyukan sa ido

core-community-hide-message-channel = Ba za ka iya ɓoye wannan saƙo a wannan tasha ba
core-community-hide-system-channel = Ba za ka iya ɓoye saƙonnin tsarin a wannan tasha ba

core-community-only-owner-dissolve-community = Mamallaki kaɗai zai iya rushe al'umma

core-community-been-dissolved-cannot-founded = An rushe wannan al'umma; ba za a iya sake kafa ta ba

core-community-founding-requires-ban-permission = Sake kafawa yana buƙatar izinin BAN da kasancewa sama da kowane memba da aka cire

core-community-control-plane-too-deep = Control plane na al'umma ya yi zurfi da yawa don a karanta shi gaba ɗaya a yanzu; an dakatar da sake kafawa don kada a bar wani memba a baya.

core-community-do-member = Ba za ka iya yin haka ga wannan memba ba

core-community-move-them-voice-channel = Mayar da su zuwa tashar murya

core-community-banned-from-community = An hana ka shiga wannan al'umma

core-community-fragment-would-not-open = Wani guntu bai buɗe ba, kuma yana iya zama sabon kwafi — an ƙi rubutawa

core-community-no-relay-we-write = Babu relay da muke rubutawa a kai da ya amsa karatun

core-community-hold-fragments-refusing-rewrite = Muna da guntaye { $count } cikin { $total } — an ƙi sake rubuta jerin da ba mu karanta gaba ɗaya ba

core-community-tombstone-published-but-relays = An wallafa tombstone amma ba ya kan relays

core-community-admin-rights-synced-device = Ikon adminka bai daidaita a wannan na'ura ba tukuna — sake buɗe al'umma ka sake gwadawa

core-community-founded-mid-action-epoch = Al'umma ta sake kafuwa a tsakiyar aiki (zamani { $old } -> { $new }); sake gwadawa

core-community-hold-community-staff-write = Ba ka da maɓallin rubutu na ma'aikatan wannan al'umma, don haka ba za ka iya ƙara girma zuwa ma'aikaci ba tukuna

core-community-held-staff-write-key = Maɓallin rubutu na ma'aikata da aka riƙe na wannan al'umma ya lalace; sake daidaitawa kafin ƙara girma

core-community-only-community-owner-grant = Mamallakin al'umma kaɗai zai iya ba da @admin

core-community-only-community-owner-revoke = Mamallakin al'umma kaɗai zai iya soke @admin

core-community-managing-roles-needs-manage = Sarrafa matsayi yana buƙatar izinin Sarrafa Matsayi

core-community-role-current-state-could = Ba a iya samo halin yanzu na wannan matsayi ba; sake gwadawa idan relays sun ba da control plane

core-community-holds-most-roles = Al'umma tana ɗaukar matsayi { $max } a mafi yawa

core-community-there-no-room-beneath = Babu sarari a ƙasan matsayinka don sabo; sake tsara matsayi tukuna

core-community-give-role-permissions-hold = Ba za ka iya ba matsayi izinin da ba ka da shi ba

core-community-only-edit-roles-beneath = Za ka iya gyara matsayin da ke ƙasa da naka kawai

core-community-role-channel-changed-once = Ba za a iya canza tashar matsayi bayan an ƙirƙira shi ba

core-community-move-permissions-hold = Ba za ka iya motsa "{ $role }" ba: yana da izinin da ba ka da su

core-community-still-uses-legacy-roster = Wannan al'umma tana amfani da tsohon jeri har yanzu

core-community-roles-read-try-again = Ba a iya karanta matsayin al'umma ba; sake gwadawa

core-community-no-room-left-bottom = Babu sauran sarari a ƙasa; sake tsara matsayi tukuna

core-community-only-move-roles-beneath = Za ka iya motsa matsayin da ke ƙasa da naka kawai, zuwa wuri a ƙasa da naka

core-community-no-room-between-those-roles-move = Babu sarari tsakanin waɗannan matsayi; motsa maƙwabci tukuna

core-community-moving-there-would-take = Motsa "{ $role }" zuwa can zai ɗauke shi daga membobin da ba za ka iya ba su ba

core-community-only-delete-roles-beneath = Za ka iya goge matsayin da ke ƙasa da naka kawai

core-community-give-everyone-permissions-hold = Ba za ka iya ba kowa izinin da ba ka da shi ba

core-community-only-channel-permissions-set = Izinin tasha ne kawai za a iya saita wa kowace tasha

core-community-no-such-channel-category = Babu irin wannan tasha ko rukuni

core-community-owner-holds-every-permission = Mamallaki yana da kowane izini a ko'ina

core-community-only-set-permissions-hold = Za ka iya saita izinin da kake da shi kawai, ga matsayi da membobin da ke ƙasa da kai

core-community-syncing-swaps-permissions-set = Daidaitawa yana musanya izinin da ba za ka iya saitawa ba; ka nemi wanda zai iya

core-community-change-who-see-private = Ba za ka iya canza wanda zai iya ganin wannan tasha ta sirri ba: ba ka da damar shiga ta kai kanka.

core-community-device-hold-channel-key = Wannan na'ura ba ta da maɓallin wannan tasha

core-community-active-signer-account = Mai sa hannu mai aiki ba na wannan asusu ba ne

core-community-roster-read-whole-no-key-delivered = Ba a iya karanta jerin gaba ɗaya ba; ba a isar da maɓalli ba

core-community-only-owner-moves-community = Mamallaki kaɗai ke mayar da al'umma zuwa sababbin matsayi

core-community-already-uses-new-roles = Wannan al'umma tana amfani da sababbin matsayi tuni

core-community-moves-new-roles-most = Al'umma tana komawa sababbin matsayi da tashoshi { $max } a mafi yawa

core-community-too-many-roles-carry = Matsayi sun yi yawa da za a ɗauka

core-community-the-control-plane-couldn-t-be = Ba a iya karanta control plane gaba ɗaya ba; ba a canza komai ba

core-community-member-holds-permissions-their = Wannan memba yana da izinin da ba ka da su, don haka ba za a iya riƙe hukuncinsa ba; ka nemi wanda ke da su

core-community-member-decided-more-than = Wannan memba ya yanke hukunci fiye da yadda rikodi ɗaya zai iya riƙewa; ba a canza komai ba

core-community-member-earlier-record-being = Ba a ba da rikodin wannan memba na baya ba; ba a canza komai ba, sake gwadawa nan ba da jimawa ba

core-community-only-owner-sets-owner = Mamallaki kaɗai ke saita matsayin mamallaki

core-community-owner-holds-roles-only = Mamallaki yana da matsayi ne a kan sababbin matsayi kawai

core-community-only-change-roles-members = Za ka iya canza matsayin membobin da ke ƙasa da kai kawai

core-community-grant-beneath-own-role = Ba za ka iya ba da "{ $role }" ba: ba ya ƙasa da matsayinka

core-community-remove-beneath-own-role = Ba za ka iya cire "{ $role }" ba: ba ya ƙasa da matsayinka

core-community-member-holds-most-roles = Memba yana ɗaukar matsayi { $max } a mafi yawa

core-community-give-opens-access-someone = Ba za ka iya ba da { $what } ba: yana buɗe { $channels } da ba ka da damar shiga. Sai wanda ke da damar ya yi, ko ka samu damar tukuna.

core-community-member-current-grant-could = Ba a iya samo ba da izinin wannan memba na yanzu ba; sake gwadawa idan relays sun ba da control plane

core-community-editing-banlist-needs-ban = Gyara jerin hanawa yana buƙatar izinin BAN

core-community-you-do-not-outrank-a-member = Ba ka fi memba da wannan hanawa ta shafa matsayi ba

core-community-private-channel-details-sealed = Bayanan wannan tasha ta sirri an rufe su da maɓallin da wannan na'ura ba ta da shi

core-community-history-read-full-try = Ba a iya karanta tarihin wannan al'umma gaba ɗaya ba; sake gwadawa cikin ɗan lokaci

core-move-relay-address = { $address } ba adireshin relay ba ne

core-move-community-needs-least-one = Al'umma tana buƙatar relay ɗaya aƙalla

core-move-community-lists-most-relays = Al'umma tana jera relays { $max } a mafi yawa

core-move-answer = { $relay } bai amsa ba

core-move-account-changed-during-move = Asusun ya canza yayin komawar

core-move-accept-which-concord-community = { $relay } ba ya karɓar { $what }, wanda al'ummar Concord ke buƙata, don haka ba a canza komai ba. Ya ce: { $error }

core-move-rate-limiting-check-relay = Yana iyakance gudun binciken, kuma relay da ke jefar da abin da ya karɓa lokacin cunkoso zai rasa wallafe-wallafen wannan al'umma idan akwai hayaniya.

core-move-said-saved-test-but = { $relay } ya ce ya adana gwajin { $what } amma bai mayar da shi ba, don haka ba a canza komai ba.{ $load }

core-move-only-reached-over-device = Za a iya isa ga { $relay } ta { $kind } kawai, kuma wannan na'ura ba ta amfani da { $kind } a yanzu, don haka ba a iya dubawa ba kuma ba a canza komai ba.

core-move-checking = Ana duba { $relay }

core-move-checking-relays = Ana duba { $count ->
    [one] relay { $count }
   *[other] relays { $count }
}

core-move-copying-message-history-far = Ana kwafar tarihin saƙonni ({ $count } zuwa yanzu)

core-move-refused-some-message-history = { $relay } ya ƙi wani ɓangare na tarihin saƙonni ({ $error })

core-move-catching-up-anything-posted = Ana cim ma duk abin da aka wallafa a tsakanin

core-move-channel-histories-read-whole = { $count ->
    [one] tarihin tasha { $count }
   *[other] tarihin tashoshi { $count }
} ba a iya karanta shi gaba ɗaya daga tsofaffin relays ba, don haka wasu tsofaffin wallafe-wallafe na iya ɓacewa a sababbin

core-move-reading-community-from-relays = Ana karanta al'umma daga relays ɗinta

core-move-none-relays-could-read = Ba a iya karanta ko ɗaya daga relays ɗinta ba

core-move-read-end = Ba a iya karanta { $relay } har ƙarshe ba

core-move-read-whole = Ba a iya karanta shi gaba ɗaya ba

core-move-community-rules-read-full = Ba a iya karanta dokokin wannan al'umma gaba ɗaya ba ({ $error }), don haka ba a canza komai ba.

core-move-parts-community-history-read = { $count ->
    [one] ɓangare { $count }
   *[other] ɓangarori { $count }
} na tarihin al'umma ba a iya karanta shi gaba ɗaya daga tsofaffin relays ɗinta ba

core-move-copying-community-structure = Ana kwafar tsarin al'umma

core-move-accept-all-community-events = { $relay } bai karɓi dukan abubuwan da suka faru a al'umma ba, don haka ba a canza komai ba. Ya ce: { $error }

core-move-confirming-holds = Ana tabbatar da cewa { $relay } yana riƙe da shi

core-move-accepted-community-events-but = { $relay } ya karɓi abubuwan da suka faru a al'umma amma bai mayar da su duka ba, don haka ba a canza komai ba.

core-move-announcing-move = Ana sanar da komawar

core-move-community-no-longer-held = Ba a riƙe wannan al'umma kuma

core-move-community-relays-changed-while = Relays na al'umma sun canza yayin wannan komawa, don haka ba a yi sanarwa ba; sake gwadawa

core-move-none-current-relays-took = Babu ko ɗaya daga relays na yanzu da ya karɓi sanarwar, don haka membobi ba za su iya sanin komawar ba kuma ba a canza komai ba ({ $error })

core-move-take-announcement = { $relay } bai karɓi sanarwar ba ({ $error })

core-move-updating-community-list = Ana sabunta jerin al'ummominka

core-channel-join-calls-channel = Ba za ka iya shiga kira a wannan tasha ba

core-channel-only-channel-writers-post = Marubutan wannan tasha ne kaɗai za su iya wallafawa a nan

core-crypto-account-changed-before-write = Asusun ya canza kafin wannan rubutu; maɓallinsa ba a buɗe yake ba kuma

core-crypto-decryption-failed-wrong-key = Buɗe ɓoyewa ya gaza (maɓalli ba daidai ba ko bayanai sun lalace)

core-crypto-account-key-derivation-from = Samar da maɓallin wannan asusu daga sabon Vector ne; sabunta don buɗe shi

core-crypto-account-key-derivation-record = Rikodin samar da maɓallin wannan asusu ya lalace

core-crypto-account-encryption-changed-while = Ɓoyewar wannan asusu ta canza yayin buɗewa; sake shigar da PIN ɗinka

core-crypto-incorrect-password = Kalmar sirri ba daidai ba ce

core-crypto-encryption-failed = Ɓoyewa ta gaza: { $error }

core-crypto-file-too-large-encrypt = Fayil ya yi girma da yawa don a ɓoye shi a matsayin abin haɗawa ɗaya (fiye da 64 GiB)

core-crypto-refusing-download-name-outside = An ƙi sunan saukewa a wajen babban fayil na saukewa

core-crypto-file-changed-while-being = Fayil ɗin ya canza yayin da ake aikawa. Sake haɗa shi don aikawa.

core-delete-account-changed-before-deletion = Asusun ya canza kafin a sa hannu kan gogewar

core-emoji-pack-not-found-any = Ba a sami fakiti a kowane relay ba

core-emoji-equip-most-packs-remove = Za ka iya ɗaukar fakiti { $max } a mafi yawa. Cire ɗaya don ƙara wani.

core-emoji-pack-hold-most-emojis = Fakiti yana iya ɗaukar emojis { $max } a mafi yawa.

core-emoji-cannot-delete-pack-own = Ba za a iya goge fakitin da ba naka ba

core-emoji-account-swapped-during-reorder = An musanya asusu yayin sake tsarawa — an dakatar

core-send-too-large-send-once = Ya yi girma da yawa don aikawa: { $size } bayan ɓoyewa, relays suna karɓar 64 KB a mafi yawa

core-send-read-file = Ba a iya karanta fayil ɗin ba: { $error }

core-send-upload-failed = Ɗorawa ta gaza:

core-send-upload-failed-error = Ɗorawa ta gaza: { $error }

core-send-no-relay-accepted-message = Babu relay da ya karɓi saƙon.

core-send-failed-send-dm-after = An kasa aika DM bayan ƙoƙari { $max } (babu relay da ya karɓi gift-wrap)

core-send-invalid-npub = npub mara inganci: { $error }

core-i2p-service-port-i2p-sam = Sabis ɗin da ke port { $port } ba SAM bridge na I2P ba ne.

core-i2p-sam-port = SAM { $version } a port { $port }

core-i2p-not-answering = Ba ya amsawa

core-i2p-building = Ana ginawa… { $seconds }s

core-i2p-off-i2p-only = A kashe (I2P Kawai)

core-i2p-no-outproxy-answering = Babu outproxy da ke amsawa

core-i2p-through = Ta { $name }

core-i2p-not-used-yet = Ba a yi amfani da shi ba tukuna

core-i2p-reach-i2p-router-127 = Ba a iya isa ga router ɗin I2P ɗinka a 127.0.0.1:{ $port }.

core-i2p-router-open-session = Router ɗinka bai iya buɗe zama ba: { $error }

core-i2p-lost-i2p-session-reconnecting = An rasa zaman I2P. Ana sake haɗawa.

core-i2p-refused-port = An ƙi port { $port } ({ $code })

core-i2p-busy = Yana kan aiki ({ $code })

core-i2p-router-closed-session = Router ya rufe zaman

core-i2p-router-closed-connection = Router ya rufe haɗin

core-i2p-no-router-answered-port = Babu router da ya amsa a port { $port }

core-i2p-found-router-sam = An sami router. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Babu router da ya amsa a wannan port.

core-i2p-port-sam-bridge = Wannan port ba SAM bridge ba ne.

core-i2p-router-asks-sam-username = Router ɗinka yana neman sunan mai amfani da kalmar sirri na SAM.

core-i2p-router-turned-down-sam = Router ɗinka ya ƙi sunan mai amfani ko kalmar sirri na SAM.

core-i2p-router-sam-too-old = SAM na router ɗinka ya tsufa da yawa. Vector yana buƙatar 3.2 ko sabo.

core-i2p-router-speaks-sam-vector = Router ɗinka yana magana da SAM { $version }. Vector yana buƙatar 3.2 ko sabo.

core-i2p-looking = Ana nema…

core-i2p-tunnels = Tunnels

core-i2p-ready = A shirye

core-i2p-waiting = Ana jira…

core-image-svg-images-supported-use = Ba a goyi bayan hotunan SVG ba; yi amfani da PNG, JPEG, GIF ko WebP

core-image-not-image-vector-read = Ba hoton da Vector zai iya karantawa ba ne (PNG, JPEG, GIF ko WebP)

core-image-read-strip-metadata = Ba a iya karanta wannan { $format } don cire metadata ɗinsa ba

core-image-x-too-many-pixels = Wannan hoto { $width }x{ $height } ne: pixels sun yi yawa da za a sake ɓoyewa

core-image-brought-under-kb = Ba za a iya rage wannan hoto zuwa ƙasa da { $size } KB ba

core-image-gif-declares-x-canvas = Wannan GIF ya bayyana canvas na { $width }x{ $height }; mafi yawa 4096x4096

core-inbox-i2p-only-their-inbox = I2P Kawai a kunne yake, don haka relays na akwatin saƙonsu a kashe suke.

core-inbox-their-inbox-relays-only = Za a iya isa ga relays na akwatin saƙonsu ta { $network } kawai.

core-inbox-none-their-inbox-relays = Babu ko ɗaya daga relays na akwatin saƙonsu da za a iya isa gare shi a wannan hanyar sadarwa.

core-inbox-i2p-only-vector-find = I2P Kawai a kunne yake, don haka Vector ba zai iya samun relays na akwatin saƙonsu ba.

core-inbox-vector-find-their-inbox = Vector ba zai iya samun relays na akwatin saƙonsu a wannan hanyar sadarwa ba.

core-app-dms-no-per-message = DM ba su da ƙarewar lokaci na kowane saƙo

core-app-only-own-author-withdraw = Marubucinsa kaɗai zai iya janye martani

core-app-empty-image-file = Fayil ɗin hoto babu komai

core-app-no-blossom-servers-configured = Ba a saita sabobin Blossom ba

core-app-not-vector-invite-link = Ba mahaɗin gayyata na Vector ba ne

core-app-community-been-dissolved-invite = An rushe wannan al'umma — an cire gayyatar

core-app-npub-hex-pubkey = { $bot } ba npub ko hex pubkey ba ne

core-app-empty-file = Fayil babu komai

core-app-community-been-dissolved = An rushe wannan al'umma

core-app-reacted-message-not-found = Ba a sami saƙon da aka yi wa martani ba

core-app-message-not-found-already = Ba a sami saƙo ba (an riga an goge shi?)

core-app-no-such-channel-community = Babu irin wannan tasha a wannan al'umma

core-app-private-channel-no-key = Wannan tasha ta sirri ba ta da maɓalli tukuna (ana jiran isar da sabon maɓalli)

core-app-moderation-tools-require-concord = Kayan sa ido suna buƙatar al'ummar Concord v2

core-app-policies-require-concord-v2 = Manufofi suna buƙatar al'ummar Concord v2

core-app-policy-exceeds-maximum-document = Manufa ta wuce matsakaicin girman takarda

core-app-none-relays-answered = Babu ko ɗaya daga relays ɗinka da ya amsa

core-app-founding-requires-concord-v2 = Sake kafawa yana buƙatar al'ummar Concord v2

core-app-kicking-requires-concord-v2 = Fitarwa tana buƙatar al'ummar Concord v2

core-app-pins-only-available-concord = Maƙallai suna samuwa ne kawai a al'ummomin Concord v2

core-app-message-not-pinned = Ba a maƙala wannan saƙo ba

core-app-pin-carries-no-attachment = Wannan maƙalla ba ta ɗauke da abin haɗawa ba

core-app-roles-need-concord-v2 = Matsayi suna buƙatar al'ummar Concord v2

core-app-new-roles-channel-access = A sababbin matsayi, ana saita damar shiga tasha a kan tashar

core-app-needs-concord-v2-community = Wannan yana buƙatar al'ummar Concord v2

core-app-rescuing-requires-concord-v2 = Ceto yana buƙatar al'ummar Concord v2

core-app-community-image-url-refused = An ƙi URL na hoton al'umma: { $error }

core-app-community-image-too-large = Hoton al'umma ya yi girma da yawa

core-app-community-image-failed-integrity = Hoton al'umma ya kasa cin gwajin amincinsa

core-app-relay-address = { $relay } ba adireshin relay ba ne

core-app-voice-relay-https-address = { $relay }: relay na murya adireshin https:// ne

core-app-most-voice-relays = Relays na murya { $max } a mafi yawa

core-app-join-leave-messages-go = Saƙonnin shiga da fita suna zuwa tashar hira

core-app-new-members-start-public = Sababbin membobi suna farawa a tashar rubutu ko dandalin tattaunawa ta jama'a

core-app-send-uncompressed-share = { $error }; aika shi ba tare da matsewa ba don raba shi yadda yake

core-app-invalid-nsec = nsec mara inganci: { $error }

core-media-file-changed-while-being = Fayil ɗin ya canza yayin da ake shigar da shi

core-media-keep-file = Ba a iya riƙe fayil ɗin ba: { $error }

core-net-only-http-urls-allowed = URL na HTTP(S) kawai aka yarda da su

core-net-private-internal-ip-addresses = Ba a yarda da adiresoshin IP na sirri/ciki ba

core-net-local-hostnames-not-allowed = Ba a yarda da sunayen host na gida ba

core-net-vector-open-local-proxy = Vector bai iya buɗe proxy ɗinsa na gida ba.

core-net-network-changed = Hanyar sadarwa ta canza.

core-embed-not-post-article-video = Ba nuni ga wallafa, labari ko bidiyo ba ne

core-embed-not-found-any-relay = Ba a samu a kowane relay ba

core-embed-repost-say-what-reposted = Wannan sake wallafawa ba ya faɗin abin da aka sake wallafawa

core-embed-reposted-post-wasn-found = Ba a sami wallafar da aka sake wallafawa ba

core-embed-unsupported-nostr-event-kind = Abin da ya faru a Nostr ba a goyi bayansa ba (nau'i { $kind })

core-notify-sent-message = Ya aika saƙo

core-notify-sent-you-a-message = Ya aiko maka saƙo

core-notify-new-message = Sabon saƙo

core-notify-received-message = Ka karɓi saƙo

core-pins-pin-up-chats-unpin = Za ka iya maƙala hirarraki { $max } a mafi yawa — cire maƙalar ɗaya tukuna

core-pins-chat-not-pinned = Ba a maƙala wannan hira ba

core-profile-relays-one-vector-read = Bayanan martabarka a relays ba irin da Vector zai iya karantawa ba ne, don haka an bar shi yadda yake

core-profile-find-profile-relays = Ba a iya samun bayanan martabarka a relays ɗinka ba

core-profile-read-profile-from-relays = Ba a iya karanta bayanan martabarka daga relays ɗinka ba

core-rail-arranged-newer-version-vector = Wani sabon sigar Vector ne ya tsara wannan jere

core-rail-holds-most-folders = Jere yana ɗaukar manyan fayiloli { $max } a mafi yawa

core-rail-no-such-folder = Babu irin wannan babban fayil

core-rail-no-such-row = Babu irin wannan layi

core-rail-no-such-community = Babu irin wannan al'umma

core-download-file-exceeds-maximum-download = Fayil ya wuce matsakaicin girman saukewa

core-download-cancelled = An soke saukewa

core-download-failed-prepare-download = An kasa shirya saukewar

core-download-failed-save-download = An kasa adana saukewar

core-expiry-message-already-expired = Wannan saƙo ya riga ya ƙare

core-signer-network-changed-try-again = Hanyar sadarwa ta canza. Sake gwadawa.

core-signer-connected-yet = Mai sa hannunka bai haɗu ba tukuna.

core-signer-invalid-bunker-url = URL na bunker mara inganci: { $error }

core-start-pinned = Ba za a iya maƙala wannan ba

core-start-pins-were-arranged-newer = Wani sabon Vector ne ya tsara maƙallanka; sabunta don canza su

core-start-holds-up-pins = Start yana ɗaukar maƙallai { $max } a mafi yawa

core-sync-archive-full-chats = Ma'ajiyar ta cika (hirarraki { $max })

core-sync-still-syncing-settings-try = Ana daidaita saitunanka har yanzu, sake gwadawa cikin ɗan lokaci

core-sync-list-full-would-no = Wannan jeri ya cika: ba zai ƙara shiga abin da ya faru ɗaya ba

core-tor-exit-timed-out-reaching = Tor exit ya ƙare lokaci yana isa ga wannan sabar.

core-tor-timed-out-building-path = Tor ya ƙare lokaci yana gina hanya. Sake gwadawa.

core-tor-server-refused-connection-from = Wannan sabar ta ƙi haɗin daga Tor.

core-tor-no-tor-exit-allows = Babu Tor exit da ya yarda da wannan port.

core-tor-exit-find-server = Tor exit bai iya samun wannan sabar ba.

core-tor-exit-reach-server = Tor exit bai iya isa ga wannan sabar ba.

core-tor-server-closed-connection = Wannan sabar ta rufe haɗin.

core-tor-relays-busy-try-again = Relays na Tor suna kan aiki. Sake gwadawa.

core-tor-onion-service-found = Ba a iya samun wannan sabis ɗin onion ba.

core-tor-onion-service-online-right = Wannan sabis ɗin onion ba ya kan layi a yanzu.

core-tor-reach-onion-service = Ba a iya isa ga wannan sabis ɗin onion ba.

core-tor-onion-service-answered-incorrectly = Wannan sabis ɗin onion ya amsa ba daidai ba.

core-tor-onion-service-needs-key = Wannan sabis ɗin onion yana buƙatar maɓalli da Vector ba shi da shi.

core-tor-onion-address-valid = Wannan adireshin onion ba shi da inganci.

core-tor-reach-server = Tor bai iya isa ga wannan sabar ba.

core-tor-needs-data-directories = Tor yana buƙatar directories na bayanansa.

core-tor-timed-out-after = Tor ya ƙare lokaci bayan { $seconds }s.

core-tor-closed-connection = Tor ya rufe haɗin.

core-tor-program-port-tor = Shirin da ke wannan port ba Tor ba ne.

core-tor-refused-vector-connection = Tor ya ƙi haɗin Vector.

core-tor-answered-incorrectly = Tor ya amsa ba daidai ba.

core-tor-exit-policy-refused-connection = Manufar exit ta Tor ta ƙi wannan haɗi.

core-tor-exit-reach-server-network = Tor exit bai iya isa ga hanyar sadarwar wannan sabar ba.

core-tor-onion-service-descriptor-invalid = Descriptor na wannan sabis ɗin onion ba shi da inganci.

core-tor-waiting-tor-port-open = Ana jiran Tor a port { $port }. Buɗe Tor Browser ko ka fara tor.

core-tor-waiting-tor-open-tor = Ana jiran Tor. Buɗe Tor Browser ko ka fara tor.

core-tor-vector-built-without-tor = An gina Vector ba tare da siffar `tor` ba.

core-tor-install-via-brew-install = Sanya ta `brew install obfs4proxy`.

core-tor-install-via-apt-install = Sanya ta `apt install obfs4proxy` (ko manajan fakiti na distro ɗinka).

core-tor-download-obfs4proxy-exe-from = Sauke `obfs4proxy.exe` daga torproject.org ka ƙara shi zuwa PATH.

core-tor-obfs4-supported-android-yet = Ba a goyi bayan Obfs4 a Android ba tukuna.

core-tor-install-obfs4proxy-platform-add = Sanya `obfs4proxy` don dandamalinka ka ƙara shi zuwa PATH.

core-tor-obfs4-bridges-configured-but = An saita bridges na Obfs4 amma ba a sami `obfs4proxy` (ko `lyrebird`) ba. { $hint }

core-tor-not-running = Tor ba ya aiki

core-transfer-code-look-right-number = Wannan lamba ba ta yi daidai ba. Lamba ce da kalmomi uku, kamar 7-orbit-lemon-stage.

core-transfer-one-code-words-check = "{ $word }" ba ɗaya daga kalmomin lambar ba ne. Duba rubutun.

core-transfer-account-no-key-device = Wannan asusu ba shi da maɓalli a wannan na'ura da za a motsa

core-transfer-newer-transfer-replaced-one = Wani sabon canja wuri ya maye gurbin wannan

core-transfer-no-transfer-running = Babu canja wuri da ke gudana

core-transfer-codes-match-check-code = Lambobin ba su yi daidai ba. Duba lambar ka sake gwadawa.

core-transfer-another-device-tried-use = Wata na'ura ta gwada amfani da wannan lamba, don haka canja wurin ya tsaya. Fara kuma da sabuwar lamba.

core-transfer-both-devices-signed-new = Na'urorin biyu sun shiga. A sabuwar na'ura, zaɓi Shiga da wata na'ura a allon shiga.

core-transfer-neither-device-signed-signed = Babu ɗaya daga cikin na'urorin da ya shiga. A na'urarka da ta shiga, buɗe Saituna ka zaɓi Shiga a wata na'ura.

core-transfer-other-device-running-different = Ɗayar na'urar tana gudanar da wani sigar Vector daban. Sabunta duka biyun ka sake gwadawa.

core-transfer-declined-other-device = An ƙi canja wurin a ɗayar na'urarka.

core-transfer-account-arrive-intact-nothing = Asusun bai isa lafiya ba, don haka ba a adana komai ba. Sake gwadawa.

core-transfer-number-entered-wrong-too = An shigar da lambar ba daidai ba sau da yawa. Fara kuma.

core-transfer-something-went-wrong-between = Wani abu ya faru tsakanin na'urorin. Sake gwadawa.

core-transfer-both-devices-same-side = Na'urorin biyu suna gefe ɗaya na canja wurin. Dole ɗaya ya shiga ɗayan kuma sabo ne.

core-transfer-the-number-was-entered-wrong-too = An shigar da lambar ba daidai ba sau da yawa a ɗayar na'urarka. Fara kuma.

core-transfer-other-device-stopped-waiting = Ɗayar na'urarka ta daina jira. Fara kuma.

core-transfer-cancelled-other-device = An soke canja wurin a ɗayar na'urarka.

core-transfer-lost-connection-relays-check = An rasa haɗi da relays. Duba haɗinka da kuma ko agogon na'urar daidai yake.

core-transfer-nothing-happened-while-transfer = Babu abin da ya faru na ɗan lokaci, don haka canja wurin ya tsaya. Fara kuma idan ka shirya.

core-transfer-code-expired-start-again = Lambar ta ƙare. Fara kuma don samun sabuwa.

core-transfer-reach-relays-check-connection = Ba a iya isa ga relays ba. Duba haɗinka ka sake gwadawa.

core-network-valid-server-address = Wannan ba adireshin sabar mai inganci ba ne.

core-network-enter-b32-i2p-address = Shigar da adireshin .b32.i2p.

core-network-enter-onion-address = Shigar da adireshin .onion.

core-network-addresses-supported-yet = Ba a goyi bayan adiresoshin { $kind } ba tukuna.

core-network-already-running = Hanyar sadarwa tana aiki tuni.

core-network-add-up-8-outproxies = Za ka iya ƙara outproxies har 8.

core-network-enter-name-up-32 = Shigar da suna har haruffa 32.

core-network-enter-b32-i2p-i2p = Shigar da adireshin .b32.i2p ko .i2p.

core-network-outproxy-already-list = Wannan outproxy yana cikin jerin tuni.

core-network-keep-one-outproxy-turn = Bar outproxy ɗaya a kunne, ko ka kunna I2P Kawai.

core-network-save-applies-until-vector = Ba a iya adana wannan ba. Yana aiki har Vector ya sake farawa.


core-network-vector-still-connecting = Vector yana haɗawa har yanzu.

core-network-still-connecting = { $network } yana haɗawa har yanzu.

core-network-cant-reach-tor = Ba a iya isa ga Tor a 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Wannan sunan I2P ba ya cikin littafin adireshi na router ɗinka. Yi amfani da adireshinsa na .b32.i2p.

core-network-i2p-address-online-right = Wannan adireshin I2P ba ya kan layi a yanzu.

core-network-outproxy-reach-server = Outproxy na { $name } bai iya isa ga wannan sabar ba.

core-network-no-outproxy-here-allows = Babu outproxy a nan da ya yarda da port { $port }.

core-network-timed-out = Lokaci ya ƙare.

core-network-use-wss-ws-i2p = Yi amfani da wss://, ko ws:// don adireshin .i2p ko .onion.

core-network-relay-url-must-include = URL na relay dole ya ƙunshi host

core-network-server-only-reachable-over = Za a iya isa ga wannan sabar ta { $network } kawai.

core-network-vector-reach-addresses-yet = Vector ba zai iya isa ga adiresoshin { $network } ba tukuna.

core-network-i2p-only-server-off = I2P Kawai a kunne yake, don haka wannan sabar a kashe take.

core-network-i2p-reach-bare-ip = I2P ba zai iya isa ga adireshin IP kaɗai ba.

core-network-local-addresses-reachable-over = Ba za a iya isa ga adiresoshin gida ta I2P ba.

core-network-blocked = An toshe: { $detail }

core-network-inside = A cikin { $network }

core-network-through-onion-address = Ta adireshin onion ɗinsa
core-network-through-i2p-address = Ta adireshin I2P ɗinsa

core-network-through-tor = Ta Tor

core-network-through-outproxy = Ta outproxy na { $name }

core-network-through-an-outproxy = Ta outproxy

core-network-build-include = Wannan ginin ba ya ƙunshe da { $network }.

core-network-look-up-i2p-only = Ba za a iya nemo shi a yanayin I2P Kawai ba.

core-network-relay-no-onion-address = Wannan relay ba ya jera adireshin onion.
core-network-relay-no-i2p-address = Wannan relay ba ya jera adireshin I2P.

core-network-relay-onion-address = Wannan relay yana jera adireshin onion.
core-network-relay-i2p-address = Wannan relay yana jera adireshin I2P.

core-network-checked-serves = An duba. Yana ba da { $host }.

core-network-address-serve-vector-use = Wannan adireshi ba ya ba da { $host }. Vector ba zai yi amfani da shi ba.

core-network-connect-check-address = Haɗa da { $network } don duba wannan adireshi.

core-network-server-no-onion-address = Wannan sabar ba ta da adireshin onion tukuna.
core-network-server-no-i2p-address = Wannan sabar ba ta da adireshin I2P tukuna.

core-network-cancelled = An soke.

core-wallpaper-image-too-large-mb = Hoton ya yi girma da yawa ({ $size } MB). Fuskokin bango suna da iyaka { $max } MB.

core-wallpaper-wallpapers-must-image-files = Fuskokin bango dole su zama fayilolin hoto.

core-wallpaper-svg-too-complex-use = Wannan SVG ya yi sarƙaƙiya da yawa don amfani a matsayin fuskar bango.

core-wallpaper-no-wallpaper-preview-publish = Babu samfotin fuskar bango da za a wallafa. Zaɓi hoto tukuna.

core-wallpaper-upload-failed = Ɗorawar fuskar bango ta gaza: { $error }

core-wallpaper-send-wallpaper-check-relays = Ba a iya aika fuskar bango ba. Duba cewa relays da kai da abokin hirarka kuke tarayya a kansu za a iya isa gare su, sannan ka sake gwadawa. ({ $error })

core-wallpaper-download-failed = Saukewar fuskar bango ta gaza: { $error }

core-wallpaper-remove-wallpaper-check-relays = Ba a iya cire fuskar bango ba. Duba cewa relays da kai da abokin hirarka kuke tarayya a kansu za a iya isa gare su, sannan ka sake gwadawa. ({ $error })

core-permission-read-clipboard = Karanta Clipboard

core-permission-write-clipboard = Rubuta a Clipboard

core-permission-autoplay-media = Kunna Kafofin Watsa Labarai Kai Tsaye

core-permission-screen-capture = Ɗaukar Allo

core-permission-midi-devices = Na'urorin MIDI

core-permission-keep-screen = Bar Allo a Kunne

core-permission-speaker-selection = Zaɓin Lasifika

core-permission-light-sensor = Na'urar Auna Haske

core-permission-access-microphone-voice-chat = Shiga makirufonka don hirar murya ko rikodi

core-permission-access-camera-video-calls = Shiga kyamararka don kiran bidiyo ko hotuna

core-permission-access-device-location = Shiga wurin na'urarka

core-permission-read-text-from-clipboard = Karanta rubutu daga clipboard ɗinka

core-permission-copy-text-clipboard = Kwafi rubutu zuwa clipboard ɗinka

core-permission-enter-fullscreen-mode = Shiga yanayin cikakken allo

core-permission-automatically-play-audio-video = Kunna sauti da bidiyo kai tsaye

core-permission-capture-screen-window = Ɗaukar allonka ko tagarka

core-permission-connect-midi-instruments-controllers = Haɗa da kayan kiɗa da na'urorin sarrafa MIDI

core-permission-play-video-floating-window = Kunna bidiyo a taga mai shawagi

core-permission-prevent-screen-from-sleeping = Hana allonka yin barci

core-permission-choose-which-speaker-use = Zaɓi lasifikar da za a yi amfani da ita don sauti

core-permission-detect-device-acceleration-movement = Gano saurin na'ura da motsinta

core-permission-detect-device-rotation-orientation = Gano jujjuyawar na'ura da alkiblarta

core-permission-access-compass-magnetic-field = Shiga bayanan kampas da filin maganaɗisu

core-permission-detect-ambient-light-levels = Gano matakan hasken muhalli

core-permission-connect-bluetooth-devices = Haɗa da na'urorin Bluetooth

core-permission-camera = Kyamara

core-permission-location = Wuri

core-permission-fullscreen = Cikakken allo

core-permission-accelerometer = Accelerometer

core-permission-gyroscope = Gyroscope

core-permission-magnetometer = Magnetometer

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Jeri yana riƙe da ID ɗin Manhajarsa

core-miniapp-only-publisher-edit-listing = Mai wallafa shi kaɗai zai iya gyara wannan jeri

core-miniapp-realtime-unavailable = Realtime ba ya samuwa: { $error }

core-miniapp-not-community-channel = Ba tashar Al'umma ba ce

core-miniapp-invalid-mini-app = Mini app mara inganci: { $error }

core-miniapp-invalid-manifest-too-large = Manifest mara inganci: ya yi girma da yawa

core-miniapp-invalid-manifest = Manifest mara inganci: { $error }

core-search-prepare-failed = An kasa shirya tambayar bincike: { $error }

core-search-query-failed = An kasa gudanar da tambayar bincike: { $error }
core-signer-not-answering = Mai sa hannunka ba ya amsawa. Tabbatar yana buɗe kuma yana kan layi.
core-signer-undecided = Mai sa hannunka bai samu amsa a kan lokaci ba. Amince da buƙatar a can, sannan ka sake gwadawa.
core-signer-relays-unreachable = Ba a iya isa ga ko ɗaya daga relays na mai sa hannunka ba. Duba haɗinka.
core-signer-declined = Mai sa hannunka ya ƙi wannan.
core-signer-dismissed = An rufe mai sa hannunka kafin ya ba da amsa.
core-signer-needs-foreground = Mai sa hannunka yana buƙatar amincewarka. Buɗe Vector ka sake gwadawa.
core-signer-missing = An cire manhajar mai sa hannunka. Sake shigar da ita, sannan ka sake gwadawa.
