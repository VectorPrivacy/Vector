### lv: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Augšupielāde apstājās: { $server } jau { $seconds } s neko nepieņem (nosūtīti { $sent } no { $total } baitiem)

core-upload-stalled-received-all-bytes = Augšupielāde apstājās: { $server } saņēma visu ({ $total } baiti), bet { $seconds } s laikā neatbildēja

core-upload-request-failed = Augšupielādes pieprasījums neizdevās: { $error }

core-upload-no-upload-attempts-were = Augšupielāde netika sākta

core-upload-accepted-upload-but-blob = { $server } pieņēma failu, bet to nevar lejupielādēt

core-upload-no-media-server-configured = Nav iestatīts neviens multivides serveris.

core-upload-accept-files = { $host } nepieņem { $kind } failus.

core-upload-refused-files-before = { $host } jau iepriekš nepieņēma { $size } lielus failus.

core-upload-today-upload-allowance-used = Šodienas augšupielādes limits ({ $limit }) serverī { $host } ir iztērēts (augšupielādēts: { $used }). Tas atjaunosies pusnaktī pēc UTC.

core-upload-today-s-upload-allowance-on-is = Šodienas augšupielādes limits serverī { $host } ir iztērēts. Tas atjaunosies pusnaktī pēc UTC.

core-upload-storage-full-delete-some = Tava krātuve serverī { $host } ir pilna ({ $used } no { $limit }). Izdzēs tur kādus failus vai izmanto citu serveri.

core-upload-storage-full = Tava krātuve serverī { $host } ir pilna.

core-upload-allows-files-up-account = { $host } no tava konta pieņem failus līdz { $limit }.

core-upload-accept-file-large = { $host } nepieņems tik lielu failu.

core-upload-accept-kind-file = { $host } nepieņem šāda veida failus.

core-upload-only-takes-uploads-from = { $host } pieņem failus tikai no Vector kontiem, kurus atpazīst. { $detail }

core-upload-rate-limiting-try-again = { $host } ierobežo pieprasījumu skaitu. Mēģini vēlreiz pēc { $seconds } s.

core-upload-is-rate-limiting-you-try-again = { $host } ierobežo pieprasījumu skaitu. Mēģini vēlreiz pēc brīža.

core-upload-out-space = Serverī { $host } vairs nav vietas.

core-upload-blocked-file = { $host } bloķēja šo failu.

core-upload-vector-checking-time-relays = Vector salīdzina laiku ar taviem relejiem. Mēģini vēlreiz pēc brīža.

core-upload-turn-decentralised-clock-settings = Ieslēdz iestatījumos „Decentralizēts pulkstenis” vai ļauj šai ierīcei iestatīt laiku automātiski.

core-upload-rejected-upload-signature-timestamp = { $host } noraidīja augšupielādes paraksta laiku – iespējams, šīs ierīces pulkstenis nav pareizs.

core-upload-rejected-upload-authorization = { $host } neatļāva augšupielādi ({ $detail }).

core-upload-hit-internal-error = Serverī { $host } radās iekšēja kļūda.

core-upload-refused-vector-upload-signature = { $host } nepieņēma Vector augšupielādes parakstu ({ $detail }).

core-upload-having-trouble-http = Serverim { $host } ir traucējumi (HTTP { $status }).

core-upload-request-failed-short = Augšupielādes pieprasījums neizdevās

core-upload-cancelled = Augšupielāde atcelta

core-upload-stalled = Augšupielāde apstājās

core-upload-stopped-accepting-file-mid = { $host } pārtrauca pieņemt failu pusceļā.

core-upload-could-not-reached = Neizdevās savienoties ar { $host }.

core-upload-altered-file-instead-storing = { $host } failu pārveidoja, nevis saglabāja tādu, kāds tas ir.

core-upload-no-media-server-is-configured-add = Nav iestatīts neviens multivides serveris. Pievieno to sadaļā Iestatījumi → Tīkls.

core-upload-no-media-server-accepted = Failu nepieņēma neviens multivides serveris:

core-upload-i2p-only-media-servers = Ieslēgts režīms „Tikai I2P”, tāpēc tavi multivides serveri ir izslēgti.

core-upload-take-uploads-from-account = { $host } nepieņem failus no šī konta.

core-upload-allows-files-up = { $host } pieņem failus līdz { $bytes }.

core-upload-invalid-server-url = Nederīga servera adrese: { $error }

core-upload-clock-slow = { $host } ziņo, ka šīs ierīces pulkstenis atpaliek apmēram par { $span }. { $hint }

core-upload-clock-fast = { $host } ziņo, ka šīs ierīces pulkstenis steidzas apmēram par { $span }. { $hint }

core-span-seconds = { $count ->
    [zero] { $count } sekundēm
    [one] { $count } sekundi
   *[other] { $count } sekundēm
}

core-span-minutes = { $count ->
    [zero] { $count } minūtēm
    [one] { $count } minūti
   *[other] { $count } minūtēm
}

core-span-hours = { $count ->
    [zero] { $count } stundām
    [one] { $count } stundu
   *[other] { $count } stundām
}

core-span-days = { $count ->
    [zero] { $count } dienām
    [one] { $count } dienu
   *[other] { $count } dienām
}

core-media-server-url-cannot-empty = Ievadi adresi

core-media-server-url-must-use-https = Adresei jāsākas ar https:// vai http://

core-media-server-url-must-include-host = Adresē jābūt servera nosaukumam

core-media-server-invalid-url = Nederīga adrese: { $error }

core-reaction-message-reached-reaction-limit = Šai ziņai vairs nevar pievienot jaunas reakcijas

core-reaction-used-all-new-reactions = Šai ziņai jau izmantotas visas tavas jaunās reakcijas

core-call-calls-not-available = Zvani nav pieejami

core-call-voice-available-platform-yet = Balss zvani šajā platformā vēl nav pieejami

core-call-not-available-platform = Šajā platformā nav pieejams

core-call-not-valid-npub = Tas nav derīgs npub

core-call-leave-voice-channel-first = Vispirms pamet balss kanālu

core-call-already-call = Tu jau esi zvanā

core-call-no-incoming-call-accept = Nav ienākoša zvana, ko pieņemt

core-call-no-call = Nav zvana

core-call-they-cannot-receive-video = Sarunbiedrs nevar saņemt video

core-call-their-vector-cannot-play = Sarunbiedra Vector nevar atskaņot tavu video. Jaunākā versijā tas darbosies.

core-call-screen-recording-off-vector = Sistēmas iestatījumos lietotnei Vector nav atļauta ekrāna ierakstīšana

core-voice-not-call = Tu neesi šajā zvanā

core-voice-unavailable = Balss nav pieejama: { $error }

core-voice-end-call-first = Vispirms beidz savu zvanu

core-voice-channel = Tas nav balss kanāls

core-voice-channel-key-hasn-arrived = Šī kanāla atslēga vēl nav saņemta

core-voice-connect-channel = Tu nevari pievienoties šim kanālam

core-voice-share-video-channel = Šajā kanālā tu nevari kopīgot video

core-voice-not-in-that-call = Tu neesi tajā zvanā

core-voice-moderator-muted-call = Moderators šajā zvanā izslēdza tavu mikrofonu

core-voice-moderator-deafened-call = Moderators šajā zvanā izslēdza tev skaņu

core-voice-video-ready-call-yet = Video šajā zvanā vēl nav gatavs

core-voice-they-share-video-here = Šeit šis dalībnieks nevar kopīgot video

core-voice-no-such-channel = Tāda kanāla nav

core-preset-one-message = { $count ->
    [zero] { $count } sakritību
    [one] { $count } sakritība
   *[other] { $count } sakritības
} vienā ziņā

core-preset-window = { $count ->
    [zero] { $count } sakritību
    [one] { $count } sakritība
   *[other] { $count } sakritības
} noteiktajā laikā

core-preset-trips = Nostrādā, ja ir { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [zero] Sarakstā ir { $count } vārdu. Meklē tikai veselus vārdus, ja vien tie nav ielikti starp *.
    [one] Sarakstā ir { $count } vārds. Meklē tikai veselus vārdus, ja vien tie nav ielikti starp *.
   *[other] Sarakstā ir { $count } vārdi. Meklē tikai veselus vārdus, ja vien tie nav ielikti starp *.
}

core-preset-link-domains = Saišu domēni

core-preset-blocked-subdomains-included = { $count ->
    [zero] Bloķēti { $count } domēnu, arī to apakšdomēni.
    [one] Bloķēts { $count } domēns, arī tā apakšdomēni.
   *[other] Bloķēti { $count } domēni, arī to apakšdomēni.
}

core-preset-same-message-repeated = Atkārtota viena un tā pati ziņa

core-preset-one-account-posting-same = Viens konts atkal un atkal raksta vienu un to pašu { $minutes ->
    [zero] { $minutes } minūšu
    [one] { $minutes } minūtes
   *[other] { $minutes } minūšu
} laikā. Lielos un mazos burtus, pieturzīmes un ciparus neņem vērā, tāpēc to mainīšana nelīdz.

core-preset-one-account-posting-the-same-thing = Viens konts atkal un atkal raksta vienu un to pašu. Lielos un mazos burtus, pieturzīmes un ciparus neņem vērā, tāpēc to mainīšana nelīdz.

core-preset-posting-too-fast = Raksta pārāk ātri

core-preset-one-account-messages-counted = Cik ziņu viens konts nosūta { $seconds ->
    [zero] { $seconds } sekunžu
    [one] { $seconds } sekundes
   *[other] { $seconds } sekunžu
} laikā neatkarīgi no satura.

core-preset-mass-tagging = Masveida pieminēšana

core-preset-how-many-distinct-people = Cik DAŽĀDU cilvēku ir pieminēti vienā ziņā. Ja viens cilvēks pieminēts vairākkārt, to skaita vienreiz.

core-preset-many-accounts-one-line = Daudz kontu, viens teksts

core-preset-more-separate-accounts-posting = Vismaz { $count } dažādi konti vienlaikus raksta vienu un to pašu. Tā izskatās reids.

core-preset-join-flood = Pievienošanās vilnis

core-preset-more-joins-within-minutes = Vismaz { $count } jauni dalībnieki { $minutes ->
    [zero] { $minutes } minūšu
    [one] { $minutes } minūtes
   *[other] { $minutes } minūšu
} laikā.

core-preset-new-account = Jauns konts

core-preset-joined-less-than-hours = { $hours ->
    [zero] Pievienojās pēdējo { $hours } stundu laikā.
    [one] Pievienojās pēdējās { $hours } stundas laikā.
   *[other] Pievienojās pēdējo { $hours } stundu laikā.
}

core-preset-barely-posted = Gandrīz nav rakstītu ziņu

core-preset-posted-most = { $count ->
    [zero] Uzrakstīja ne vairāk kā { $count } ziņas.
    [one] Uzrakstīja ne vairāk kā { $count } ziņu.
   *[other] Uzrakstīja ne vairāk kā { $count } ziņas.
}

core-preset-someone-posts-word-from = Kāds uzraksta vārdu no tava saraksta.

core-preset-words-catch = Meklējamie vārdi

core-preset-one-per-line-use = Pa vienam katrā rindā. Raksti *vārds*, lai to atrastu arī garākos vārdos.

core-preset-someone-posts-link-domain = Kāds publicē saiti uz domēnu no tava saraksta.

core-preset-domains-block = Bloķējamie domēni

core-preset-one-per-line-matches = Pa vienam katrā rindā. Attiecas uz domēnu un tā apakšdomēniem.

core-preset-one-account-posting-same-thing-over-over = Viens konts pusstundas laikā atkal un atkal raksta vienu un to pašu. Lielos un mazos burtus, pieturzīmes un ciparus neņem vērā, tāpēc to mainīšana nelīdz.

core-preset-one-message-naming-crowd = Viena ziņa, kurā pieminēts vesels pūlis. Skaita dažādus cilvēkus, tāpēc viens cilvēks, pieminēts divdesmit reizes, joprojām ir viens – kaitinoši, bet ne reids.

core-preset-one-account-posting-faster = Viens konts raksta ātrāk, nekā cilvēks parasti spēj, neatkarīgi no satura. Noķer surogātpasta sūtītāju, kas katru reizi tekstu mazliet pamaina.

core-preset-over-how-many-seconds = Cik sekunžu laikā

core-preset-span-counts-within-10 = Laiks, kurā skaita ziņas. 10 noķer īsu uzplūdu, 60 – ilgstošu plūdu.

core-preset-separate-accounts-posting-same = Dažādi konti vienlaikus raksta vienu un to pašu. Tā izskatās reids.

core-preset-vector-defaults = Vector noklusējums

core-preset-raid-detection-running-here = Reidu noteikšana, kas šeit jau darbojas. Atver, lai izlasītu visus noteikumus vai saglabātu savu versiju.

core-preset-swarm-fresh-accounts-posting = Svaigu kontu bars raksta vienu un to pašu

core-preset-built-anti-raid-policy = Iebūvēta aizsardzība pret reidiem: laikus pamana reidu un brīdina tevi ar aizdomīgo kontu sarakstu, lai vari ātri rīkoties.

core-preset-what-these-rules-do = Ko šie noteikumi dara

core-preset-every-rule-runs-here = Visi šeit darbojošies noteikumi pēc kārtas.

core-preset-how-much-takes-trip = Cik daudz vajag, lai noteikums nostrādātu, un cik drošs ir rezultāts.

core-preset-scam-links = Krāpnieciskas saites

core-preset-blocks-link-shorteners-redirectors = Bloķē saišu saīsinātājus un pāradresētājus, aiz kuriem slēpjas krāpnieki.

core-preset-claim-airdrop-bit-ly = Saņem savu airdrop: bit.ly/…

core-preset-only-catches-shorteners-bundled = Noķer tikai iekļautajā sarakstā esošos saīsinātājus un tevis pievienotos domēnus.

core-preset-also-block-these-domains = Bloķēt arī šos domēnus

core-preset-one-per-line-bundled = Pa vienam katrā rindā. Iekļautais saīsinātāju saraksts darbojas vienmēr.

core-preset-never-flag-these-domains = Nekad neatzīmēt šos domēnus

core-preset-own-links-docs-anything = Tavas saites, dokumenti un viss, kam uzticies.

core-preset-no-spam = Bez surogātpasta

core-preset-same-message-over-over = Viena un tā pati ziņa atkal un atkal, no viena vai daudziem kontiem.

core-preset-same-pitch-twelve-times = Viena un tā pati reklāma divpadsmit reizes

core-preset-counts-shapes-not-words = Skatās uz teksta uzbūvi, nevis vārdiem: burtu, pieturzīmju vai ciparu mainīšana surogātpasta sūtītājam nelīdzēs.

core-preset-word-filter = Vārdu filtrs

core-preset-any-list-words-choose = Jebkurš tevis izvēlēts vārdu saraksts, ar izņēmumiem atsevišķos kanālos.

core-preset-spoilers-slurs-scam-phrase = Maitekļi, apvainojumi vai krāpnieku frāze

core-preset-whole-words-default-filtering = Pēc noklusējuma meklē veselus vārdus, tāpēc filtrs „ola” neskar vārdu „skola”.

core-preset-allowed-these-channels = Atļauts šajos kanālos

core-preset-filter-ignores-these-channels = Šajos kanālos filtrs nedarbojas vispār.

core-preset-mass-tagging-name = Masveida pieminēšana

core-preset-one-message-names-crowd = Viena ziņa, kurā pieminēts pūlis, nevis viens cilvēks.

core-preset-post-tagging-twelve-people = Ziņa, kurā reizē pieminēti divpadsmit cilvēki

core-preset-counts-distinct-people-per = Skaita dažādus cilvēkus vienā ziņā: ja vienu cilvēku piemin divdesmit reizes, tas joprojām ir viens cilvēks.

core-preset-announcement-channels-where-tagging = Paziņojumu kanāli, kuros visus piemin ar nolūku.

core-preset-rate-limit = Ziņu biežuma limits

core-preset-too-many-messages-too = Pārāk daudz ziņu pārāk īsā laikā no viena konta neatkarīgi no satura.

core-preset-twelve-messages-ten-seconds = Divpadsmit ziņas desmit sekundēs

core-preset-counts-messages-not-content = Skaita ziņas, nevis skatās saturu: rosīgā kanālā var nostrādāt arī uz ātru rakstītāju, tāpēc pirms ieslēgšanas apskati priekšskatījumu.

core-preset-start-from-scratch = Sākt no nulles

core-preset-empty-policy-name-add = Tukša politika. Dod tai nosaukumu, pievieno vajadzīgos noteikumus un apskati priekšskatījumu, pirms kaut kas sāk darboties.

core-preset-whatever-community-actually-needs = Tas, kas šai kopienai tiešām vajadzīgs

core-preset-policy-no-rules-catches = Politika bez noteikumiem neko nenoķer, un to redzēsi arī priekšskatījumā.

core-preset-policy-name = Politikas nosaukums

core-preset-what-will-see-list = Ko redzēsi sarakstā.

core-preset-add-many-like-any = Pievieno, cik vēlies. Pietiek, ja nostrādā kaut viens.

core-preset-these-channels-ignored-entirely = Šajos kanālos politika nedarbojas vispār.

core-preset-new-policy = Jauna politika

core-preset-words = Vārdi

core-preset-patterns = Šabloni

core-preset-rules = Noteikumi

core-preset-expressions = { $count ->
    [zero] Katrā ziņā meklē { $count } izteiksmes
    [one] Katrā ziņā meklē { $count } izteiksmi
   *[other] Katrā ziņā meklē { $count } izteiksmes
}

core-preset-hits = { $count ->
    [zero] { $count } sakritību
    [one] { $count } sakritība
   *[other] { $count } sakritības
}

core-preset-then = { $first }, pēc tam { $next }

core-policy-posted-same-message-other = Rakstīja to pašu, ko vēl { $count ->
    [zero] { $count } dalībnieku
    [one] { $count } dalībnieks
   *[other] { $count } dalībnieki
} – „{ $quoted }”

core-policy-joined-burst = Pievienojās vienā vilnī ar citiem (kopā { $count })

core-policy-barely-posted = Gandrīz nav rakstītu ziņu

core-policy-repeated-one-message-times = Atkārtoja vienu ziņu { $count ->
    [1] vienreiz
    [zero] { $count } reizes
    [one] { $count } reizi
   *[other] { $count } reizes
}

core-policy-posted-flagged-link = { $count ->
    [zero] Publicēja { $count } aizdomīgas saites
    [one] Publicēja { $count } aizdomīgu saiti
   *[other] Publicēja { $count } aizdomīgas saites
}

core-policy-posted-flagged-link-s = { $count ->
    [zero] Publicēja { $count } aizdomīgas saites
    [one] Publicēja { $count } aizdomīgu saiti
   *[other] Publicēja { $count } aizdomīgas saites
}: { $domains }

core-policy-used-time = Lietoja „{ $name }” { $count ->
    [1] (vienreiz)
    [zero] ({ $count } reizes)
    [one] ({ $count } reizi)
   *[other] ({ $count } reizes)
}

core-policy-matched-rule = Nostrādāja noteikums „{ $rule }”

core-policy-long-standing-member = Sens dalībnieks

core-policy-sent-messages = Nosūtīja { $count ->
    [zero] { $count } ziņas
    [one] { $count } ziņu
   *[other] { $count } ziņas
} { $seconds } s laikā

core-raid-community-owner = Kopienas īpašnieks

core-raid-holds-role = Ir loma

core-raid-posted-same-message-other = Rakstīja to pašu, ko vēl { $count ->
    [zero] { $count } dalībnieku
    [one] { $count } dalībnieks
   *[other] { $count } dalībnieki
}

core-raid-joined-last-24h = Pievienojās pēdējās 24 stundās

core-raid-never-posted = Nav uzrakstīta neviena ziņa

core-raid-only-message = Tikai { $count ->
    [zero] { $count } ziņu
    [one] { $count } ziņa
   *[other] { $count } ziņas
}

core-raid-repeats-one-message = Atkārto vienu un to pašu ziņu

core-raid-long-standing-active-member = Sens un aktīvs dalībnieks

core-raid-varied-conversation-history = Daudzveidīga sarunu vēsture

core-community-svg-supported-community-icons = SVG nevar izmantot kā kopienas ikonu vai vāka attēlu

core-community-relay-stopped-answering = Relejs pārstāja atbildēt

core-community-still-connecting-wait-moment = { $network } vēl savienojas. Uzgaidi brīdi un mēģini vēlreiz.

core-community-none-community-relays-reachable = Tīklā { $network } nav sasniedzams neviens šīs kopienas relejs.

core-community-no-relay-accepted-event = Neviens relejs nepieņēma izmaiņas

core-community-no-relay-accepted-the-event-within = Neviens relejs { $seconds } s laikā nepieņēma izmaiņas

core-community-only-community-staff-hold = Šīs kopienas rakstīšanas atslēga ir tikai tās komandai; palūdz administratoram vēlreiz nosūtīt tavu paaugstinājumu

core-community-already-invite-link-labeled = Tev jau ir ielūguma saite ar nosaukumu „{ $label }”. Izvēlies citu nosaukumu.

core-community-needs-permission = { $action }: vajadzīga atļauja „{ $permission }”

core-community-category-needs-name = Kategorijai vajag nosaukumu

core-community-holds-most-categories = Kopienā var būt ne vairāk kā { $max } kategorijas

core-community-no-room-another-category = Vairs nav vietas jaunai kategorijai

core-community-no-room-between-those = Starp šīm kategorijām nav vietas

core-community-no-room-between-those-channels = Starp šiem kanāliem nav vietas

core-community-category-sets-own-permissions = Šai kategorijai ir savas atļaujas, tāpēc, lai tajā izveidotu kanālu, vajadzīga atļauja „Pārvaldīt lomas”

core-community-duplicate-private-channel-read = Nevar dublēt privātu kanālu, kuru nevari lasīt

core-community-channel-permissions-set-above = Šim kanālam ir atļaujas, kas iestatītas augstāk par tavām lomām, tāpēc to var dublēt tikai kāds ar augstāku lomu

core-community-channel-made-but-not = Kanāls ir izveidots, bet ne viss tajā tika pārkopēts: { $error }

core-community-no-room-order-these = Nav vietas, lai tos sakārtotu

core-community-making-channel-private-needs = Lai kanālu padarītu privātu, kopienai jāpāriet uz jaunajām lomām

core-community-only-edit-private-channel = Rediģēt var tikai tādu privāto kanālu, kuru vari lasīt
core-community-turn-view-channel-back = Pirms padari šo kanālu publisku, atkal ieslēdz visiem “Skatīt kanālu”

core-community-channel-public-every-member = Kanāls ir publisks: to jau var lasīt visi dalībnieki

core-community-channel-is-public-every-member-already = Kanāls ir publisks – to jau var lasīt visi dalībnieki

core-community-not-authorized-manage-channel = Tev nav tiesību pārvaldīt piekļuvi šim kanālam

core-community-channel-no-permission-less = Kanālam nav tādas piekļuves lomas bez atļaujām, ko piešķirt

core-community-channel-public-there-no = Kanāls ir publisks – nav piekļuves, ko atņemt

core-community-owner-supreme-cannot-removed = Īpašniekam ir augstākās tiesības, un īpašnieku nevar noņemt

core-community-channel-access-role-not = Šī kanāla piekļuves loma vēl nav ielādēta. Mēģini vēlreiz pēc brīža, kad releji būs atsūtījuši kopienas datus

core-community-we-hold-no-key = Mums nav šī kanāla atslēgas, tāpēc to nevar nomainīt

core-community-roster-read-whole-no = Dalībnieku sarakstu neizdevās nolasīt pilnībā, tāpēc neviena kanāla atslēgas vēl nav nomainītas

core-community-the-roster-couldn-t-be-read = Dalībnieku sarakstu neizdevās nolasīt pilnībā, tāpēc neviena kanāla atslēgas vēl nav nomainītas; nākamajā sinhronizācijas reizē mēģināsim vēlreiz

core-community-too-many-invite-links = Ielūguma saišu ir pārāk daudz, lai tās sinhronizētu. Vispirms dažas atsauc vai ļauj tām beigties

core-community-private-channel-key-not = Šī privātā kanāla atslēga vēl nav saņemta

core-community-copy-invite-list-read = Neizdevās nolasīt vienu tava ielūgumu saraksta kopiju, tāpēc tā netiek pārrakstīta: { $error }

core-community-channel-pins-sealed-under = Šī kanāla piespraustās ziņas ir šifrētas ar atslēgu, kuras tev nav. Ja piespraustu jaunu, vecās pazustu

core-community-channel-already-holds-pins = Šajā kanālā jau ir { $max } piespraustas ziņas. Vispirms kādu atspraud
core-dm-already-holds-pins = Šajā čatā jau ir { $max } piespraustas ziņas. Vispirms kādu atspraud.

core-community-message-not-found-device = Ziņa šīs ierīces vēsturē nav atrasta

core-community-message-wrap-no-longer = Šīs kopienas relejos ziņas vairs nav

core-community-message-from-key-epoch = Šī ziņa ir šifrēta ar vecu atslēgu, kuras šajā ierīcē vairs nav

core-community-message-seal-form-cannot = Šāda veida ziņu nevar piespraust

core-community-message-proof-did-not = Šīs ziņas īstumu neizdevās apstiprināt

core-community-message-from-root-epoch = Šī ziņa ir šifrēta ar vecu kopienas atslēgu, kuras šajā ierīcē vairs nav

core-community-no-invite-list-found = Nav atrasts ielūgumu saraksts, no kura kaut ko atsaukt

core-community-control-plane-read-whole = Kopienas pārvaldības datus neizdevās nolasīt pilnībā

core-community-invite-expired = Šī ielūguma termiņš ir beidzies

core-community-invite-link-been-revoked = Šī ielūguma saite ir atsaukta

core-community-invite-bundle-not-found = Ielūguma dati relejos nav atrasti

core-community-timed-out-here-until = Šeit tev ir pagaidu klusums līdz { $time }

core-community-not-authorized-kick-member = Tev nav tiesību izmest šo dalībnieku

core-community-only-time-out-members = Apklusināt uz laiku vari tikai dalībniekus ar zemāku lomu, un tam vajag atļauju „Apklusināt dalībniekus uz laiku”

core-community-nickname-hold-line-breaks = Segvārdā nedrīkst būt rindu pārtraukumi vai vadības rakstzīmes

core-community-nickname-most-characters = Segvārds nedrīkst būt garāks par { $max } rakstzīmēm

core-community-change-nickname-here = Šeit tu nevari mainīt savu segvārdu

core-community-only-change-nicknames-members = Mainīt segvārdus vari tikai dalībniekiem ar zemāku lomu, un tam vajag atļauju „Pārvaldīt segvārdus”

core-community-do-not-outrank-member = Tava loma nav augstāka par šī dalībnieka lomu

core-community-rescuing-stranded-members-requires = Atgriezt dalībniekus, kas palikuši bez atslēgām, var tikai īpašnieks vai kāds ar atļauju „Bloķēt dalībniekus”

core-community-rescue-requires-split-community = Atgriezt dalībniekus var tikai tad, ja kopiena ir sadalījusies (nav pārvaldības atslēgas)

core-community-dissolved-accepts-no-new = Šī kopiena ir likvidēta, un moderēt to vairs nevar

core-community-hide-message-channel = Šajā kanālā tu nevari paslēpt šo ziņu

core-community-hide-system-channel = Šajā kanālā tu nevari paslēpt sistēmas ziņas

core-community-only-owner-dissolve-community = Likvidēt kopienu var tikai īpašnieks

core-community-been-dissolved-cannot-founded = Šī kopiena ir likvidēta, un to nevar nodibināt no jauna

core-community-founding-requires-ban-permission = Lai kopienu nodibinātu no jauna, vajadzīga atļauja „Bloķēt dalībniekus” un loma, kas ir augstāka par visiem noņemtajiem dalībniekiem

core-community-control-plane-too-deep = Kopienas pārvaldības datu ir tik daudz, ka šobrīd tos nevar nolasīt pilnībā. Dibināšana no jauna ir apturēta, lai neviens dalībnieks nepaliktu ārpusē.

core-community-do-member = Tu nevari to darīt ar šo dalībnieku

core-community-move-them-voice-channel = Pārvieto dalībnieku uz balss kanālu

core-community-banned-from-community = Tev ir liegta piekļuve šai kopienai

core-community-fragment-would-not-open = Vienu daļu neizdevās atvērt, un tā var būt jaunākā, tāpēc nekas netika pārrakstīts

core-community-no-relay-we-write = Neatbildēja neviens no relejiem, kuros rakstām

core-community-hold-fragments-refusing-rewrite = Saņemtas { $count } no { $total } daļām, tāpēc nekas netika pārrakstīts, kamēr nav nolasīts viss

core-community-tombstone-published-but-relays = Paziņojums par likvidēšanu ir nosūtīts, bet relejos tā nav

core-community-admin-rights-synced-device = Tavas administratora tiesības šajā ierīcē vēl nav sinhronizētas. Atver kopienu no jauna un mēģini vēlreiz

core-community-founded-mid-action-epoch = Pa to laiku kopienu nodibināja no jauna (atslēgu maiņa { $old } → { $new }). Mēģini vēlreiz

core-community-hold-community-staff-write = Tev nav šīs kopienas komandas rakstīšanas atslēgas, tāpēc pagaidām nevari uzņemt komandā jaunus cilvēkus

core-community-held-staff-write-key = Šīs kopienas komandas rakstīšanas atslēga ir bojāta. Pirms paaugstināšanas sinhronizē kopienu vēlreiz

core-community-only-community-owner-grant = @admin var piešķirt tikai kopienas īpašnieks

core-community-only-community-owner-revoke = @admin var atņemt tikai kopienas īpašnieks

core-community-managing-roles-needs-manage = Lai pārvaldītu lomas, vajadzīga atļauja „Pārvaldīt lomas”

core-community-role-current-state-could = Neizdevās ielādēt šīs lomas pašreizējo stāvokli. Mēģini vēlreiz, kad releji būs atsūtījuši kopienas datus

core-community-holds-most-roles = Kopienā var būt ne vairāk kā { $max } lomas

core-community-there-no-room-beneath = Zem tavas lomas nav vietas jaunai lomai. Vispirms sakārto lomas citādi

core-community-give-role-permissions-hold = Nevar piešķirt lomai atļaujas, kuru tev nav

core-community-only-edit-roles-beneath = Rediģēt vari tikai lomas, kas ir zemākas par tavējo

core-community-role-channel-changed-once = Kad loma ir izveidota, tās kanālu vairs nevar mainīt

core-community-move-permissions-hold = Lomu „{ $role }” nevar pārvietot: tai ir atļaujas, kuru tev nav

core-community-still-uses-legacy-roster = Šī kopiena vēl izmanto veco lomu sistēmu

core-community-roles-read-try-again = Neizdevās nolasīt kopienas lomas. Mēģini vēlreiz

core-community-no-room-left-bottom = Apakšā vairs nav vietas. Vispirms sakārto lomas citādi

core-community-only-move-roles-beneath = Pārvietot vari tikai lomas, kas ir zemākas par tavējo, un tikai uz vietu zem tās

core-community-no-room-between-those-roles-move = Starp šīm lomām nav vietas. Vispirms pārvieto kādu no blakus esošajām

core-community-moving-there-would-take = Ja lomu „{ $role }” pārvietotu tur, to zaudētu dalībnieki, kuriem tu to nevari atdot

core-community-only-delete-roles-beneath = Dzēst vari tikai lomas, kas ir zemākas par tavējo

core-community-give-everyone-permissions-hold = Nevar piešķirt visiem atļaujas, kuru tev nav

core-community-only-channel-permissions-set = Atsevišķam kanālam var iestatīt tikai kanāla atļaujas

core-community-no-such-channel-category = Tāda kanāla vai kategorijas nav

core-community-owner-holds-every-permission = Īpašniekam visur ir visas atļaujas

core-community-only-set-permissions-hold = Iestatīt vari tikai tās atļaujas, kuras tev ir, un tikai lomām un dalībniekiem zem tevis

core-community-syncing-swaps-permissions-set = Sinhronizēšana nomainītu atļaujas, kuras tu nevari iestatīt. Palūdz to kādam, kas var

core-community-change-who-see-private = Tu nevari mainīt, kas redz šo privāto kanālu: tev nav tam piekļuves.

core-community-device-hold-channel-key = Šajā ierīcē nav tā kanāla atslēgas

core-community-active-signer-account = Parakstīšanas lietotnē ir aktīvs cits konts

core-community-roster-read-whole-no-key-delivered = Dalībnieku sarakstu neizdevās nolasīt pilnībā, un neviena atslēga netika nosūtīta

core-community-only-owner-moves-community = Pārcelt kopienu uz jaunajām lomām var tikai īpašnieks

core-community-already-uses-new-roles = Šī kopiena jau izmanto jaunās lomas

core-community-moves-new-roles-most = Uz jaunajām lomām var pāriet kopiena, kurā ir ne vairāk kā { $max } kanāli

core-community-too-many-roles-carry = Pārāk daudz lomu, ko pārnest

core-community-the-control-plane-couldn-t-be = Kopienas pārvaldības datus neizdevās nolasīt pilnībā. Nekas netika mainīts

core-community-member-holds-permissions-their = Šim dalībniekam ir atļaujas, kuru tev nav, tāpēc šī dalībnieka lēmumus nevar saglabāt. Palūdz to kādam, kam šīs atļaujas ir

core-community-member-decided-more-than = Šis dalībnieks pieņēma vairāk lēmumu, nekā ietilpst vienā ierakstā. Nekas netika mainīts

core-community-member-earlier-record-being = Releji neatsūta šī dalībnieka iepriekšējo ierakstu. Nekas netika mainīts; mēģini vēlreiz pēc brīža

core-community-only-owner-sets-owner = Īpašnieka lomas nosaka tikai pats īpašnieks

core-community-owner-holds-roles-only = Īpašniekam lomas var būt tikai jaunajā lomu sistēmā

core-community-only-change-roles-members = Mainīt lomas vari tikai dalībniekiem ar zemāku lomu

core-community-grant-beneath-own-role = Lomu „{ $role }” nevar piešķirt: tā nav zemāka par tavējo

core-community-remove-beneath-own-role = Lomu „{ $role }” nevar noņemt: tā nav zemāka par tavējo

core-community-member-holds-most-roles = Dalībniekam var būt ne vairāk kā { $max } lomas

core-community-give-opens-access-someone = Tu nevari piešķirt „{ $what }”: tas dod piekļuvi, kuras tev nav ({ $channels }). Lai to izdara kāds, kam piekļuve ir, vai vispirms iegūsti to.

core-community-member-current-grant-could = Neizdevās ielādēt šī dalībnieka pašreizējās lomas. Mēģini vēlreiz, kad releji būs atsūtījuši kopienas datus

core-community-editing-banlist-needs-ban = Lai mainītu bloķēto sarakstu, vajadzīga atļauja „Bloķēt dalībniekus”

core-community-you-do-not-outrank-a-member = Tava loma nav augstāka par kādu no dalībniekiem, kurus gribi bloķēt

core-community-private-channel-details-sealed = Šī privātā kanāla dati ir šifrēti ar atslēgu, kuras šajā ierīcē nav

core-community-history-read-full-try = Šīs kopienas vēsturi neizdevās nolasīt pilnībā. Mēģini vēlreiz pēc brīža

core-move-relay-address = { $address } nav releja adrese

core-move-community-needs-least-one = Kopienai vajag vismaz vienu releju

core-move-community-lists-most-relays = Kopienai var būt ne vairāk kā { $max } releji

core-move-answer = { $relay } neatbildēja

core-move-account-changed-during-move = Pārcelšanas laikā tika nomainīts konts

core-move-accept-which-concord-community = { $relay } nepieņem { $what }, bet Concord kopienai tas ir vajadzīgs, tāpēc nekas netika mainīts. Releja atbilde: { $error }

core-move-rate-limiting-check-relay = Relejs pārbaudes laikā ierobežoja pieprasījumus. Ja relejs slodzes laikā pazaudē to, ko pieņēmis, tas pazaudētu arī šīs kopienas ziņas.

core-move-said-saved-test-but = { $relay } apgalvoja, ka saglabāja pārbaudes datus ({ $what }), bet tos neatdod, tāpēc nekas netika mainīts.{ $load }

core-move-only-reached-over-device = { $relay } ir sasniedzams tikai tīklā { $kind }, bet šī ierīce to pašlaik neizmanto. Releju nevarēja pārbaudīt, tāpēc nekas netika mainīts.

core-move-checking = Pārbauda { $relay }

core-move-checking-relays = { $count ->
    [zero] Pārbauda { $count } relejus
    [one] Pārbauda { $count } releju
   *[other] Pārbauda { $count } relejus
}

core-move-copying-message-history-far = Kopē ziņu vēsturi (pagaidām { $count })

core-move-refused-some-message-history = { $relay } nepieņēma daļu ziņu vēstures ({ $error })

core-move-catching-up-anything-posted = Kopē pa šo laiku uzrakstīto

core-move-channel-histories-read-whole = { $count ->
    [zero] No vecajiem relejiem neizdevās pilnībā nolasīt { $count } kanālu vēsturi, tāpēc jaunajos var trūkt dažu vecu ziņu
    [one] No vecajiem relejiem neizdevās pilnībā nolasīt { $count } kanāla vēsturi, tāpēc jaunajos var trūkt dažu vecu ziņu
   *[other] No vecajiem relejiem neizdevās pilnībā nolasīt { $count } kanālu vēsturi, tāpēc jaunajos var trūkt dažu vecu ziņu
}

core-move-reading-community-from-relays = Nolasa kopienu no tās relejiem

core-move-none-relays-could-read = Neizdevās nolasīt nevienu no tās relejiem

core-move-read-end = { $relay }: neizdevās nolasīt līdz galam

core-move-read-whole = To neizdevās nolasīt pilnībā

core-move-community-rules-read-full = Šīs kopienas noteikumus neizdevās nolasīt pilnībā ({ $error }), tāpēc nekas netika mainīts.

core-move-parts-community-history-read = { $count ->
    [zero] No vecajiem relejiem neizdevās pilnībā nolasīt { $count } kopienas vēstures daļas
    [one] No vecajiem relejiem neizdevās pilnībā nolasīt { $count } kopienas vēstures daļu
   *[other] No vecajiem relejiem neizdevās pilnībā nolasīt { $count } kopienas vēstures daļas
}

core-move-copying-community-structure = Kopē kopienas uzbūvi

core-move-accept-all-community-events = { $relay } nepieņēma visus kopienas datus, tāpēc nekas netika mainīts. Releja atbilde: { $error }

core-move-confirming-holds = Pārbauda, vai { $relay } visu saglabāja

core-move-accepted-community-events-but = { $relay } pieņēma kopienas datus, bet neatdod tos visus, tāpēc nekas netika mainīts.

core-move-announcing-move = Paziņo par pārcelšanu

core-move-community-no-longer-held = Šīs kopienas ierīcē vairs nav

core-move-community-relays-changed-while = Pārcelšanas laikā mainījās kopienas releji, tāpēc par to netika paziņots. Mēģini vēlreiz

core-move-none-current-relays-took = Neviens no pašreizējiem relejiem nepieņēma paziņojumu, tāpēc dalībnieki par pārcelšanu neuzzinātu un nekas netika mainīts ({ $error })

core-move-take-announcement = { $relay } nepieņēma paziņojumu ({ $error })

core-move-updating-community-list = Atjaunina tavu kopienu sarakstu

core-channel-join-calls-channel = Šajā kanālā tu nevari pievienoties zvaniem

core-channel-only-channel-writers-post = Šeit var rakstīt tikai tie, kam šajā kanālā tas atļauts

core-crypto-account-changed-before-write = Pirms saglabāšanas tika nomainīts konts, un tā atslēga vairs nav atbloķēta

core-crypto-decryption-failed-wrong-key = Neizdevās atšifrēt (nepareiza atslēga vai bojāti dati)

core-crypto-account-key-derivation-from = Šī konta atslēgu izveidoja jaunāka Vector versija. Atjaunini lietotni, lai to atbloķētu

core-crypto-account-key-derivation-record = Šī konta atslēgas dati ir bojāti

core-crypto-account-encryption-changed-while = Atbloķēšanas laikā mainījās šī konta šifrēšana. Ievadi PIN kodu vēlreiz

core-crypto-incorrect-password = Nepareiza parole

core-crypto-encryption-failed = Neizdevās šifrēt: { $error }

core-crypto-file-too-large-encrypt = Fails ir pārāk liels, lai to šifrētu kā vienu pielikumu (vairāk nekā 64 GiB)

core-crypto-refusing-download-name-outside = Faila nosaukums ved ārpus lejupielāžu mapes, tāpēc lejupielāde ir noraidīta

core-crypto-file-changed-while-being = Sūtīšanas laikā fails mainījās. Pievieno to vēlreiz, lai nosūtītu.

core-delete-account-changed-before-deletion = Konts tika nomainīts, pirms dzēšana bija parakstīta

core-emoji-pack-not-found-any = Pakotne nav atrasta nevienā relejā

core-emoji-equip-most-packs-remove = Vienlaikus vari lietot ne vairāk kā { $max } pakotnes. Noņem kādu, lai pievienotu citu.

core-emoji-pack-hold-most-emojis = Pakotnē var būt ne vairāk kā { $max } emocijzīmes.

core-emoji-cannot-delete-pack-own = Nevar dzēst pakotni, kas nav tava

core-emoji-account-swapped-during-reorder = Kārtošanas laikā tika nomainīts konts – darbība pārtraukta

core-send-too-large-send-once = Pārāk liels, lai nosūtītu: šifrēts tas ir { $size }, bet releji pieņem ne vairāk kā 64 KB

core-send-read-file = Neizdevās nolasīt failu: { $error }

core-send-upload-failed = Neizdevās augšupielādēt:

core-send-upload-failed-error = Neizdevās augšupielādēt: { $error }

core-send-no-relay-accepted-message = Neviens relejs nepieņēma ziņu.

core-send-failed-send-dm-after = Neizdevās nosūtīt privāto ziņu; mēģinājumu skaits: { $max } (neviens relejs to nepieņēma)

core-send-invalid-npub = Nederīgs npub: { $error }

core-i2p-service-port-i2p-sam = Portā { $port } nedarbojas I2P SAM tilts.

core-i2p-sam-port = SAM { $version } portā { $port }

core-i2p-not-answering = Neatbild

core-i2p-building = Veido… { $seconds } s

core-i2p-off-i2p-only = Izslēgts (tikai I2P)

core-i2p-no-outproxy-answering = Neatbild neviens izejas starpniekserveris

core-i2p-through = Caur { $name }

core-i2p-not-used-yet = Vēl nav izmantots

core-i2p-reach-i2p-router-127 = Neizdodas savienoties ar tavu I2P maršrutētāju adresē 127.0.0.1:{ $port }.

core-i2p-router-open-session = Tavs maršrutētājs nevarēja atvērt sesiju: { $error }

core-i2p-lost-i2p-session-reconnecting = I2P sesija pārtrūka. Savienojas no jauna.

core-i2p-refused-port = Noraidīja portu { $port } ({ $code })

core-i2p-busy = Aizņemts ({ $code })

core-i2p-router-closed-session = Maršrutētājs aizvēra sesiju

core-i2p-router-closed-connection = Maršrutētājs pārtrauca savienojumu

core-i2p-no-router-answered-port = Portā { $port } neatbildēja neviens maršrutētājs

core-i2p-found-router-sam = Maršrutētājs atrasts. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Šajā portā neatbildēja neviens maršrutētājs.

core-i2p-port-sam-bridge = Šajā portā nav SAM tilta.

core-i2p-router-asks-sam-username = Tavs maršrutētājs prasa SAM lietotājvārdu un paroli.

core-i2p-router-turned-down-sam = Tavs maršrutētājs nepieņēma SAM lietotājvārdu vai paroli.

core-i2p-router-sam-too-old = Tava maršrutētāja SAM ir pārāk vecs. Vector vajadzīga versija 3.2 vai jaunāka.

core-i2p-router-speaks-sam-vector = Tavs maršrutētājs izmanto SAM { $version }. Vector vajadzīga versija 3.2 vai jaunāka.

core-i2p-looking = Meklē…

core-i2p-tunnels = Tuneļi

core-i2p-ready = Gatavs

core-i2p-waiting = Gaida…

core-image-svg-images-supported-use = SVG attēlus nevar izmantot. Izvēlies PNG, JPEG, GIF vai WebP

core-image-not-image-vector-read = Vector nevar nolasīt šo attēlu (der PNG, JPEG, GIF vai WebP)

core-image-read-strip-metadata = Šo { $format } attēlu neizdevās nolasīt, lai izņemtu metadatus

core-image-x-too-many-pixels = Šis attēls ir { $width }x{ $height }: tajā ir pārāk daudz pikseļu, lai to pārkodētu

core-image-brought-under-kb = Šo attēlu nevar samazināt zem { $size } KB

core-image-gif-declares-x-canvas = Šī GIF izmērs ir { $width }x{ $height }, bet atļauts ne vairāk kā 4096x4096

core-inbox-i2p-only-their-inbox = Ieslēgts režīms „Tikai I2P”, tāpēc saņēmēja iesūtnes releji ir izslēgti.

core-inbox-their-inbox-relays-only = Saņēmēja iesūtnes releji ir sasniedzami tikai tīklā { $network }.

core-inbox-none-their-inbox-relays = Šajā tīklā nav sasniedzams neviens saņēmēja iesūtnes relejs.

core-inbox-i2p-only-vector-find = Ieslēgts režīms „Tikai I2P”, tāpēc Vector nevar atrast saņēmēja iesūtnes relejus.

core-inbox-vector-find-their-inbox = Vector šajā tīklā nevar atrast saņēmēja iesūtnes relejus.

core-app-dms-no-per-message = Privātajās ziņās atsevišķai ziņai nevar iestatīt termiņu

core-app-only-own-author-withdraw = Reakciju var atsaukt tikai tās autors

core-app-empty-image-file = Attēla fails ir tukšs

core-app-no-blossom-servers-configured = Nav iestatīts neviens Blossom serveris

core-app-not-vector-invite-link = Tā nav Vector ielūguma saite

core-app-community-been-dissolved-invite = Šī kopiena ir likvidēta – ielūgums noņemts

core-app-npub-hex-pubkey = { $bot } nav npub vai publiskā atslēga heksadecimālā formā

core-app-empty-file = Fails ir tukšs

core-app-community-been-dissolved = Šī kopiena ir likvidēta

core-app-reacted-message-not-found = Ziņa, uz kuru attiecas reakcija, nav atrasta

core-app-message-not-found-already = Ziņa nav atrasta (varbūt jau izdzēsta?)

core-app-no-such-channel-community = Šajā kopienā tāda kanāla nav

core-app-private-channel-no-key = Šim privātajam kanālam vēl nav atslēgas (gaida jauno atslēgu)

core-app-moderation-tools-require-concord = Moderēšanas rīki darbojas tikai Concord v2 kopienās

core-app-policies-require-concord-v2 = Politikas darbojas tikai Concord v2 kopienās

core-app-policy-exceeds-maximum-document = Politika pārsniedz atļauto lielumu

core-app-none-relays-answered = Neatbildēja neviens no taviem relejiem

core-app-founding-requires-concord-v2 = Nodibināt no jauna var tikai Concord v2 kopienu

core-app-kicking-requires-concord-v2 = Izmest dalībniekus var tikai Concord v2 kopienās

core-app-pins-only-available-concord = Piespraust ziņas var tikai Concord v2 kopienās

core-app-message-not-pinned = Šī ziņa nav piesprausta

core-app-pin-carries-no-attachment = Šai piespraustajai ziņai nav pielikuma

core-app-roles-need-concord-v2 = Lomas darbojas tikai Concord v2 kopienās

core-app-new-roles-channel-access = Jaunajā lomu sistēmā piekļuvi kanālam iestata pašā kanālā

core-app-needs-concord-v2-community = Tam vajadzīga Concord v2 kopiena

core-app-rescuing-requires-concord-v2 = Atgriezt dalībniekus var tikai Concord v2 kopienās

core-app-community-image-url-refused = Kopienas attēla adrese noraidīta: { $error }

core-app-community-image-too-large = Kopienas attēls ir pārāk liels

core-app-community-image-failed-integrity = Kopienas attēls neizturēja pārbaudi: tas ir bojāts vai mainīts

core-app-relay-address = { $relay } nav releja adrese

core-app-voice-relay-https-address = { $relay }: balss releja adresei jāsākas ar https://

core-app-most-voice-relays = Ne vairāk kā { $max } balss releji

core-app-join-leave-messages-go = Ziņas par pievienošanos un aiziešanu var sūtīt tikai uz teksta kanālu

core-app-new-members-start-public = Jaunie dalībnieki sāk publiskā teksta vai foruma kanālā

core-app-send-uncompressed-share = { $error }; lai kopīgotu to nemainītu, nosūti bez saspiešanas

core-app-invalid-nsec = Nederīgs nsec: { $error }

core-media-file-changed-while-being = Pārvietošanas laikā fails mainījās

core-media-keep-file = Neizdevās paturēt failu: { $error }

core-net-only-http-urls-allowed = Atļautas tikai HTTP(S) adreses

core-net-private-internal-ip-addresses = Privātas un iekšējas IP adreses nav atļautas

core-net-local-hostnames-not-allowed = Lokāli datoru nosaukumi nav atļauti

core-net-vector-open-local-proxy = Vector neizdevās atvērt lokālo starpniekserveri.

core-net-network-changed = Tīkls mainījās.

core-embed-not-post-article-video = Tā nav atsauce uz ierakstu, rakstu vai video

core-embed-not-found-any-relay = Nav atrasts nevienā relejā

core-embed-repost-say-what-reposted = Šajā pārpublicējumā nav norādīts, kas ir pārpublicēts

core-embed-reposted-post-wasn-found = Pārpublicētais ieraksts nav atrasts

core-embed-unsupported-nostr-event-kind = Neatbalstīts Nostr ieraksta veids ({ $kind })

core-notify-sent-message = Nosūtīja ziņu

core-notify-sent-you-a-message = Nosūtīja tev ziņu

core-notify-new-message = Jauna ziņa

core-notify-received-message = Tev ir jauna ziņa

core-pins-pin-up-chats-unpin = Vari piespraust līdz { $max } čatiem. Vispirms kādu atspraud

core-pins-chat-not-pinned = Šis čats nav piesprausts

core-profile-relays-one-vector-read = Vector nevar nolasīt relejos esošo tavu profilu, tāpēc tas palika nemainīts

core-profile-find-profile-relays = Tavos relejos neizdevās atrast tavu profilu

core-profile-read-profile-from-relays = Neizdevās nolasīt tavu profilu no relejiem

core-rail-arranged-newer-version-vector = Šo joslu sakārtoja jaunāka Vector versija

core-rail-holds-most-folders = Joslā var būt ne vairāk kā { $max } mapes

core-rail-no-such-folder = Tādas mapes nav

core-rail-no-such-row = Tādas rindas nav

core-rail-no-such-community = Tādas kopienas nav

core-download-file-exceeds-maximum-download = Fails pārsniedz lejupielādes lieluma ierobežojumu

core-download-cancelled = Lejupielāde atcelta

core-download-failed-prepare-download = Neizdevās sagatavot lejupielādi

core-download-failed-save-download = Neizdevās saglabāt lejupielādi

core-expiry-message-already-expired = Šīs ziņas termiņš jau ir beidzies

core-signer-network-changed-try-again = Tīkls mainījās. Mēģini vēlreiz.

core-signer-connected-yet = Tava parakstīšanas lietotne vēl nav pievienota.

core-signer-invalid-bunker-url = Nederīga bunker adrese: { $error }

core-start-pinned = To nevar piespraust

core-start-pins-were-arranged-newer = Piespraustos vienumus sakārtoja jaunāka Vector versija. Atjaunini lietotni, lai tos mainītu

core-start-holds-up-pins = Galvenajā izvēlnē var piespraust līdz { $max } vienumiem

core-sync-archive-full-chats = Arhīvs ir pilns (čatu skaits: { $max })

core-sync-still-syncing-settings-try = Tavi iestatījumi vēl sinhronizējas. Mēģini vēlreiz pēc brīža

core-sync-list-full-would-no = Šis saraksts ir pilns: vairāk tajā neietilpst

core-tor-exit-timed-out-reaching = Tor izejas mezgls pārāk ilgi nevarēja savienoties ar šo serveri.

core-tor-timed-out-building-path = Tor pārāk ilgi neizdevās izveidot ceļu. Mēģini vēlreiz.

core-tor-server-refused-connection-from = Šis serveris noraidīja savienojumu no Tor.

core-tor-no-tor-exit-allows = Neviens Tor izejas mezgls neatļauj šo portu.

core-tor-exit-find-server = Tor izejas mezgls nevarēja atrast šo serveri.

core-tor-exit-reach-server = Tor izejas mezgls nevarēja savienoties ar šo serveri.

core-tor-server-closed-connection = Šis serveris pārtrauca savienojumu.

core-tor-relays-busy-try-again = Tor releji ir aizņemti. Mēģini vēlreiz.

core-tor-onion-service-found = Šo onion pakalpojumu nevar atrast.

core-tor-onion-service-online-right = Šis onion pakalpojums pašlaik nav tiešsaistē.

core-tor-reach-onion-service = Neizdevās savienoties ar šo onion pakalpojumu.

core-tor-onion-service-answered-incorrectly = Šis onion pakalpojums atbildēja nepareizi.

core-tor-onion-service-needs-key = Šim onion pakalpojumam vajadzīga atslēga, kuras Vector nav.

core-tor-onion-address-valid = Šī onion adrese nav derīga.

core-tor-reach-server = Tor nevarēja savienoties ar šo serveri.

core-tor-needs-data-directories = Tor vajadzīgas savas datu mapes.

core-tor-timed-out-after = Tor neatbildēja { $seconds } s laikā.

core-tor-closed-connection = Tor pārtrauca savienojumu.

core-tor-program-port-tor = Programma šajā portā nav Tor.

core-tor-refused-vector-connection = Tor noraidīja Vector savienojumu.

core-tor-answered-incorrectly = Tor atbildēja nepareizi.

core-tor-exit-policy-refused-connection = Tor izejas noteikumi neatļāva šo savienojumu.

core-tor-exit-reach-server-network = Tor izejas mezgls nevarēja savienoties ar šī servera tīklu.

core-tor-onion-service-descriptor-invalid = Šī onion pakalpojuma apraksts nav derīgs.

core-tor-waiting-tor-port-open = Gaida Tor portā { $port }. Atver Tor Browser vai palaid tor.

core-tor-waiting-tor-open-tor = Gaida Tor. Atver Tor Browser vai palaid tor.

core-tor-vector-built-without-tor = Šī Vector versija ir izveidota bez `tor` funkcijas.

core-tor-install-via-brew-install = Instalē ar `brew install obfs4proxy`.

core-tor-install-via-apt-install = Instalē ar `apt install obfs4proxy` (vai ar savas distribūcijas pakotņu pārvaldnieku).

core-tor-download-obfs4proxy-exe-from = Lejupielādē `obfs4proxy.exe` no torproject.org un pievieno to PATH.

core-tor-obfs4-supported-android-yet = Obfs4 uz Android vēl nedarbojas.

core-tor-install-obfs4proxy-platform-add = Instalē savai platformai paredzēto `obfs4proxy` un pievieno to PATH.

core-tor-obfs4-bridges-configured-but = Obfs4 tilti ir iestatīti, bet `obfs4proxy` (vai `lyrebird`) nav atrasts. { $hint }

core-tor-not-running = Tor nedarbojas

core-transfer-code-look-right-number = Kods neizskatās pareizs. Tas ir skaitlis un trīs vārdi, piemēram, 7-orbit-lemon-stage.

core-transfer-one-code-words-check = Koda vārdu sarakstā nav vārda „{ $word }”. Pārbaudi pareizrakstību.

core-transfer-account-no-key-device = Šajā ierīcē nav šī konta atslēgas, ko pārnest

core-transfer-newer-transfer-replaced-one = Šo pārnešanu aizstāja jaunāka

core-transfer-no-transfer-running = Šobrīd nekas netiek pārnests

core-transfer-codes-match-check-code = Kodi nesakrita. Pārbaudi kodu un mēģini vēlreiz.

core-transfer-another-device-tried-use = Šo kodu mēģināja izmantot cita ierīce, tāpēc pārnešana ir apturēta. Sāc no jauna ar jaunu kodu.

core-transfer-both-devices-signed-new = Abās ierīcēs jau ir konts. Jaunajā ierīcē pierakstīšanās ekrānā izvēlies „Pierakstīties ar citu ierīci”.

core-transfer-neither-device-signed-signed = Nevienā no ierīcēm nav konta. Ierīcē, kurā konts jau ir, atver iestatījumus un izvēlies „Pierakstīties citā ierīcē”.

core-transfer-other-device-running-different = Otrā ierīcē ir cita Vector versija. Atjaunini abas un mēģini vēlreiz.

core-transfer-declined-other-device = Pārnešana tika noraidīta otrā ierīcē.

core-transfer-account-arrive-intact-nothing = Konts pienāca bojāts, tāpēc nekas netika saglabāts. Mēģini vēlreiz.

core-transfer-number-entered-wrong-too = Pārāk daudz reižu ievadīts nepareizs skaitlis. Sāc no jauna.

core-transfer-something-went-wrong-between = Starp ierīcēm kaut kas nogāja greizi. Mēģini vēlreiz.

core-transfer-both-devices-same-side = Abas ierīces ir vienā pārnešanas pusē. Vienā jau jābūt kontam, bet otrai jābūt jaunai.

core-transfer-the-number-was-entered-wrong-too = Otrā ierīcē pārāk daudz reižu ievadīts nepareizs skaitlis. Sāc no jauna.

core-transfer-other-device-stopped-waiting = Otra ierīce pārstāja gaidīt. Sāc no jauna.

core-transfer-cancelled-other-device = Pārnešana tika atcelta otrā ierīcē.

core-transfer-lost-connection-relays-check = Pārtrūka savienojums ar relejiem. Pārbaudi internetu un to, vai ierīces pulkstenis rāda pareizi.

core-transfer-nothing-happened-while-transfer = Kādu laiku nekas nenotika, tāpēc pārnešana ir apturēta. Kad vari, sāc no jauna.

core-transfer-code-expired-start-again = Koda termiņš beidzās. Sāc no jauna, lai saņemtu citu.

core-transfer-reach-relays-check-connection = Neizdevās savienoties ar relejiem. Pārbaudi internetu un mēģini vēlreiz.

core-network-valid-server-address = Tā nav derīga servera adrese.

core-network-enter-b32-i2p-address = Ievadi .b32.i2p adresi.

core-network-enter-onion-address = Ievadi .onion adresi.

core-network-addresses-supported-yet = { $kind } adreses vēl netiek atbalstītas.

core-network-already-running = Viens tīkls jau darbojas.

core-network-add-up-8-outproxies = Vari pievienot līdz 8 izejas starpniekserveriem.

core-network-enter-name-up-32 = Ievadi nosaukumu, ne garāku par 32 rakstzīmēm.

core-network-enter-b32-i2p-i2p = Ievadi .b32.i2p vai .i2p adresi.

core-network-outproxy-already-list = Šis izejas starpniekserveris jau ir sarakstā.

core-network-keep-one-outproxy-turn = Atstāj ieslēgtu vismaz vienu izejas starpniekserveri vai ieslēdz „Tikai I2P”.

core-network-save-applies-until-vector = Neizdevās to saglabāt. Tas būs spēkā, līdz Vector tiks palaists no jauna.


core-network-vector-still-connecting = Vector vēl savienojas.

core-network-still-connecting = { $network } vēl savienojas.

core-network-cant-reach-tor = Neizdodas savienoties ar Tor adresē 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Šī I2P nosaukuma nav tava maršrutētāja adrešu grāmatā. Izmanto tā .b32.i2p adresi.

core-network-i2p-address-online-right = Šī I2P adrese pašlaik nav tiešsaistē.

core-network-outproxy-reach-server = Izejas starpniekserveris { $name } nevarēja savienoties ar šo serveri.

core-network-no-outproxy-here-allows = Neviens izejas starpniekserveris šeit neatļauj portu { $port }.

core-network-timed-out = Beidzās gaidīšanas laiks.

core-network-use-wss-ws-i2p = Izmanto wss:// vai, ja adrese ir .i2p vai .onion, ws://.

core-network-relay-url-must-include = Releja adresē jābūt servera nosaukumam

core-network-server-only-reachable-over = Šis serveris ir sasniedzams tikai tīklā { $network }.

core-network-vector-reach-addresses-yet = Vector vēl nevar atvērt { $network } adreses.

core-network-i2p-only-server-off = Ieslēgts režīms „Tikai I2P”, tāpēc šis serveris ir izslēgts.

core-network-i2p-reach-bare-ip = I2P nevar savienoties ar parastu IP adresi.

core-network-local-addresses-reachable-over = Lokālās adreses tīklā I2P nav sasniedzamas.

core-network-blocked = Bloķēts: { $detail }

core-network-inside = Tīklā { $network }

core-network-through-onion-address = Izmanto tā onion adresi
core-network-through-i2p-address = Izmanto tā I2P adresi

core-network-through-tor = Caur Tor

core-network-through-outproxy = Caur izejas starpniekserveri { $name }

core-network-through-an-outproxy = Caur izejas starpniekserveri

core-network-build-include = Šajā Vector versijā { $network } nav iekļauts.

core-network-look-up-i2p-only = Režīmā „Tikai I2P” to nevar uzmeklēt.

core-network-relay-no-onion-address = Šim relejam nav norādīta onion adrese.
core-network-relay-no-i2p-address = Šim relejam nav norādīta I2P adrese.

core-network-relay-onion-address = Šim relejam ir norādīta onion adrese.
core-network-relay-i2p-address = Šim relejam ir norādīta I2P adrese.

core-network-checked-serves = Pārbaudīts. Šī adrese ved uz { $host }.

core-network-address-serve-vector-use = Šī adrese neved uz { $host }. Vector to neizmantos.

core-network-connect-check-address = Izveido savienojumu ar { $network }, lai pārbaudītu šo adresi.

core-network-server-no-onion-address = Šim serverim vēl nav norādīta onion adrese.
core-network-server-no-i2p-address = Šim serverim vēl nav norādīta I2P adrese.

core-network-cancelled = Atcelts.

core-wallpaper-image-too-large-mb = Attēls ir pārāk liels ({ $size } MB). Fons var būt līdz { $max } MB.

core-wallpaper-wallpapers-must-image-files = Fonam var izmantot tikai attēlus.

core-wallpaper-svg-too-complex-use = Šis SVG ir pārāk sarežģīts, lai to izmantotu kā fonu.

core-wallpaper-no-wallpaper-preview-publish = Nav fona, ko publicēt. Vispirms izvēlies attēlu.

core-wallpaper-upload-failed = Neizdevās augšupielādēt fonu: { $error }

core-wallpaper-send-wallpaper-check-relays = Neizdevās nosūtīt fonu. Pārbaudi, vai releji, kas ir gan tev, gan tavam kontaktam, ir sasniedzami, un mēģini vēlreiz. ({ $error })

core-wallpaper-download-failed = Neizdevās lejupielādēt fonu: { $error }

core-wallpaper-remove-wallpaper-check-relays = Neizdevās noņemt fonu. Pārbaudi, vai releji, kas ir gan tev, gan tavam kontaktam, ir sasniedzami, un mēģini vēlreiz. ({ $error })

core-permission-read-clipboard = Starpliktuves lasīšana

core-permission-write-clipboard = Kopēšana starpliktuvē

core-permission-autoplay-media = Automātiska atskaņošana

core-permission-screen-capture = Ekrāna tveršana

core-permission-midi-devices = MIDI ierīces

core-permission-keep-screen = Neizslēgt ekrānu

core-permission-speaker-selection = Skaļruņa izvēle

core-permission-light-sensor = Gaismas sensors

core-permission-access-microphone-voice-chat = Izmantot mikrofonu balss sarunām vai ierakstiem

core-permission-access-camera-video-calls = Izmantot kameru video zvaniem vai fotoattēliem

core-permission-access-device-location = Piekļūt ierīces atrašanās vietai

core-permission-read-text-from-clipboard = Lasīt tekstu no starpliktuves

core-permission-copy-text-clipboard = Kopēt tekstu starpliktuvē

core-permission-enter-fullscreen-mode = Pārslēgties pilnekrāna režīmā

core-permission-automatically-play-audio-video = Automātiski atskaņot audio un video

core-permission-capture-screen-window = Tvert ekrānu vai logu

core-permission-connect-midi-instruments-controllers = Izmantot MIDI instrumentus un kontrolierus

core-permission-play-video-floating-window = Atskaņot video peldošā logā

core-permission-prevent-screen-from-sleeping = Neļaut ekrānam izslēgties

core-permission-choose-which-speaker-use = Izvēlēties, no kura skaļruņa skan audio

core-permission-detect-device-acceleration-movement = Noteikt ierīces paātrinājumu un kustību

core-permission-detect-device-rotation-orientation = Noteikt ierīces pagriezienu un stāvokli

core-permission-access-compass-magnetic-field = Izmantot kompasa un magnētiskā lauka datus

core-permission-detect-ambient-light-levels = Noteikt apkārtējās gaismas līmeni

core-permission-connect-bluetooth-devices = Savienoties ar Bluetooth ierīcēm

core-permission-camera = Kamera

core-permission-location = Atrašanās vieta

core-permission-fullscreen = Pilnekrāna režīms

core-permission-accelerometer = Akselerometrs

core-permission-gyroscope = Žiroskops

core-permission-magnetometer = Magnetometrs

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Publicētas lietotnes ID nevar mainīt

core-miniapp-only-publisher-edit-listing = Šo ierakstu var rediģēt tikai tā publicētājs

core-miniapp-realtime-unavailable = Reāllaika savienojums nav pieejams: { $error }

core-miniapp-not-community-channel = Tas nav kopienas kanāls

core-miniapp-invalid-mini-app = Nederīga minilietotne: { $error }

core-miniapp-invalid-manifest-too-large = Nederīgs manifests: pārāk liels

core-miniapp-invalid-manifest = Nederīgs manifests: { $error }

core-search-prepare-failed = Neizdevās sagatavot meklēšanu: { $error }

core-search-query-failed = Neizdevās meklēt: { $error }
core-signer-not-answering = Tava parakstīšanas lietotne neatbild. Pārbaudi, vai tā ir atvērta un tiešsaistē.
core-signer-undecided = Tava parakstīšanas lietotne laikā nesaņēma atbildi. Apstiprini pieprasījumu tajā un mēģini vēlreiz.
core-signer-relays-unreachable = Neizdevās sasniegt nevienu parakstīšanas lietotnes releju. Pārbaudi savienojumu.
core-signer-declined = Tava parakstīšanas lietotne to noraidīja.
core-signer-dismissed = Tava parakstīšanas lietotne tika aizvērta, pirms tā atbildēja.
core-signer-needs-foreground = Parakstīšanas lietotnei vajag tavu apstiprinājumu. Atver Vector un mēģini vēlreiz.
core-signer-missing = Tava parakstīšanas lietotne vairs nav instalēta. Instalē to no jauna un mēģini vēlreiz.
