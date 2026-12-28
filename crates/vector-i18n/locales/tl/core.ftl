### tl: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Natigil ang upload: walang tinanggap ang { $server } sa loob ng { $seconds }s ({ $sent } sa { $total } bytes ang naipadala)
core-upload-stalled-received-all-bytes = Natigil ang upload: natanggap ng { $server } ang lahat ng { $total } bytes pero walang sagot sa loob ng { $seconds }s
core-upload-request-failed = Pumalya ang upload request: { $error }
core-upload-no-upload-attempts-were = Walang ginawang upload attempt
core-upload-accepted-upload-but-blob = Tinanggap ng { $server } ang upload pero hindi makuha ang blob
core-upload-no-media-server-configured = Walang naka-configure na media server.
core-upload-accept-files = Hindi tumatanggap ng { $kind } na mga file ang { $host }.
core-upload-refused-files-before = Tumanggi na ang { $host } sa mga file na { $size } dati.
core-upload-today-upload-allowance-used = Ubos na ang { $limit } na upload allowance mo ngayong araw sa { $host } ({ $used } ang na-upload). Magre-reset ito sa hatinggabi UTC.
core-upload-today-s-upload-allowance-on-is = Ubos na ang upload allowance mo ngayong araw sa { $host }. Magre-reset ito sa hatinggabi UTC.
core-upload-storage-full-delete-some = Puno na ang storage mo sa { $host } ({ $used } sa { $limit }). Magbura ng ilang file doon, o gumamit ng ibang server.
core-upload-storage-full = Puno na ang storage mo sa { $host }.
core-upload-allows-files-up-account = Pinapayagan ng { $host } ang mga file hanggang { $limit } para sa account mo.
core-upload-accept-file-large = Hindi tatanggapin ng { $host } ang file na ganito kalaki.
core-upload-accept-kind-file = Hindi tumatanggap ng ganitong uri ng file ang { $host }.
core-upload-only-takes-uploads-from = Tumatanggap lang ang { $host } ng upload mula sa mga Vector account na kilala nito. { $detail }
core-upload-rate-limiting-try-again = Nilimitahan ka ng { $host }; subukan ulit sa loob ng { $seconds }s.
core-upload-is-rate-limiting-you-try-again = Nilimitahan ka ng { $host }; subukan ulit mamaya.
core-upload-out-space = Wala nang espasyo ang { $host }.
core-upload-blocked-file = Na-block ng { $host } ang file na ito.
core-upload-vector-checking-time-relays = Chine-check ng Vector ang oras kasama ang mga relay mo; subukan ulit sa ilang sandali.
core-upload-turn-decentralised-clock-settings = I-on ang Decentralised Clock sa Settings, o ayusin ang orasan ng device na awtomatikong mag-update.
core-upload-rejected-upload-signature-timestamp = Tinanggihan ng { $host } ang timestamp ng upload signature — maaaring mali ang orasan ng device na ito.
core-upload-rejected-upload-authorization = Tinanggihan ng { $host } ang upload authorization ({ $detail }).
core-upload-hit-internal-error = Nagka-internal error ang { $host }.
core-upload-refused-vector-upload-signature = Tinanggihan ng { $host } ang upload signature ng Vector ({ $detail }).
core-upload-having-trouble-http = May problema ang { $host } (HTTP { $status }).
core-upload-request-failed-short = Pumalya ang upload request
core-upload-cancelled = Kinansela ang upload
core-upload-stalled = Natigil ang upload
core-upload-stopped-accepting-file-mid = Huminto ang { $host } sa pagtanggap ng file sa kalagitnaan.
core-upload-could-not-reached = Hindi maabot ang { $host }.
core-upload-altered-file-instead-storing = Binago ng { $host } ang file imbes na i-store ito.
core-upload-no-media-server-is-configured-add = Walang naka-configure na media server. Magdagdag ng isa sa Settings → Network.
core-upload-no-media-server-accepted = Walang media server na tumanggap ng file:
core-upload-i2p-only-media-servers = Naka-on ang I2P-Only, kaya naka-off ang mga media server mo.
core-upload-take-uploads-from-account = Hindi tatanggap ang { $host } ng upload mula sa account na ito.
core-upload-allows-files-up = Pinapayagan ng { $host } ang mga file hanggang { $bytes }.
core-upload-invalid-server-url = Di-wastong server URL: { $error }
core-upload-clock-slow = Sabi ng { $host }, mga { $span } na atrasado ang orasan ng device na ito. { $hint }
core-upload-clock-fast = Sabi ng { $host }, mga { $span } na maaga ang orasan ng device na ito. { $hint }
core-span-seconds = { $count ->
    [one] { $count } segundo
   *[other] { $count } segundo
}
core-span-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minuto
}
core-span-hours = { $count ->
    [one] { $count } oras
   *[other] { $count } oras
}
core-span-days = { $count ->
    [one] { $count } araw
   *[other] { $count } araw
}

core-media-server-url-cannot-empty = Hindi puwedeng walang laman ang URL
core-media-server-url-must-use-https = Dapat gumamit ang URL ng https:// o http://
core-media-server-url-must-include-host = Dapat may host ang URL
core-media-server-invalid-url = Di-wastong URL: { $error }

core-reaction-message-reached-reaction-limit = Naabot na ng mensaheng ito ang limitasyon ng reaksyon
core-reaction-used-all-new-reactions = Nagamit mo na ang lahat ng bago mong reaksyon sa mensaheng ito

core-call-calls-not-available = Hindi available ang mga tawag
core-call-voice-available-platform-yet = Hindi pa available ang voice sa platform na ito
core-call-not-available-platform = Hindi available sa platform na ito
core-call-not-valid-npub = Hindi wastong npub
core-call-leave-voice-channel-first = Umalis muna sa voice channel
core-call-already-call = Nasa tawag na
core-call-no-incoming-call-accept = Walang papasok na tawag na sasagutin
core-call-no-call = Walang tawag
core-call-they-cannot-receive-video = Hindi sila makakatanggap ng video
core-call-their-vector-cannot-play = Hindi ma-play ng Vector niya ang video mo. Kaya ito ng mas bagong bersyon.
core-call-screen-recording-off-vector = Naka-off ang screen recording para sa Vector sa System Settings

core-voice-not-call = Wala sa tawag na ito
core-voice-unavailable = Hindi available ang voice: { $error }
core-voice-end-call-first = Tapusin muna ang tawag mo
core-voice-channel = Hindi iyan voice channel
core-voice-channel-key-hasn-arrived = Hindi pa dumarating ang key ng channel na ito
core-voice-connect-channel = Hindi ka puwedeng kumonekta sa channel na ito
core-voice-share-video-channel = Hindi ka puwedeng mag-share ng video sa channel na ito
core-voice-not-in-that-call = Wala sa tawag na iyon
core-voice-moderator-muted-call = Ini-mute ka ng isang moderator sa tawag na ito
core-voice-moderator-deafened-call = Ni-deafen ka ng isang moderator sa tawag na ito
core-voice-video-ready-call-yet = Hindi pa handa ang video sa tawag na ito
core-voice-they-share-video-here = Hindi sila puwedeng mag-share ng video dito
core-voice-no-such-channel = Walang ganoong channel

core-preset-one-message = { $count ->
    [one] { $count } hit
   *[other] { $count } hit
} sa isang mensahe
core-preset-window = { $count ->
    [one] { $count } hit
   *[other] { $count } hit
} sa window
core-preset-trips = Tumatrigger sa { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } salita
   *[other] { $count } salita
} sa listahan, tinutugma bilang buong salita maliban kung nilagyan mo ng *.
core-preset-link-domains = Mga domain ng link
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } domain
   *[other] { $count } domain
} ang naka-block, kasama ang mga subdomain.
core-preset-same-message-repeated = Paulit-ulit na mensahe
core-preset-one-account-posting-same = Isang account na paulit-ulit na nagpo-post ng parehong bagay sa loob ng { $minutes ->
    [one] { $minutes } minuto
   *[other] { $minutes } minuto
}. Hindi pinapansin ang uri ng letra, bantas at numero, kaya hindi makakatulong ang pagbabago sa mga ito.
core-preset-one-account-posting-the-same-thing = Isang account na paulit-ulit na nagpo-post ng parehong bagay. Hindi pinapansin ang uri ng letra, bantas at numero, kaya hindi makakatulong ang pagbabago sa mga ito.
core-preset-posting-too-fast = Masyadong mabilis mag-post
core-preset-one-account-messages-counted = Mga mensahe ng isang account na binibilang sa loob ng anumang { $seconds ->
    [one] { $seconds } segundo
   *[other] { $seconds } segundo
}, kahit ano pa ang sinasabi.
core-preset-mass-tagging = Mass tagging
core-preset-how-many-distinct-people = Ilang NATATANGING tao ang binabanggit ng isang mensahe. Isang beses lang binibilang ang paulit-ulit na pag-tag sa iisang tao.
core-preset-many-accounts-one-line = Maraming account, iisang linya
core-preset-more-separate-accounts-posting = { $count } o higit pang magkakahiwalay na account na nagpo-post ng parehong linya nang sabay. Ganito ang hugis ng isang raid.
core-preset-join-flood = Biglaang pagsali
core-preset-more-joins-within-minutes = { $count } o higit pang pagsali sa loob ng { $minutes ->
    [one] { $minutes } minuto
   *[other] { $minutes } minuto
}.
core-preset-new-account = Bagong account
core-preset-joined-less-than-hours = Sumali wala pang { $hours ->
    [one] { $hours } oras
   *[other] { $hours } oras
} ang nakalipas.
core-preset-barely-posted = Halos hindi nagpo-post
core-preset-posted-most = Nag-post ng hindi hihigit sa { $count ->
    [one] { $count } mensahe
   *[other] { $count } mensahe
}.
core-preset-someone-posts-word-from = May nag-post ng salita mula sa listahan mo.
core-preset-words-catch = Mga salitang hahanapin
core-preset-one-per-line-use = Isa bawat linya. Gamitin ang *salita* para tumugma sa loob ng mas mahabang salita.
core-preset-someone-posts-link-domain = May nag-post ng link sa domain na nasa listahan mo.
core-preset-domains-block = Mga domain na i-block
core-preset-one-per-line-matches = Isa bawat linya. Tinutugma ang domain at ang mga subdomain nito.
core-preset-one-account-posting-same-thing-over-over = Isang account na paulit-ulit na nagpo-post ng parehong bagay sa loob ng kalahating oras. Hindi pinapansin ang uri ng letra, bantas at numero, kaya hindi makakatulong ang pagbabago sa mga ito.
core-preset-one-message-naming-crowd = Isang mensaheng bumabanggit ng maraming tao. Binibilang ang natatanging tao, kaya ang dalawampung ping sa iisang tao ay isang tao lang — nakakainis, pero hindi raid.
core-preset-one-account-posting-faster = Isang account na nagpo-post nang mas mabilis kaysa sa makatwirang bilis ng pag-type ng tao, kahit ano pa ang sinasabi. Nahuhuli ang spammer na bahagya lang binabago ang teksto para magmukhang iba sa bawat pagkakataon.
core-preset-over-how-many-seconds = Sa loob ng ilang segundo
core-preset-span-counts-within-10 = Ang tagal kung saan ito nagbibilang. Ang 10 ay nakakahuli ng biglaang dagsa; ang 60 ay nakakahuli ng tuloy-tuloy na pagbaha.
core-preset-separate-accounts-posting-same = Magkakahiwalay na account na nagpo-post ng parehong linya nang sabay. Ganito ang hugis ng isang raid.
core-preset-vector-defaults = Mga Default ng Vector
core-preset-raid-detection-running-here = Raid detection, tumatakbo na rito. Buksan para basahin ang bawat rule, o i-save ang sarili mong bersyon.
core-preset-swarm-fresh-accounts-posting = Dagsa ng mga bagong account na nagpo-post ng iisang linya
core-preset-built-anti-raid-policy = Built-In na Anti-Raid Policy: maagap na nakakatuklas ng mga raid at nag-aalerto sa iyo gamit ang listahan ng mga pinaghihinalaan para mabilis na maaksyunan.
core-preset-what-these-rules-do = Ano ang ginagawa ng mga rule na ito
core-preset-every-rule-runs-here = Bawat rule na tumatakbo rito, ayon sa pagkakasunod-sunod.
core-preset-how-much-takes-trip = Gaano karami ang kailangan para ma-trigger ang rule, at gaano katiyak ang resulta.
core-preset-scam-links = Mga Scam Link
core-preset-blocks-link-shorteners-redirectors = Binu-block ang mga link shortener at redirector na pinagtataguan ng mga scam.
core-preset-claim-airdrop-bit-ly = Kunin ang airdrop mo sa bit.ly/…
core-preset-only-catches-shorteners-bundled = Ang mga shortener lang sa kasamang listahan ang nahuhuli, kasama ang anumang domain na idagdag mo.
core-preset-also-block-these-domains = I-block din ang mga domain na ito
core-preset-one-per-line-bundled = Isa bawat linya. Laging kasama ang listahan ng mga shortener na kasama sa app.
core-preset-never-flag-these-domains = Huwag kailanman i-flag ang mga domain na ito
core-preset-own-links-docs-anything = Ang sarili mong mga link, docs, at anumang pinagkakatiwalaan mo.
core-preset-no-spam = Bawal ang Spam
core-preset-same-message-over-over = Paulit-ulit na parehong mensahe, mula sa isang account o marami.
core-preset-same-pitch-twelve-times = Parehong alok, labindalawang beses
core-preset-counts-shapes-not-words = Hugis ang binibilang, hindi salita: hindi makakatulong sa spammer ang pagpapalit ng uri ng letra, bantas o numero.
core-preset-word-filter = Word Filter
core-preset-any-list-words-choose = Anumang listahan ng mga salita na pipiliin mo, na may exception bawat channel.
core-preset-spoilers-slurs-scam-phrase = Mga spoiler, panlalait, o pariralang panloloko
core-preset-whole-words-default-filtering = Buong salita bilang default, kaya hindi madadamay ang "start" kapag finilter ang "art".
core-preset-allowed-these-channels = Pinapayagan sa mga channel na ito
core-preset-filter-ignores-these-channels = Hindi pinapansin ng filter ang mga channel na ito.
core-preset-mass-tagging-name = Mass Tagging
core-preset-one-message-names-crowd = Isang mensaheng bumabanggit ng maraming tao, hindi ng isang tao.
core-preset-post-tagging-twelve-people = Isang post na nag-tag ng labindalawang tao nang sabay
core-preset-counts-distinct-people-per = Binibilang ang natatanging tao bawat mensahe: ang pag-ping sa iisang tao nang dalawampung beses ay isang tao lang ang bilang, dahil iyon ang totoo.
core-preset-announcement-channels-where-tagging = Mga announcement channel kung saan ang pag-tag sa lahat ang layunin.
core-preset-rate-limit = Rate Limit
core-preset-too-many-messages-too = Masyadong maraming mensahe nang sobrang bilis mula sa isang account, kahit ano pa ang sinasabi.
core-preset-twelve-messages-ten-seconds = Labindalawang mensahe sa loob ng sampung segundo
core-preset-counts-messages-not-content = Mensahe ang binibilang, hindi nilalaman: puwedeng ma-trigger ng mabilis mag-type sa masiglang channel, kaya mag-preview muna bago i-enable.
core-preset-start-from-scratch = Magsimula sa wala
core-preset-empty-policy-name-add = Walang lamang policy. Pangalanan ito, idagdag ang mga rule na gusto mo, at mag-preview bago may tumakbo.
core-preset-whatever-community-actually-needs = Anumang talagang kailangan ng komunidad na ito
core-preset-policy-no-rules-catches = Walang nahuhuli ang policy na walang rule, at sasabihin iyan ng preview.
core-preset-policy-name = Pangalan ng policy
core-preset-what-will-see-list = Ang makikita mo sa listahan.
core-preset-add-many-like-any = Magdagdag ng kasing dami ng gusto mo. Kaya ng alinman sa mga ito na magpasya nang mag-isa.
core-preset-these-channels-ignored-entirely = Hindi pinapansin ang mga channel na ito.
core-preset-new-policy = Bagong policy
core-preset-words = Mga salita
core-preset-patterns = Mga pattern
core-preset-rules = Mga rule
core-preset-expressions = { $count ->
    [one] { $count } expression
   *[other] { $count } expression
} na itinutugma sa bawat mensahe.
core-preset-hits = { $count ->
    [one] { $count } hit
   *[other] { $count } hit
}
core-preset-then = { $first }, pagkatapos { $next }

core-policy-posted-same-message-other = Nag-post ng parehong mensahe gaya ng { $count } pang { $count ->
    [one] miyembro
   *[other] miyembro
} — “{ $quoted }”
core-policy-joined-burst = Sumali sa biglaang dagsa ng { $count }
core-policy-barely-posted = Halos hindi nagpo-post
core-policy-repeated-one-message-times = Inulit ang isang mensahe { $count ->
    [one] nang isang beses
   *[other] nang { $count } beses
}
core-policy-posted-flagged-link = Nag-post ng { $count ->
    [one] { $count } na-flag na link
   *[other] { $count } na-flag na link
}
core-policy-posted-flagged-link-s = Nag-post ng { $count ->
    [one] { $count } na-flag na link
   *[other] { $count } na-flag na link
}: { $domains }
core-policy-used-time = Ginamit ang { $name } { $count ->
    [one] (isang beses)
   *[other] ({ $count } beses)
}
core-policy-matched-rule = Tumugma sa rule na { $rule }
core-policy-long-standing-member = Matagal nang miyembro
core-policy-sent-messages = Nagpadala ng { $count ->
    [one] { $count } mensahe
   *[other] { $count } mensahe
} sa loob ng { $seconds }s

core-raid-community-owner = May-ari ng komunidad
core-raid-holds-role = May hawak na role
core-raid-posted-same-message-other = Nag-post ng parehong mensahe gaya ng { $count } pang { $count ->
    [one] miyembro
   *[other] miyembro
}
core-raid-joined-last-24h = Sumali sa nakalipas na 24 oras
core-raid-never-posted = Hindi pa kailanman nag-post
core-raid-only-message = { $count ->
    [one] { $count } mensahe lang
   *[other] { $count } mensahe lang
}
core-raid-repeats-one-message = Inuulit ang isang mensahe
core-raid-long-standing-active-member = Matagal nang aktibong miyembro
core-raid-varied-conversation-history = Iba't ibang history ng usapan

core-community-svg-supported-community-icons = Hindi sinusuportahan ang SVG para sa mga icon o banner ng komunidad
core-community-relay-stopped-answering = Huminto sa pagsagot ang relay
core-community-still-connecting-wait-moment = Kumokonekta pa rin ang { $network }. Maghintay sandali at subukan ulit.
core-community-none-community-relays-reachable = Walang maabot na relay ng komunidad na ito sa { $network }.
core-community-no-relay-accepted-event = Walang relay na tumanggap ng event
core-community-no-relay-accepted-the-event-within = Walang relay na tumanggap ng event sa loob ng { $seconds }s
core-community-only-community-staff-hold = Staff lang ng komunidad ang may hawak ng write key ng komunidad na ito; hilingin sa isang admin na ipadala ulit ang promotion mo
core-community-already-invite-link-labeled = May invite link ka nang may label na “{ $label }”. Pumili ng ibang label.
core-community-needs-permission = Kailangan ng { $action } ang permission na { $permission }
core-community-category-needs-name = Kailangan ng pangalan ng category
core-community-holds-most-categories = Hanggang { $max } category lang ang kaya ng isang komunidad
core-community-no-room-another-category = Wala nang espasyo para sa isa pang category
core-community-no-room-between-those = Walang espasyo sa pagitan ng mga category na iyon
core-community-no-room-between-those-channels = Walang espasyo sa pagitan ng mga channel na iyon
core-community-category-sets-own-permissions = May sarili nitong permissions ang category na ito, kaya kailangan ng channel dito ang "Pamahalaan ang mga Role" para mabago ang mga iyon
core-community-duplicate-private-channel-read = Hindi mo madu-duplicate ang private na channel na hindi mo mababasa
core-community-channel-permissions-set-above = May permissions ang channel na ito na mas mataas kaysa sa mga role mo, kaya ang nasa itaas mo lang ang makakapag-duplicate nito
core-community-channel-made-but-not = Nagawa ang channel, pero hindi lahat ay nakopya rito: { $error }
core-community-no-room-order-these = Walang espasyo para ayusin ang mga ito
core-community-making-channel-private-needs = Kailangang nasa bagong mga role ang komunidad para gawing private ang channel
core-community-only-edit-private-channel = Private na channel lang na mababasa mo ang puwede mong i-edit
core-community-turn-view-channel-back = I-on ulit ang “Tingnan ang Channel” para sa lahat bago gawing pampubliko ang channel na ito
core-community-channel-public-every-member = Public ang channel: nababasa na ito ng bawat miyembro
core-community-channel-is-public-every-member-already = Public ang channel — nababasa na ito ng bawat miyembro
core-community-not-authorized-manage-channel = Wala kang pahintulot na pamahalaan ang access ng channel na ito
core-community-channel-no-permission-less = Walang access role na walang permission na maibibigay ang channel
core-community-channel-public-there-no = Public ang channel — walang access na babawiin
core-community-owner-supreme-cannot-removed = Pinakamataas ang owner at hindi maaalis
core-community-channel-access-role-not = Hindi pa naipoproseso ang access role ng channel na ito — subukan ulit kapag naibigay na ito ng control plane
core-community-we-hold-no-key = Wala kaming key para sa channel na ito, kaya hindi namin ito mai-rotate
core-community-roster-read-whole-no = Hindi nabasa nang buo ang roster, kaya wala pang channel na na-rotate
core-community-the-roster-couldn-t-be-read = Hindi nabasa nang buo ang roster, kaya wala pang channel na na-rotate; susubukan ulit sa susunod na follow
core-community-too-many-invite-links = Masyadong maraming invite link na i-sync: bawiin ang ilan, o hayaang mag-expire, muna
core-community-private-channel-key-not = Hindi pa dumarating ang key ng private na channel na ito
core-community-copy-invite-list-read = Hindi nabasa ang kopya ng invite list mo, kaya hindi ito pinapalitan: { $error }
core-community-channel-pins-sealed-under = Naka-seal sa ilalim ng key na wala sa iyo ang mga pin ng channel na ito; buburahin sila ng pag-pin
core-community-channel-already-holds-pins = May { $max } pin na ang channel na ito; mag-unpin muna ng isa
core-dm-already-holds-pins = { $max } na ang pin sa chat na ito. Mag-unpin muna ng isa.
core-community-message-not-found-device = Hindi makita ang mensahe sa history ng device na ito
core-community-message-wrap-no-longer = Hindi na ibinibigay ng mga relay ng komunidad na ito ang wrap ng mensahe
core-community-message-from-key-epoch = Ang mensaheng iyon ay mula sa key epoch na wala na sa device na ito
core-community-message-seal-form-cannot = Hindi mapi-pin ang seal form ng mensaheng ito
core-community-message-proof-did-not = Hindi na-verify ang proof ng mensaheng ito
core-community-message-from-root-epoch = Ang mensaheng iyon ay mula sa root epoch na wala na sa device na ito
core-community-no-invite-list-found = Walang nakitang invite list na babawian
core-community-control-plane-read-whole = Hindi nabasa nang buo ang Control Plane
core-community-invite-expired = Nag-expire na ang invite na ito
core-community-invite-link-been-revoked = Binawi na ang invite link na ito
core-community-invite-bundle-not-found = Hindi makita ang invite bundle sa mga relay
core-community-timed-out-here-until = Naka-timeout ka rito hanggang { $time }
core-community-not-authorized-kick-member = Wala kang pahintulot na i-kick ang miyembrong ito
core-community-only-time-out-members = Mga miyembro lang na mas mababa sa iyo ang puwede mong i-timeout, gamit ang "I-timeout ang mga Miyembro"
core-community-nickname-hold-line-breaks = Hindi puwedeng may line break o control character ang palayaw
core-community-nickname-most-characters = Hanggang { $max } character lang ang palayaw
core-community-change-nickname-here = Hindi mo mababago ang palayaw mo rito
core-community-only-change-nicknames-members = Mga palayaw lang ng miyembrong mas mababa sa iyo ang puwede mong baguhin, gamit ang "Pamahalaan ang mga Palayaw"
core-community-do-not-outrank-member = Hindi mas mataas ang ranggo mo sa miyembrong ito
core-community-rescuing-stranded-members-requires = Kailangan ng rotation authority (owner o "I-ban ang mga Miyembro") para iligtas ang mga na-stranded na miyembro
core-community-rescue-requires-split-community = Kailangan ng split na komunidad para sa rescue (walang hawak na control pk)
core-community-dissolved-accepts-no-new = Binuwag na ang komunidad na ito — wala na itong tatanggaping bagong moderation action
core-community-hide-message-channel = Hindi mo maitatago ang mensaheng iyon sa channel na ito
core-community-hide-system-channel = Hindi ka puwedeng magtago ng system message sa channel na ito
core-community-only-owner-dissolve-community = Ang owner lang ang puwedeng bumuwag ng komunidad
core-community-been-dissolved-cannot-founded = Binuwag na ang komunidad na ito; hindi na ito puwedeng i-refound
core-community-founding-requires-ban-permission = Kailangan ng permission na "I-ban ang mga Miyembro" at mas mataas na ranggo kaysa sa bawat inalis na miyembro para sa re-founding
core-community-control-plane-too-deep = Masyadong malalim ang control plane ng komunidad para mabasa nang buo ngayon; huminto ang re-founding para walang maiwang miyembro.
core-community-do-member = Hindi mo iyan puwedeng gawin sa miyembrong ito
core-community-move-them-voice-channel = Ilipat sila sa voice channel
core-community-banned-from-community = Naka-ban ka sa komunidad na ito
core-community-fragment-would-not-open = Hindi mabuksan ang isang fragment, at maaaring ito ang pinakabagong kopya — tumatangging magsulat
core-community-no-relay-we-write = Walang sumagot sa pagbasa mula sa mga relay na sinusulatan namin
core-community-hold-fragments-refusing-rewrite = May hawak na { $count } sa { $total } fragment — tumatangging mag-rewrite ng set na hindi pa namin nababasa nang buo
core-community-tombstone-published-but-relays = Na-publish ang tombstone pero wala ito sa mga relay
core-community-admin-rights-synced-device = Hindi pa naka-sync sa device na ito ang admin rights mo — buksan ulit ang komunidad at subukan ulit
core-community-founded-mid-action-epoch = Na-refound ang komunidad habang may ginagawa (epoch { $old } -> { $new }); subukan ulit
core-community-hold-community-staff-write = Wala sa iyo ang staff write key ng komunidad na ito, kaya hindi ka pa makakapag-promote sa staff
core-community-held-staff-write-key = Sira ang hawak na staff write key ng komunidad na ito; mag-sync ulit bago mag-promote
core-community-only-community-owner-grant = Ang owner lang ng komunidad ang makakapagbigay ng @admin
core-community-only-community-owner-revoke = Ang owner lang ng komunidad ang makakapagbawi ng @admin
core-community-managing-roles-needs-manage = Kailangan ng permission na "Pamahalaan ang mga Role" para pamahalaan ang mga role
core-community-role-current-state-could = Hindi makuha ang kasalukuyang estado ng role na ito; subukan ulit kapag naibigay na ng mga relay ang control plane
core-community-holds-most-roles = Hanggang { $max } role lang ang kaya ng isang komunidad
core-community-there-no-room-beneath = Walang espasyo sa ibaba ng role mo para sa bago; ayusin muna ang pagkakasunod ng mga role
core-community-give-role-permissions-hold = Hindi ka puwedeng magbigay sa role ng permissions na wala sa iyo
core-community-only-edit-roles-beneath = Mga role lang na mas mababa sa iyo ang puwede mong i-edit
core-community-role-channel-changed-once = Hindi na mababago ang channel ng role kapag nagawa na ito
core-community-move-permissions-hold = Hindi mo mailipat ang "{ $role }": may permissions ito na wala sa iyo
core-community-still-uses-legacy-roster = Gumagamit pa rin ng legacy roster ang komunidad na ito
core-community-roles-read-try-again = Hindi nabasa ang mga role ng komunidad; subukan ulit
core-community-no-room-left-bottom = Wala nang espasyo sa ibaba; ayusin muna ang pagkakasunod ng mga role
core-community-only-move-roles-beneath = Mga role lang na mas mababa sa iyo ang puwede mong ilipat, sa lugar na mas mababa sa iyo
core-community-no-room-between-those-roles-move = Walang espasyo sa pagitan ng mga role na iyon; ilipat muna ang katabi
core-community-moving-there-would-take = Kapag inilipat doon ang "{ $role }", mawawala ito sa mga miyembrong hindi mo mabibigyan nito
core-community-only-delete-roles-beneath = Mga role lang na mas mababa sa iyo ang puwede mong burahin
core-community-give-everyone-permissions-hold = Hindi ka puwedeng magbigay sa lahat ng permissions na wala sa iyo
core-community-only-channel-permissions-set = Channel permissions lang ang puwedeng itakda bawat channel
core-community-no-such-channel-category = Walang ganoong channel o category
core-community-owner-holds-every-permission = Hawak ng owner ang bawat permission saanman
core-community-only-set-permissions-hold = Permissions lang na hawak mo ang puwede mong itakda, para sa mga role at miyembrong mas mababa sa iyo
core-community-syncing-swaps-permissions-set = Papalitan ng pag-sync ang permissions na hindi mo kayang itakda; humingi ng tulong sa may kakayahan
core-community-change-who-see-private = Hindi mo mababago kung sino ang makakakita sa private na channel na ito: wala kang access dito.
core-community-device-hold-channel-key = Wala sa device na ito ang key ng channel na iyon
core-community-active-signer-account = Hindi ang account na ito ang aktibong signer
core-community-roster-read-whole-no-key-delivered = Hindi nabasa nang buo ang roster; walang key na naihatid
core-community-only-owner-moves-community = Ang owner lang ang puwedeng maglipat ng komunidad sa bagong mga role
core-community-already-uses-new-roles = Gumagamit na ng bagong mga role ang komunidad na ito
core-community-moves-new-roles-most = Hanggang { $max } channel lang ang puwedeng ilipat ng komunidad sa bagong mga role
core-community-too-many-roles-carry = Masyadong maraming role na dadalhin
core-community-the-control-plane-couldn-t-be = Hindi nabasa nang buo ang control plane; walang binago
core-community-member-holds-permissions-their = May permissions ang miyembrong ito na wala sa iyo, kaya hindi mapapanatili ang mga desisyon niya; humingi ng tulong sa may hawak ng mga ito
core-community-member-decided-more-than = Mas marami ang pinagpasyahan ng miyembrong ito kaysa sa kaya ng isang record; walang binago
core-community-member-earlier-record-being = Hindi ibinibigay ang naunang record ng miyembrong ito; walang binago, subukan ulit mamaya
core-community-only-owner-sets-owner = Ang owner lang ang nagtatakda ng mga role ng owner
core-community-owner-holds-roles-only = May hawak lang na mga role ang owner sa bagong mga role
core-community-only-change-roles-members = Mga role lang ng miyembrong mas mababa sa iyo ang puwede mong baguhin
core-community-grant-beneath-own-role = Hindi mo maibibigay ang "{ $role }": hindi ito mas mababa sa role mo
core-community-remove-beneath-own-role = Hindi mo maaalis ang "{ $role }": hindi ito mas mababa sa role mo
core-community-member-holds-most-roles = Hanggang { $max } role lang ang puwedeng hawakan ng isang miyembro
core-community-give-opens-access-someone = Hindi mo maibibigay ang { $what }: magbubukas ito ng { $channels } na wala kang access. Dapat may access ang magbibigay, o kumuha muna ng access.
core-community-member-current-grant-could = Hindi makuha ang kasalukuyang grant ng miyembrong ito; subukan ulit kapag naibigay na ng mga relay ang control plane
core-community-editing-banlist-needs-ban = Kailangan ng permission na "I-ban ang mga Miyembro" para i-edit ang listahan ng ban
core-community-you-do-not-outrank-a-member = Hindi mas mataas ang ranggo mo sa isang miyembrong target ng ban na ito
core-community-private-channel-details-sealed = Naka-seal ang detalye ng private na channel na ito sa ilalim ng key na wala sa device na ito
core-community-history-read-full-try = Hindi nabasa nang buo ang history ng komunidad na ito; subukan ulit sa ilang sandali

core-move-relay-address = Hindi relay address ang { $address }
core-move-community-needs-least-one = Kailangan ng komunidad ng kahit isang relay
core-move-community-lists-most-relays = Hanggang { $max } relay lang ang puwedeng ilista ng isang komunidad
core-move-answer = Hindi sumagot ang { $relay }
core-move-account-changed-during-move = Nagbago ang account habang naglilipat
core-move-accept-which-concord-community = Hindi tumatanggap ang { $relay } ng { $what }, na kailangan ng isang Concord community, kaya walang binago. Sabi nito: { $error }
core-move-rate-limiting-check-relay = Nililimitahan nito ang check, at ang relay na nagbabalewala ng tinatanggap kapag abala ay mawawalan ng mga post ng komunidad na ito kapag maraming tao.
core-move-said-saved-test-but = Sabi ng { $relay }, na-save nito ang test na { $what } pero hindi nito naibabalik, kaya walang binago.{ $load }
core-move-only-reached-over-device = Maaabot lang ang { $relay } sa pamamagitan ng { $kind }, at hindi gumagamit ng { $kind } ang device na ito ngayon, kaya hindi ito na-check at walang binago.
core-move-checking = Chine-check ang { $relay }
core-move-checking-relays = Chine-check ang { $count ->
    [one] { $count } relay
   *[other] { $count } relay
}
core-move-copying-message-history-far = Kinokopya ang history ng mensahe ({ $count } na sa ngayon)
core-move-refused-some-message-history = Tinanggihan ng { $relay } ang ilang history ng mensahe ({ $error })
core-move-catching-up-anything-posted = Inaabutan ang anumang na-post sa pagitan
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } history ng channel
   *[other] { $count } history ng channel
} ang hindi nabasa nang buo mula sa mga lumang relay, kaya maaaring kulang ang ilang lumang post sa mga bago
core-move-reading-community-from-relays = Binabasa ang komunidad mula sa mga relay nito
core-move-none-relays-could-read = Walang relay nito ang nabasa
core-move-read-end = Hindi nabasa hanggang dulo ang { $relay }
core-move-read-whole = Hindi ito nabasa nang buo
core-move-community-rules-read-full = Hindi nabasa nang buo ang mga rule ng komunidad na ito ({ $error }), kaya walang binago.
core-move-parts-community-history-read = { $count ->
    [one] { $count } bahagi
   *[other] { $count } bahagi
} ng history ng komunidad ang hindi nabasa nang buo mula sa mga lumang relay nito
core-move-copying-community-structure = Kinokopya ang istruktura ng komunidad
core-move-accept-all-community-events = Hindi tinanggap ng { $relay } ang lahat ng event ng komunidad, kaya walang binago. Sabi nito: { $error }
core-move-confirming-holds = Kinukumpirma na hawak ito ng { $relay }
core-move-accepted-community-events-but = Tinanggap ng { $relay } ang mga event ng komunidad pero hindi nito naibabalik ang lahat, kaya walang binago.
core-move-announcing-move = Inaanunsyo ang paglipat
core-move-community-no-longer-held = Hindi na hawak ang komunidad na ito
core-move-community-relays-changed-while = Nagbago ang mga relay ng komunidad habang tumatakbo ang paglipat, kaya walang naanunsyo; subukan ulit
core-move-none-current-relays-took = Walang kasalukuyang relay na tumanggap ng anunsyo, kaya hindi malalaman ng mga miyembro ang paglipat at walang binago ({ $error })
core-move-take-announcement = Hindi tinanggap ng { $relay } ang anunsyo ({ $error })
core-move-updating-community-list = Ina-update ang listahan ng mga komunidad mo

core-channel-join-calls-channel = Hindi ka puwedeng sumali sa mga tawag sa channel na ito
core-channel-only-channel-writers-post = Ang mga writer lang ng channel na ito ang puwedeng mag-post dito

core-crypto-account-changed-before-write = Nagbago ang account bago ang pagsulat na ito; hindi na naka-unlock ang key nito
core-crypto-decryption-failed-wrong-key = Pumalya ang decryption (maling key o sirang data)
core-crypto-account-key-derivation-from = Mula sa mas bagong Vector ang key derivation ng account na ito; mag-update para ma-unlock ito
core-crypto-account-key-derivation-record = Sira ang key derivation record ng account na ito
core-crypto-account-encryption-changed-while = Nagbago ang encryption ng account na ito habang ina-unlock; ilagay ulit ang PIN mo
core-crypto-incorrect-password = Maling password
core-crypto-encryption-failed = Pumalya ang encryption: { $error }
core-crypto-file-too-large-encrypt = Masyadong malaki ang file para i-encrypt bilang isang attachment (lampas 64 GiB)
core-crypto-refusing-download-name-outside = Tinatanggihan ang pangalan ng download na nasa labas ng download folder
core-crypto-file-changed-while-being = Nagbago ang file habang ipinapadala. I-attach ulit ito para maipadala.

core-delete-account-changed-before-deletion = Nagbago ang account bago napirmahan ang pagbura

core-emoji-pack-not-found-any = Hindi makita ang pack sa alinmang relay
core-emoji-equip-most-packs-remove = Hanggang { $max } pack lang ang puwede mong i-equip. Mag-alis ng isa para makapagdagdag pa.
core-emoji-pack-hold-most-emojis = Hanggang { $max } emoji lang ang kaya ng isang pack.
core-emoji-cannot-delete-pack-own = Hindi mo mabubura ang pack na hindi sa iyo
core-emoji-account-swapped-during-reorder = Nagpalit ng account habang nag-aayos — kinansela

core-send-too-large-send-once = Masyadong malaki para ipadala: { $size } kapag na-encrypt, hanggang 64 KB lang ang tinatanggap ng mga relay
core-send-read-file = Hindi mabasa ang file: { $error }
core-send-upload-failed = Pumalya ang upload:
core-send-upload-failed-error = Pumalya ang upload: { $error }
core-send-no-relay-accepted-message = Walang relay na tumanggap ng mensahe.
core-send-failed-send-dm-after = Hindi naipadala ang direct message pagkatapos ng { $max } na pagsubok (walang relay na tumanggap ng gift-wrap)
core-send-invalid-npub = Di-wastong npub: { $error }

core-i2p-service-port-i2p-sam = Hindi I2P SAM bridge ang serbisyo sa port { $port }.
core-i2p-sam-port = SAM { $version } sa port { $port }
core-i2p-not-answering = Hindi sumasagot
core-i2p-building = Binubuo… { $seconds }s
core-i2p-off-i2p-only = Off (I2P-Only)
core-i2p-no-outproxy-answering = Walang sumasagot na outproxy
core-i2p-through = Sa pamamagitan ng { $name }
core-i2p-not-used-yet = Hindi pa nagagamit
core-i2p-reach-i2p-router-127 = Hindi maabot ang I2P router mo sa 127.0.0.1:{ $port }.
core-i2p-router-open-session = Hindi nakapagbukas ng session ang router mo: { $error }
core-i2p-lost-i2p-session-reconnecting = Nawala ang I2P session. Kumokonekta ulit.
core-i2p-refused-port = Tinanggihan ang port { $port } ({ $code })
core-i2p-busy = Abala ({ $code })
core-i2p-router-closed-session = Isinara ng router ang session
core-i2p-router-closed-connection = Isinara ng router ang koneksyon
core-i2p-no-router-answered-port = Walang router na sumagot sa port { $port }
core-i2p-found-router-sam = May nakitang router. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Walang router na sumagot sa port na ito.
core-i2p-port-sam-bridge = Hindi SAM bridge ang port na ito.
core-i2p-router-asks-sam-username = Humihingi ang router mo ng SAM username at password.
core-i2p-router-turned-down-sam = Tinanggihan ng router mo ang SAM username o password.
core-i2p-router-sam-too-old = Masyadong luma ang SAM ng router mo. Kailangan ng Vector ang 3.2 o mas bago.
core-i2p-router-speaks-sam-vector = SAM { $version } ang gamit ng router mo. Kailangan ng Vector ang 3.2 o mas bago.
core-i2p-looking = Naghahanap…
core-i2p-tunnels = Mga Tunnel
core-i2p-ready = Handa na
core-i2p-waiting = Naghihintay…

core-image-svg-images-supported-use = Hindi sinusuportahan ang mga SVG na larawan; gumamit ng PNG, JPEG, GIF o WebP
core-image-not-image-vector-read = Hindi ito larawang mababasa ng Vector (PNG, JPEG, GIF o WebP)
core-image-read-strip-metadata = Hindi nabasa ang { $format } na ito para tanggalin ang metadata
core-image-x-too-many-pixels = { $width }x{ $height } ang larawang ito: masyadong maraming pixel para i-re-encode
core-image-brought-under-kb = Hindi mapapaliit ang larawang ito sa ilalim ng { $size } KB
core-image-gif-declares-x-canvas = Nagdedeklara ang GIF na ito ng canvas na { $width }x{ $height }; hanggang 4096x4096 lang

core-inbox-i2p-only-their-inbox = Naka-on ang I2P-Only, kaya naka-off ang mga inbox relay nila.
core-inbox-their-inbox-relays-only = Maaabot lang sa { $network } ang mga inbox relay nila.
core-inbox-none-their-inbox-relays = Walang maabot na inbox relay nila sa network na ito.
core-inbox-i2p-only-vector-find = Naka-on ang I2P-Only, kaya hindi mahanap ng Vector ang mga inbox relay nila.
core-inbox-vector-find-their-inbox = Hindi mahanap ng Vector ang mga inbox relay nila sa network na ito.

core-app-dms-no-per-message = Walang expiry bawat mensahe ang mga direct message
core-app-only-own-author-withdraw = Ang sarili nitong may-akda lang ang puwedeng bumawi ng reaksyon
core-app-empty-image-file = Walang laman ang image file
core-app-no-blossom-servers-configured = Walang naka-configure na Blossom server
core-app-not-vector-invite-link = Hindi ito Vector invite link
core-app-community-been-dissolved-invite = Binuwag na ang komunidad na ito — inalis ang invite
core-app-npub-hex-pubkey = Hindi npub o hex pubkey ang { $bot }
core-app-empty-file = Walang laman ang file
core-app-community-been-dissolved = Binuwag na ang komunidad na ito
core-app-reacted-message-not-found = Hindi makita ang mensaheng nireaksyunan
core-app-message-not-found-already = Hindi makita ang mensahe (binura na ba?)
core-app-no-such-channel-community = Walang ganoong channel sa komunidad na ito
core-app-private-channel-no-key = Wala pang key ang private na channel na ito (hinihintay ang rekey delivery)
core-app-moderation-tools-require-concord = Kailangan ng Concord v2 community para sa mga moderation tool
core-app-policies-require-concord-v2 = Kailangan ng Concord v2 community para sa mga policy
core-app-policy-exceeds-maximum-document = Lampas sa pinakamataas na laki ng dokumento ang policy
core-app-none-relays-answered = Walang sumagot sa mga relay mo
core-app-founding-requires-concord-v2 = Kailangan ng Concord v2 community para sa re-founding
core-app-kicking-requires-concord-v2 = Kailangan ng Concord v2 community para mag-kick
core-app-pins-only-available-concord = Sa mga Concord v2 community lang available ang mga pin
core-app-message-not-pinned = Hindi naka-pin ang mensaheng iyon
core-app-pin-carries-no-attachment = Walang attachment ang pin na ito
core-app-roles-need-concord-v2 = Kailangan ng Concord v2 community para sa mga role
core-app-new-roles-channel-access = Sa bagong mga role, itinatakda sa channel ang channel access
core-app-needs-concord-v2-community = Kailangan nito ng Concord v2 community
core-app-rescuing-requires-concord-v2 = Kailangan ng Concord v2 community para sa rescue
core-app-community-image-url-refused = Tinanggihan ang URL ng larawan ng komunidad: { $error }
core-app-community-image-too-large = Masyadong malaki ang larawan ng komunidad
core-app-community-image-failed-integrity = Hindi pumasa sa integrity check ang larawan ng komunidad
core-app-relay-address = Hindi relay address ang { $relay }
core-app-voice-relay-https-address = { $relay }: https:// address ang voice relay
core-app-most-voice-relays = Hanggang { $max } voice relay lang
core-app-join-leave-messages-go = Napupunta sa isang chat channel ang mga mensahe ng pagsali at pag-alis
core-app-new-members-start-public = Nagsisimula ang mga bagong miyembro sa public na text o forum channel
core-app-send-uncompressed-share = { $error }; ipadala ito nang hindi naka-compress para maibahagi nang buo
core-app-invalid-nsec = Di-wastong nsec: { $error }

core-media-file-changed-while-being = Nagbago ang file habang inililipat
core-media-keep-file = Hindi maitabi ang file: { $error }

core-net-only-http-urls-allowed = HTTP(S) URL lang ang pinapayagan
core-net-private-internal-ip-addresses = Hindi pinapayagan ang mga private/internal na IP address
core-net-local-hostnames-not-allowed = Hindi pinapayagan ang mga local hostname
core-net-vector-open-local-proxy = Hindi nabuksan ng Vector ang local proxy nito.
core-net-network-changed = Nagbago ang network.

core-embed-not-post-article-video = Hindi ito reference sa post, artikulo o video
core-embed-not-found-any-relay = Hindi makita sa alinmang relay
core-embed-repost-say-what-reposted = Hindi sinasabi ng repost na ito kung ano ang ni-repost
core-embed-reposted-post-wasn-found = Hindi nakita ang ni-repost na post
core-embed-unsupported-nostr-event-kind = Hindi suportadong Nostr event (kind { $kind })

core-notify-sent-message = Nagpadala ng mensahe
core-notify-sent-you-a-message = Nagpadala sa iyo ng mensahe
core-notify-new-message = Bagong mensahe
core-notify-received-message = May natanggap kang mensahe

core-pins-pin-up-chats-unpin = Hanggang { $max } chat ang puwede mong i-pin — mag-unpin muna ng isa
core-pins-chat-not-pinned = Hindi naka-pin ang chat na iyon

core-profile-relays-one-vector-read = Hindi mababasa ng Vector ang profile mo sa mga relay, kaya iniwan itong ganoon
core-profile-find-profile-relays = Hindi makita ang profile mo sa mga relay mo
core-profile-read-profile-from-relays = Hindi mabasa ang profile mo mula sa mga relay mo

core-rail-arranged-newer-version-vector = Inayos ng mas bagong bersyon ng Vector ang rail na ito
core-rail-holds-most-folders = Hanggang { $max } folder lang ang kaya ng isang rail
core-rail-no-such-folder = Walang ganoong folder
core-rail-no-such-row = Walang ganoong row
core-rail-no-such-community = Walang ganoong komunidad

core-download-file-exceeds-maximum-download = Lampas sa pinakamataas na laki ng download ang file
core-download-cancelled = Kinansela ang download
core-download-failed-prepare-download = Hindi napaghandaan ang download
core-download-failed-save-download = Hindi na-save ang download

core-expiry-message-already-expired = Nag-expire na ang mensaheng iyon

core-signer-network-changed-try-again = Nagbago ang network. Subukan ulit.
core-signer-connected-yet = Hindi pa nakakonekta ang signer mo.
core-signer-invalid-bunker-url = Di-wastong bunker URL: { $error }

core-start-pinned = Hindi iyan mapi-pin
core-start-pins-were-arranged-newer = Inayos ng mas bagong Vector ang mga pin mo; mag-update para mabago ang mga ito
core-start-holds-up-pins = Hanggang { $max } pin ang kaya ng Start

core-sync-archive-full-chats = Puno na ang archive ({ $max } chat)
core-sync-still-syncing-settings-try = Sini-sync pa ang settings mo, subukan ulit sa ilang sandali
core-sync-list-full-would-no = Puno na ang listahang ito: hindi na ito kakasya sa isang event

core-tor-exit-timed-out-reaching = Nag-timeout ang Tor exit sa pag-abot sa server na ito.
core-tor-timed-out-building-path = Nag-timeout ang Tor sa pagbuo ng path. Subukan ulit.
core-tor-server-refused-connection-from = Tinanggihan ng server na ito ang koneksyon mula sa Tor.
core-tor-no-tor-exit-allows = Walang Tor exit na pumapayag sa port na ito.
core-tor-exit-find-server = Hindi mahanap ng Tor exit ang server na ito.
core-tor-exit-reach-server = Hindi maabot ng Tor exit ang server na ito.
core-tor-server-closed-connection = Isinara ng server na ito ang koneksyon.
core-tor-relays-busy-try-again = Abala ang mga Tor relay. Subukan ulit.
core-tor-onion-service-found = Hindi makita ang onion service na ito.
core-tor-onion-service-online-right = Hindi online ngayon ang onion service na ito.
core-tor-reach-onion-service = Hindi maabot ang onion service na ito.
core-tor-onion-service-answered-incorrectly = Mali ang sagot ng onion service na ito.
core-tor-onion-service-needs-key = Kailangan ng onion service na ito ng key na wala sa Vector.
core-tor-onion-address-valid = Hindi wasto ang onion address na iyon.
core-tor-reach-server = Hindi maabot ng Tor ang server na ito.
core-tor-needs-data-directories = Kailangan ng Tor ang mga data directory nito.
core-tor-timed-out-after = Nag-timeout ang Tor pagkatapos ng { $seconds }s.
core-tor-closed-connection = Isinara ng Tor ang koneksyon.
core-tor-program-port-tor = Hindi Tor ang program sa port na ito.
core-tor-refused-vector-connection = Tinanggihan ng Tor ang koneksyon ng Vector.
core-tor-answered-incorrectly = Mali ang sagot ng Tor.
core-tor-exit-policy-refused-connection = Tinanggihan ng exit policy ng Tor ang koneksyong ito.
core-tor-exit-reach-server-network = Hindi maabot ng Tor exit ang network ng server na ito.
core-tor-onion-service-descriptor-invalid = Di-wasto ang descriptor ng onion service na ito.
core-tor-waiting-tor-port-open = Naghihintay sa Tor sa port { $port }. Buksan ang Tor Browser o i-start ang tor.
core-tor-waiting-tor-open-tor = Naghihintay sa Tor. Buksan ang Tor Browser o i-start ang tor.
core-tor-vector-built-without-tor = Binuo ang Vector nang walang `tor` feature.
core-tor-install-via-brew-install = I-install gamit ang `brew install obfs4proxy`.
core-tor-install-via-apt-install = I-install gamit ang `apt install obfs4proxy` (o ang package manager ng distro mo).
core-tor-download-obfs4proxy-exe-from = I-download ang `obfs4proxy.exe` mula sa torproject.org at idagdag ito sa PATH.
core-tor-obfs4-supported-android-yet = Hindi pa suportado ang Obfs4 sa Android.
core-tor-install-obfs4proxy-platform-add = I-install ang `obfs4proxy` para sa platform mo at idagdag ito sa PATH.
core-tor-obfs4-bridges-configured-but = May naka-configure na obfs4 bridge pero hindi nahanap ang `obfs4proxy` (o `lyrebird`). { $hint }
core-tor-not-running = Hindi tumatakbo ang Tor

core-transfer-code-look-right-number = Mukhang mali ang code na iyan. Isa itong numero at tatlong salita, tulad ng 7-orbit-lemon-stage.
core-transfer-one-code-words-check = Hindi isa sa mga salita ng code ang "{ $word }". Tingnan ang spelling.
core-transfer-account-no-key-device = Walang key sa device na ito ang account na ito na maaaring ilipat
core-transfer-newer-transfer-replaced-one = Pinalitan ng mas bagong transfer ang isang ito
core-transfer-no-transfer-running = Walang tumatakbong transfer
core-transfer-codes-match-check-code = Hindi nagtugma ang mga code. Tingnan ang code at subukan ulit.
core-transfer-another-device-tried-use = May ibang device na sumubok gamitin ang code na ito, kaya huminto ang transfer. Magsimula ulit gamit ang bagong code.
core-transfer-both-devices-signed-new = Parehong naka-sign in ang dalawang device. Sa bagong device, piliin ang "Mag-sign in gamit ang Ibang Device" sa login screen.
core-transfer-neither-device-signed-signed = Walang naka-sign in sa dalawang device. Sa device na naka-sign in ka, buksan ang Settings at piliin ang "Mag-sign in sa Ibang Device".
core-transfer-other-device-running-different = Iba ang bersyon ng Vector sa kabilang device. I-update ang dalawa at subukan ulit.
core-transfer-declined-other-device = Tinanggihan ang transfer sa kabilang device mo.
core-transfer-account-arrive-intact-nothing = Hindi buo ang pagdating ng account, kaya walang na-save. Subukan ulit.
core-transfer-number-entered-wrong-too = Maraming beses na maling nailagay ang numero. Magsimula ulit.
core-transfer-something-went-wrong-between = May nangyaring mali sa pagitan ng mga device. Subukan ulit.
core-transfer-both-devices-same-side = Parehong nasa iisang panig ng transfer ang dalawang device. Dapat naka-sign in ang isa at bago ang isa pa.
core-transfer-the-number-was-entered-wrong-too = Maraming beses na maling nailagay ang numero sa kabilang device mo. Magsimula ulit.
core-transfer-other-device-stopped-waiting = Tumigil sa paghihintay ang kabilang device mo. Magsimula ulit.
core-transfer-cancelled-other-device = Kinansela ang transfer sa kabilang device mo.
core-transfer-lost-connection-relays-check = Nawala ang koneksyon sa mga relay. Tingnan ang koneksyon mo at kung tama ang orasan ng device.
core-transfer-nothing-happened-while-transfer = Walang nangyari nang matagal, kaya huminto ang transfer. Magsimula ulit kapag handa ka na.
core-transfer-code-expired-start-again = Nag-expire ang code. Magsimula ulit para sa bago.
core-transfer-reach-relays-check-connection = Hindi maabot ang mga relay. Tingnan ang koneksyon mo at subukan ulit.

core-network-valid-server-address = Hindi wastong server address iyan.
core-network-enter-b32-i2p-address = Maglagay ng .b32.i2p address.
core-network-enter-onion-address = Maglagay ng .onion address.
core-network-addresses-supported-yet = Hindi pa suportado ang mga { $kind } address.
core-network-already-running = May tumatakbo nang network.
core-network-add-up-8-outproxies = Hanggang 8 outproxy ang puwede mong idagdag.
core-network-enter-name-up-32 = Maglagay ng pangalang hanggang 32 character.
core-network-enter-b32-i2p-i2p = Maglagay ng .b32.i2p o .i2p address.
core-network-outproxy-already-list = Nasa listahan na ang outproxy na ito.
core-network-keep-one-outproxy-turn = Panatilihing naka-on ang isang outproxy, o i-on ang I2P-Only.
core-network-save-applies-until-vector = Hindi ito na-save. Valid ito hanggang mag-restart ang Vector.
core-network-vector-still-connecting = Kumokonekta pa ang Vector.
core-network-still-connecting = Kumokonekta pa ang { $network }.
core-network-cant-reach-tor = Hindi maabot ang Tor sa 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Wala sa address book ng router mo ang I2P name na ito. Gamitin ang .b32.i2p address nito.
core-network-i2p-address-online-right = Hindi online ngayon ang I2P address na ito.
core-network-outproxy-reach-server = Hindi maabot ng { $name } outproxy ang server na ito.
core-network-no-outproxy-here-allows = Walang outproxy rito na pumapayag sa port { $port }.
core-network-timed-out = Nag-timeout.
core-network-use-wss-ws-i2p = Gamitin ang wss://, o ws:// para sa .i2p o .onion address.
core-network-relay-url-must-include = Dapat may host ang Relay URL
core-network-server-only-reachable-over = Maaabot lang sa { $network } ang server na ito.
core-network-vector-reach-addresses-yet = Hindi pa maabot ng Vector ang mga { $network } address.
core-network-i2p-only-server-off = Naka-on ang I2P-Only, kaya naka-off ang server na ito.
core-network-i2p-reach-bare-ip = Hindi maabot ng I2P ang hubad na IP address.
core-network-local-addresses-reachable-over = Hindi maaabot sa I2P ang mga local address.
core-network-blocked = Naka-block: { $detail }
core-network-inside = Sa loob ng { $network }
core-network-through-onion-address = Sa pamamagitan ng onion address nito
core-network-through-i2p-address = Sa pamamagitan ng I2P address nito
core-network-through-tor = Sa pamamagitan ng Tor
core-network-through-outproxy = Sa pamamagitan ng { $name } outproxy
core-network-through-an-outproxy = Sa pamamagitan ng isang outproxy
core-network-build-include = Walang { $network } ang build na ito.
core-network-look-up-i2p-only = Hindi ito mahahanap sa I2P-Only mode.
core-network-relay-no-onion-address = Walang nakalistang onion address ang relay na ito.
core-network-relay-no-i2p-address = Walang nakalistang I2P address ang relay na ito.
core-network-relay-onion-address = May nakalistang onion address ang relay na ito.
core-network-relay-i2p-address = May nakalistang I2P address ang relay na ito.
core-network-checked-serves = Na-check na. Nagsisilbi ito ng { $host }.
core-network-address-serve-vector-use = Hindi nagsisilbi ng { $host } ang address na ito. Hindi ito gagamitin ng Vector.
core-network-connect-check-address = Kumonekta sa { $network } para ma-check ang address na ito.
core-network-server-no-onion-address = Wala pang onion address ang server na ito.
core-network-server-no-i2p-address = Wala pang I2P address ang server na ito.
core-network-cancelled = Kinansela.

core-wallpaper-image-too-large-mb = Masyadong malaki ang larawan ({ $size } MB). Hanggang { $max } MB lang ang wallpaper.
core-wallpaper-wallpapers-must-image-files = Dapat image file ang mga wallpaper.
core-wallpaper-svg-too-complex-use = Masyadong kumplikado ang SVG na iyon para gamitin bilang wallpaper.
core-wallpaper-no-wallpaper-preview-publish = Walang wallpaper preview na ipa-publish. Pumili muna ng larawan.
core-wallpaper-upload-failed = Pumalya ang pag-upload ng wallpaper: { $error }
core-wallpaper-send-wallpaper-check-relays = Hindi naipadala ang wallpaper. Tingnan kung maaabot ang mga relay na pareho ninyo ng contact mo, at subukan ulit. ({ $error })
core-wallpaper-download-failed = Pumalya ang pag-download ng wallpaper: { $error }
core-wallpaper-remove-wallpaper-check-relays = Hindi naalis ang wallpaper. Tingnan kung maaabot ang mga relay na pareho ninyo ng contact mo, at subukan ulit. ({ $error })

core-permission-read-clipboard = Basahin ang Clipboard
core-permission-write-clipboard = Sumulat sa Clipboard
core-permission-autoplay-media = Autoplay Media
core-permission-screen-capture = Screen Capture
core-permission-midi-devices = Mga MIDI Device
core-permission-keep-screen = Panatilihing Bukas ang Screen
core-permission-speaker-selection = Pagpili ng Speaker
core-permission-light-sensor = Light Sensor
core-permission-access-microphone-voice-chat = I-access ang microphone mo para sa voice chat o pag-record
core-permission-access-camera-video-calls = I-access ang camera mo para sa mga video call o larawan
core-permission-access-device-location = I-access ang lokasyon ng device mo
core-permission-read-text-from-clipboard = Basahin ang teksto mula sa clipboard mo
core-permission-copy-text-clipboard = Kopyahin ang teksto sa clipboard mo
core-permission-enter-fullscreen-mode = Pumasok sa fullscreen mode
core-permission-automatically-play-audio-video = Awtomatikong magpatugtog ng audio at video
core-permission-capture-screen-window = I-capture ang screen o window mo
core-permission-connect-midi-instruments-controllers = Kumonekta sa mga MIDI instrument at controller
core-permission-play-video-floating-window = Magpatugtog ng video sa floating window
core-permission-prevent-screen-from-sleeping = Pigilan ang pag-sleep ng screen mo
core-permission-choose-which-speaker-use = Piliin kung aling speaker ang gagamitin para sa audio
core-permission-detect-device-acceleration-movement = Tuklasin ang acceleration at galaw ng device
core-permission-detect-device-rotation-orientation = Tuklasin ang pag-ikot at orientation ng device
core-permission-access-compass-magnetic-field = I-access ang data ng compass at magnetic field
core-permission-detect-ambient-light-levels = Tuklasin ang antas ng liwanag sa paligid
core-permission-connect-bluetooth-devices = Kumonekta sa mga Bluetooth device
core-permission-camera = Camera
core-permission-location = Lokasyon
core-permission-fullscreen = Fullscreen
core-permission-accelerometer = Accelerometer
core-permission-gyroscope = Gyroscope
core-permission-magnetometer = Magnetometer
core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Pinapanatili ng listing ang App ID nito
core-miniapp-only-publisher-edit-listing = Ang publisher lang nito ang puwedeng mag-edit ng listing na ito
core-miniapp-realtime-unavailable = Hindi available ang realtime: { $error }
core-miniapp-not-community-channel = Hindi ito channel ng komunidad
core-miniapp-invalid-mini-app = Di-wastong Mini App: { $error }
core-miniapp-invalid-manifest-too-large = Di-wastong manifest: masyadong malaki
core-miniapp-invalid-manifest = Di-wastong manifest: { $error }
core-search-prepare-failed = Hindi napaghandaan ang search query: { $error }
core-search-query-failed = Hindi napatakbo ang search query: { $error }
core-signer-not-answering = Hindi sumasagot ang signer mo. Tingnan kung bukas ito at online.
core-signer-undecided = Hindi nakakuha ng sagot ang signer mo sa tamang oras. Aprubahan ang request doon, tapos subukan ulit.
core-signer-relays-unreachable = Hindi maabot ang alinman sa mga relay ng signer mo. Tingnan ang koneksyon mo.
core-signer-declined = Tinanggihan ito ng signer mo.
core-signer-dismissed = Isinara ang signer mo bago ito nakasagot.
core-signer-needs-foreground = Kailangan ng signer mo ang pag-apruba mo. Buksan ang Vector at subukan ulit.
core-signer-missing = Hindi na naka-install ang signer app mo. I-install ulit ito, tapos subukan muli.
