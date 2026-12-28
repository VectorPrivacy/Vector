### lt: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Įkėlimas įstrigo: { $server } { $seconds } s nieko nepriėmė (išsiųsta { $sent } iš { $total } baitų)

core-upload-stalled-received-all-bytes = Įkėlimas įstrigo: { $server } gavo visus duomenis ({ $total } baitų), bet per { $seconds } s neatsakė

core-upload-request-failed = Įkėlimo užklausa nepavyko: { $error }

core-upload-no-upload-attempts-were = Failo nebandyta įkelti

core-upload-accepted-upload-but-blob = { $server } priėmė failą, bet jo iš ten nepavyksta gauti

core-upload-no-media-server-configured = Nenustatytas joks medijos serveris.

core-upload-accept-files = { $host } nepriima tokio tipo failų: { $kind }.

core-upload-refused-files-before = { $host } jau yra atmetęs tokio dydžio failų: { $size }.

core-upload-today-upload-allowance-used = Šiandienos įkėlimo limitas serveryje { $host } išnaudotas (įkelta { $used } iš { $limit }). Jis atsinaujins vidurnaktį UTC laiku.

core-upload-today-s-upload-allowance-on-is = Šiandienos įkėlimo limitas serveryje { $host } išnaudotas. Jis atsinaujins vidurnaktį UTC laiku.

core-upload-storage-full-delete-some = Tavo saugykla serveryje { $host } pilna ({ $used } iš { $limit }). Ištrink ten kelis failus arba naudok kitą serverį.

core-upload-storage-full = Tavo saugykla serveryje { $host } pilna.

core-upload-allows-files-up-account = Didžiausias failas, kurį tavo paskyrai leidžia įkelti { $host }: { $limit }.

core-upload-accept-file-large = { $host } nepriima tokių didelių failų.

core-upload-accept-kind-file = { $host } nepriima tokio tipo failų.

core-upload-only-takes-uploads-from = { $host } priima failus tik iš atpažintų Vector paskyrų. { $detail }

core-upload-rate-limiting-try-again = { $host } riboja užklausų dažnį. Bandyk dar kartą po { $seconds } s.

core-upload-is-rate-limiting-you-try-again = { $host } riboja užklausų dažnį. Netrukus bandyk dar kartą.

core-upload-out-space = Serveryje { $host } nebeliko vietos.

core-upload-blocked-file = { $host } užblokavo šį failą.

core-upload-vector-checking-time-relays = Vector tikrina laiką su tavo perdavimo serveriais. Po akimirkos bandyk dar kartą.

core-upload-turn-decentralised-clock-settings = Nustatymuose įjunk „Decentralizuotas laikrodis“ arba leisk šiam įrenginiui laiką nustatyti automatiškai.

core-upload-rejected-upload-signature-timestamp = { $host } atmetė įkėlimo parašą dėl jo laiko – gali būti, kad šio įrenginio laikrodis rodo netikslų laiką.

core-upload-rejected-upload-authorization = { $host } nesuteikė leidimo įkelti ({ $detail }).

core-upload-hit-internal-error = Serveryje { $host } įvyko vidinė klaida.

core-upload-refused-vector-upload-signature = { $host } nepriėmė Vector įkėlimo parašo ({ $detail }).

core-upload-having-trouble-http = Serveris { $host } turi nesklandumų (HTTP { $status }).

core-upload-request-failed-short = Įkėlimo užklausa nepavyko

core-upload-cancelled = Įkėlimas atšauktas

core-upload-stalled = Įkėlimas įstrigo

core-upload-stopped-accepting-file-mid = { $host } nustojo priimti failą įpusėjus įkėlimui.

core-upload-could-not-reached = Nepavyko pasiekti { $host }.

core-upload-altered-file-instead-storing = { $host } pakeitė failą, užuot jį išsaugojęs.

core-upload-no-media-server-is-configured-add = Nenustatytas joks medijos serveris. Pridėk jį skiltyje „Nustatymai → Tinklas“.

core-upload-no-media-server-accepted = Failo nepriėmė nė vienas medijos serveris:

core-upload-i2p-only-media-servers = Įjungtas režimas „Tik I2P“, todėl tavo medijos serveriai išjungti.

core-upload-take-uploads-from-account = { $host } nepriima failų iš šios paskyros.

core-upload-allows-files-up = Didžiausias failas, kurį leidžia įkelti { $host }: { $bytes }.

core-upload-invalid-server-url = Netinkamas serverio URL: { $error }

core-upload-clock-slow = { $host } praneša, kad šio įrenginio laikrodis vėluoja apie { $span }. { $hint }

core-upload-clock-fast = { $host } praneša, kad šio įrenginio laikrodis skuba apie { $span }. { $hint }

core-span-seconds = { $count ->
    [one] { $count } sekundę
    [few] { $count } sekundes
    [many] { $count } sekundės
   *[other] { $count } sekundžių
}

core-span-minutes = { $count ->
    [one] { $count } minutę
    [few] { $count } minutes
    [many] { $count } minutės
   *[other] { $count } minučių
}

core-span-hours = { $count ->
    [one] { $count } valandą
    [few] { $count } valandas
    [many] { $count } valandos
   *[other] { $count } valandų
}

core-span-days = { $count ->
    [one] { $count } dieną
    [few] { $count } dienas
    [many] { $count } dienos
   *[other] { $count } dienų
}

core-media-server-url-cannot-empty = Įvesk URL

core-media-server-url-must-use-https = URL turi prasidėti https:// arba http://

core-media-server-url-must-include-host = URL turi būti nurodytas serveris

core-media-server-invalid-url = Netinkamas URL: { $error }

core-reaction-message-reached-reaction-limit = Prie šios žinutės daugiau reakcijų pridėti negalima

core-reaction-used-all-new-reactions = Naujų reakcijų prie šios žinutės pridėti nebegali

core-call-calls-not-available = Skambučiai neveikia

core-call-voice-available-platform-yet = Garso ryšys šioje platformoje dar neveikia

core-call-not-available-platform = Šioje platformoje neveikia

core-call-not-valid-npub = Netinkamas npub

core-call-leave-voice-channel-first = Pirma išeik iš balso kanalo

core-call-already-call = Skambutis jau vyksta

core-call-no-incoming-call-accept = Nėra skambučio, į kurį būtų galima atsiliepti

core-call-no-call = Skambučio nėra

core-call-they-cannot-receive-video = Pašnekovo programėlė nepriima vaizdo

core-call-their-vector-cannot-play = Pašnekovo Vector versija tavo vaizdo parodyti negali. Naujesnė galės.

core-call-screen-recording-off-vector = Sistemos nustatymuose Vector neleidžiama įrašyti ekrano

core-voice-not-call = Šiame skambutyje nedalyvauji

core-voice-unavailable = Garso ryšys neveikia: { $error }

core-voice-end-call-first = Pirma baik savo skambutį

core-voice-channel = Tai ne balso kanalas

core-voice-channel-key-hasn-arrived = Šio kanalo raktas dar negautas

core-voice-connect-channel = Prie šio kanalo prisijungti negali

core-voice-share-video-channel = Šiame kanale vaizdo bendrinti negali

core-voice-not-in-that-call = Tame skambutyje nedalyvauji

core-voice-moderator-muted-call = Šiame skambutyje moderatorius tau išjungė mikrofoną

core-voice-moderator-deafened-call = Šiame skambutyje moderatorius tau išjungė garsą

core-voice-video-ready-call-yet = Vaizdas šiame skambutyje dar neparuoštas

core-voice-they-share-video-here = Šis narys čia vaizdo bendrinti negali

core-voice-no-such-channel = Tokio kanalo nėra

core-preset-one-message = { $count ->
    [one] { $count } atitikmuo
    [few] { $count } atitikmenys
    [many] { $count } atitikmens
   *[other] { $count } atitikmenų
} vienoje žinutėje

core-preset-window = { $count ->
    [one] { $count } atitikmuo
    [few] { $count } atitikmenys
    [many] { $count } atitikmens
   *[other] { $count } atitikmenų
} per nustatytą laiką

core-preset-trips = Suveikimo riba: { $thresholds }.

core-preset-list-matched-whole-words = Sąraše { $count ->
    [one] { $count } žodis
    [few] { $count } žodžiai
    [many] { $count } žodžio
   *[other] { $count } žodžių
}. Ieškoma tik ištisų žodžių, nebent iš abiejų pusių pridėsi *.

core-preset-link-domains = Nuorodų domenai

core-preset-blocked-subdomains-included = { $count ->
    [one] Blokuojamas { $count } domenas
    [few] Blokuojami { $count } domenai
    [many] Blokuojama { $count } domeno
   *[other] Blokuojama { $count } domenų
}, įskaitant subdomenus.

core-preset-same-message-repeated = Kartojama ta pati žinutė

core-preset-one-account-posting-same = Viena paskyra per { $minutes ->
    [one] { $minutes } minutę
    [few] { $minutes } minutes
    [many] { $minutes } minutės
   *[other] { $minutes } minučių
} vis skelbia tą patį. Į raidžių dydį, skyrybą ir skaitmenis nežiūrima, todėl juos pakeitus taisyklės neapeisi.

core-preset-one-account-posting-the-same-thing = Viena paskyra vis skelbia tą patį. Į raidžių dydį, skyrybą ir skaitmenis nežiūrima, todėl juos pakeitus taisyklės neapeisi.

core-preset-posting-too-fast = Rašoma per greitai

core-preset-one-account-messages-counted = Skaičiuojama, kiek žinučių viena paskyra parašo per bet kurį { $seconds ->
    [one] { $seconds } sekundės
    [few] { $seconds } sekundžių
    [many] { $seconds } sekundės
   *[other] { $seconds } sekundžių
} laikotarpį, kad ir kas jose būtų.

core-preset-mass-tagging = Masinis minėjimas

core-preset-how-many-distinct-people = Kiek SKIRTINGŲ žmonių paminėta vienoje žinutėje. Tą patį žmogų paminėjus kelis kartus, skaičiuojama vieną kartą.

core-preset-many-accounts-one-line = Daug paskyrų, viena eilutė

core-preset-more-separate-accounts-posting = { $count } ar daugiau atskirų paskyrų tuo pat metu skelbia tą pačią eilutę. Taip atrodo antpuolis.

core-preset-join-flood = Prisijungimų banga

core-preset-more-joins-within-minutes = { $count } ar daugiau prisijungimų per { $minutes ->
    [one] { $minutes } minutę
    [few] { $minutes } minutes
    [many] { $minutes } minutės
   *[other] { $minutes } minučių
}.

core-preset-new-account = Nauja paskyra

core-preset-joined-less-than-hours = Prisijungė mažiau nei prieš { $hours ->
    [one] { $hours } valandą
    [few] { $hours } valandas
    [many] { $hours } valandos
   *[other] { $hours } valandų
}.

core-preset-barely-posted = Beveik nerašo

core-preset-posted-most = Parašė ne daugiau kaip { $count ->
    [one] { $count } žinutę
    [few] { $count } žinutes
    [many] { $count } žinutės
   *[other] { $count } žinučių
}.

core-preset-someone-posts-word-from = Kas nors parašo žodį iš tavo sąrašo.

core-preset-words-catch = Ieškomi žodžiai

core-preset-one-per-line-use = Po vieną eilutėje. Rašyk *žodis*, jei nori rasti jį ir ilgesniuose žodžiuose.

core-preset-someone-posts-link-domain = Kas nors paskelbia nuorodą į domeną iš tavo sąrašo.

core-preset-domains-block = Blokuojami domenai

core-preset-one-per-line-matches = Po vieną eilutėje. Taikoma ir domenui, ir jo subdomenams.

core-preset-one-account-posting-same-thing-over-over = Viena paskyra per pusvalandį vis skelbia tą patį. Į raidžių dydį, skyrybą ir skaitmenis nežiūrima, todėl juos pakeitus taisyklės neapeisi.

core-preset-one-message-naming-crowd = Vienoje žinutėje paminėta daugybė žmonių. Skaičiuojami skirtingi žmonės, tad dvidešimt kartų paminėtas vienas žmogus yra vienas žmogus – tai erzina, bet tai ne antpuolis.

core-preset-one-account-posting-faster = Viena paskyra rašo greičiau, nei žmogus įprastai spėja rinkti tekstą, kad ir ką rašytų. Taip sugaunami tie, kurie savo brukalą kaskart šiek tiek pakeičia, kad jis atrodytų kitoks.

core-preset-over-how-many-seconds = Per kiek sekundžių

core-preset-span-counts-within-10 = Laikotarpis, per kurį skaičiuojama. 10 pagauna trumpą pliūpsnį, 60 – ilgesnį užtvindymą.

core-preset-separate-accounts-posting-same = Atskiros paskyros tuo pat metu skelbia tą pačią eilutę. Taip atrodo antpuolis.

core-preset-vector-defaults = Numatytoji Vector politika

core-preset-raid-detection-running-here = Antpuolių aptikimas, čia jau veikia. Atverk ir peržiūrėk visas taisykles arba išsaugok savo versiją.

core-preset-swarm-fresh-accounts-posting = Būrys ką tik sukurtų paskyrų skelbia tą pačią eilutę

core-preset-built-anti-raid-policy = Įtaisyta apsauga nuo antpuolių: aptinka juos iš anksto ir parodo įtariamųjų sąrašą, kad galėtum greitai sureaguoti.

core-preset-what-these-rules-do = Ką daro šios taisyklės

core-preset-every-rule-runs-here = Visos čia veikiančios taisyklės, iš eilės.

core-preset-how-much-takes-trip = Kiek reikia, kad taisyklė suveiktų, ir kiek patikimas rezultatas.

core-preset-scam-links = Apgavikų nuorodos

core-preset-blocks-link-shorteners-redirectors = Blokuoja nuorodų trumpintuves ir peradresavimo svetaines, kuriomis dangstosi apgavikai.

core-preset-claim-airdrop-bit-ly = Atsiimk savo „airdrop“: bit.ly/…

core-preset-only-catches-shorteners-bundled = Pagauna tik įtaisytame sąraše esančias trumpintuves ir tavo pridėtus domenus.

core-preset-also-block-these-domains = Blokuoti ir šiuos domenus

core-preset-one-per-line-bundled = Po vieną eilutėje. Įtaisytas trumpintuvių sąrašas naudojamas visada.

core-preset-never-flag-these-domains = Niekada nežymėti šių domenų

core-preset-own-links-docs-anything = Tavo nuorodos, dokumentai, viskas, kuo pasitiki.

core-preset-no-spam = Jokio brukalo

core-preset-same-message-over-over = Ta pati žinutė vėl ir vėl, iš vienos ar daugelio paskyrų.

core-preset-same-pitch-twelve-times = Ta pati reklama dvylika kartų

core-preset-counts-shapes-not-words = Lygina žinutės pavidalą, o ne žodžius: pakeitus raidžių dydį, skyrybą ar skaitmenis, taisyklės neapeisi.

core-preset-word-filter = Žodžių filtras

core-preset-any-list-words-choose = Bet koks tavo sudarytas žodžių sąrašas, su išimtimis atskiriems kanalams.

core-preset-spoilers-slurs-scam-phrase = Spoileriai, užgaulūs žodžiai ar apgavikų frazės

core-preset-whole-words-default-filtering = Įprastai ieškoma ištisų žodžių, tad filtruojant „rožė“ žodis „drožė“ nekliūva.

core-preset-allowed-these-channels = Leidžiama šiuose kanaluose

core-preset-filter-ignores-these-channels = Šiuose kanaluose filtras visai neveikia.

core-preset-mass-tagging-name = Masinis minėjimas

core-preset-one-message-names-crowd = Viena žinutė, kurioje minimas ne žmogus, o visa minia.

core-preset-post-tagging-twelve-people = Įrašas, kuriame iškart paminėta dvylika žmonių

core-preset-counts-distinct-people-per = Skaičiuoja skirtingus žmones vienoje žinutėje: dvidešimt kartų paminėtas vienas žmogus ir lieka vienas.

core-preset-announcement-channels-where-tagging = Skelbimų kanalai, kuriuose paminėti visus ir yra esmė.

core-preset-rate-limit = Žinučių dažnio riba

core-preset-too-many-messages-too = Per daug žinučių per trumpą laiką iš vienos paskyros, kad ir kas jose būtų.

core-preset-twelve-messages-ten-seconds = Dvylika žinučių per dešimt sekundžių

core-preset-counts-messages-not-content = Skaičiuoja žinutes, o ne jų turinį: gyvame kanale ji gali suveikti ir dėl greitai rašančio žmogaus, todėl prieš įjungiant verta peržiūrėti, kas pakliūtų.

core-preset-start-from-scratch = Pradėti nuo nulio

core-preset-empty-policy-name-add = Tuščia politika. Pavadink ją, pridėk norimas taisykles ir dar prieš paleidžiant peržiūrėk, kas pakliūtų.

core-preset-whatever-community-actually-needs = Ko šiai bendruomenei iš tiesų reikia

core-preset-policy-no-rules-catches = Politika be taisyklių nieko nepagauna, tą parodys ir peržiūra.

core-preset-policy-name = Politikos pavadinimas

core-preset-what-will-see-list = Ką matysi sąraše.

core-preset-add-many-like-any = Pridėk kiek nori. Pakanka, kad suveiktų bent viena.

core-preset-these-channels-ignored-entirely = Šiuose kanaluose politika visai neveikia.

core-preset-new-policy = Nauja politika

core-preset-words = Žodžiai

core-preset-patterns = Šablonai

core-preset-rules = Taisyklės

core-preset-expressions = { $count ->
    [one] Kiekvienai žinutei taikoma { $count } reguliarioji išraiška
    [few] Kiekvienai žinutei taikomos { $count } reguliariosios išraiškos
    [many] Kiekvienai žinutei taikoma { $count } reguliariosios išraiškos
   *[other] Kiekvienai žinutei taikoma { $count } reguliariųjų išraiškų
}.

core-preset-hits = { $count ->
    [one] { $count } atitikmuo
    [few] { $count } atitikmenys
    [many] { $count } atitikmens
   *[other] { $count } atitikmenų
}

core-preset-then = { $first }, tada { $next }

core-policy-posted-same-message-other = Paskelbė tą pačią žinutę kaip ir dar { $count ->
    [one] { $count } narys
    [few] { $count } nariai
    [many] { $count } nario
   *[other] { $count } narių
} – „{ $quoted }“

core-policy-joined-burst = Prisijungė per prisijungimų bangą (iš viso { $count })

core-policy-barely-posted = Beveik nieko neparašė

core-policy-repeated-one-message-times = Vieną žinutę pakartojo { $count ->
    [one] { $count } kartą
    [few] { $count } kartus
    [many] { $count } karto
   *[other] { $count } kartų
}

core-policy-posted-flagged-link = Paskelbė { $count ->
    [one] { $count } draudžiamą nuorodą
    [few] { $count } draudžiamas nuorodas
    [many] { $count } draudžiamos nuorodos
   *[other] { $count } draudžiamų nuorodų
}

core-policy-posted-flagged-link-s = Paskelbė { $count ->
    [one] { $count } draudžiamą nuorodą
    [few] { $count } draudžiamas nuorodas
    [many] { $count } draudžiamos nuorodos
   *[other] { $count } draudžiamų nuorodų
}: { $domains }

core-policy-used-time = Parašė { $name } ({ $count ->
    [one] { $count } kartą
    [few] { $count } kartus
    [many] { $count } karto
   *[other] { $count } kartų
})

core-policy-matched-rule = Suveikė taisyklė „{ $rule }“

core-policy-long-standing-member = Bendruomenėje jau seniai

core-policy-sent-messages = Per { $seconds } s išsiuntė { $count ->
    [one] { $count } žinutę
    [few] { $count } žinutes
    [many] { $count } žinutės
   *[other] { $count } žinučių
}

core-raid-community-owner = Bendruomenės savininkas

core-raid-holds-role = Turi rolę

core-raid-posted-same-message-other = Paskelbė tą pačią žinutę kaip ir dar { $count ->
    [one] { $count } narys
    [few] { $count } nariai
    [many] { $count } nario
   *[other] { $count } narių
}

core-raid-joined-last-24h = Prisijungė per pastarąją parą

core-raid-never-posted = Dar nieko neparašė

core-raid-only-message = Tik { $count ->
    [one] { $count } žinutė
    [few] { $count } žinutės
    [many] { $count } žinutės
   *[other] { $count } žinučių
}

core-raid-repeats-one-message = Kartoja vieną žinutę

core-raid-long-standing-active-member = Bendruomenėje jau seniai, aktyviai dalyvauja

core-raid-varied-conversation-history = Rašo įvairias žinutes

core-community-svg-supported-community-icons = Bendruomenės piktogramai ir viršeliui SVG netinka

core-community-relay-stopped-answering = Perdavimo serveris nustojo atsakinėti

core-community-still-connecting-wait-moment = { $network } dar jungiasi. Šiek tiek palauk ir bandyk dar kartą.

core-community-none-community-relays-reachable = Nė vieno šios bendruomenės perdavimo serverio per { $network } pasiekti nepavyksta.

core-community-no-relay-accepted-event = Įvykio nepriėmė nė vienas perdavimo serveris

core-community-no-relay-accepted-the-event-within = Per { $seconds } s įvykio nepriėmė nė vienas perdavimo serveris

core-community-only-community-staff-hold = Šios bendruomenės rašymo raktą turi tik jos komanda; paprašyk administratoriaus dar kartą atsiųsti tavo paskyrimą

core-community-already-invite-link-labeled = Kvietimo nuorodą su žyma „{ $label }“ jau turi. Sugalvok kitą žymą.

core-community-needs-permission = Šiam veiksmui ({ $action }) reikia leidimo „{ $permission }“

core-community-category-needs-name = Kategorijai reikia pavadinimo

core-community-holds-most-categories = Daugiausia kategorijų bendruomenėje: { $max }

core-community-no-room-another-category = Dar vienai kategorijai vietos nebėra

core-community-no-room-between-those = Tarp šių kategorijų nėra vietos

core-community-no-room-between-those-channels = Tarp šių kanalų nėra vietos

core-community-category-sets-own-permissions = Ši kategorija turi savo leidimus, todėl norint sukurti joje kanalą, reikia leidimo „Tvarkyti roles“

core-community-duplicate-private-channel-read = Negali dubliuoti privataus kanalo, kurio negali skaityti

core-community-channel-permissions-set-above = Šiame kanale yra leidimų, nustatytų aukštesnėms už tavo rolėms, todėl jį dubliuoti gali tik aukštesnę rolę turintis narys

core-community-channel-made-but-not = Kanalas sukurtas, bet nukopijuota ne viskas: { $error }

core-community-no-room-order-these = Šiems elementams išrikiuoti nebėra vietos

core-community-making-channel-private-needs = Kad kanalą būtų galima padaryti privatų, bendruomenė turi naudoti naująsias roles

core-community-only-edit-private-channel = Redaguoti gali tik tuos privačius kanalus, kuriuos gali skaityti
core-community-turn-view-channel-back = Prieš paversdamas šį kanalą viešu, vėl įjunk „Matyti kanalą“ visiems

core-community-channel-public-every-member = Kanalas viešas: jį ir taip skaito visi nariai

core-community-channel-is-public-every-member-already = Kanalas viešas – jį ir taip skaito visi nariai

core-community-not-authorized-manage-channel = Neturi teisės tvarkyti prieigos prie šio kanalo

core-community-channel-no-permission-less = Šiame kanale nėra vien prieigai skirtos rolės, kurią būtų galima suteikti

core-community-channel-public-there-no = Kanalas viešas – nėra prieigos, kurią būtų galima atimti

core-community-owner-supreme-cannot-removed = Savininkas yra aukščiau visų, tad jo pašalinti negalima

core-community-channel-access-role-not = Šio kanalo prieigos rolė dar neįkelta – bandyk dar kartą, kai ją atsiųs perdavimo serveriai

core-community-we-hold-no-key = Šis įrenginys neturi šio kanalo rakto, todėl negali jo atnaujinti

core-community-roster-read-whole-no = Nepavyko gauti viso narių sąrašo, todėl nė vieno kanalo raktai dar neatnaujinti

core-community-the-roster-couldn-t-be-read = Nepavyko gauti viso narių sąrašo, todėl nė vieno kanalo raktai dar neatnaujinti; kitą kartą sinchronizuojant bus bandoma vėl

core-community-too-many-invite-links = Per daug kvietimo nuorodų, kad jas būtų galima sinchronizuoti: pirma kelias atšauk arba palauk, kol nustos galioti

core-community-private-channel-key-not = Šio privataus kanalo raktas dar negautas

core-community-copy-invite-list-read = Nepavyko perskaityti tavo kvietimų sąrašo kopijos, todėl ji nebus perrašyta: { $error }

core-community-channel-pins-sealed-under = Šio kanalo prisegtos žinutės užšifruotos raktu, kurio neturi; prisegus naują, jos dingtų

core-community-channel-already-holds-pins = Daugiausia prisegtų žinučių šiame kanale: { $max }. Pirma kurią nors atsek
core-dm-already-holds-pins = Daugiausia prisegtų žinučių šiame pokalbyje: { $max }. Pirma kurią nors atsek.

core-community-message-not-found-device = Šio įrenginio istorijoje tokios žinutės nėra

core-community-message-wrap-no-longer = Šios bendruomenės perdavimo serveriai tos žinutės nebeturi

core-community-message-from-key-epoch = Ta žinutė užšifruota senesniu raktu, kurio šis įrenginys nebeturi

core-community-message-seal-form-cannot = Ši žinutė užšifruota taip, kad jos prisegti negalima

core-community-message-proof-did-not = Nepavyko patvirtinti šios žinutės tikrumo

core-community-message-from-root-epoch = Ta žinutė užšifruota senesniu pagrindiniu bendruomenės raktu, kurio šis įrenginys nebeturi

core-community-no-invite-list-found = Kvietimų sąrašas nerastas, todėl nėra ko atšaukti

core-community-control-plane-read-whole = Nepavyko gauti visų bendruomenės valdymo duomenų

core-community-invite-expired = Šis kvietimas nebegalioja

core-community-invite-link-been-revoked = Ši kvietimo nuoroda atšaukta

core-community-invite-bundle-not-found = Perdavimo serveriuose šio kvietimo duomenų nerasta

core-community-timed-out-here-until = Čia tau laikinai neleidžiama rašyti iki { $time }

core-community-not-authorized-kick-member = Neturi teisės išmesti šio nario

core-community-only-time-out-members = Laikinai nutildyti gali tik žemesnio rango narius, ir tik turint leidimą „Laikinai nutildyti narius“

core-community-nickname-hold-line-breaks = Slapyvardyje negali būti eilučių lūžių ir valdymo simbolių

core-community-nickname-most-characters = Didžiausias slapyvardžio ilgis simboliais: { $max }

core-community-change-nickname-here = Čia savo slapyvardžio pakeisti negali

core-community-only-change-nicknames-members = Keisti gali tik žemesnio rango narių slapyvardžius, ir tik turint leidimą „Tvarkyti slapyvardžius“

core-community-do-not-outrank-member = Šio nario rangas nėra žemesnis už tavąjį

core-community-rescuing-stranded-members-requires = Atskirtus narius sugrąžinti gali tik tie, kas gali atnaujinti raktus (savininkas arba leidimą „Blokuoti narius“ turintis narys)

core-community-rescue-requires-split-community = Sugrąžinti narius galima tik į suskilusią bendruomenę (nėra jos valdymo rakto)

core-community-dissolved-accepts-no-new = Ši bendruomenė panaikinta – jos moderuoti nebegalima

core-community-hide-message-channel = Šiame kanale tos žinutės paslėpti negali

core-community-hide-system-channel = Šiame kanale sistemos žinučių paslėpti negali

core-community-only-owner-dissolve-community = Panaikinti bendruomenę gali tik savininkas

core-community-been-dissolved-cannot-founded = Ši bendruomenė panaikinta; jos atkurti negalima

core-community-founding-requires-ban-permission = Bendruomenei perkurti reikia leidimo „Blokuoti narius“ ir aukštesnės rolės už visų šalinamų narių

core-community-control-plane-too-deep = Šiuo metu bendruomenės valdymo duomenų per daug, kad pavyktų gauti juos visus; perkūrimas sustabdytas, kad neliktų atskirtų narių.

core-community-do-member = Su šiuo nariu to padaryti negali

core-community-move-them-voice-channel = Perkelk į balso kanalą

core-community-banned-from-community = Šioje bendruomenėje tave užblokavo

core-community-fragment-would-not-open = Nepavyko atverti vienos sąrašo dalies, o ji gali būti naujausia – kad nieko neprarastum, sąrašas nepakeistas

core-community-no-relay-we-write = Neatsakė nė vienas perdavimo serveris, į kurį rašoma

core-community-hold-fragments-refusing-rewrite = Gauta dalių: { $count } iš { $total } – kol negautos visos, sąrašas nebus perrašytas

core-community-tombstone-published-but-relays = Ištrynimo žyma paskelbta, bet perdavimo serveriuose jos nėra

core-community-admin-rights-synced-device = Tavo administratoriaus teisės šiame įrenginyje dar nesinchronizuotos – atverk bendruomenę iš naujo ir bandyk dar kartą

core-community-founded-mid-action-epoch = Tuo metu bendruomenė buvo perkurta (raktų versija { $old } → { $new }); bandyk dar kartą

core-community-hold-community-staff-write = Neturi šios bendruomenės komandos rašymo rakto, todėl skirti komandos narių dar negali

core-community-held-staff-write-key = Turimas šios bendruomenės komandos rašymo raktas sugadintas; prieš skiriant narius, jį reikia sinchronizuoti iš naujo

core-community-only-community-owner-grant = Suteikti @admin gali tik bendruomenės savininkas

core-community-only-community-owner-revoke = Atimti @admin gali tik bendruomenės savininkas

core-community-managing-roles-needs-manage = Rolėms tvarkyti reikia leidimo „Tvarkyti roles“

core-community-role-current-state-could = Nepavyko gauti dabartinės šios rolės būsenos; bandyk dar kartą, kai perdavimo serveriai atsiųs bendruomenės duomenis

core-community-holds-most-roles = Daugiausia rolių bendruomenėje: { $max }

core-community-there-no-room-beneath = Po tavo role nebėra vietos naujai; pirma pakeisk rolių tvarką

core-community-give-role-permissions-hold = Negali rolei suteikti leidimų, kurių neturi

core-community-only-edit-roles-beneath = Redaguoti gali tik už tavąją žemesnes roles

core-community-role-channel-changed-once = Sukūrus rolę, jos kanalo pakeisti nebegalima

core-community-move-permissions-hold = Negali perkelti „{ $role }“: ši rolė turi leidimų, kurių neturi tu

core-community-still-uses-legacy-roster = Ši bendruomenė vis dar naudoja senąjį narių sąrašą

core-community-roles-read-try-again = Nepavyko gauti bendruomenės rolių; bandyk dar kartą

core-community-no-room-left-bottom = Apačioje nebėra vietos; pirma pakeisk rolių tvarką

core-community-only-move-roles-beneath = Perkelti gali tik už tavąją žemesnes roles, ir tik žemiau savosios

core-community-no-room-between-those-roles-move = Tarp šių rolių nėra vietos; pirma perkelk gretimą

core-community-moving-there-would-take = Ten perkėlus „{ $role }“, jos netektų nariai, kuriems negali jos suteikti

core-community-only-delete-roles-beneath = Ištrinti gali tik už tavąją žemesnes roles

core-community-give-everyone-permissions-hold = Negali visiems suteikti leidimų, kurių neturi

core-community-only-channel-permissions-set = Kanalui galima nustatyti tik kanalo leidimus

core-community-no-such-channel-category = Tokio kanalo ar kategorijos nėra

core-community-owner-holds-every-permission = Savininkas visur turi visus leidimus

core-community-only-set-permissions-hold = Nustatyti gali tik tuos leidimus, kuriuos turi, ir tik žemesnio rango rolėms bei nariams

core-community-syncing-swaps-permissions-set = Sinchronizuojant pasikeistų leidimai, kurių nustatyti negali; paprašyk to, kas gali

core-community-change-who-see-private = Negali pakeisti, kas mato šį privatų kanalą: prieigos prie jo neturi ir tu.

core-community-device-hold-channel-key = Šis įrenginys neturi to kanalo rakto

core-community-active-signer-account = Įjungta pasirašymo programa priklauso kitai paskyrai

core-community-roster-read-whole-no-key-delivered = Nepavyko gauti viso narių sąrašo; raktai neišsiųsti

core-community-only-owner-moves-community = Perjungti bendruomenę į naująsias roles gali tik savininkas

core-community-already-uses-new-roles = Ši bendruomenė jau naudoja naująsias roles

core-community-moves-new-roles-most = Į naująsias roles galima perjungti bendruomenę, kurioje kanalų ne daugiau kaip { $max }

core-community-too-many-roles-carry = Per daug rolių, kad pavyktų jas perkelti

core-community-the-control-plane-couldn-t-be = Nepavyko gauti visų valdymo duomenų; niekas nepakeista

core-community-member-holds-permissions-their = Šis narys turi leidimų, kurių neturi tu, todėl jo nustatymų išsaugoti nepavyks; paprašyk to, kas tuos leidimus turi

core-community-member-decided-more-than = Šis narys yra nustatęs daugiau, nei telpa į vieną įrašą; niekas nepakeista

core-community-member-earlier-record-being = Perdavimo serveriai neatsiunčia ankstesnio šio nario įrašo; niekas nepakeista, netrukus bandyk dar kartą

core-community-only-owner-sets-owner = Savininko roles keisti gali tik savininkas

core-community-owner-holds-roles-only = Savininkas gali turėti rolių tik tada, kai bendruomenė naudoja naująsias roles

core-community-only-change-roles-members = Keisti gali tik žemesnio rango narių roles

core-community-grant-beneath-own-role = Negali suteikti „{ $role }“: ši rolė nėra žemesnė už tavąją

core-community-remove-beneath-own-role = Negali atimti „{ $role }“: ši rolė nėra žemesnė už tavąją

core-community-member-holds-most-roles = Daugiausia rolių vienam nariui: { $max }

core-community-give-opens-access-someone = Negali suteikti: { $what }. Taip atsivertų kanalai, prie kurių neturi prieigos ({ $channels }). Tai turi padaryti prieigą turintis narys, arba pirma gauk prieigą ir tu.

core-community-member-current-grant-could = Nepavyko gauti dabartinių šio nario rolių; bandyk dar kartą, kai perdavimo serveriai atsiųs bendruomenės duomenis

core-community-editing-banlist-needs-ban = Užblokuotųjų sąrašui redaguoti reikia leidimo „Blokuoti narius“

core-community-you-do-not-outrank-a-member = Tarp blokuojamų narių yra toks, kurio rangas nėra žemesnis už tavąjį

core-community-private-channel-details-sealed = Šio privataus kanalo duomenys užšifruoti raktu, kurio šis įrenginys neturi

core-community-history-read-full-try = Nepavyko gauti visos šios bendruomenės istorijos; po akimirkos bandyk dar kartą

core-move-relay-address = { $address } nėra perdavimo serverio adresas

core-move-community-needs-least-one = Bendruomenei reikia bent vieno perdavimo serverio

core-move-community-lists-most-relays = Daugiausia perdavimo serverių vienai bendruomenei: { $max }

core-move-answer = { $relay } neatsakė

core-move-account-changed-during-move = Perkeliant pasikeitė paskyra

core-move-accept-which-concord-community = { $relay } nepriima to, ko reikia Concord bendruomenei ({ $what }), todėl niekas nepakeista. Serverio atsakymas: { $error }

core-move-rate-limiting-check-relay = Tikrinant serveris ribojo užklausų dažnį, o esant didelei apkrovai toks serveris pamestų dalį šios bendruomenės žinučių.

core-move-said-saved-test-but = { $relay } pranešė, kad bandomąjį įrašą ({ $what }) išsaugojo, bet jo nebegrąžina, todėl niekas nepakeista.{ $load }

core-move-only-reached-over-device = { $relay } pasiekiamas tik per { $kind }, o šis įrenginys dabar { $kind } nenaudoja, todėl patikrinti nepavyko ir niekas nepakeista.

core-move-checking = Tikrinama: { $relay }

core-move-checking-relays = { $count ->
    [one] Tikrinamas { $count } perdavimo serveris
    [few] Tikrinami { $count } perdavimo serveriai
    [many] Tikrinama { $count } perdavimo serverio
   *[other] Tikrinama { $count } perdavimo serverių
}

core-move-copying-message-history-far = Kopijuojama žinučių istorija (kol kas { $count })

core-move-refused-some-message-history = { $relay } nepriėmė dalies žinučių istorijos ({ $error })

core-move-catching-up-anything-posted = Kopijuojama tai, kas parašyta per tą laiką

core-move-channel-histories-read-whole = Iš senųjų perdavimo serverių nepavyko gauti visos { $count ->
    [one] { $count } kanalo
    [few] { $count } kanalų
    [many] { $count } kanalo
   *[other] { $count } kanalų
} istorijos, todėl naujuosiuose gali trūkti dalies senų žinučių

core-move-reading-community-from-relays = Bendruomenės duomenys gaunami iš jos perdavimo serverių

core-move-none-relays-could-read = Nepavyko gauti duomenų iš nė vieno jos perdavimo serverio

core-move-read-end = { $relay } atsiuntė ne visus duomenis

core-move-read-whole = Nepavyko gauti visų duomenų

core-move-community-rules-read-full = Nepavyko gauti visų šios bendruomenės taisyklių ({ $error }), todėl niekas nepakeista.

core-move-parts-community-history-read = Iš senųjų perdavimo serverių nepavyko gauti visos bendruomenės istorijos: trūksta { $count ->
    [one] { $count } dalies
    [few] { $count } dalių
    [many] { $count } dalies
   *[other] { $count } dalių
}

core-move-copying-community-structure = Kopijuojama bendruomenės struktūra

core-move-accept-all-community-events = { $relay } priėmė ne visus bendruomenės įvykius, todėl niekas nepakeista. Serverio atsakymas: { $error }

core-move-confirming-holds = Tikrinama, ar viską išsaugojo { $relay }

core-move-accepted-community-events-but = { $relay } priėmė bendruomenės įvykius, bet grąžina ne visus, todėl niekas nepakeista.

core-move-announcing-move = Pranešama apie perkėlimą

core-move-community-no-longer-held = Šios bendruomenės įrenginyje nebėra

core-move-community-relays-changed-while = Perkeliant pasikeitė bendruomenės perdavimo serveriai, todėl apie perkėlimą nepranešta; bandyk dar kartą

core-move-none-current-relays-took = Pranešimo nepriėmė nė vienas dabartinis perdavimo serveris, todėl nariai apie perkėlimą nesužinotų ir niekas nepakeista ({ $error })

core-move-take-announcement = { $relay } nepriėmė pranešimo ({ $error })

core-move-updating-community-list = Atnaujinamas tavo bendruomenių sąrašas

core-channel-join-calls-channel = Šiame kanale prie skambučių prisijungti negali

core-channel-only-channel-writers-post = Čia rašyti gali tik tam teisę turintys nariai

core-crypto-account-changed-before-write = Prieš įrašant pasikeitė paskyra; ankstesnės raktas jau užrakintas

core-crypto-decryption-failed-wrong-key = Nepavyko iššifruoti (netinkamas raktas arba sugadinti duomenys)

core-crypto-account-key-derivation-from = Šios paskyros raktas sukurtas naujesne Vector versija; atnaujink programėlę, kad atrakintum

core-crypto-account-key-derivation-record = Sugadintas šios paskyros įrašas, kurio reikia raktui atkurti

core-crypto-account-encryption-changed-while = Atrakinant pasikeitė šios paskyros šifravimas; dar kartą įvesk PIN kodą

core-crypto-incorrect-password = Neteisingas slaptažodis

core-crypto-encryption-failed = Nepavyko užšifruoti: { $error }

core-crypto-file-too-large-encrypt = Failas per didelis, kad jį būtų galima užšifruoti kaip vieną priedą (daugiau nei 64 GiB)

core-crypto-refusing-download-name-outside = Atsisiuntimas atmestas: failo pavadinimas nukreipia už atsisiuntimų aplanko ribų

core-crypto-file-changed-while-being = Siunčiamas failas pasikeitė. Kad išsiųstum, pridėk jį iš naujo.

core-delete-account-changed-before-deletion = Prieš pasirašant ištrynimą pasikeitė paskyra

core-emoji-pack-not-found-any = Rinkinio nerasta nė viename perdavimo serveryje

core-emoji-equip-most-packs-remove = Daugiausia naudojamų rinkinių: { $max }. Kad pridėtum kitą, vieną pašalink.

core-emoji-pack-hold-most-emojis = Daugiausia jaustukų rinkinyje: { $max }.

core-emoji-cannot-delete-pack-own = Ne savo rinkinio ištrinti negali

core-emoji-account-swapped-during-reorder = Keičiant tvarką pasikeitė paskyra – veiksmas nutrauktas

core-send-too-large-send-once = Per didelė siųsti: užšifruota užima { $size }, o perdavimo serveriai priima ne daugiau kaip 64 KB

core-send-read-file = Nepavyko perskaityti failo: { $error }

core-send-upload-failed = Nepavyko įkelti:

core-send-upload-failed-error = Nepavyko įkelti: { $error }

core-send-no-relay-accepted-message = Žinutės nepriėmė nė vienas perdavimo serveris.

core-send-failed-send-dm-after = Asmeninės žinutės išsiųsti nepavyko (bandymų: { $max }): jos nepriėmė nė vienas perdavimo serveris

core-send-invalid-npub = Netinkamas npub: { $error }

core-i2p-service-port-i2p-sam = { $port } prievade veikianti paslauga nėra I2P SAM tiltas.

core-i2p-sam-port = SAM { $version }, prievadas { $port }

core-i2p-not-answering = Neatsako

core-i2p-building = Kuriama… { $seconds } s

core-i2p-off-i2p-only = Išjungta (tik I2P)

core-i2p-no-outproxy-answering = Neatsako nė vienas išėjimo tarpinis serveris

core-i2p-through = Per { $name }

core-i2p-not-used-yet = Dar nenaudota

core-i2p-reach-i2p-router-127 = Nepavyksta pasiekti tavo I2P maršrutizatoriaus adresu 127.0.0.1:{ $port }.

core-i2p-router-open-session = Maršrutizatoriui nepavyko atverti seanso: { $error }

core-i2p-lost-i2p-session-reconnecting = Nutrūko I2P seansas. Jungiamasi iš naujo.

core-i2p-refused-port = Atmestas prievadas { $port } ({ $code })

core-i2p-busy = Užimta ({ $code })

core-i2p-router-closed-session = Maršrutizatorius užvėrė seansą

core-i2p-router-closed-connection = Maršrutizatorius nutraukė ryšį

core-i2p-no-router-answered-port = { $port } prievade neatsakė joks maršrutizatorius

core-i2p-found-router-sam = Maršrutizatorius rastas. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Šiame prievade neatsakė joks maršrutizatorius.

core-i2p-port-sam-bridge = Šiame prievade veikia ne SAM tiltas.

core-i2p-router-asks-sam-username = Maršrutizatorius prašo SAM naudotojo vardo ir slaptažodžio.

core-i2p-router-turned-down-sam = Maršrutizatorius nepriėmė SAM naudotojo vardo arba slaptažodžio.

core-i2p-router-sam-too-old = Maršrutizatoriaus SAM per senas. Vector reikia 3.2 arba naujesnės versijos.

core-i2p-router-speaks-sam-vector = Maršrutizatorius naudoja SAM { $version }. Vector reikia 3.2 arba naujesnės versijos.

core-i2p-looking = Ieškoma…

core-i2p-tunnels = Tuneliai

core-i2p-ready = Paruošta

core-i2p-waiting = Laukiama…

core-image-svg-images-supported-use = SVG paveikslėliai netinka; naudok PNG, JPEG, GIF arba WebP

core-image-not-image-vector-read = Tokio paveikslėlio Vector neatpažįsta (tinka PNG, JPEG, GIF arba WebP)

core-image-read-strip-metadata = Nepavyko perskaityti šio { $format } failo, kad būtų pašalinti metaduomenys

core-image-x-too-many-pixels = Šis paveikslėlis yra { $width }x{ $height }: per daug pikselių, kad jį būtų galima perkoduoti

core-image-brought-under-kb = Šio paveikslėlio nepavyksta sumažinti iki { $size } KB

core-image-gif-declares-x-canvas = Šio GIF matmenys – { $width }x{ $height }; didžiausi leidžiami – 4096x4096

core-inbox-i2p-only-their-inbox = Įjungtas režimas „Tik I2P“, todėl pašnekovo gavimo serveriai nepasiekiami.

core-inbox-their-inbox-relays-only = Pašnekovo gavimo serveriai pasiekiami tik per { $network }.

core-inbox-none-their-inbox-relays = Šiame tinkle nepasiekiamas nė vienas pašnekovo gavimo serveris.

core-inbox-i2p-only-vector-find = Įjungtas režimas „Tik I2P“, todėl Vector neranda pašnekovo gavimo serverių.

core-inbox-vector-find-their-inbox = Šiame tinkle Vector neranda pašnekovo gavimo serverių.

core-app-dms-no-per-message = Asmeninėse žinutėse atskiros žinutės galiojimo laiko nustatyti negalima

core-app-only-own-author-withdraw = Reakciją atšaukti gali tik ją pridėjęs žmogus

core-app-empty-image-file = Paveikslėlio failas tuščias

core-app-no-blossom-servers-configured = Nenustatytas joks Blossom serveris

core-app-not-vector-invite-link = Tai ne Vector kvietimo nuoroda

core-app-community-been-dissolved-invite = Ši bendruomenė panaikinta – kvietimas pašalintas

core-app-npub-hex-pubkey = { $bot } nėra nei npub, nei šešioliktainis viešasis raktas

core-app-empty-file = Failas tuščias

core-app-community-been-dissolved = Ši bendruomenė panaikinta

core-app-reacted-message-not-found = Žinutė, į kurią reaguota, nerasta

core-app-message-not-found-already = Žinutė nerasta (gal jau ištrinta?)

core-app-no-such-channel-community = Tokio kanalo šioje bendruomenėje nėra

core-app-private-channel-no-key = Šis privatus kanalas dar neturi rakto (laukiama, kol jis bus gautas)

core-app-moderation-tools-require-concord = Moderavimo įrankiai veikia tik Concord v2 bendruomenėse

core-app-policies-require-concord-v2 = Politikos veikia tik Concord v2 bendruomenėse

core-app-policy-exceeds-maximum-document = Politika viršija didžiausią leidžiamą dydį

core-app-none-relays-answered = Neatsakė nė vienas tavo perdavimo serveris

core-app-founding-requires-concord-v2 = Perkurti galima tik Concord v2 bendruomenę

core-app-kicking-requires-concord-v2 = Išmesti narius galima tik iš Concord v2 bendruomenių

core-app-pins-only-available-concord = Prisegti žinutes galima tik Concord v2 bendruomenėse

core-app-message-not-pinned = Ta žinutė neprisegta

core-app-pin-carries-no-attachment = Prisegta žinutė neturi priedo

core-app-roles-need-concord-v2 = Rolės veikia tik Concord v2 bendruomenėse

core-app-new-roles-channel-access = Naudojant naująsias roles, prieiga nustatoma pačiame kanale

core-app-needs-concord-v2-community = Tai veikia tik Concord v2 bendruomenėse

core-app-rescuing-requires-concord-v2 = Sugrąžinti narius galima tik Concord v2 bendruomenėse

core-app-community-image-url-refused = Bendruomenės paveikslėlio URL atmestas: { $error }

core-app-community-image-too-large = Bendruomenės paveikslėlis per didelis

core-app-community-image-failed-integrity = Bendruomenės paveikslėlis sugadintas arba pakeistas

core-app-relay-address = { $relay } nėra perdavimo serverio adresas

core-app-voice-relay-https-address = { $relay }: balso perdavimo serverio adresas turi prasidėti https://

core-app-most-voice-relays = Daugiausia balso perdavimo serverių: { $max }

core-app-join-leave-messages-go = Žinutes apie prisijungusius ir išėjusius narius galima siųsti tik į pokalbių kanalą

core-app-new-members-start-public = Nauji nariai pradeda viešame teksto arba forumo kanale

core-app-send-uncompressed-share = { $error }; jei nori bendrinti tokį, koks yra, siųsk nesuglaudintą

core-app-invalid-nsec = Netinkamas nsec: { $error }

core-media-file-changed-while-being = Perkeliamas failas pasikeitė

core-media-keep-file = Nepavyko išsaugoti failo: { $error }

core-net-only-http-urls-allowed = Leidžiami tik HTTP(S) URL

core-net-private-internal-ip-addresses = Privatūs ir vidiniai IP adresai neleidžiami

core-net-local-hostnames-not-allowed = Vietiniai serverių vardai neleidžiami

core-net-vector-open-local-proxy = Vector nepavyko paleisti vietinio tarpinio serverio.

core-net-network-changed = Pasikeitė tinklas.

core-embed-not-post-article-video = Tai ne nuoroda į įrašą, straipsnį ar vaizdo įrašą

core-embed-not-found-any-relay = Nerasta nė viename perdavimo serveryje

core-embed-repost-say-what-reposted = Šiame pasidalytame įraše nenurodyta, kuo pasidalyta

core-embed-reposted-post-wasn-found = Pasidalytas įrašas nerastas

core-embed-unsupported-nostr-event-kind = Nepalaikomas Nostr įvykis (tipas { $kind })

core-notify-sent-message = Atsiuntė žinutę

core-notify-sent-you-a-message = Atsiuntė tau žinutę

core-notify-new-message = Nauja žinutė

core-notify-received-message = Gauta žinutė

core-pins-pin-up-chats-unpin = Daugiausia prisegtų pokalbių: { $max } – pirma vieną atsek

core-pins-chat-not-pinned = Tas pokalbis neprisegtas

core-profile-relays-one-vector-read = Perdavimo serveriuose esančio tavo profilio Vector perskaityti negali, todėl jis paliktas toks, koks yra

core-profile-find-profile-relays = Tavo perdavimo serveriuose nepavyko rasti tavo profilio

core-profile-read-profile-from-relays = Nepavyko gauti tavo profilio iš perdavimo serverių

core-rail-arranged-newer-version-vector = Ši juosta sutvarkyta naujesne Vector versija

core-rail-holds-most-folders = Daugiausia aplankų juostoje: { $max }

core-rail-no-such-folder = Tokio aplanko nėra

core-rail-no-such-row = Tokios eilutės nėra

core-rail-no-such-community = Tokios bendruomenės nėra

core-download-file-exceeds-maximum-download = Failas viršija didžiausią leidžiamą atsisiuntimo dydį

core-download-cancelled = Atsisiuntimas atšauktas

core-download-failed-prepare-download = Nepavyko pasiruošti atsisiųsti

core-download-failed-save-download = Nepavyko išsaugoti atsisiųsto failo

core-expiry-message-already-expired = Tos žinutės laikas jau pasibaigė

core-signer-network-changed-try-again = Pasikeitė tinklas. Bandyk dar kartą.

core-signer-connected-yet = Tavo pasirašymo programa dar neprijungta.

core-signer-invalid-bunker-url = Netinkamas bunker URL: { $error }

core-start-pinned = To prisegti negalima

core-start-pins-were-arranged-newer = Tavo prisegti elementai sutvarkyti naujesne Vector versija; atnaujink programėlę, kad galėtum juos keisti

core-start-holds-up-pins = Daugiausia prisegtų elementų pagrindiniame meniu: { $max }

core-sync-archive-full-chats = Archyvas pilnas (pokalbių: { $max })

core-sync-still-syncing-settings-try = Nustatymai dar sinchronizuojami, po akimirkos bandyk dar kartą

core-sync-list-full-would-no = Šis sąrašas pilnas: daugiau į vieną įvykį netilptų

core-tor-exit-timed-out-reaching = Tor išėjimo mazgas per ilgai laukė šio serverio atsakymo.

core-tor-timed-out-building-path = Tor per ilgai kūrė maršrutą. Bandyk dar kartą.

core-tor-server-refused-connection-from = Šis serveris nepriėmė ryšio iš Tor.

core-tor-no-tor-exit-allows = Šio prievado neleidžia joks Tor išėjimo mazgas.

core-tor-exit-find-server = Tor išėjimo mazgas nerado šio serverio.

core-tor-exit-reach-server = Tor išėjimo mazgui nepavyko pasiekti šio serverio.

core-tor-server-closed-connection = Šis serveris nutraukė ryšį.

core-tor-relays-busy-try-again = Tor serveriai užimti. Bandyk dar kartą.

core-tor-onion-service-found = Šios onion paslaugos rasti nepavyksta.

core-tor-onion-service-online-right = Ši onion paslauga dabar neveikia.

core-tor-reach-onion-service = Nepavyko pasiekti šios onion paslaugos.

core-tor-onion-service-answered-incorrectly = Ši onion paslauga atsakė netinkamai.

core-tor-onion-service-needs-key = Šiai onion paslaugai reikia rakto, kurio Vector neturi.

core-tor-onion-address-valid = Tas onion adresas netinkamas.

core-tor-reach-server = Per Tor nepavyko pasiekti šio serverio.

core-tor-needs-data-directories = Tor reikia duomenų aplankų.

core-tor-timed-out-after = Tor neatsakė per { $seconds } s.

core-tor-closed-connection = Tor nutraukė ryšį.

core-tor-program-port-tor = Šiame prievade veikianti programa nėra Tor.

core-tor-refused-vector-connection = Tor nepriėmė Vector ryšio.

core-tor-answered-incorrectly = Tor atsakė netinkamai.

core-tor-exit-policy-refused-connection = Šį ryšį atmetė Tor išėjimo mazgo taisyklės.

core-tor-exit-reach-server-network = Tor išėjimo mazgui nepavyko pasiekti šio serverio tinklo.

core-tor-onion-service-descriptor-invalid = Šios onion paslaugos aprašas netinkamas.

core-tor-waiting-tor-port-open = Laukiama Tor { $port } prievade. Atverk Tor Browser arba paleisk tor.

core-tor-waiting-tor-open-tor = Laukiama Tor. Atverk Tor Browser arba paleisk tor.

core-tor-vector-built-without-tor = Ši Vector versija sukurta be funkcijos `tor`.

core-tor-install-via-brew-install = Įdiek komanda `brew install obfs4proxy`.

core-tor-install-via-apt-install = Įdiek komanda `apt install obfs4proxy` (arba naudok savo distribucijos paketų tvarkytuvę).

core-tor-download-obfs4proxy-exe-from = Atsisiųsk `obfs4proxy.exe` iš torproject.org ir įtrauk jį į PATH.

core-tor-obfs4-supported-android-yet = Android įrenginiuose obfs4 dar neveikia.

core-tor-install-obfs4proxy-platform-add = Įdiek savo platformai skirtą `obfs4proxy` ir įtrauk jį į PATH.

core-tor-obfs4-bridges-configured-but = Nustatyti obfs4 tiltai, bet nerasta nei `obfs4proxy`, nei `lyrebird`. { $hint }

core-tor-not-running = Tor neveikia

core-transfer-code-look-right-number = Kodas atrodo netinkamas. Jį sudaro skaičius ir trys žodžiai, pavyzdžiui, 7-orbit-lemon-stage.

core-transfer-one-code-words-check = Kode negali būti žodžio „{ $word }“. Patikrink, ar parašyta be klaidų.

core-transfer-account-no-key-device = Šiame įrenginyje nėra šios paskyros rakto, kurį būtų galima perkelti

core-transfer-newer-transfer-replaced-one = Šį perkėlimą pakeitė naujesnis

core-transfer-no-transfer-running = Šiuo metu niekas neperkeliama

core-transfer-codes-match-check-code = Kodai nesutapo. Patikrink kodą ir bandyk dar kartą.

core-transfer-another-device-tried-use = Šį kodą bandė panaudoti kitas įrenginys, todėl perkėlimas sustabdytas. Pradėk iš naujo su nauju kodu.

core-transfer-both-devices-signed-new = Prie paskyros prisijungta abiejuose įrenginiuose. Naujajame įrenginyje, prisijungimo ekrane, pasirink „Prisijungti naudojant kitą įrenginį“.

core-transfer-neither-device-signed-signed = Prie paskyros neprisijungta nė viename įrenginyje. Ten, kur jau naudojiesi paskyra, atverk nustatymus ir pasirink „Prisijungti kitame įrenginyje“.

core-transfer-other-device-running-different = Kitame įrenginyje įdiegta kita Vector versija. Atnaujink abu ir bandyk dar kartą.

core-transfer-declined-other-device = Perkėlimas atmestas kitame tavo įrenginyje.

core-transfer-account-arrive-intact-nothing = Paskyros duomenys atkeliavo sugadinti, todėl niekas neišsaugota. Bandyk dar kartą.

core-transfer-number-entered-wrong-too = Per daug kartų įvestas neteisingas skaičius. Pradėk iš naujo.

core-transfer-something-went-wrong-between = Įrenginiams nepavyko susikalbėti. Bandyk dar kartą.

core-transfer-both-devices-same-side = Abu įrenginiai atlieka tą patį vaidmenį. Viename jau turi būti prisijungta prie paskyros, o kitas turi būti naujas.

core-transfer-the-number-was-entered-wrong-too = Kitame tavo įrenginyje per daug kartų įvestas neteisingas skaičius. Pradėk iš naujo.

core-transfer-other-device-stopped-waiting = Kitas tavo įrenginys nebelaukia. Pradėk iš naujo.

core-transfer-cancelled-other-device = Perkėlimas atšauktas kitame tavo įrenginyje.

core-transfer-lost-connection-relays-check = Nutrūko ryšys su perdavimo serveriais. Patikrink interneto ryšį ir ar įrenginio laikrodis rodo tikslų laiką.

core-transfer-nothing-happened-while-transfer = Kurį laiką nieko nevyko, todėl perkėlimas sustabdytas. Kai galėsi, pradėk iš naujo.

core-transfer-code-expired-start-again = Kodas nebegalioja. Pradėk iš naujo ir gausi naują.

core-transfer-reach-relays-check-connection = Nepavyko pasiekti perdavimo serverių. Patikrink ryšį ir bandyk dar kartą.

core-network-valid-server-address = Tai netinkamas serverio adresas.

core-network-enter-b32-i2p-address = Įvesk .b32.i2p adresą.

core-network-enter-onion-address = Įvesk .onion adresą.

core-network-addresses-supported-yet = { $kind } adresai dar nepalaikomi.

core-network-already-running = Tinklas jau veikia.

core-network-add-up-8-outproxies = Galima pridėti iki 8 išėjimo tarpinių serverių.

core-network-enter-name-up-32 = Įvesk pavadinimą, ne ilgesnį kaip 32 simboliai.

core-network-enter-b32-i2p-i2p = Įvesk .b32.i2p arba .i2p adresą.

core-network-outproxy-already-list = Šis išėjimo tarpinis serveris jau yra sąraše.

core-network-keep-one-outproxy-turn = Palik įjungtą bent vieną išėjimo tarpinį serverį arba įjunk „Tik I2P“.

core-network-save-applies-until-vector = Nepavyko išsaugoti. Pakeitimas galios, kol programėlė Vector bus paleista iš naujo.


core-network-vector-still-connecting = Vector dar jungiasi.

core-network-still-connecting = { $network } dar jungiasi.

core-network-cant-reach-tor = Nepavyksta pasiekti Tor adresu 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Šio I2P vardo nėra tavo maršrutizatoriaus adresų knygoje. Naudok .b32.i2p adresą.

core-network-i2p-address-online-right = Šis I2P adresas dabar nepasiekiamas.

core-network-outproxy-reach-server = Per išėjimo tarpinį serverį { $name } nepavyko pasiekti šio serverio.

core-network-no-outproxy-here-allows = Prievado { $port } čia neleidžia joks išėjimo tarpinis serveris.

core-network-timed-out = Baigėsi laukimo laikas.

core-network-use-wss-ws-i2p = Naudok wss:// arba, jei adresas .i2p ar .onion, ws://.

core-network-relay-url-must-include = Perdavimo serverio URL turi būti nurodytas serveris

core-network-server-only-reachable-over = Šis serveris pasiekiamas tik per { $network }.

core-network-vector-reach-addresses-yet = Vector { $network } adresų dar nepasiekia.

core-network-i2p-only-server-off = Įjungtas režimas „Tik I2P“, todėl šis serveris išjungtas.

core-network-i2p-reach-bare-ip = Per I2P negalima pasiekti vien IP adreso.

core-network-local-addresses-reachable-over = Vietiniai adresai per I2P nepasiekiami.

core-network-blocked = Užblokuota: { $detail }

core-network-inside = { $network } viduje

core-network-through-onion-address = Per savo onion adresą
core-network-through-i2p-address = Per savo I2P adresą

core-network-through-tor = Per Tor

core-network-through-outproxy = Per išėjimo tarpinį serverį { $name }

core-network-through-an-outproxy = Per išėjimo tarpinį serverį

core-network-build-include = Šioje versijoje { $network } nėra.

core-network-look-up-i2p-only = Veikiant režimui „Tik I2P“ to patikrinti negalima.

core-network-relay-no-onion-address = Šis perdavimo serveris nenurodo onion adreso.
core-network-relay-no-i2p-address = Šis perdavimo serveris nenurodo I2P adreso.

core-network-relay-onion-address = Šis perdavimo serveris nurodo onion adresą.
core-network-relay-i2p-address = Šis perdavimo serveris nurodo I2P adresą.

core-network-checked-serves = Patikrinta. Šiuo adresu veikia { $host }.

core-network-address-serve-vector-use = Šiuo adresu { $host } neveikia. Vector jo nenaudos.

core-network-connect-check-address = Prisijunk prie { $network }, kad patikrintum šį adresą.

core-network-server-no-onion-address = Šis serveris dar neturi onion adreso.
core-network-server-no-i2p-address = Šis serveris dar neturi I2P adreso.

core-network-cancelled = Atšaukta.

core-wallpaper-image-too-large-mb = Paveikslėlis per didelis ({ $size } MB). Didžiausias leidžiamas fono dydis – { $max } MB.

core-wallpaper-wallpapers-must-image-files = Fonui tinka tik paveikslėlių failai.

core-wallpaper-svg-too-complex-use = Šis SVG per sudėtingas, kad būtų fonas.

core-wallpaper-no-wallpaper-preview-publish = Nėra fono peržiūros, kurią būtų galima paskelbti. Pirma pasirink paveikslėlį.

core-wallpaper-upload-failed = Nepavyko įkelti fono: { $error }

core-wallpaper-send-wallpaper-check-relays = Nepavyko išsiųsti fono. Patikrink, ar pasiekiami bendri tavo ir pašnekovo perdavimo serveriai, ir bandyk dar kartą. ({ $error })

core-wallpaper-download-failed = Nepavyko atsisiųsti fono: { $error }

core-wallpaper-remove-wallpaper-check-relays = Nepavyko pašalinti fono. Patikrink, ar pasiekiami bendri tavo ir pašnekovo perdavimo serveriai, ir bandyk dar kartą. ({ $error })

core-permission-read-clipboard = Skaityti iškarpinę

core-permission-write-clipboard = Rašyti į iškarpinę

core-permission-autoplay-media = Automatiškai leisti mediją

core-permission-screen-capture = Fiksuoti ekraną

core-permission-midi-devices = MIDI įrenginiai

core-permission-keep-screen = Neužgesinti ekrano

core-permission-speaker-selection = Garsiakalbio pasirinkimas

core-permission-light-sensor = Šviesos jutiklis

core-permission-access-microphone-voice-chat = Naudoti mikrofoną balso pokalbiams ar įrašymui

core-permission-access-camera-video-calls = Naudoti kamerą vaizdo skambučiams ar nuotraukoms

core-permission-access-device-location = Matyti įrenginio vietą

core-permission-read-text-from-clipboard = Skaityti tekstą iš iškarpinės

core-permission-copy-text-clipboard = Kopijuoti tekstą į iškarpinę

core-permission-enter-fullscreen-mode = Įjungti viso ekrano režimą

core-permission-automatically-play-audio-video = Automatiškai leisti garsą ir vaizdo įrašus

core-permission-capture-screen-window = Fiksuoti ekraną arba langą

core-permission-connect-midi-instruments-controllers = Prisijungti prie MIDI instrumentų ir valdiklių

core-permission-play-video-floating-window = Rodyti vaizdo įrašą slankiajame lange

core-permission-prevent-screen-from-sleeping = Neleisti ekranui užgesti

core-permission-choose-which-speaker-use = Pasirinkti, per kurį garsiakalbį leisti garsą

core-permission-detect-device-acceleration-movement = Nustatyti įrenginio pagreitį ir judesius

core-permission-detect-device-rotation-orientation = Nustatyti įrenginio pasukimą ir padėtį

core-permission-access-compass-magnetic-field = Naudoti kompaso ir magnetinio lauko duomenis

core-permission-detect-ambient-light-levels = Nustatyti aplinkos apšvietimą

core-permission-connect-bluetooth-devices = Prisijungti prie Bluetooth įrenginių

core-permission-camera = Kamera

core-permission-location = Vieta

core-permission-fullscreen = Visas ekranas

core-permission-accelerometer = Akselerometras

core-permission-gyroscope = Giroskopas

core-permission-magnetometer = Magnetometras

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Paskelbtos programėlės ID pakeisti negalima

core-miniapp-only-publisher-edit-listing = Šį puslapį redaguoti gali tik jį paskelbęs leidėjas

core-miniapp-realtime-unavailable = Tikralaikis ryšys neveikia: { $error }

core-miniapp-not-community-channel = Tai ne bendruomenės kanalas

core-miniapp-invalid-mini-app = Netinkama miniprogramėlė: { $error }

core-miniapp-invalid-manifest-too-large = Netinkamas manifestas: per didelis

core-miniapp-invalid-manifest = Netinkamas manifestas: { $error }

core-search-prepare-failed = Nepavyko parengti paieškos užklausos: { $error }

core-search-query-failed = Nepavyko atlikti paieškos: { $error }
core-signer-not-answering = Tavo pasirašymo programa neatsako. Patikrink, ar ji atidaryta ir prisijungusi.
core-signer-undecided = Tavo pasirašymo programa laiku negavo atsakymo. Patvirtink užklausą joje ir bandyk dar kartą.
core-signer-relays-unreachable = Nepavyko pasiekti nė vienos pasirašymo programos relės. Patikrink ryšį.
core-signer-declined = Tavo pasirašymo programa tai atmetė.
core-signer-dismissed = Tavo pasirašymo programa buvo uždaryta, kol dar nebuvo atsakiusi.
core-signer-needs-foreground = Pasirašymo programai reikia tavo patvirtinimo. Atidaryk Vector ir bandyk dar kartą.
core-signer-missing = Tavo pasirašymo programa nebeįdiegta. Įdiek ją iš naujo ir bandyk dar kartą.
