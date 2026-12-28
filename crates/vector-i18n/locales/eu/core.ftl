### eu: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Igoera geldituta: { $server } zerbitzariak ez du ezer jaso { $seconds } segundotan ({ $total } bytetik { $sent } bidalita)

core-upload-stalled-received-all-bytes = Igoera geldituta: { $server } zerbitzariak byte guztiak jaso ditu ({ $total }), baina ez du erantzun { $seconds } segundotan

core-upload-request-failed = Igoera-eskaerak huts egin du: { $error }

core-upload-no-upload-attempts-were = Ez da igotzen saiatu

core-upload-accepted-upload-but-blob = { $server } zerbitzariak igoera onartu du, baina fitxategia ezin da bertatik deskargatu

core-upload-no-media-server-configured = Ez dago multimedia-zerbitzaririk konfiguratuta.

core-upload-accept-files = { $host } zerbitzariak ez du mota honetako fitxategirik onartzen: { $kind }.

core-upload-refused-files-before = { $host } zerbitzariak lehen ere baztertu ditu { $size } inguruko fitxategiak.

core-upload-today-upload-allowance-used = Agortu duzu { $host } zerbitzariko gaurko igoera-muga: { $limit } ({ $used } igota). UTC gauerdian berrituko da.

core-upload-today-s-upload-allowance-on-is = Agortu duzu { $host } zerbitzariko gaurko igoera-muga. UTC gauerdian berrituko da.

core-upload-storage-full-delete-some = Beteta daukazu { $host } zerbitzariko biltegia ({ $used } / { $limit }). Ezabatu fitxategi batzuk bertan, edo erabili beste zerbitzari bat.

core-upload-storage-full = Beteta daukazu { $host } zerbitzariko biltegia.

core-upload-allows-files-up-account = { $host } zerbitzarian, zure kontuaren muga { $limit } da fitxategi bakoitzeko.

core-upload-accept-file-large = { $host } zerbitzariak ez du hain fitxategi handirik onartzen.

core-upload-accept-kind-file = { $host } zerbitzariak ez du mota honetako fitxategirik onartzen.

core-upload-only-takes-uploads-from = { $host } zerbitzariak ezagutzen dituen Vector kontuen igoerak bakarrik onartzen ditu. { $detail }

core-upload-rate-limiting-try-again = Eskaera gehiegi egin dituzu { $host } zerbitzarian; saiatu berriro { $seconds } segundo barru.

core-upload-is-rate-limiting-you-try-again = Eskaera gehiegi egin dituzu { $host } zerbitzarian; saiatu berriro pixka bat barru.

core-upload-out-space = { $host } zerbitzaria lekurik gabe dago.

core-upload-blocked-file = { $host } zerbitzariak fitxategi hau blokeatu du.

core-upload-vector-checking-time-relays = Vector ordua egiaztatzen ari da zure erreleekin; saiatu berriro une bat barru.

core-upload-turn-decentralised-clock-settings = Aktibatu “Erloju deszentralizatua” Ezarpenetan, edo jarri gailuaren erlojua automatikoki eguneratzeko.

core-upload-rejected-upload-signature-timestamp = { $host } zerbitzariak igoera-sinaduraren ordua baztertu du; baliteke gailu honen erlojua gaizki egotea.

core-upload-rejected-upload-authorization = { $host } zerbitzariak igotzeko baimena baztertu du ({ $detail }).

core-upload-hit-internal-error = { $host } zerbitzariak barne-errore bat izan du.

core-upload-refused-vector-upload-signature = { $host } zerbitzariak Vector-en igoera-sinadura baztertu du ({ $detail }).

core-upload-having-trouble-http = { $host } zerbitzaria arazoak izaten ari da (HTTP { $status }).

core-upload-request-failed-short = Igoera-eskaerak huts egin du

core-upload-cancelled = Igoera bertan behera utzita

core-upload-stalled = Igoera geldituta

core-upload-stopped-accepting-file-mid = { $host } zerbitzariak erdibidean utzi dio fitxategia jasotzeari.

core-upload-could-not-reached = Ezin izan da { $host } zerbitzariarekin konektatu.

core-upload-altered-file-instead-storing = { $host } zerbitzariak fitxategia aldatu egin du, zegoen bezala gorde beharrean.

core-upload-no-media-server-is-configured-add = Ez dago multimedia-zerbitzaririk konfiguratuta. Gehitu bat hemen: Ezarpenak → Sarea.

core-upload-no-media-server-accepted = Multimedia-zerbitzari batek ere ez du fitxategia onartu:

core-upload-i2p-only-media-servers = “I2P bakarrik” aktibatuta dago; horregatik, zure multimedia-zerbitzariak desaktibatuta daude.

core-upload-take-uploads-from-account = { $host } zerbitzariak ez du kontu honen igoerarik onartzen.

core-upload-allows-files-up = { $host } zerbitzarian, fitxategien muga { $bytes } da.

core-upload-invalid-server-url = Zerbitzariaren URLa baliogabea da: { $error }

core-upload-clock-slow = { $host } zerbitzariaren arabera, gailu honen erlojua { $span } inguru atzeratuta dago. { $hint }

core-upload-clock-fast = { $host } zerbitzariaren arabera, gailu honen erlojua { $span } inguru aurreratuta dago. { $hint }

core-span-seconds = { $count ->
    [one] segundo bat
   *[other] { $count } segundo
}

core-span-minutes = { $count ->
    [one] minutu bat
   *[other] { $count } minutu
}

core-span-hours = { $count ->
    [one] ordubete
   *[other] { $count } ordu
}

core-span-days = { $count ->
    [one] egun bat
   *[other] { $count } egun
}

core-media-server-url-cannot-empty = Idatzi URL bat

core-media-server-url-must-use-https = URLak https:// edo http:// izan behar du hasieran

core-media-server-url-must-include-host = URLari zerbitzariaren helbidea falta zaio

core-media-server-invalid-url = URL baliogabea: { $error }

core-reaction-message-reached-reaction-limit = Mezu honek ezin du erreakzio gehiago izan

core-reaction-used-all-new-reactions = Mezu honetan ezin duzu erreakzio berri gehiago jarri

core-call-calls-not-available = Deiak ez daude erabilgarri

core-call-voice-available-platform-yet = Ahotsa oraindik ez dago erabilgarri plataforma honetan

core-call-not-available-platform = Ez dago erabilgarri plataforma honetan

core-call-not-valid-npub = Npub hori ez da baliozkoa

core-call-leave-voice-channel-first = Irten ahots-kanaletik lehenik

core-call-already-call = Dagoeneko dei batean zaude

core-call-no-incoming-call-accept = Ez dago erantzuteko deirik

core-call-no-call = Ez dago deirik

core-call-they-cannot-receive-video = Ezin du bideorik jaso

core-call-their-vector-cannot-play = Haren Vector bertsioak ezin du zure bideoa erreproduzitu. Berriago batek bai.

core-call-screen-recording-off-vector = Vector-ek ez du pantaila grabatzeko baimenik Sistemaren ezarpenetan

core-voice-not-call = Ez zaude dei honetan

core-voice-unavailable = Ahotsa ez dago erabilgarri: { $error }

core-voice-end-call-first = Amaitu lehenik zure deia

core-voice-channel = Hori ez da ahots-kanala

core-voice-channel-key-hasn-arrived = Kanal honen gakoa oraindik ez da iritsi

core-voice-connect-channel = Ezin zara kanal honetara konektatu

core-voice-share-video-channel = Ezin duzu bideorik partekatu kanal honetan

core-voice-not-in-that-call = Ez zaude dei horretan

core-voice-moderator-muted-call = Moderatzaile batek mututu egin zaitu dei honetan

core-voice-moderator-deafened-call = Moderatzaile batek soinua kendu dizu dei honetan

core-voice-video-ready-call-yet = Dei honetako bideoa oraindik ez dago prest

core-voice-they-share-video-here = Ezin du hemen bideorik partekatu

core-voice-no-such-channel = Ez dago horrelako kanalik

core-preset-one-message = { $count ->
    [one] behin mezu berean
   *[other] { $count } aldiz mezu berean
}

core-preset-window = { $count ->
    [one] behin tarte berean
   *[other] { $count } aldiz tarte berean
}

core-preset-trips = Muga: { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] Hitz { $count } zerrendan. Hitz osoak bakarrik bilatzen dira, * artean jarri ezean.
   *[other] { $count } hitz zerrendan. Hitz osoak bakarrik bilatzen dira, * artean jarri ezean.
}

core-preset-link-domains = Esteken domeinuak

core-preset-blocked-subdomains-included = { $count ->
    [one] Domeinu { $count } blokeatuta, azpidomeinuak barne.
   *[other] { $count } domeinu blokeatuta, azpidomeinuak barne.
}

core-preset-same-message-repeated = Mezu bera behin eta berriz

core-preset-one-account-posting-same = { $minutes ->
    [one] Kontu batek gauza bera behin eta berriz bidaltzen du minutu bateko tartean. Maiuskulak, puntuazioa eta zenbakiak ez dira kontuan hartzen; alferrik da horiek aldatzea.
   *[other] Kontu batek gauza bera behin eta berriz bidaltzen du { $minutes } minutuko tartean. Maiuskulak, puntuazioa eta zenbakiak ez dira kontuan hartzen; alferrik da horiek aldatzea.
}

core-preset-one-account-posting-the-same-thing = Kontu batek gauza bera behin eta berriz bidaltzen du. Maiuskulak, puntuazioa eta zenbakiak ez dira kontuan hartzen; alferrik da horiek aldatzea.

core-preset-posting-too-fast = Azkarregi idaztea

core-preset-one-account-messages-counted = { $seconds ->
    [one] Kontu batek segundo batean bidalitako mezuak zenbatzen ditu, edozer diotela ere.
   *[other] Kontu batek { $seconds } segundotan bidalitako mezuak zenbatzen ditu, edozer diotela ere.
}

core-preset-mass-tagging = Aipamen masiboak

core-preset-how-many-distinct-people = Mezu batek zenbat pertsona DESBERDIN aipatzen dituen. Pertsona bera hainbat aldiz aipatzea behin zenbatzen da.

core-preset-many-accounts-one-line = Kontu asko, mezu bera

core-preset-more-separate-accounts-posting = { $count } kontu edo gehiagok mezu bera bidaltzen dute aldi berean. Eraso baten itxura.

core-preset-join-flood = Sarrera-uholdea

core-preset-more-joins-within-minutes = { $minutes ->
    [one] { $count } kide berri edo gehiago minutu batean.
   *[other] { $count } kide berri edo gehiago { $minutes } minututan.
}

core-preset-new-account = Kontu berria

core-preset-joined-less-than-hours = { $hours ->
    [one] Duela ordubete baino gutxiago sartu da.
   *[other] Duela { $hours } ordu baino gutxiago sartu da.
}

core-preset-barely-posted = Ia ez du idatzi

core-preset-posted-most = { $count ->
    [one] Gehienez mezu bat bidali du.
   *[other] Gehienez { $count } mezu bidali ditu.
}

core-preset-someone-posts-word-from = Norbaitek zure zerrendako hitz bat idazten du.

core-preset-words-catch = Harrapatu beharreko hitzak

core-preset-one-per-line-use = Bat lerroko. Erabili *hitza* hitz luzeagoen barruan ere bilatzeko.

core-preset-someone-posts-link-domain = Norbaitek zure zerrendako domeinu baterako esteka bat bidaltzen du.

core-preset-domains-block = Blokeatu beharreko domeinuak

core-preset-one-per-line-matches = Bat lerroko. Domeinua eta bere azpidomeinuak hartzen ditu.

core-preset-one-account-posting-same-thing-over-over = Kontu batek gauza bera behin eta berriz bidaltzen du ordu erdiko tartean. Maiuskulak, puntuazioa eta zenbakiak ez dira kontuan hartzen; alferrik da horiek aldatzea.

core-preset-one-message-naming-crowd = Mezu bakarrean jende pila aipatzea. Pertsona desberdinak zenbatzen dira; beraz, pertsona bera hogei aldiz aipatzea pertsona bakarra da: gogaikarria, baina ez erasoa.

core-preset-one-account-posting-faster = Kontu batek inork idatz dezakeena baino azkarrago bidaltzen ditu mezuak, edozer diotela ere. Testua aldiro pixka bat aldatzen duten spam-egileak harrapatzen ditu.

core-preset-over-how-many-seconds = Zenbat segundotan

core-preset-span-counts-within-10 = Mezuak zenbatzeko denbora-tartea. 10 segundok bat-bateko bolada harrapatzen dute; 60k, uholde luzea.

core-preset-separate-accounts-posting-same = Hainbat kontuk mezu bera bidaltzen dute aldi berean. Eraso baten itxura.

core-preset-vector-defaults = Vector-en lehenetsiak

core-preset-raid-detection-running-here = Eraso-detekzioa, hemen martxan dagoeneko. Ireki arau guztiak irakurtzeko, edo gorde zure bertsioa.

core-preset-swarm-fresh-accounts-posting = Kontu berri mordo bat mezu bera bidaltzen

core-preset-built-anti-raid-policy = Erasoen aurkako politika integratua: erasoak garaiz detektatzen ditu, eta susmagarrien zerrenda bidaltzen dizu azkar jokatzeko.

core-preset-what-these-rules-do = Arau hauek zer egiten duten

core-preset-every-rule-runs-here = Hemen martxan dauden arau guztiak, ordenan.

core-preset-how-much-takes-trip = Zenbat behar den arau bat aktibatzeko, eta zenbateko ziurtasuna duen emaitzak.

core-preset-scam-links = Iruzur-estekak

core-preset-blocks-link-shorteners-redirectors = Iruzurrek ezkutatzeko erabiltzen dituzten esteka-laburtzaileak eta birbideratzaileak blokeatzen ditu.

core-preset-claim-airdrop-bit-ly = Eskuratu zure airdropa: bit.ly/…

core-preset-only-catches-shorteners-bundled = Barneko zerrendako laburtzaileak bakarrik harrapatzen ditu, eta zuk gehitutako domeinuak.

core-preset-also-block-these-domains = Blokeatu domeinu hauek ere

core-preset-one-per-line-bundled = Bat lerroko. Barneko laburtzaileen zerrenda beti dago aktibo.

core-preset-never-flag-these-domains = Ez markatu inoiz domeinu hauek

core-preset-own-links-docs-anything = Zure estekak, dokumentazioa, fidagarria den edozer.

core-preset-no-spam = Spamik ez

core-preset-same-message-over-over = Mezu bera behin eta berriz, kontu batetik edo askotatik.

core-preset-same-pitch-twelve-times = Iragarki bera, hamabi aldiz

core-preset-counts-shapes-not-words = Formari begiratzen dio, ez hitzei: maiuskulak, puntuazioa edo zenbakiak aldatzeak ez dio spam-egileari ezertarako balio.

core-preset-word-filter = Hitz-iragazkia

core-preset-any-list-words-choose = Zuk aukeratutako hitzen zerrenda, kanalkako salbuespenekin.

core-preset-spoilers-slurs-scam-phrase = Spoilerrak, irainak edo iruzur-esaldi bat

core-preset-whole-words-default-filtering = Berez, hitz osoak bakarrik: “ate” iragazita ere, “aterki” ez da ukitzen.

core-preset-allowed-these-channels = Kanal hauetan baimenduta

core-preset-filter-ignores-these-channels = Iragazkiak ez die kanal hauei begiratzen.

core-preset-mass-tagging-name = Aipamen masiboak

core-preset-one-message-names-crowd = Pertsona bat baino, jende pila aipatzen duen mezua.

core-preset-post-tagging-twelve-people = Hamabi lagun batera aipatzen dituen mezua

core-preset-counts-distinct-people-per = Mezu bakoitzean pertsona desberdinak zenbatzen ditu: pertsona bat hogei aldiz aipatzea pertsona bat da, besterik ez.

core-preset-announcement-channels-where-tagging = Iragarpen-kanalak, hain zuzen denak aipatzeko daudenak.

core-preset-rate-limit = Abiadura-muga

core-preset-too-many-messages-too = Kontu batek mezu gehiegi azkarregi, edozer diotela ere.

core-preset-twelve-messages-ten-seconds = Hamabi mezu hamar segundotan

core-preset-counts-messages-not-content = Mezuak zenbatzen ditu, ez edukia: kanal bizi batean, azkar idazten duenak ere aktiba dezake. Ikusi aurrebista aktibatu aurretik.

core-preset-start-from-scratch = Hasi hutsetik

core-preset-empty-policy-name-add = Politika hutsa. Eman izena, gehitu nahi dituzun arauak eta ikusi aurrebista ezer martxan jarri aurretik.

core-preset-whatever-community-actually-needs = Komunitate honek benetan behar duena

core-preset-policy-no-rules-catches = Araurik gabeko politikak ez du ezer harrapatzen, eta aurrebistak hala esango dizu.

core-preset-policy-name = Politikaren izena

core-preset-what-will-see-list = Zerrendan ikusiko duzun izena.

core-preset-add-many-like-any = Gehitu nahi beste. Bat bera nahikoa da kide bat markatzeko.

core-preset-these-channels-ignored-entirely = Kanal hauek ez dira kontuan hartzen.

core-preset-new-policy = Politika berria

core-preset-words = Hitzak

core-preset-patterns = Ereduak

core-preset-rules = Arauak

core-preset-expressions = { $count ->
    [one] Adierazpen erregular { $count }, mezu guztiekin alderatua.
   *[other] { $count } adierazpen erregular, mezu guztiekin alderatuak.
}

core-preset-hits = { $count ->
    [one] behin
   *[other] { $count } aldiz
}

core-preset-then = { $first }; gero, { $next }

core-policy-posted-same-message-other = { $count ->
    [one] Beste kide baten mezu bera bidali du: “{ $quoted }”
   *[other] Beste { $count } kideren mezu bera bidali du: “{ $quoted }”
}

core-policy-joined-burst = { $count } kideko bolada batean sartu da

core-policy-barely-posted = Ia ez du idatzi

core-policy-repeated-one-message-times = { $count ->
    [one] Mezu bera behin errepikatu du
   *[other] Mezu bera { $count } aldiz errepikatu du
}

core-policy-posted-flagged-link = { $count ->
    [one] Markatutako esteka bat bidali du
   *[other] Markatutako { $count } esteka bidali ditu
}

core-policy-posted-flagged-link-s = { $count ->
    [one] Markatutako esteka bat bidali du: { $domains }
   *[other] Markatutako { $count } esteka bidali ditu: { $domains }
}

core-policy-used-time = { $count ->
    [one] Hau erabili du: { $name } (behin)
   *[other] Hau erabili du: { $name } ({ $count } aldiz)
}

core-policy-matched-rule = Arau hau aktibatu du: { $rule }

core-policy-long-standing-member = Aspaldiko kidea

core-policy-sent-messages = { $count ->
    [one] Mezu bat bidali du { $seconds } segundotan
   *[other] { $count } mezu bidali ditu { $seconds } segundotan
}

core-raid-community-owner = Komunitatearen jabea

core-raid-holds-role = Rol bat du

core-raid-posted-same-message-other = { $count ->
    [one] Beste kide baten mezu bera bidali du
   *[other] Beste { $count } kideren mezu bera bidali du
}

core-raid-joined-last-24h = Azken 24 orduetan sartu da

core-raid-never-posted = Ez du inoiz idatzi

core-raid-only-message = { $count ->
    [one] Mezu bakarra du
   *[other] { $count } mezu bakarrik ditu
}

core-raid-repeats-one-message = Mezu bera errepikatzen du

core-raid-long-standing-active-member = Aspaldiko kide aktiboa

core-raid-varied-conversation-history = Denetariko elkarrizketak izan ditu

core-community-svg-supported-community-icons = Komunitateen ikonoek eta goiburuko irudiek ezin dute SVG izan

core-community-relay-stopped-answering = Erreleak erantzuteari utzi dio

core-community-still-connecting-wait-moment = { $network } oraindik konektatzen ari da. Itxaron une bat eta saiatu berriro.

core-community-none-community-relays-reachable = { $network } sarean ezin da komunitate honetako errele bakar batekin ere konektatu.

core-community-no-relay-accepted-event = Errele batek ere ez du onartu

core-community-no-relay-accepted-the-event-within = Errele batek ere ez du onartu { $seconds } segundotan

core-community-only-community-staff-hold = Komunitatea kudeatzen dutenek bakarrik dute idazteko gakoa; eskatu administratzaile bati zure rola berriro emateko

core-community-already-invite-link-labeled = Baduzu lehendik “{ $label }” izeneko gonbidapen-esteka bat. Aukeratu beste izen bat.

core-community-needs-permission = “{ $permission }” baimena behar da honetarako: { $action }

core-community-category-needs-name = Kategoriak izen bat behar du

core-community-holds-most-categories = Komunitate batek gehienez { $max } kategoria izan ditzake

core-community-no-room-another-category = Ez da beste kategoriarik sartzen

core-community-no-room-between-those = Ez dago lekurik kategoria horien artean

core-community-no-room-between-those-channels = Ez dago lekurik kanal horien artean

core-community-category-sets-own-permissions = Kategoria honek bere baimenak ditu; bertan kanal bat sortzeko, “Kudeatu rolak” baimena behar duzu

core-community-duplicate-private-channel-read = Ezin duzu irakurri ezin duzun kanal pribatu bat bikoiztu

core-community-channel-permissions-set-above = Kanal honetako baimen batzuk zure rolen gainetik daude; zure gainetik dagoen norbaitek bakarrik bikoitz dezake

core-community-channel-made-but-not = Kanala sortu da, baina ezin izan da dena kopiatu: { $error }

core-community-no-room-order-these = Ez dago lekurik hauek ordenatzeko

core-community-making-channel-private-needs = Kanal bat pribatu bihurtzeko, komunitateak rol berriak erabili behar ditu

core-community-only-edit-private-channel = Irakur ditzakezun kanal pribatuak bakarrik edita ditzakezu
core-community-turn-view-channel-back = Aktibatu berriro «Ikusi kanala» guztientzat kanal hau publiko egin aurretik

core-community-channel-public-every-member = Kanala publikoa da: kide guztiek irakur dezakete dagoeneko

core-community-channel-is-public-every-member-already = Kanala publikoa da: kide guztiek irakur dezakete dagoeneko

core-community-not-authorized-manage-channel = Ez duzu kanal honen sarbidea kudeatzeko baimenik

core-community-channel-no-permission-less = Kanal honek ez du baimen gehigarririk gabeko sarbide-rolik emateko

core-community-channel-public-there-no = Kanala publikoa da: ez dago kentzeko sarbiderik

core-community-owner-supreme-cannot-removed = Jabea denen gainetik dago; ezin da kendu

core-community-channel-access-role-not = Kanal honen sarbide-rola oraindik ez da iritsi; saiatu berriro pixka bat barru

core-community-we-hold-no-key = Ez daukagu kanal honen gakoa; beraz, ezin dugu berritu

core-community-roster-read-whole-no = Ezin izan da kideen zerrenda osorik irakurri; oraingoz ez da kanalen gakorik berritu

core-community-the-roster-couldn-t-be-read = Ezin izan da kideen zerrenda osorik irakurri; oraingoz ez da kanalen gakorik berritu. Aurrerago saiatuko gara berriro

core-community-too-many-invite-links = Gonbidapen-esteka gehiegi daude sinkronizatzeko: baliogabetu batzuk, edo itxaron iraungi arte

core-community-private-channel-key-not = Kanal pribatu honen gakoa oraindik ez da iritsi

core-community-copy-invite-list-read = Ezin izan da zure gonbidapen-zerrendaren kopia bat irakurri; horregatik, ez da gainidatziko: { $error }

core-community-channel-pins-sealed-under = Kanal honetako mezu finkatuak zuk ez duzun gako batekin zifratuta daude; beste bat finkatuz gero, galdu egingo lirateke

core-community-channel-already-holds-pins = Kanal honek { $max } mezu ditu finkatuta dagoeneko; desfinkatu bat lehenik
core-dm-already-holds-pins = Txat honek { $max } mezu ditu finkatuta dagoeneko. Desfinkatu bat lehenik.

core-community-message-not-found-device = Mezua ez dago gailu honen historian

core-community-message-wrap-no-longer = Komunitatearen erreleek jada ez dute mezu hau

core-community-message-from-key-epoch = Mezu hori gailu honek jada ez duen gako zahar batekin zifratuta dago

core-community-message-seal-form-cannot = Mota honetako mezuak ezin dira finkatu

core-community-message-proof-did-not = Ezin izan da mezu honen benetakotasuna egiaztatu

core-community-message-from-root-epoch = Mezu hori gailu honek jada ez duen komunitate-gako zahar batekin zifratuta dago

core-community-no-invite-list-found = Ez da gonbidapen-zerrendarik aurkitu; ez dago zer baliogabetu

core-community-control-plane-read-whole = Ezin izan da komunitatearen konfigurazioa osorik irakurri

core-community-invite-expired = Gonbidapen hau iraungita dago

core-community-invite-link-been-revoked = Gonbidapen-esteka hau baliogabetu egin da

core-community-invite-bundle-not-found = Gonbidapena ez dago erreleetan

core-community-timed-out-here-until = Aldi baterako isilduta zaude hemen, data honetara arte: { $time }

core-community-not-authorized-kick-member = Ez duzu kide hau kanporatzeko baimenik

core-community-only-time-out-members = “Isildu kideak aldi baterako” baimena behar duzu, eta zure azpiko kideekin bakarrik balio du

core-community-nickname-hold-line-breaks = Ezizenak ezin du lerro-jauzirik edo kontrol-karaktererik izan

core-community-nickname-most-characters = Ezizenak gehienez { $max } karaktere izan ditzake

core-community-change-nickname-here = Hemen ezin duzu ezizena aldatu

core-community-only-change-nicknames-members = “Kudeatu ezizenak” baimena behar duzu, eta zure azpiko kideekin bakarrik balio du

core-community-do-not-outrank-member = Kide hau ez dago zure azpitik

core-community-rescuing-stranded-members-requires = Kanpoan geratutako kideak berreskuratzeko, jabea izan edo “Debekatu kideak” baimena izan behar duzu

core-community-rescue-requires-split-community = Zatituta geratu den komunitate batean bakarrik egin daiteke berreskuratzea

core-community-dissolved-accepts-no-new = Komunitate hau desegin egin da; ez du moderazio-ekintza gehiago onartzen

core-community-hide-message-channel = Ezin duzu mezu hori ezkutatu kanal honetan

core-community-hide-system-channel = Ezin dituzu sistemaren mezuak ezkutatu kanal honetan

core-community-only-owner-dissolve-community = Jabeak bakarrik desegin dezake komunitatea

core-community-been-dissolved-cannot-founded = Komunitate hau desegin egin da; ezin da birsortu

core-community-founding-requires-ban-permission = Komunitatea birsortzeko, “Debekatu kideak” baimena behar duzu, eta kendutako kide guztien gainetik egon

core-community-control-plane-too-deep = Komunitatearen konfigurazioa handiegia da orain osorik irakurtzeko; birsortzea gelditu egin da, inor kanpoan gera ez dadin.

core-community-do-member = Ezin diozu hori egin kide honi

core-community-move-them-voice-channel = Mugitu kidea ahots-kanal batera

core-community-banned-from-community = Komunitate honetan debekatuta zaude

core-community-fragment-would-not-open = Zati bat ezin izan da ireki, eta kopiarik berriena izan daiteke; ez da ezer idatzi

core-community-no-relay-we-write = Erabiltzen ditugun erreleetatik batek ere ez du erantzun

core-community-hold-fragments-refusing-rewrite = { $total } zatitik { $count } bakarrik ditugu; ez da ezer berridatziko dena irakurri arte

core-community-tombstone-published-but-relays = Ezabatze-oharra argitaratu da, baina ez dago erreleetan

core-community-admin-rights-synced-device = Zure administratzaile-baimenak ez dira oraindik gailu honekin sinkronizatu; ireki berriro komunitatea eta saiatu berriz

core-community-founded-mid-action-epoch = Komunitatea birsortu egin da bitartean ({ $old } → { $new }); saiatu berriro

core-community-hold-community-staff-write = Ez daukazu komunitate hau kudeatzeko gakoa; oraindik ezin duzu inor administratzaile egin

core-community-held-staff-write-key = Komunitate hau kudeatzeko gakoa hondatuta dago; sinkronizatu berriro inor administratzaile egin aurretik

core-community-only-community-owner-grant = Komunitatearen jabeak bakarrik eman dezake @admin rola

core-community-only-community-owner-revoke = Komunitatearen jabeak bakarrik ken dezake @admin rola

core-community-managing-roles-needs-manage = Rolak kudeatzeko, “Kudeatu rolak” baimena behar da

core-community-role-current-state-could = Ezin izan da rol honen uneko egoera lortu; saiatu berriro erreleek erantzuten dutenean

core-community-holds-most-roles = Komunitate batek gehienez { $max } rol izan ditzake

core-community-there-no-room-beneath = Ez dago lekurik zure rolaren azpian beste bat sortzeko; aldatu rolen ordena lehenik

core-community-give-role-permissions-hold = Ezin diozu rol bati zuk ez duzun baimenik eman

core-community-only-edit-roles-beneath = Zure azpiko rolak bakarrik edita ditzakezu

core-community-role-channel-changed-once = Rola sortu ondoren, ezin da bere kanala aldatu

core-community-move-permissions-hold = Ezin duzu “{ $role }” mugitu: zuk ez dituzun baimenak ditu

core-community-still-uses-legacy-roster = Komunitate honek rol zaharrak erabiltzen ditu oraindik

core-community-roles-read-try-again = Ezin izan dira komunitatearen rolak irakurri; saiatu berriro

core-community-no-room-left-bottom = Ez dago lekurik behealdean; aldatu rolen ordena lehenik

core-community-only-move-roles-beneath = Zure azpiko rolak bakarrik mugi ditzakezu, eta zure azpian utzi behar dituzu

core-community-no-room-between-those-roles-move = Ez dago lekurik rol horien artean; mugitu aldameneko bat lehenik

core-community-moving-there-would-take = “{ $role }” hara mugituz gero, rol hori galduko lukete zuk berriro eman ezin diezun kideek

core-community-only-delete-roles-beneath = Zure azpiko rolak bakarrik ezaba ditzakezu

core-community-give-everyone-permissions-hold = Ezin diezu denei zuk ez duzun baimenik eman

core-community-only-channel-permissions-set = Kanalka, kanalei dagozkien baimenak bakarrik ezar daitezke

core-community-no-such-channel-category = Ez dago horrelako kanal edo kategoriarik

core-community-owner-holds-every-permission = Jabeak baimen guztiak ditu leku guztietan

core-community-only-set-permissions-hold = Zuk dituzun baimenak bakarrik ezar ditzakezu, zure azpiko rol eta kideentzat

core-community-syncing-swaps-permissions-set = Sinkronizatzeak zuk ezarri ezin dituzun baimenak aldatuko lituzke; eskatu ahal duen norbaiti

core-community-change-who-see-private = Ezin duzu aldatu nork ikus dezakeen kanal pribatu hau: zuk zeuk ere ez duzu sarbiderik.

core-community-device-hold-channel-key = Gailu honek ez du kanal horren gakoa

core-community-active-signer-account = Sinatzaile aktiboa ez da kontu honetakoa

core-community-roster-read-whole-no-key-delivered = Ezin izan da kideen zerrenda osorik irakurri; ez da gakorik banatu

core-community-only-owner-moves-community = Jabeak bakarrik alda dezake komunitatea rol berrietara

core-community-already-uses-new-roles = Komunitate honek rol berriak erabiltzen ditu dagoeneko

core-community-moves-new-roles-most = Rol berrietara aldatzeko, komunitateak gehienez { $max } kanal izan ditzake

core-community-too-many-roles-carry = Rol gehiegi daude denak eramateko

core-community-the-control-plane-couldn-t-be = Ezin izan da komunitatearen konfigurazioa osorik irakurri; ez da ezer aldatu

core-community-member-holds-permissions-their = Kide honek zuk ez dituzun baimenak ditu, eta ezin dira bere erabakiak gorde; eskatu baimen horiek dituen norbaiti

core-community-member-decided-more-than = Kide honek erregistro batean sartzen dena baino erabaki gehiago hartu ditu; ez da ezer aldatu

core-community-member-earlier-record-being = Erreleek ez dute kide honen aurreko erregistroa ematen; ez da ezer aldatu. Saiatu berriro pixka bat barru

core-community-only-owner-sets-owner = Jabearen rolak jabeak bakarrik ezar ditzake

core-community-owner-holds-roles-only = Jabeak rol berriekin bakarrik izan ditzake rolak

core-community-only-change-roles-members = Zure azpiko kideen rolak bakarrik alda ditzakezu

core-community-grant-beneath-own-role = Ezin duzu “{ $role }” eman: ez dago zure rolaren azpitik

core-community-remove-beneath-own-role = Ezin duzu “{ $role }” kendu: ez dago zure rolaren azpitik

core-community-member-holds-most-roles = Kide batek gehienez { $max } rol izan ditzake

core-community-give-opens-access-someone = Ezin duzu hau eman: { $what }. Zuk ikusi ezin duzuna irekiko luke: { $channels }. Eskatu sarbidea duen norbaiti, edo lortu sarbidea lehenik.

core-community-member-current-grant-could = Ezin izan dira kide honen uneko rolak lortu; saiatu berriro erreleek erantzuten dutenean

core-community-editing-banlist-needs-ban = Debekuen zerrenda editatzeko, “Debekatu kideak” baimena behar da

core-community-you-do-not-outrank-a-member = Debekatu nahi duzun kide bat ez dago zure azpitik

core-community-private-channel-details-sealed = Kanal pribatu honen xehetasunak gailu honek ez duen gako batekin zifratuta daude

core-community-history-read-full-try = Ezin izan da komunitate honen historia osorik irakurri; saiatu berriro une bat barru

core-move-relay-address = { $address } ez da errele baten helbidea

core-move-community-needs-least-one = Komunitateak gutxienez errele bat behar du

core-move-community-lists-most-relays = Komunitate batek gehienez { $max } errele izan ditzake

core-move-answer = { $relay } erreleak ez du erantzun

core-move-account-changed-during-move = Kontua aldatu egin da lekualdatzearen erdian

core-move-accept-which-concord-community = { $relay } erreleak ez du hau onartzen, eta Concord komunitateek behar dute: { $what }. Ez da ezer aldatu. Erreleak dio: { $error }

core-move-rate-limiting-check-relay = Erreleak mugatu egin du egiaztapena. Lanpetuta dagoenean onartutakoa galtzen duen errele batek komunitatearen mezuak galduko lituzke.

core-move-said-saved-test-but = { $relay } erreleak dio proba hau gorde duela, baina ez du itzultzen: { $what }. Ez da ezer aldatu.{ $load }

core-move-only-reached-over-device = { $relay } errelera { $kind } bidez bakarrik irits daiteke, eta gailu hau ez da orain { $kind } erabiltzen ari. Ezin izan da egiaztatu, eta ez da ezer aldatu.

core-move-checking = { $relay } egiaztatzen

core-move-checking-relays = { $count ->
    [one] Errele { $count } egiaztatzen
   *[other] { $count } errele egiaztatzen
}

core-move-copying-message-history-far = Mezuen historia kopiatzen ({ $count } orain arte)

core-move-refused-some-message-history = { $relay } erreleak mezuen historiaren zati bat baztertu du ({ $error })

core-move-catching-up-anything-posted = Bitartean idatzitakoa jasotzen

core-move-channel-histories-read-whole = { $count ->
    [one] Kanal baten historia ezin izan da osorik irakurri errele zaharretatik; baliteke mezu zahar batzuk berrietan falta izatea
   *[other] { $count } kanalen historia ezin izan da osorik irakurri errele zaharretatik; baliteke mezu zahar batzuk berrietan falta izatea
}

core-move-reading-community-from-relays = Komunitatea bere erreleetatik irakurtzen

core-move-none-relays-could-read = Ezin izan da errele batetik ere irakurri

core-move-read-end = { $relay } errelea ezin izan da amaieraraino irakurri

core-move-read-whole = Ezin izan da osorik irakurri

core-move-community-rules-read-full = Ezin izan dira komunitate honen arauak osorik irakurri ({ $error }); ez da ezer aldatu.

core-move-parts-community-history-read = { $count ->
    [one] Komunitatearen historiaren zati bat ezin izan da osorik irakurri errele zaharretatik
   *[other] Komunitatearen historiaren { $count } zati ezin izan dira osorik irakurri errele zaharretatik
}

core-move-copying-community-structure = Komunitatearen egitura kopiatzen

core-move-accept-all-community-events = { $relay } erreleak ez du komunitatearen eduki guztia onartu; ez da ezer aldatu. Erreleak dio: { $error }

core-move-confirming-holds = { $relay } erreleak dena duela egiaztatzen

core-move-accepted-community-events-but = { $relay } erreleak komunitatearen edukia onartu du, baina ez du dena itzultzen; ez da ezer aldatu.

core-move-announcing-move = Lekualdatzea iragartzen

core-move-community-no-longer-held = Jada ez zaude komunitate honetan

core-move-community-relays-changed-while = Komunitatearen erreleak aldatu egin dira lekualdatzearen erdian; ez da ezer iragarri. Saiatu berriro

core-move-none-current-relays-took = Oraingo errele batek ere ez du iragarpena onartu; kideek ez lukete aldaketaren berririk izango, eta ez da ezer aldatu ({ $error })

core-move-take-announcement = { $relay } erreleak ez du iragarpena onartu ({ $error })

core-move-updating-community-list = Zure komunitateen zerrenda eguneratzen

core-channel-join-calls-channel = Ezin zara kanal honetako deietan sartu

core-channel-only-channel-writers-post = Kanal honetan idazteko baimena dutenek bakarrik idatz dezakete hemen

core-crypto-account-changed-before-write = Kontua aldatu egin da gorde aurretik; bere gakoa jada ez dago desblokeatuta

core-crypto-decryption-failed-wrong-key = Ezin izan da deszifratu (gakoa okerra da edo datuak hondatuta daude)

core-crypto-account-key-derivation-from = Kontu hau Vector berriago batekin babestu zen; eguneratu desblokeatzeko

core-crypto-account-key-derivation-record = Kontu hau desblokeatzeko datuak hondatuta daude

core-crypto-account-encryption-changed-while = Kontuaren zifratzea aldatu egin da desblokeatu bitartean; sartu berriro PINa

core-crypto-incorrect-password = Pasahitz okerra

core-crypto-encryption-failed = Ezin izan da zifratu: { $error }

core-crypto-file-too-large-encrypt = Fitxategia handiegia da eranskin bakar gisa zifratzeko (64 GiB baino gehiago)

core-crypto-refusing-download-name-outside = Izen horrekin fitxategia deskarga-karpetatik kanpo gordeko litzateke; ez da deskargatu

core-crypto-file-changed-while-being = Fitxategia aldatu egin da bidaltzen ari zen bitartean. Erantsi berriro bidaltzeko.

core-delete-account-changed-before-deletion = Kontua aldatu egin da ezabatzea sinatu aurretik

core-emoji-pack-not-found-any = Paketea ez dago errele batean ere

core-emoji-equip-most-packs-remove = Gehienez { $max } pakete izan ditzakezu aktibo. Kendu bat beste bat gehitzeko.

core-emoji-pack-hold-most-emojis = Pakete batek gehienez { $max } emoji izan ditzake.

core-emoji-cannot-delete-pack-own = Ezin duzu zurea ez den pakete bat ezabatu

core-emoji-account-swapped-during-reorder = Kontua aldatu egin da ordenatu bitartean; ez da ezer aldatu

core-send-too-large-send-once = Handiegia da bidaltzeko: { $size } zifratu ondoren, eta erreleek gehienez 64 KB onartzen dituzte

core-send-read-file = Ezin izan da fitxategia irakurri: { $error }

core-send-upload-failed = Ezin izan da igo:

core-send-upload-failed-error = Ezin izan da igo: { $error }

core-send-no-relay-accepted-message = Errele batek ere ez du mezua onartu.

core-send-failed-send-dm-after = Ezin izan da mezu zuzena bidali { $max } saiakeraren ondoren (errele batek ere ez du onartu)

core-send-invalid-npub = Npub baliogabea: { $error }

core-i2p-service-port-i2p-sam = { $port } atakan dagoen zerbitzua ez da I2P SAM zubi bat.

core-i2p-sam-port = SAM { $version } · { $port } ataka

core-i2p-not-answering = Ez du erantzuten

core-i2p-building = Eraikitzen… { $seconds } s

core-i2p-off-i2p-only = Desaktibatuta (I2P bakarrik)

core-i2p-no-outproxy-answering = Irteerako proxy batek ere ez du erantzuten

core-i2p-through = { $name } bidez

core-i2p-not-used-yet = Oraindik erabili gabe

core-i2p-reach-i2p-router-127 = Ezin da zure I2P bideratzailearekin konektatu: 127.0.0.1:{ $port }.

core-i2p-router-open-session = Zure bideratzaileak ezin izan du saiorik ireki: { $error }

core-i2p-lost-i2p-session-reconnecting = I2P saioa galdu da. Berriro konektatzen.

core-i2p-refused-port = { $port } ataka baztertuta ({ $code })

core-i2p-busy = Lanpetuta ({ $code })

core-i2p-router-closed-session = Bideratzaileak saioa itxi du

core-i2p-router-closed-connection = Bideratzaileak konexioa itxi du

core-i2p-no-router-answered-port = Ez dago bideratzailerik { $port } atakan

core-i2p-found-router-sam = Bideratzaile bat aurkitu da. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Ez dago bideratzailerik ataka honetan.

core-i2p-port-sam-bridge = Ataka hau ez da SAM zubi bat.

core-i2p-router-asks-sam-username = Zure bideratzaileak SAM erabiltzaile-izena eta pasahitza eskatzen ditu.

core-i2p-router-turned-down-sam = Zure bideratzaileak SAM erabiltzaile-izena edo pasahitza baztertu du.

core-i2p-router-sam-too-old = Zure bideratzailearen SAM zaharregia da. Vector-ek 3.2 edo berriagoa behar du.

core-i2p-router-speaks-sam-vector = Zure bideratzaileak SAM { $version } erabiltzen du. Vector-ek 3.2 edo berriagoa behar du.

core-i2p-looking = Bilatzen…

core-i2p-tunnels = Tunelak

core-i2p-ready = Prest

core-i2p-waiting = Itxaroten…

core-image-svg-images-supported-use = SVG irudiak ez dira onartzen; erabili PNG, JPEG, GIF edo WebP

core-image-not-image-vector-read = Vector-ek ezin du irudi hau irakurri (PNG, JPEG, GIF edo WebP izan behar du)

core-image-read-strip-metadata = Ezin izan da { $format } irudi hau irakurri metadatuak kentzeko

core-image-x-too-many-pixels = Irudi honek { $width }x{ $height } pixel ditu: gehiegi berriro kodetzeko

core-image-brought-under-kb = Ezin da irudi hau { $size } KB baino txikiago egin

core-image-gif-declares-x-canvas = GIF honek { $width }x{ $height } pixel ditu; gehienez 4096x4096 izan ditzake

core-inbox-i2p-only-their-inbox = “I2P bakarrik” aktibatuta dago; horregatik, haren sarrera-erreleak desaktibatuta daude.

core-inbox-their-inbox-relays-only = Haren sarrera-erreleetara { $network } bidez bakarrik irits daiteke.

core-inbox-none-their-inbox-relays = Sare honetatik ezin da haren sarrera-errele bakar batera ere iritsi.

core-inbox-i2p-only-vector-find = “I2P bakarrik” aktibatuta dago; horregatik, Vector-ek ezin ditu haren sarrera-erreleak aurkitu.

core-inbox-vector-find-their-inbox = Vector-ek ezin ditu haren sarrera-erreleak aurkitu sare honetan.

core-app-dms-no-per-message = Mezu zuzenetan ezin da mezu bakoitzarentzat iraungitze-denbora bat jarri

core-app-only-own-author-withdraw = Erreakzio bat jarri duenak bakarrik ken dezake

core-app-empty-image-file = Irudi-fitxategia hutsik dago

core-app-no-blossom-servers-configured = Ez dago Blossom zerbitzaririk konfiguratuta

core-app-not-vector-invite-link = Hori ez da Vector gonbidapen-esteka bat

core-app-community-been-dissolved-invite = Komunitate hau desegin egin da; gonbidapena kendu da

core-app-npub-hex-pubkey = { $bot } ez da npub bat, ezta gako publiko hamaseitar bat ere

core-app-empty-file = Fitxategia hutsik dago

core-app-community-been-dissolved = Komunitate hau desegin egin da

core-app-reacted-message-not-found = Ez da aurkitu erreakzioa duen mezua

core-app-message-not-found-already = Ez da mezua aurkitu (ezabatuta egongo da?)

core-app-no-such-channel-community = Komunitate honetan ez dago horrelako kanalik

core-app-private-channel-no-key = Kanal pribatu honek ez du gakorik oraindik (gako berriaren zain)

core-app-moderation-tools-require-concord = Moderazio-tresnek Concord v2 komunitate bat behar dute

core-app-policies-require-concord-v2 = Politikek Concord v2 komunitate bat behar dute

core-app-policy-exceeds-maximum-document = Politika handiegia da

core-app-none-relays-answered = Zure errele batek ere ez du erantzun

core-app-founding-requires-concord-v2 = Komunitatea birsortzeko, Concord v2 bertsioa behar da

core-app-kicking-requires-concord-v2 = Kideak kanporatzeko, Concord v2 komunitate bat behar da

core-app-pins-only-available-concord = Mezuak finkatzeko, Concord v2 komunitate bat behar da

core-app-message-not-pinned = Mezu hori ez dago finkatuta

core-app-pin-carries-no-attachment = Finkatutako mezu honek ez du eranskinik

core-app-roles-need-concord-v2 = Rolek Concord v2 komunitate bat behar dute

core-app-new-roles-channel-access = Rol berriekin, kanalaren sarbidea kanalean bertan ezartzen da

core-app-needs-concord-v2-community = Honek Concord v2 komunitate bat behar du

core-app-rescuing-requires-concord-v2 = Kideak berreskuratzeko, Concord v2 komunitate bat behar da

core-app-community-image-url-refused = Komunitatearen irudiaren URLa baztertu da: { $error }

core-app-community-image-too-large = Komunitatearen irudia handiegia da

core-app-community-image-failed-integrity = Komunitatearen irudia hondatuta edo aldatuta dago

core-app-relay-address = { $relay } ez da errele baten helbidea

core-app-voice-relay-https-address = { $relay }: ahots-erreleen helbideek https:// izan behar dute hasieran

core-app-most-voice-relays = Gehienez { $max } ahots-errele

core-app-join-leave-messages-go = Sarrera- eta irteera-mezuek testu-kanal batera joan behar dute

core-app-new-members-start-public = Kide berriek testu- edo foro-kanal publiko batean hasi behar dute

core-app-send-uncompressed-share = { $error }; bidali konprimitu gabe, dagoen bezala partekatzeko

core-app-invalid-nsec = Nsec baliogabea: { $error }

core-media-file-changed-while-being = Fitxategia aldatu egin da mugitzen ari zen bitartean

core-media-keep-file = Ezin izan da fitxategia gorde: { $error }

core-net-only-http-urls-allowed = HTTP(S) URLak bakarrik onartzen dira

core-net-private-internal-ip-addresses = Ez da IP helbide pribatu edo barnekorik onartzen

core-net-local-hostnames-not-allowed = Ez da ostalari-izen lokalik onartzen

core-net-vector-open-local-proxy = Vector-ek ezin izan du bere proxy lokala ireki.

core-net-network-changed = Sarea aldatu egin da.

core-embed-not-post-article-video = Hori ez da argitalpen, artikulu edo bideo baten erreferentzia

core-embed-not-found-any-relay = Ez dago errele batean ere

core-embed-repost-say-what-reposted = Partekatze honek ez du esaten zer partekatu duen

core-embed-reposted-post-wasn-found = Ez da aurkitu partekatutako argitalpena

core-embed-unsupported-nostr-event-kind = Vector-ek ez du Nostr gertaera mota hau onartzen ({ $kind } mota)

core-notify-sent-message = Mezu bat bidali du

core-notify-sent-you-a-message = Mezu bat bidali dizu

core-notify-new-message = Mezu berria

core-notify-received-message = Mezu bat jaso duzu

core-pins-pin-up-chats-unpin = Gehienez { $max } txat finka ditzakezu; desfinkatu bat lehenik

core-pins-chat-not-pinned = Txat hori ez dago finkatuta

core-profile-relays-one-vector-read = Vector-ek ezin du erreleetan duzun profila irakurri; dagoen bezala utzi da

core-profile-find-profile-relays = Ezin izan da zure profila aurkitu zure erreleetan

core-profile-read-profile-from-relays = Ezin izan da zure profila irakurri zure erreleetatik

core-rail-arranged-newer-version-vector = Alboko barra hau Vector berriago batekin antolatu da

core-rail-holds-most-folders = Alboko barran gehienez { $max } karpeta sartzen dira

core-rail-no-such-folder = Ez dago horrelako karpetarik

core-rail-no-such-row = Ez dago horrelako errenkadarik

core-rail-no-such-community = Ez dago horrelako komunitaterik

core-download-file-exceeds-maximum-download = Fitxategia handiegia da deskargatzeko

core-download-cancelled = Deskarga bertan behera utzita

core-download-failed-prepare-download = Ezin izan da deskarga prestatu

core-download-failed-save-download = Ezin izan da deskarga gorde

core-expiry-message-already-expired = Mezu hori iraungita dago

core-signer-network-changed-try-again = Sarea aldatu egin da. Saiatu berriro.

core-signer-connected-yet = Zure sinatzailea oraindik ez dago konektatuta.

core-signer-invalid-bunker-url = Bunker URL baliogabea: { $error }

core-start-pinned = Hori ezin da finkatu

core-start-pins-were-arranged-newer = Finkatutakoak Vector berriago batekin antolatu ziren; eguneratu aldatzeko

core-start-holds-up-pins = Menu nagusian gehienez { $max } elementu finka ditzakezu

core-sync-archive-full-chats = Artxiboa beteta dago ({ $max } txat)

core-sync-still-syncing-settings-try = Zure ezarpenak sinkronizatzen ari dira oraindik; saiatu berriro une bat barru

core-sync-list-full-would-no = Zerrenda beteta dago: ez da gehiago sartzen

core-tor-exit-timed-out-reaching = Tor-en irteera-nodoak ez du zerbitzari honen erantzunik jaso garaiz.

core-tor-timed-out-building-path = Tor-ek denbora gehiegi behar izan du bidea eraikitzeko. Saiatu berriro.

core-tor-server-refused-connection-from = Zerbitzari honek Tor bidezko konexioa baztertu du.

core-tor-no-tor-exit-allows = Tor-en irteera-nodo batek ere ez du ataka hau onartzen.

core-tor-exit-find-server = Tor-en irteera-nodoak ezin izan du zerbitzaria aurkitu.

core-tor-exit-reach-server = Tor-en irteera-nodoak ezin izan du zerbitzariarekin konektatu.

core-tor-server-closed-connection = Zerbitzari honek konexioa itxi du.

core-tor-relays-busy-try-again = Tor-en erreleak lanpetuta daude. Saiatu berriro.

core-tor-onion-service-found = Ezin da onion zerbitzu hau aurkitu.

core-tor-onion-service-online-right = Onion zerbitzu hau ez dago orain konektatuta.

core-tor-reach-onion-service = Ezin izan da onion zerbitzu honekin konektatu.

core-tor-onion-service-answered-incorrectly = Onion zerbitzu honek erantzun okerra eman du.

core-tor-onion-service-needs-key = Onion zerbitzu honek Vector-ek ez duen gako bat behar du.

core-tor-onion-address-valid = Onion helbide hori ez da baliozkoa.

core-tor-reach-server = Tor-ek ezin izan du zerbitzari honekin konektatu.

core-tor-needs-data-directories = Tor-ek bere datu-karpetak behar ditu.

core-tor-timed-out-after = Tor-ek ez du erantzun { $seconds } segundotan.

core-tor-closed-connection = Tor-ek konexioa itxi du.

core-tor-program-port-tor = Ataka honetan dagoen programa ez da Tor.

core-tor-refused-vector-connection = Tor-ek Vector-en konexioa baztertu du.

core-tor-answered-incorrectly = Tor-ek erantzun okerra eman du.

core-tor-exit-policy-refused-connection = Tor-en irteera-nodoaren arauek konexio hau baztertu dute.

core-tor-exit-reach-server-network = Tor-en irteera-nodoak ezin izan du zerbitzari honen sarearekin konektatu.

core-tor-onion-service-descriptor-invalid = Onion zerbitzu honen deskribatzailea ez da baliozkoa.

core-tor-waiting-tor-port-open = Tor-en zain { $port } atakan. Ireki Tor Browser edo abiarazi tor.

core-tor-waiting-tor-open-tor = Tor-en zain. Ireki Tor Browser edo abiarazi tor.

core-tor-vector-built-without-tor = Vector-en bertsio honek ez du `tor` eginbidea.

core-tor-install-via-brew-install = Instalatzeko: `brew install obfs4proxy`.

core-tor-install-via-apt-install = Instalatzeko: `apt install obfs4proxy` (edo zure banaketaren pakete-kudeatzailea).

core-tor-download-obfs4proxy-exe-from = Deskargatu `obfs4proxy.exe` torproject.org gunetik eta gehitu PATH aldagaiari.

core-tor-obfs4-supported-android-yet = Obfs4 oraindik ez dabil Android-en.

core-tor-install-obfs4proxy-platform-add = Instalatu zure plataformarako `obfs4proxy` eta gehitu PATH aldagaiari.

core-tor-obfs4-bridges-configured-but = Obfs4 zubiak konfiguratuta daude, baina ez da `obfs4proxy` (edo `lyrebird`) aurkitu. { $hint }

core-tor-not-running = Tor ez dago martxan

core-transfer-code-look-right-number = Kode hori ez da zuzena. Zenbaki bat eta hiru hitz izan behar ditu; adibidez, 7-orbit-lemon-stage.

core-transfer-one-code-words-check = “{ $word }” ez da kodeko hitzetako bat. Begiratu ondo idatzita dagoen.

core-transfer-account-no-key-device = Kontu honek ez du mugitzeko gakorik gailu honetan

core-transfer-newer-transfer-replaced-one = Transferentzia berriago batek honen lekua hartu du

core-transfer-no-transfer-running = Ez dago transferentziarik martxan

core-transfer-codes-match-check-code = Kodeak ez datoz bat. Egiaztatu kodea eta saiatu berriro.

core-transfer-another-device-tried-use = Beste gailu bat kode hau erabiltzen saiatu da, eta transferentzia gelditu egin da. Hasi berriro kode berri batekin.

core-transfer-both-devices-signed-new = Bi gailuek dute saioa hasita. Gailu berrian, aukeratu “Hasi saioa beste gailu batekin” saioa hasteko pantailan.

core-transfer-neither-device-signed-signed = Bi gailuetako batek ere ez du saiorik hasita. Saioa hasita duen gailuan, ireki Ezarpenak eta aukeratu “Hasi saioa beste gailu batean”.

core-transfer-other-device-running-different = Beste gailuak Vector-en beste bertsio bat du. Eguneratu biak eta saiatu berriro.

core-transfer-declined-other-device = Transferentzia baztertu egin da beste gailuan.

core-transfer-account-arrive-intact-nothing = Kontua ez da osorik iritsi, eta ez da ezer gorde. Saiatu berriro.

core-transfer-number-entered-wrong-too = Zenbakia gaizki sartu da gehiegitan. Hasi berriro.

core-transfer-something-went-wrong-between = Zerbaitek huts egin du bi gailuen artean. Saiatu berriro.

core-transfer-both-devices-same-side = Bi gailuak transferentziaren alde berean daude. Batek saioa hasita izan behar du, eta besteak ez.

core-transfer-the-number-was-entered-wrong-too = Zenbakia gaizki sartu da gehiegitan beste gailuan. Hasi berriro.

core-transfer-other-device-stopped-waiting = Beste gailuak itxaroteari utzi dio. Hasi berriro.

core-transfer-cancelled-other-device = Transferentzia bertan behera utzi da beste gailuan.

core-transfer-lost-connection-relays-check = Erreleekiko konexioa galdu da. Egiaztatu konexioa eta gailuaren ordua.

core-transfer-nothing-happened-while-transfer = Denbora luzez ez da ezer gertatu, eta transferentzia gelditu egin da. Prest zaudenean, hasi berriro.

core-transfer-code-expired-start-again = Kodea iraungita dago. Hasi berriro beste bat lortzeko.

core-transfer-reach-relays-check-connection = Ezin izan da erreleekin konektatu. Egiaztatu konexioa eta saiatu berriro.

core-network-valid-server-address = Zerbitzari-helbide hori ez da baliozkoa.

core-network-enter-b32-i2p-address = Idatzi .b32.i2p helbide bat.

core-network-enter-onion-address = Idatzi .onion helbide bat.

core-network-addresses-supported-yet = Oraindik ezin da mota honetako helbiderik erabili: { $kind }.

core-network-already-running = Badago sare bat martxan dagoeneko.

core-network-add-up-8-outproxies = Gehienez 8 irteerako proxy gehi ditzakezu.

core-network-enter-name-up-32 = Idatzi izen bat, gehienez 32 karakterekoa.

core-network-enter-b32-i2p-i2p = Idatzi .b32.i2p edo .i2p helbide bat.

core-network-outproxy-already-list = Irteerako proxy hau zerrendan dago dagoeneko.

core-network-keep-one-outproxy-turn = Utzi irteerako proxy bat aktibatuta, edo aktibatu “I2P bakarrik”.

core-network-save-applies-until-vector = Ezin izan da gorde. Vector berrabiarazi arte bakarrik balioko du.


core-network-vector-still-connecting = Vector oraindik konektatzen ari da.

core-network-still-connecting = { $network } oraindik konektatzen ari da.

core-network-cant-reach-tor = Ezin da Tor-ekin konektatu: 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = I2P izen hau ez dago zure bideratzailearen helbide-liburuan. Erabili bere .b32.i2p helbidea.

core-network-i2p-address-online-right = I2P helbide hau ez dago orain konektatuta.

core-network-outproxy-reach-server = { $name } irteerako proxyak ezin izan du zerbitzari honekin konektatu.

core-network-no-outproxy-here-allows = Hemengo irteerako proxy batek ere ez du { $port } ataka onartzen.

core-network-timed-out = Denbora agortu da.

core-network-use-wss-ws-i2p = Erabili wss://, edo ws:// helbidea .i2p edo .onion bada.

core-network-relay-url-must-include = Errelearen URLari zerbitzariaren helbidea falta zaio

core-network-server-only-reachable-over = Zerbitzari honetara { $network } bidez bakarrik irits daiteke.

core-network-vector-reach-addresses-yet = Vector-ek oraindik ezin du { $network } helbideekin konektatu.

core-network-i2p-only-server-off = “I2P bakarrik” aktibatuta dago; horregatik, zerbitzari hau desaktibatuta dago.

core-network-i2p-reach-bare-ip = I2P ezin da IP helbide huts batekin konektatu.

core-network-local-addresses-reachable-over = Helbide lokaletara ezin da I2P bidez iritsi.

core-network-blocked = Blokeatuta: { $detail }

core-network-inside = { $network } barruan

core-network-through-onion-address = Bere onion helbidearen bidez
core-network-through-i2p-address = Bere I2P helbidearen bidez

core-network-through-tor = Tor bidez

core-network-through-outproxy = { $name } irteerako proxyaren bidez

core-network-through-an-outproxy = Irteerako proxy baten bidez

core-network-build-include = Vector-en bertsio honek ez du { $network } onartzen.

core-network-look-up-i2p-only = “I2P bakarrik” aktibatuta dagoenean ezin da bilatu.

core-network-relay-no-onion-address = Errele honek ez du onion helbiderik iragartzen.
core-network-relay-no-i2p-address = Errele honek ez du I2P helbiderik iragartzen.

core-network-relay-onion-address = Errele honek onion helbide bat iragartzen du.
core-network-relay-i2p-address = Errele honek I2P helbide bat iragartzen du.

core-network-checked-serves = Egiaztatuta: { $host } zerbitzariarena da.

core-network-address-serve-vector-use = Helbide hau ez da { $host } zerbitzariarena. Vector-ek ez du erabiliko.

core-network-connect-check-address = Konektatu { $network } sarera helbide hau egiaztatzeko.

core-network-server-no-onion-address = Zerbitzari honek oraindik ez du onion helbiderik.
core-network-server-no-i2p-address = Zerbitzari honek oraindik ez du I2P helbiderik.

core-network-cancelled = Bertan behera utzita.

core-wallpaper-image-too-large-mb = Irudia handiegia da ({ $size } MB). Horma-paperek gehienez { $max } MB izan ditzakete.

core-wallpaper-wallpapers-must-image-files = Horma-paperak irudi-fitxategia izan behar du.

core-wallpaper-svg-too-complex-use = SVG hori konplexuegia da horma-paper gisa erabiltzeko.

core-wallpaper-no-wallpaper-preview-publish = Ez dago horma-paperik argitaratzeko. Aukeratu irudi bat lehenik.

core-wallpaper-upload-failed = Ezin izan da horma-papera igo: { $error }

core-wallpaper-send-wallpaper-check-relays = Ezin izan da horma-papera bidali. Egiaztatu zuk eta zure kontaktuak partekatzen dituzuen erreleak eskuragarri daudela, eta saiatu berriro. ({ $error })

core-wallpaper-download-failed = Ezin izan da horma-papera deskargatu: { $error }

core-wallpaper-remove-wallpaper-check-relays = Ezin izan da horma-papera kendu. Egiaztatu zuk eta zure kontaktuak partekatzen dituzuen erreleak eskuragarri daudela, eta saiatu berriro. ({ $error })

core-permission-read-clipboard = Irakurri arbela

core-permission-write-clipboard = Idatzi arbelean

core-permission-autoplay-media = Erreprodukzio automatikoa

core-permission-screen-capture = Pantaila-kaptura

core-permission-midi-devices = MIDI gailuak

core-permission-keep-screen = Mantendu pantaila piztuta

core-permission-speaker-selection = Bozgorailuaren aukeraketa

core-permission-light-sensor = Argi-sentsorea

core-permission-access-microphone-voice-chat = Erabili mikrofonoa ahots-txatetarako edo grabatzeko

core-permission-access-camera-video-calls = Erabili kamera bideo-deietarako edo argazkietarako

core-permission-access-device-location = Jakin gailua non dagoen

core-permission-read-text-from-clipboard = Irakurri arbeleko testua

core-permission-copy-text-clipboard = Kopiatu testua arbelera

core-permission-enter-fullscreen-mode = Jarri pantaila osoan

core-permission-automatically-play-audio-video = Erreproduzitu audioa eta bideoa automatikoki

core-permission-capture-screen-window = Kapturatu pantaila edo leiho bat

core-permission-connect-midi-instruments-controllers = Konektatu MIDI tresnetara eta kontrolagailuetara

core-permission-play-video-floating-window = Erreproduzitu bideoa leiho flotatzaile batean

core-permission-prevent-screen-from-sleeping = Ez utzi pantaila itzaltzen

core-permission-choose-which-speaker-use = Aukeratu zein bozgorailutan entzun audioa

core-permission-detect-device-acceleration-movement = Detektatu gailuaren azelerazioa eta mugimendua

core-permission-detect-device-rotation-orientation = Detektatu gailuaren biraketa eta orientazioa

core-permission-access-compass-magnetic-field = Irakurri iparrorratzaren eta eremu magnetikoaren datuak

core-permission-detect-ambient-light-levels = Detektatu inguruko argia

core-permission-connect-bluetooth-devices = Konektatu Bluetooth gailuetara

core-permission-camera = Kamera

core-permission-location = Kokapena

core-permission-fullscreen = Pantaila osoa

core-permission-accelerometer = Azelerometroa

core-permission-gyroscope = Giroskopioa

core-permission-magnetometer = Magnetometroa

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Argitaratutako aplikazio baten IDa ezin da aldatu

core-miniapp-only-publisher-edit-listing = Argitaratu duenak bakarrik edita dezake

core-miniapp-realtime-unavailable = Denbora errealeko konexioa ez dago erabilgarri: { $error }

core-miniapp-not-community-channel = Hori ez da komunitate bateko kanala

core-miniapp-invalid-mini-app = Mini App baliogabea: { $error }

core-miniapp-invalid-manifest-too-large = Manifestua baliogabea da: handiegia da

core-miniapp-invalid-manifest = Manifestua baliogabea da: { $error }

core-search-prepare-failed = Ezin izan da bilaketa prestatu: { $error }

core-search-query-failed = Ezin izan da bilatu: { $error }
core-signer-not-answering = Sinatzaileak ez du erantzuten. Egiaztatu irekita eta konektatuta dagoela.
core-signer-undecided = Sinatzaileak ez du garaiz erantzunik jaso. Onartu eskaera bertan, eta saiatu berriro.
core-signer-relays-unreachable = Ezin izan da sinatzailearen erreleetako batera ere konektatu. Egiaztatu zure konexioa.
core-signer-declined = Sinatzaileak uko egin dio.
core-signer-dismissed = Sinatzailea erantzun aurretik itxi da.
core-signer-needs-foreground = Sinatzaileak zure onarpena behar du. Ireki Vector eta saiatu berriro.
core-signer-missing = Sinadura-aplikazioa ez dago instalatuta jada. Instalatu berriro, eta saiatu berriz.
