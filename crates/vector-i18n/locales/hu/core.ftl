### hu: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = A feltöltés elakadt: a szerver ({ $server }) { $seconds } mp óta nem fogad adatot (elküldve: { $sent } / { $total } bájt)

core-upload-stalled-received-all-bytes = A feltöltés elakadt: a szerver ({ $server }) megkapta a teljes fájlt ({ $total } bájt), de { $seconds } mp alatt sem válaszolt

core-upload-request-failed = Nem sikerült feltölteni: { $error }

core-upload-no-upload-attempts-were = A feltöltés el sem indult

core-upload-accepted-upload-but-blob = A szerver ({ $server }) elfogadta a fájlt, de nem lehet letölteni róla

core-upload-no-media-server-configured = Nincs beállítva médiaszerver.

core-upload-accept-files = Ez a szerver nem fogad { $kind } fájlokat: { $host }.

core-upload-refused-files-before = Ez a szerver korábban már visszautasított ekkora ({ $size }) fájlt: { $host }.

core-upload-today-upload-allowance-used = Elfogyott a mai feltöltési kereted ({ $limit }) ezen a szerveren: { $host }. Eddig feltöltve: { $used }. A keret éjfélkor (UTC) újraindul.

core-upload-today-s-upload-allowance-on-is = Elfogyott a mai feltöltési kereted ezen a szerveren: { $host }. A keret éjfélkor (UTC) újraindul.

core-upload-storage-full-delete-some = Megtelt a tárhelyed ezen a szerveren: { $host } ({ $used } / { $limit }). Törölj róla néhány fájlt, vagy használj másik szervert.

core-upload-storage-full = Megtelt a tárhelyed ezen a szerveren: { $host }.

core-upload-allows-files-up-account = A fiókoddal legfeljebb { $limit } méretű fájlt tölthetsz fel ide: { $host }.

core-upload-accept-file-large = Ez a szerver nem fogad ekkora fájlt: { $host }.

core-upload-accept-kind-file = Ez a szerver nem fogad ilyen fájlt: { $host }.

core-upload-only-takes-uploads-from = Ez a szerver csak olyan Vector-fiókoktól fogad fájlt, amelyeket ismer: { $host }. { $detail }

core-upload-rate-limiting-try-again = Túl sok kérést küldtél ennek a szervernek: { $host }. Próbáld újra { $seconds } mp múlva.

core-upload-is-rate-limiting-you-try-again = Túl sok kérést küldtél ennek a szervernek: { $host }. Próbáld újra egy kicsit később.

core-upload-out-space = Megtelt ez a szerver: { $host }.

core-upload-blocked-file = Ez a szerver letiltotta ezt a fájlt: { $host }.

core-upload-vector-checking-time-relays = A Vector éppen a reléktől kérdezi le a pontos időt, próbáld újra egy kicsit később.

core-upload-turn-decentralised-clock-settings = Kapcsold be a Beállításokban a „Decentralizált óra” lehetőséget, vagy állítsd az eszköz óráját automatikusra.

core-upload-rejected-upload-signature-timestamp = A szerver ({ $host }) nem fogadta el a feltöltés időbélyegét. Lehet, hogy rosszul jár az eszköz órája.

core-upload-rejected-upload-authorization = A szerver ({ $host }) elutasította a feltöltési engedélyt ({ $detail }).

core-upload-hit-internal-error = Belső hiba történt ezen a szerveren: { $host }.

core-upload-refused-vector-upload-signature = A szerver ({ $host }) nem fogadta el a Vector aláírását ({ $detail }).

core-upload-having-trouble-http = Gond van ezzel a szerverrel: { $host } (HTTP { $status }).

core-upload-request-failed-short = Nem sikerült feltölteni

core-upload-cancelled = Feltöltés megszakítva

core-upload-stalled = A feltöltés elakadt

core-upload-stopped-accepting-file-mid = A szerver ({ $host }) a feltöltés közben leállt a fájl fogadásával.

core-upload-could-not-reached = Nem érhető el ez a szerver: { $host }.

core-upload-altered-file-instead-storing = A szerver ({ $host }) módosította a fájlt, ahelyett hogy eltárolta volna.

core-upload-no-media-server-is-configured-add = Nincs beállítva médiaszerver. Itt adhatsz hozzá: Beállítások → Hálózat.

core-upload-no-media-server-accepted = Egyik médiaszerver sem fogadta el a fájlt:

core-upload-i2p-only-media-servers = A „Csak I2P” be van kapcsolva, ezért a médiaszervereid most nem használhatók.

core-upload-take-uploads-from-account = Ez a szerver nem fogad feltöltést ettől a fióktól: { $host }.

core-upload-allows-files-up = Erre a szerverre legfeljebb { $bytes } méretű fájlt tölthetsz fel: { $host }.

core-upload-invalid-server-url = Érvénytelen szerver-URL: { $error }

core-upload-clock-slow = A szerver ({ $host }) szerint az eszköz órája késik, az eltérés kb. { $span }. { $hint }

core-upload-clock-fast = A szerver ({ $host }) szerint az eszköz órája siet, az eltérés kb. { $span }. { $hint }

core-span-seconds = { $count ->
    [one] { $count } másodperc
   *[other] { $count } másodperc
}

core-span-minutes = { $count ->
    [one] { $count } perc
   *[other] { $count } perc
}

core-span-hours = { $count ->
    [one] { $count } óra
   *[other] { $count } óra
}

core-span-days = { $count ->
    [one] { $count } nap
   *[other] { $count } nap
}

core-media-server-url-cannot-empty = Adj meg egy URL-t

core-media-server-url-must-use-https = Az URL-nek https:// vagy http:// előtaggal kell kezdődnie

core-media-server-url-must-include-host = Az URL-ből hiányzik a szerver neve

core-media-server-invalid-url = Érvénytelen URL: { $error }

core-reaction-message-reached-reaction-limit = Erre az üzenetre már nem fér több reakció

core-reaction-used-all-new-reactions = Erre az üzenetre már nem adhatsz több új reakciót

core-call-calls-not-available = A hívások nem érhetők el

core-call-voice-available-platform-yet = Ezen a platformon még nincs hanghívás

core-call-not-available-platform = Ezen a platformon nem érhető el

core-call-not-valid-npub = Ez nem érvényes npub

core-call-leave-voice-channel-first = Előbb lépj ki a hangcsatornából

core-call-already-call = Már hívásban vagy

core-call-no-incoming-call-accept = Nincs bejövő hívás, amelyet fogadhatnál

core-call-no-call = Nincs hívás

core-call-they-cannot-receive-video = A másik fél nem tud videót fogadni
core-call-their-vector-cannot-play = A másik fél Vector-verziója nem tudja lejátszani a videódat. Egy újabb már igen.

core-call-screen-recording-off-vector = A Rendszerbeállításokban a Vectornak nincs engedélyezve a képernyőfelvétel

core-voice-not-call = Nem vagy ebben a hívásban

core-voice-unavailable = A hang nem érhető el: { $error }

core-voice-end-call-first = Előbb fejezd be a hívásodat

core-voice-channel = Ez nem hangcsatorna

core-voice-channel-key-hasn-arrived = Ennek a csatornának a kulcsa még nem érkezett meg

core-voice-connect-channel = Nem csatlakozhatsz ehhez a csatornához

core-voice-share-video-channel = Ebben a csatornában nem oszthatsz meg videót

core-voice-not-in-that-call = Nem vagy abban a hívásban

core-voice-moderator-muted-call = Egy moderátor elnémított ebben a hívásban

core-voice-moderator-deafened-call = Egy moderátor süketített ebben a hívásban

core-voice-video-ready-call-yet = Ebben a hívásban még nem használható a videó

core-voice-they-share-video-here = Itt nem oszthat meg videót

core-voice-no-such-channel = Nincs ilyen csatorna

core-preset-one-message = { $count ->
    [one] { $count } találat
   *[other] { $count } találat
} egy üzenetben

core-preset-window = { $count ->
    [one] { $count } találat
   *[other] { $count } találat
} az időablakban

core-preset-trips = Riasztási küszöb: { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] { $count } szó
   *[other] { $count } szó
} van a listán. Csak teljes szóra illeszkednek, hacsak nem teszed őket * közé.

core-preset-link-domains = Linkek domainjei

core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } domain
   *[other] { $count } domain
} letiltva, az aldomainekkel együtt.

core-preset-same-message-repeated = Ismétlődő üzenet

core-preset-one-account-posting-same = Egy fiók újra meg újra ugyanazt küldi { $minutes ->
    [one] { $minutes } percen
   *[other] { $minutes } percen
} belül. A kis- és nagybetű, az írásjelek és a számok nem számítanak, hiába változtatja őket.

core-preset-one-account-posting-the-same-thing = Egy fiók újra meg újra ugyanazt küldi. A kis- és nagybetű, az írásjelek és a számok nem számítanak, hiába változtatja őket.

core-preset-posting-too-fast = Túl gyors üzenetküldés

core-preset-one-account-messages-counted = Egy fiók összes üzenete bármely { $seconds ->
    [one] { $seconds } másodpercben
   *[other] { $seconds } másodpercben
}, a tartalmuktól függetlenül.

core-preset-mass-tagging = Tömeges megemlítés

core-preset-how-many-distinct-people = Hány KÜLÖNBÖZŐ embert említ meg egy üzenet. Ha valakit többször is megemlít, az is csak egynek számít.

core-preset-many-accounts-one-line = Sok fiók, egy szöveg

core-preset-more-separate-accounts-posting = Legalább { $count } különböző fiók küldi egyszerre ugyanazt a szöveget. Így néz ki egy raid.

core-preset-join-flood = Tömeges belépés

core-preset-more-joins-within-minutes = Legalább { $count } belépés { $minutes ->
    [one] { $minutes } percen
   *[other] { $minutes } percen
} belül.

core-preset-new-account = Új fiók

core-preset-joined-less-than-hours = Kevesebb mint { $hours ->
    [one] { $hours } órája
   *[other] { $hours } órája
} lépett be.

core-preset-barely-posted = Alig írt valamit

core-preset-posted-most = Legfeljebb { $count ->
    [one] { $count } üzenetet
   *[other] { $count } üzenetet
} küldött.

core-preset-someone-posts-word-from = Valaki leír egy szót a listádról.

core-preset-words-catch = Figyelt szavak

core-preset-one-per-line-use = Soronként egy. A *szó* alak hosszabb szavak belsejében is keres.

core-preset-someone-posts-link-domain = Valaki olyan linket küld, amelynek a domainje a listádon van.

core-preset-domains-block = Letiltandó domainek

core-preset-one-per-line-matches = Soronként egy. Az aldomainekre is vonatkozik.

core-preset-one-account-posting-same-thing-over-over = Egy fiók fél órán belül újra meg újra ugyanazt küldi. A kis- és nagybetű, az írásjelek és a számok nem számítanak, hiába változtatja őket.

core-preset-one-message-naming-crowd = Egyetlen üzenet, amely egy egész tömeget említ meg. A különböző embereket számolja: ha valakit hússzor említenek meg, az egy ember. Idegesítő, de nem raid.

core-preset-one-account-posting-faster = Egy fiók gyorsabban küldi az üzeneteket, mint ahogy egy ember gépelni tud, bármit is ír. Elkapja azt a spammert is, aki mindig épp csak annyit változtat a szövegen, hogy másnak tűnjön.

core-preset-over-how-many-seconds = Hány másodpercen belül

core-preset-span-counts-within-10 = Ezen az időtartamon belül számol. A 10 a hirtelen hullámot kapja el, a 60 a tartós áradatot.

core-preset-separate-accounts-posting-same = Különböző fiókok egyszerre ugyanazt a szöveget küldik. Így néz ki egy raid.

core-preset-vector-defaults = A Vector alapszabályai

core-preset-raid-detection-running-here = Raidek észlelése, ez itt már most is fut. Nyisd meg, ha látni szeretnéd az összes szabályt, vagy ments belőle saját változatot.

core-preset-swarm-fresh-accounts-posting = Egy rakás friss fiók ugyanazt a szöveget küldi

core-preset-built-anti-raid-policy = Beépített raid elleni szabályzat: magától észleli a raideket, és a gyanúsítottak listájával együtt szól, hogy gyorsan léphess.

core-preset-what-these-rules-do = Mit csinálnak ezek a szabályok?

core-preset-every-rule-runs-here = Az összes itt futó szabály, sorrendben.

core-preset-how-much-takes-trip = Mennyi kell ahhoz, hogy egy szabály jelezzen, és mennyire biztos az eredmény.

core-preset-scam-links = Csaló linkek

core-preset-blocks-link-shorteners-redirectors = Letiltja a linkrövidítőket és átirányítókat, amelyek mögé a csalások bújnak.

core-preset-claim-airdrop-bit-ly = Itt az airdropod: bit.ly/…

core-preset-only-catches-shorteners-bundled = Csak a mellékelt lista rövidítőit és az általad hozzáadott domaineket kapja el.

core-preset-also-block-these-domains = További letiltott domainek

core-preset-one-per-line-bundled = Soronként egy. A mellékelt rövidítőlista mindig benne van.

core-preset-never-flag-these-domains = Mindig engedélyezett domainek

core-preset-own-links-docs-anything = A saját linkjeid, dokumentumaid, bármi, amiben megbízol.

core-preset-no-spam = Spamszűrő

core-preset-same-message-over-over = Ugyanaz az üzenet újra meg újra, egy vagy több fióktól.

core-preset-same-pitch-twelve-times = Ugyanaz a reklámszöveg tizenkétszer

core-preset-counts-shapes-not-words = A mintát nézi, nem a szavakat: hiába változtatja a spammer a betűket, az írásjeleket vagy a számokat.

core-preset-word-filter = Szószűrő

core-preset-any-list-words-choose = Tetszőleges szólista, csatornánkénti kivételekkel.

core-preset-spoilers-slurs-scam-phrase = Spoilerek, sértő szavak vagy egy csaló szöveg

core-preset-whole-words-default-filtering = Alapból csak a teljes szót nézi: ha az „art” szót szűröd, a „start” nem akad fenn.

core-preset-allowed-these-channels = Ezekben a csatornákban engedélyezett

core-preset-filter-ignores-these-channels = A szűrő ezeket a csatornákat egyáltalán nem figyeli.

core-preset-mass-tagging-name = Tömeges megemlítés

core-preset-one-message-names-crowd = Egy üzenet, amely nem egy embert, hanem egy egész tömeget említ meg.

core-preset-post-tagging-twelve-people = Egy üzenet, amely egyszerre tizenkét embert említ meg

core-preset-counts-distinct-people-per = Üzenetenként a különböző embereket számolja: ha valakit hússzor említenek meg, az egynek számít, mert egy is.

core-preset-announcement-channels-where-tagging = Közleménycsatornák, ahol épp az a lényeg, hogy mindenkit megemlíts.

core-preset-rate-limit = Sebességkorlát

core-preset-too-many-messages-too = Túl sok üzenet túl gyorsan egy fióktól, bármit is ír.

core-preset-twelve-messages-ten-seconds = Tizenkét üzenet tíz másodperc alatt

core-preset-counts-messages-not-content = Az üzeneteket számolja, nem a tartalmukat. Egy pörgő csatornában a gyorsan gépelők is fennakadhatnak rajta, ezért bekapcsolás előtt nézd meg az előnézetet.

core-preset-start-from-scratch = Kezdés nulláról

core-preset-empty-policy-name-add = Üres szabályzat. Nevezd el, add hozzá a szabályokat, és nézd meg az előnézetet, mielőtt bármi elindul.

core-preset-whatever-community-actually-needs = Bármi, amire a közösségednek szüksége van

core-preset-policy-no-rules-catches = Szabályok nélkül a szabályzat semmit sem fog meg, és ezt az előnézet is jelzi.

core-preset-policy-name = Szabályzat neve

core-preset-what-will-see-list = Ezt látod majd a listában.

core-preset-add-many-like-any = Annyit adsz hozzá, amennyit szeretnél. Egy tag megjelöléséhez már egyetlen szabály is elég.

core-preset-these-channels-ignored-entirely = Ezeket a csatornákat egyáltalán nem figyeli.

core-preset-new-policy = Új szabályzat

core-preset-words = Szavak

core-preset-patterns = Minták

core-preset-rules = Szabályok

core-preset-expressions = { $count ->
    [one] { $count } kifejezés
   *[other] { $count } kifejezés
}, mindegyik üzenetben keresve.

core-preset-hits = { $count ->
    [one] { $count } találat
   *[other] { $count } találat
}

core-preset-then = { $first }, majd { $next }

core-policy-posted-same-message-other = Ugyanazt az üzenetet küldte, mint még { $count ->
    [one] { $count } tag
   *[other] { $count } tag
}: „{ $quoted }”

core-policy-joined-burst = Egy { $count } fős hullámmal lépett be

core-policy-barely-posted = Alig írt valamit

core-policy-repeated-one-message-times = Ugyanazt az üzenetet { $count ->
    [one] még egyszer elküldte
   *[other] { $count } alkalommal ismételte meg
}

core-policy-posted-flagged-link = { $count ->
    [one] { $count } tiltott linket
   *[other] { $count } tiltott linket
} küldött

core-policy-posted-flagged-link-s = { $count ->
    [one] { $count } tiltott linket
   *[other] { $count } tiltott linket
} küldött: { $domains }

core-policy-used-time = Használta: { $name } { $count ->
    [one] (egyszer)
   *[other] ({ $count } alkalommal)
}

core-policy-matched-rule = Erre a szabályra illeszkedik: { $rule }

core-policy-long-standing-member = Régi tag

core-policy-sent-messages = { $seconds } mp alatt { $count ->
    [one] { $count } üzenetet
   *[other] { $count } üzenetet
} küldött

core-raid-community-owner = A közösség tulajdonosa

core-raid-holds-role = Van rangja

core-raid-posted-same-message-other = Ugyanazt az üzenetet küldte, mint még { $count ->
    [one] { $count } tag
   *[other] { $count } tag
}

core-raid-joined-last-24h = Az elmúlt 24 órában lépett be

core-raid-never-posted = Még sosem írt

core-raid-only-message = Csak { $count ->
    [one] { $count } üzenete
   *[other] { $count } üzenete
} van

core-raid-repeats-one-message = Ugyanazt az üzenetet ismétli

core-raid-long-standing-active-member = Régi, aktív tag

core-raid-varied-conversation-history = Változatos üzenetei vannak

core-community-svg-supported-community-icons = A közösség ikonja és szalagképe nem lehet SVG

core-community-relay-stopped-answering = A relé már nem válaszol

core-community-still-connecting-wait-moment = Még tart a csatlakozás ehhez a hálózathoz: { $network }. Várj egy kicsit, és próbáld újra.

core-community-none-community-relays-reachable = A közösség egyik reléje sem érhető el ezen a hálózaton: { $network }.

core-community-no-relay-accepted-event = Egyik relé sem fogadta el az eseményt

core-community-no-relay-accepted-the-event-within = { $seconds } mp alatt egyik relé sem fogadta el az eseményt

core-community-only-community-staff-hold = Ide csak a közösség stábja írhat, és neked még nincs meg hozzá a kulcsod. Kérd meg az egyik admint, hogy léptessen elő újra

core-community-already-invite-link-labeled = Már van ilyen nevű meghívólinked: „{ $label }”. Válassz másik nevet.

core-community-needs-permission = Ehhez jogosultság kell: { $permission } ({ $action })

core-community-category-needs-name = Adj nevet a kategóriának

core-community-holds-most-categories = Egy közösségben legfeljebb { $max } kategória lehet

core-community-no-room-another-category = Nem fér el több kategória

core-community-no-room-between-those = E két kategória közé nem fér be több

core-community-no-room-between-those-channels = E két csatorna közé nem fér be több

core-community-category-sets-own-permissions = Ennek a kategóriának saját jogosultságai vannak, ezért csak úgy hozhatsz létre benne csatornát, ha itt is megvan a „Rangok kezelése” jogosultságod

core-community-duplicate-private-channel-read = Nem másolhatsz olyan privát csatornát, amelyet nem olvashatsz

core-community-channel-permissions-set-above = Ennek a csatornának a jogosultságait részben a rangjaid felett állították be, ezért csak nálad magasabb rangú tag másolhatja

core-community-channel-made-but-not = A csatorna létrejött, de nem mindent sikerült átmásolni: { $error }

core-community-no-room-order-these = Nincs elég hely a sorrend beállításához

core-community-making-channel-private-needs = A csatornát csak akkor teheted priváttá, ha a közösség már az új rangokat használja

core-community-only-edit-private-channel = Csak olyan privát csatornát szerkeszthetsz, amelyet olvashatsz is
core-community-turn-view-channel-back = Mielőtt nyilvánossá teszed ezt a csatornát, kapcsold vissza mindenkinek a „Csatorna megtekintése” jogot

core-community-channel-public-every-member = Ez a csatorna nyilvános, már minden tag olvashatja

core-community-channel-is-public-every-member-already = Ez a csatorna nyilvános, már minden tag olvashatja

core-community-not-authorized-manage-channel = Nincs jogosultságod a csatorna hozzáféréseit kezelni

core-community-channel-no-permission-less = Ehhez a csatornához nincs olyan rang, amely csak hozzáférést adna

core-community-channel-public-there-no = Ez a csatorna nyilvános, nincs mit visszavonni

core-community-owner-supreme-cannot-removed = A tulajdonost senki sem távolíthatja el

core-community-channel-access-role-not = A csatorna hozzáférési rangja még nem érkezett meg teljesen. Próbáld újra, ha a relék már elküldték

core-community-we-hold-no-key = Ennek a csatornának nincs meg a kulcsa ezen az eszközön, ezért nem cserélhető le

core-community-roster-read-whole-no = Nem sikerült a teljes taglistát beolvasni, ezért még egy csatorna kulcsát sem cseréltük le

core-community-the-roster-couldn-t-be-read = Nem sikerült a teljes taglistát beolvasni, ezért még egy csatorna kulcsát sem cseréltük le. A következő frissítéskor újra megpróbáljuk

core-community-too-many-invite-links = Túl sok a meghívólinked a szinkronizáláshoz: vonj vissza néhányat, vagy várd meg, hogy lejárjanak

core-community-private-channel-key-not = Ennek a privát csatornának a kulcsa még nem érkezett meg

core-community-copy-invite-list-read = Nem sikerült beolvasni a meghívóid listájának egyik példányát, ezért nem írjuk felül: { $error }

core-community-channel-pins-sealed-under = A csatorna kitűzött üzeneteit olyan kulcs védi, amely nálad nincs meg. Ha most kitűznél valamit, elvesznének

core-community-channel-already-holds-pins = Ebben a csatornában már a megengedett { $max } üzenet van kitűzve. Előbb vegyél le egyet
core-dm-already-holds-pins = Ebben a csevegésben már a megengedett { $max } üzenet van kitűzve. Előbb vegyél le egyet.

core-community-message-not-found-device = Ez az üzenet nincs meg az eszköz előzményeiben

core-community-message-wrap-no-longer = Ezt az üzenetet a közösség reléi már nem tárolják

core-community-message-from-key-epoch = Ez az üzenet egy régebbi kulccsal készült, amely ezen az eszközön már nincs meg

core-community-message-seal-form-cannot = Ez az üzenet a titkosítása miatt nem tűzhető ki

core-community-message-proof-did-not = Nem sikerült ellenőrizni az üzenet hitelességét

core-community-message-from-root-epoch = Ez az üzenet a közösség egy régebbi főkulcsával készült, amely ezen az eszközön már nincs meg

core-community-no-invite-list-found = Nincs meghívólista, amelyből vissza lehetne vonni

core-community-control-plane-read-whole = Nem sikerült a teljes vezérlőadatokat beolvasni

core-community-invite-expired = Ez a meghívó lejárt

core-community-invite-link-been-revoked = Ezt a meghívólinket visszavonták

core-community-invite-bundle-not-found = A meghívó adatai nem találhatók meg a reléken

core-community-timed-out-here-until = Itt fel vagy függesztve eddig: { $time }

core-community-not-authorized-kick-member = Nincs jogosultságod kirúgni ezt a tagot

core-community-only-time-out-members = Csak nálad alacsonyabb rangú tagokat függeszthetsz fel, a „Tagok felfüggesztése” jogosultsággal

core-community-nickname-hold-line-breaks = A becenévben nem lehet sortörés vagy vezérlőkarakter

core-community-nickname-most-characters = A becenév legfeljebb { $max } karakter hosszú lehet

core-community-change-nickname-here = Itt nem módosíthatod a becenevedet

core-community-only-change-nicknames-members = Csak nálad alacsonyabb rangú tagok becenevét módosíthatod, a „Becenevek kezelése” jogosultsággal

core-community-do-not-outrank-member = Ennek a tagnak a rangja nem alacsonyabb a tiednél

core-community-rescuing-stranded-members-requires = Az elakadt tagok visszahozásához kulcscserére jogosultnak kell lenned (tulajdonosként vagy kitiltási jogosultsággal)

core-community-rescue-requires-split-community = A visszahozásnak csak kettészakadt közösségnél van értelme (nincs meg a vezérlő nyilvános kulcsa)

core-community-dissolved-accepts-no-new = Ez a közösség megszűnt, már nem lehet moderálni

core-community-hide-message-channel = Ebben a csatornában nem rejtheted el ezt az üzenetet
core-community-hide-system-channel = Ebben a csatornában nem rejthetsz el rendszerüzeneteket

core-community-only-owner-dissolve-community = Csak a tulajdonos szüntetheti meg a közösséget

core-community-been-dissolved-cannot-founded = Ez a közösség megszűnt, nem lehet újraalapítani

core-community-founding-requires-ban-permission = Az újraalapításhoz kitiltási jogosultság és minden eltávolított tagénál magasabb rang kell

core-community-control-plane-too-deep = A közösségnek most túl sok a vezérlőadata ahhoz, hogy mindet beolvassuk. Az újraalapítás leállt, hogy senki se maradjon le.

core-community-do-member = Ezzel a taggal ezt nem teheted meg

core-community-move-them-voice-channel = Helyezd át egy hangcsatornába

core-community-banned-from-community = Ki vagy tiltva ebből a közösségből

core-community-fragment-would-not-open = A közösséglista egy részét nem sikerült megnyitni, pedig lehet, hogy az a legfrissebb, ezért nem írjuk felül

core-community-no-relay-we-write = Egyik relé sem válaszolt, amelyre írni szoktunk

core-community-hold-fragments-refusing-rewrite = { $total } részből csak { $count } van meg. Amíg nem olvastuk be az egészet, nem írjuk felül

core-community-tombstone-published-but-relays = A megszüntetés jelzése elment, de nem található meg a reléken

core-community-admin-rights-synced-device = Az adminjogaid még nem szinkronizálódtak erre az eszközre. Nyisd meg újra a közösséget, és próbáld meg még egyszer

core-community-founded-mid-action-epoch = A közösséget közben újraalapították (korszak: { $old } -> { $new }). Próbáld újra

core-community-hold-community-staff-write = Nincs meg nálad a stáb írókulcsa ehhez a közösséghez, ezért még nem léptethetsz elő mást a stábba

core-community-held-staff-write-key = A stáb írókulcsa ehhez a közösséghez megsérült. Az előléptetés előtt szinkronizálj újra

core-community-only-community-owner-grant = Csak a közösség tulajdonosa adhatja meg az @admin rangot

core-community-only-community-owner-revoke = Csak a közösség tulajdonosa vonhatja vissza az @admin rangot

core-community-managing-roles-needs-manage = A rangok kezeléséhez „Rangok kezelése” jogosultság kell

core-community-role-current-state-could = Nem sikerült lekérni a rang jelenlegi állapotát. Próbáld újra, ha a relék már válaszolnak

core-community-holds-most-roles = Egy közösségben legfeljebb { $max } rang lehet

core-community-there-no-room-beneath = A rangod alatt nem fér el új. Előbb rendezd át a rangokat

core-community-give-role-permissions-hold = Nem adhatsz egy rangnak olyan jogosultságot, amely neked sincs

core-community-only-edit-roles-beneath = Csak a sajátodnál alacsonyabb rangokat szerkesztheted

core-community-role-channel-changed-once = A rang csatornája a létrehozás után már nem módosítható

core-community-move-permissions-hold = Nem helyezheted át ezt a rangot: „{ $role }”. Olyan jogosultságai vannak, amelyek neked nincsenek

core-community-still-uses-legacy-roster = Ez a közösség még a régi rangrendszert használja

core-community-roles-read-try-again = Nem sikerült beolvasni a közösség rangjait. Próbáld újra

core-community-no-room-left-bottom = Alul már nincs hely. Előbb rendezd át a rangokat

core-community-only-move-roles-beneath = Csak a sajátodnál alacsonyabb rangokat helyezheted át, és csak a sajátod alá

core-community-no-room-between-those-roles-move = E két rang közé nem fér be több. Előbb helyezd át az egyik szomszédost

core-community-moving-there-would-take = Ha ide helyezed át ezt a rangot („{ $role }”), olyan tagok is elveszítik, akiknek nem adhatod vissza

core-community-only-delete-roles-beneath = Csak a sajátodnál alacsonyabb rangokat törölheted

core-community-give-everyone-permissions-hold = Nem adhatsz mindenkinek olyan jogosultságot, amely neked sincs

core-community-only-channel-permissions-set = Csatornánként csak a csatornákra vonatkozó jogosultságok állíthatók be

core-community-no-such-channel-category = Nincs ilyen csatorna vagy kategória

core-community-owner-holds-every-permission = A tulajdonosnak mindenhol minden jogosultsága megvan

core-community-only-set-permissions-hold = Csak olyan jogosultságot állíthatsz be, amely neked is megvan, és csak nálad alacsonyabb rangoknak és tagoknak

core-community-syncing-swaps-permissions-set = A szinkronizálás olyan jogosultságokat is megváltoztatna, amelyeket nem állíthatsz be. Kérj meg valakit, aki megteheti

core-community-change-who-see-private = Nem módosíthatod, ki látja ezt a privát csatornát, mert neked sincs hozzáférésed.

core-community-device-hold-channel-key = Ezen az eszközön nincs meg annak a csatornának a kulcsa

core-community-active-signer-account = Az aktív aláíró nem ehhez a fiókhoz tartozik

core-community-roster-read-whole-no-key-delivered = Nem sikerült a teljes taglistát beolvasni, ezért senki sem kapott kulcsot

core-community-only-owner-moves-community = Csak a tulajdonos állíthatja át a közösséget az új rangokra

core-community-already-uses-new-roles = Ez a közösség már az új rangokat használja

core-community-moves-new-roles-most = Csak legfeljebb { $max } csatornás közösség állítható át az új rangokra

core-community-too-many-roles-carry = Túl sok a rang az átálláshoz

core-community-the-control-plane-couldn-t-be = Nem sikerült a teljes vezérlőadatokat beolvasni, ezért semmi sem változott

core-community-member-holds-permissions-their = Ennek a tagnak olyan jogosultságai vannak, amelyek neked nincsenek, ezért a döntéseit nem tudod megőrizni. Kérj meg valakit, akinek megvannak

core-community-member-decided-more-than = Ennek a tagnak több döntése van, mint amennyi egy bejegyzésbe elfér, ezért semmi sem változott

core-community-member-earlier-record-being = Ennek a tagnak a korábbi bejegyzését most egyik relé sem küldi el, ezért semmi sem változott. Próbáld újra egy kicsit később

core-community-only-owner-sets-owner = A tulajdonos rangjait csak a tulajdonos állíthatja be

core-community-owner-holds-roles-only = A tulajdonosnak csak az új rangrendszerben lehetnek rangjai

core-community-only-change-roles-members = Csak nálad alacsonyabb rangú tagok rangjait módosíthatod

core-community-grant-beneath-own-role = Nem adhatod oda ezt a rangot: „{ $role }”. Nem alacsonyabb a sajátodnál

core-community-remove-beneath-own-role = Nem veheted el ezt a rangot: „{ $role }”. Nem alacsonyabb a sajátodnál

core-community-member-holds-most-roles = Egy tagnak legfeljebb { $max } rangja lehet

core-community-give-opens-access-someone = Ezt nem adhatod meg ({ $what }), mert olyan csatornákat is megnyitna, amelyekhez nincs hozzáférésed ({ $channels }). Kérj meg valakit, akinek van, vagy előbb szerezz te is hozzáférést.

core-community-member-current-grant-could = Nem sikerült lekérni ennek a tagnak a jelenlegi rangjait. Próbáld újra, ha a relék már válaszolnak

core-community-editing-banlist-needs-ban = A kitiltások szerkesztéséhez kitiltási jogosultság kell

core-community-you-do-not-outrank-a-member = Ez a kitiltás olyan tagot is érint, akinek a rangja nem alacsonyabb a tiednél

core-community-private-channel-details-sealed = A privát csatorna adatait olyan kulcs védi, amely ezen az eszközön nincs meg

core-community-history-read-full-try = Nem sikerült a közösség teljes előzményét beolvasni. Próbáld újra egy kicsit később

core-move-relay-address = Ez nem relécím: { $address }

core-move-community-needs-least-one = Egy közösségnek legalább egy relére szüksége van

core-move-community-lists-most-relays = Egy közösségnek legfeljebb { $max } reléje lehet

core-move-answer = Nem válaszolt: { $relay }

core-move-account-changed-during-move = A költözés közben másik fiókra váltottál

core-move-accept-which-concord-community = Ez a relé ({ $relay }) nem fogad el olyan adatot ({ $what }), amelyre egy Concord-közösségnek szüksége van, ezért semmi sem változott. A válasza: { $error }

core-move-rate-limiting-check-relay = A relé már az ellenőrzést is lassította. Ha terhelés alatt eldobja azt, amit elfogadott, nagy forgalomnál elvesznének a közösség üzenetei.

core-move-said-saved-test-but = A relé ({ $relay }) azt jelezte, hogy elmentette a próbaadatot ({ $what }), de nem küldi vissza, ezért semmi sem változott.{ $load }

core-move-only-reached-over-device = Ez a relé ({ $relay }) csak ezen a hálózaton érhető el: { $kind }. Ez az eszköz most nem azt használja, ezért nem lehetett ellenőrizni, és semmi sem változott.

core-move-checking = Relé ellenőrzése: { $relay }

core-move-checking-relays = { $count ->
    [one] { $count } relé ellenőrzése
   *[other] { $count } relé ellenőrzése
}

core-move-copying-message-history-far = Üzenetelőzmények másolása (eddig { $count })

core-move-refused-some-message-history = A relé ({ $relay }) nem fogadta el az üzenetelőzmények egy részét ({ $error })

core-move-catching-up-anything-posted = A közben érkezett üzenetek átmásolása

core-move-channel-histories-read-whole = { $count ->
    [one] { $count } csatorna előzményeit
   *[other] { $count } csatorna előzményeit
} nem sikerült teljesen beolvasni a régi relékről, ezért néhány régi üzenet hiányozhat az újakról

core-move-reading-community-from-relays = A közösség beolvasása a relékről

core-move-none-relays-could-read = Egyik relét sem sikerült beolvasni

core-move-read-end = Nem sikerült végig beolvasni: { $relay }

core-move-read-whole = Nem sikerült teljesen beolvasni

core-move-community-rules-read-full = Nem sikerült a közösség összes szabályát beolvasni ({ $error }), ezért semmi sem változott.

core-move-parts-community-history-read = A közösség előzményeinek { $count ->
    [one] { $count } részét
   *[other] { $count } részét
} nem sikerült teljesen beolvasni a régi relékről

core-move-copying-community-structure = A közösség felépítésének másolása

core-move-accept-all-community-events = A relé ({ $relay }) nem fogadta el a közösség összes adatát, ezért semmi sem változott. A válasza: { $error }

core-move-confirming-holds = Ellenőrizzük, hogy minden megvan-e itt: { $relay }

core-move-accepted-community-events-but = A relé ({ $relay }) elfogadta a közösség adatait, de nem mindet küldi vissza, ezért semmi sem változott.

core-move-announcing-move = A költözés bejelentése

core-move-community-no-longer-held = Ez a közösség már nincs meg ezen az eszközön

core-move-community-relays-changed-while = A költözés közben megváltoztak a közösség reléi, ezért semmit sem jelentettünk be. Próbáld újra

core-move-none-current-relays-took = A mostani relék közül egyik sem fogadta el a bejelentést. A tagok nem tudnának a költözésről, ezért semmi sem változott ({ $error })

core-move-take-announcement = A relé ({ $relay }) nem fogadta el a bejelentést ({ $error })

core-move-updating-community-list = Közösségeid listájának frissítése

core-channel-join-calls-channel = Ebben a csatornában nem csatlakozhatsz hívásokhoz

core-channel-only-channel-writers-post = Ide csak azok írhatnak, akiknek engedélyezték

core-crypto-account-changed-before-write = Mentés előtt másik fiókra váltottál, ennek a kulcsa már le van zárva

core-crypto-decryption-failed-wrong-key = Nem sikerült visszafejteni (rossz kulcs vagy sérült adat)

core-crypto-account-key-derivation-from = Ennek a fióknak a titkosítása egy újabb Vectorral készült. A feloldásához frissítsd az alkalmazást

core-crypto-account-key-derivation-record = Megsérültek a fiók feloldásához szükséges adatok

core-crypto-account-encryption-changed-while = A fiók titkosítása feloldás közben megváltozott. Add meg újra a PIN-kódot

core-crypto-incorrect-password = Hibás jelszó

core-crypto-encryption-failed = Nem sikerült titkosítani: { $error }

core-crypto-file-too-large-encrypt = A fájl túl nagy ahhoz, hogy egyetlen mellékletként titkosítsuk (nagyobb, mint 64 GiB)

core-crypto-refusing-download-name-outside = A fájl neve a letöltési mappán kívülre mutat, ezért nem töltjük le

core-crypto-file-changed-while-being = Küldés közben megváltozott a fájl. Csatold újra, ha el szeretnéd küldeni.

core-delete-account-changed-before-deletion = A törlés aláírása előtt másik fiókra váltottál

core-emoji-pack-not-found-any = Ez a csomag egyik relén sem található meg

core-emoji-equip-most-packs-remove = Egyszerre legfeljebb { $max } csomagot használhatsz. Távolíts el egyet, hogy újat adhass hozzá.

core-emoji-pack-hold-most-emojis = Egy csomagban legfeljebb { $max } emoji lehet.

core-emoji-cannot-delete-pack-own = Csak a saját csomagodat törölheted

core-emoji-account-swapped-during-reorder = Átrendezés közben másik fiókra váltottál, ezért megszakítottuk

core-send-too-large-send-once = Túl nagy a küldéshez: titkosítva { $size }, a relék legfeljebb 64 KB-ot fogadnak

core-send-read-file = Nem sikerült beolvasni a fájlt: { $error }

core-send-upload-failed = Nem sikerült feltölteni:

core-send-upload-failed-error = Nem sikerült feltölteni: { $error }

core-send-no-relay-accepted-message = Egyik relé sem fogadta el az üzenetet.

core-send-failed-send-dm-after = { $max } próbálkozás után sem sikerült elküldeni a közvetlen üzenetet (egyik relé sem fogadta el)

core-send-invalid-npub = Érvénytelen npub: { $error }

core-i2p-service-port-i2p-sam = Ezen a porton nem I2P SAM-híd fut: { $port }.

core-i2p-sam-port = SAM { $version }, port: { $port }

core-i2p-not-answering = Nem válaszol

core-i2p-building = Felépítés… { $seconds } mp

core-i2p-off-i2p-only = Ki (Csak I2P)

core-i2p-no-outproxy-answering = Egyik outproxy sem válaszol

core-i2p-through = Útvonal: { $name }

core-i2p-not-used-yet = Még nem használtuk

core-i2p-reach-i2p-router-127 = Nem érhető el az I2P-routered itt: 127.0.0.1:{ $port }.

core-i2p-router-open-session = A routered nem tudott munkamenetet nyitni: { $error }

core-i2p-lost-i2p-session-reconnecting = Megszakadt az I2P-munkamenet. Újracsatlakozás.

core-i2p-refused-port = Elutasított port: { $port } ({ $code })

core-i2p-busy = Foglalt ({ $code })

core-i2p-router-closed-session = A router lezárta a munkamenetet

core-i2p-router-closed-connection = A router bontotta a kapcsolatot

core-i2p-no-router-answered-port = Nem válaszolt router ezen a porton: { $port }

core-i2p-found-router-sam = Megvan a router. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Ezen a porton nem válaszolt router.

core-i2p-port-sam-bridge = Ez a port nem SAM-híd.

core-i2p-router-asks-sam-username = A routered SAM-felhasználónevet és jelszót kér.

core-i2p-router-turned-down-sam = A routered elutasította a SAM-felhasználónevet vagy jelszót.

core-i2p-router-sam-too-old = A routered SAM-verziója túl régi. A Vectorhoz legalább 3.2-es kell.

core-i2p-router-speaks-sam-vector = A routered SAM-verziója: { $version }. A Vectorhoz legalább 3.2-es kell.

core-i2p-looking = Keresés…

core-i2p-tunnels = Alagutak

core-i2p-ready = Kész

core-i2p-waiting = Várakozás…

core-image-svg-images-supported-use = SVG-képet nem lehet használni. PNG, JPEG, GIF vagy WebP képet válassz

core-image-not-image-vector-read = Ezt a képet a Vector nem tudja megnyitni (PNG, JPEG, GIF vagy WebP kell)

core-image-read-strip-metadata = Nem sikerült eltávolítani a kép ({ $format }) metaadatait, mert nem olvasható

core-image-x-too-many-pixels = Ez a kép { $width }x{ $height } méretű, ennyi képpontot nem lehet újrakódolni

core-image-brought-under-kb = Ezt a képet nem sikerült a mérethatár ({ $size } KB) alá vinni

core-image-gif-declares-x-canvas = Ennek a GIF-nek a vászonmérete { $width }x{ $height }, legfeljebb 4096x4096 lehet

core-inbox-i2p-only-their-inbox = A „Csak I2P” be van kapcsolva, ezért a címzett postaláda-reléi nem érhetők el.

core-inbox-their-inbox-relays-only = A címzett postaláda-reléi csak ezen a hálózaton érhetők el: { $network }.

core-inbox-none-their-inbox-relays = Ezen a hálózaton a címzett egyik postaláda-reléje sem érhető el.

core-inbox-i2p-only-vector-find = A „Csak I2P” be van kapcsolva, ezért a Vector nem találja a címzett postaláda-reléit.

core-inbox-vector-find-their-inbox = A Vector ezen a hálózaton nem találja a címzett postaláda-reléit.

core-app-dms-no-per-message = A közvetlen üzeneteknél nem lehet üzenetenként lejáratot beállítani

core-app-only-own-author-withdraw = A reakciót csak az vonhatja vissza, aki küldte

core-app-empty-image-file = Üres képfájl

core-app-no-blossom-servers-configured = Nincs beállítva Blossom-szerver

core-app-not-vector-invite-link = Ez nem Vector-meghívólink

core-app-community-been-dissolved-invite = Ez a közösség megszűnt, a meghívót eltávolítottuk

core-app-npub-hex-pubkey = Ez nem npub vagy hexadecimális nyilvános kulcs: { $bot }

core-app-empty-file = Üres fájl

core-app-community-been-dissolved = Ez a közösség megszűnt

core-app-reacted-message-not-found = Az üzenet, amelyre reagáltál, nem található

core-app-message-not-found-already = Az üzenet nem található (talán már törölték)

core-app-no-such-channel-community = Nincs ilyen csatorna ebben a közösségben

core-app-private-channel-no-key = Ehhez a privát csatornához még nem érkezett meg az új kulcs

core-app-moderation-tools-require-concord = A moderálási eszközök csak Concord v2 közösségben használhatók

core-app-policies-require-concord-v2 = Szabályzatok csak Concord v2 közösségben használhatók

core-app-policy-exceeds-maximum-document = A szabályzat túl nagy

core-app-none-relays-answered = Egyik reléd sem válaszolt

core-app-founding-requires-concord-v2 = Csak Concord v2 közösséget lehet újraalapítani

core-app-kicking-requires-concord-v2 = Kirúgni csak Concord v2 közösségből lehet

core-app-pins-only-available-concord = Üzeneteket csak Concord v2 közösségben lehet kitűzni

core-app-message-not-pinned = Ez az üzenet nincs kitűzve

core-app-pin-carries-no-attachment = Ennek a kitűzött üzenetnek nincs melléklete

core-app-roles-need-concord-v2 = Rangok csak Concord v2 közösségben használhatók

core-app-new-roles-channel-access = Az új rangoknál a hozzáférést magánál a csatornánál lehet beállítani

core-app-needs-concord-v2-community = Ez csak Concord v2 közösségben használható

core-app-rescuing-requires-concord-v2 = Tagokat visszahozni csak Concord v2 közösségben lehet

core-app-community-image-url-refused = A közösség képének URL-je nem fogadható el: { $error }

core-app-community-image-too-large = A közösség képe túl nagy

core-app-community-image-failed-integrity = A közösség képe sérült vagy módosult

core-app-relay-address = Ez nem relécím: { $relay }

core-app-voice-relay-https-address = { $relay }: a hangrelé címe https:// előtaggal kezdődik

core-app-most-voice-relays = Legfeljebb { $max } hangrelé adható meg

core-app-join-leave-messages-go = A belépési és kilépési üzenetek csak szöveges csatornába kerülhetnek

core-app-new-members-start-public = Az új tagok csak nyilvános szöveges vagy fórumcsatornában kezdhetnek

core-app-send-uncompressed-share = { $error }; tömörítés nélkül változatlanul elküldheted

core-app-invalid-nsec = Érvénytelen nsec: { $error }

core-media-file-changed-while-being = A fájl beolvasás közben megváltozott

core-media-keep-file = Nem sikerült eltárolni a fájlt: { $error }

core-net-only-http-urls-allowed = Csak HTTP(S) URL használható

core-net-private-internal-ip-addresses = Privát vagy belső IP-cím nem használható

core-net-local-hostnames-not-allowed = Helyi gépnév nem használható

core-net-vector-open-local-proxy = A Vector nem tudta elindítani a helyi proxyját.

core-net-network-changed = A hálózat megváltozott.

core-embed-not-post-article-video = Ez nem bejegyzésre, cikkre vagy videóra mutat

core-embed-not-found-any-relay = Egyik relén sem található

core-embed-repost-say-what-reposted = Ebből a megosztásból nem derül ki, mit osztottak meg

core-embed-reposted-post-wasn-found = A megosztott bejegyzés nem található

core-embed-unsupported-nostr-event-kind = Nem támogatott Nostr-esemény (típus: { $kind })

core-notify-sent-message = Üzenetet küldött

core-notify-sent-you-a-message = Üzenetet küldött neked

core-notify-new-message = Új üzenet

core-notify-received-message = Üzeneted érkezett

core-pins-pin-up-chats-unpin = Legfeljebb { $max } csevegést tűzhetsz ki. Előbb vegyél le egyet

core-pins-chat-not-pinned = Ez a csevegés nincs kitűzve

core-profile-relays-one-vector-read = A reléken lévő profilodat a Vector nem tudja értelmezni, ezért nem nyúltunk hozzá

core-profile-find-profile-relays = A reléiden nem található a profilod

core-profile-read-profile-from-relays = Nem sikerült beolvasni a profilodat a relékről

core-rail-arranged-newer-version-vector = Ezt az oldalsávot a Vector egy újabb verziójával rendezték el

core-rail-holds-most-folders = Az oldalsávon legfeljebb { $max } mappa lehet

core-rail-no-such-folder = Nincs ilyen mappa

core-rail-no-such-row = Nincs ilyen sor

core-rail-no-such-community = Nincs ilyen közösség

core-download-file-exceeds-maximum-download = A fájl nagyobb a letölthető méretnél

core-download-cancelled = Letöltés megszakítva

core-download-failed-prepare-download = Nem sikerült előkészíteni a letöltést

core-download-failed-save-download = Nem sikerült menteni a letöltést

core-expiry-message-already-expired = Ez az üzenet már lejárt

core-signer-network-changed-try-again = A hálózat megváltozott. Próbáld újra.

core-signer-connected-yet = Az aláíród még nem csatlakozott.

core-signer-invalid-bunker-url = Érvénytelen bunker-URL: { $error }

core-start-pinned = Ezt nem lehet kitűzni

core-start-pins-were-arranged-newer = A kitűzött elemeidet a Vector egy újabb verziójával rendezted el. A módosításhoz frissíts

core-start-holds-up-pins = A Start menübe legfeljebb { $max } elemet tűzhetsz ki

core-sync-archive-full-chats = Megtelt az archívum ({ $max } csevegés)

core-sync-still-syncing-settings-try = A beállításaid még szinkronizálódnak, próbáld újra egy kicsit később

core-sync-list-full-would-no = Ez a lista megtelt, nem fér el benne több

core-tor-exit-timed-out-reaching = A Tor kilépő csomópontja nem érte el időben ezt a szervert.

core-tor-timed-out-building-path = A Tor nem tudott időben útvonalat felépíteni. Próbáld újra.

core-tor-server-refused-connection-from = Ez a szerver nem fogad kapcsolatot Torból.

core-tor-no-tor-exit-allows = Egyik kilépő Tor-csomópont sem engedi ezt a portot.

core-tor-exit-find-server = A Tor kilépő csomópontja nem találta ezt a szervert.

core-tor-exit-reach-server = A Tor kilépő csomópontja nem érte el ezt a szervert.

core-tor-server-closed-connection = A szerver bontotta a kapcsolatot.

core-tor-relays-busy-try-again = A Tor-relék leterheltek. Próbáld újra.

core-tor-onion-service-found = Ez az onion szolgáltatás nem található.

core-tor-onion-service-online-right = Ez az onion szolgáltatás most nem érhető el.

core-tor-reach-onion-service = Nem sikerült elérni ezt az onion szolgáltatást.

core-tor-onion-service-answered-incorrectly = Ez az onion szolgáltatás hibás választ adott.

core-tor-onion-service-needs-key = Ehhez az onion szolgáltatáshoz olyan kulcs kell, amely a Vectornak nincs meg.

core-tor-onion-address-valid = Ez az onion cím érvénytelen.

core-tor-reach-server = A Tor nem érte el ezt a szervert.

core-tor-needs-data-directories = A Tornak szüksége van az adatmappáira.

core-tor-timed-out-after = A Tor { $seconds } mp alatt sem válaszolt.

core-tor-closed-connection = A Tor bontotta a kapcsolatot.

core-tor-program-port-tor = Ezen a porton nem a Tor fut.

core-tor-refused-vector-connection = A Tor elutasította a Vector kapcsolatát.

core-tor-answered-incorrectly = A Tor hibás választ adott.

core-tor-exit-policy-refused-connection = A Tor kilépési szabályai nem engedik ezt a kapcsolatot.

core-tor-exit-reach-server-network = A Tor kilépő csomópontja nem érte el a szerver hálózatát.

core-tor-onion-service-descriptor-invalid = Ennek az onion szolgáltatásnak hibás a leírója.

core-tor-waiting-tor-port-open = Várakozás a Torra ezen a porton: { $port }. Nyisd meg a Tor Browsert, vagy indítsd el a tor programot.

core-tor-waiting-tor-open-tor = Várakozás a Torra. Nyisd meg a Tor Browsert, vagy indítsd el a tor programot.

core-tor-vector-built-without-tor = A Vector a `tor` funkció nélkül készült.

core-tor-install-via-brew-install = Telepítés: `brew install obfs4proxy`.

core-tor-install-via-apt-install = Telepítés: `apt install obfs4proxy` (vagy a disztribúciód csomagkezelőjével).

core-tor-download-obfs4proxy-exe-from = Töltsd le az `obfs4proxy.exe` fájlt a torproject.org oldalról, és add hozzá a PATH-hoz.

core-tor-obfs4-supported-android-yet = Androidon az obfs4 még nem használható.

core-tor-install-obfs4proxy-platform-add = Telepítsd az `obfs4proxy` programot, és add hozzá a PATH-hoz.

core-tor-obfs4-bridges-configured-but = Be vannak állítva obfs4-hidak, de az `obfs4proxy` (vagy a `lyrebird`) nem található. { $hint }

core-tor-not-running = A Tor nem fut

core-transfer-code-look-right-number = Ez a kód nem stimmel. Egy számból és három szóból áll, például 7-orbit-lemon-stage.

core-transfer-one-code-words-check = Ez nem kódszó: „{ $word }”. Ellenőrizd, jól írtad-e.

core-transfer-account-no-key-device = Ennek a fióknak nincs átvihető kulcsa ezen az eszközön

core-transfer-newer-transfer-replaced-one = Közben új átvitel indult, ez leállt

core-transfer-no-transfer-running = Most nem fut átvitel

core-transfer-codes-match-check-code = A kódok nem egyeznek. Ellenőrizd a kódot, és próbáld újra.

core-transfer-another-device-tried-use = Egy másik eszköz is megpróbálta használni ezt a kódot, ezért az átvitel leállt. Kezdd újra új kóddal.

core-transfer-both-devices-signed-new = Mindkét eszközön be vagy jelentkezve. Az új eszköz bejelentkezési képernyőjén válaszd a „Bejelentkezés másik eszközzel” lehetőséget.

core-transfer-neither-device-signed-signed = Egyik eszközön sem vagy bejelentkezve. Azon az eszközön, ahol már van fiókod, nyisd meg a Beállításokat, és válaszd a „Bejelentkezés másik eszközön” lehetőséget.

core-transfer-other-device-running-different = A másik eszközön a Vector más verziója fut. Frissítsd mindkettőt, és próbáld újra.

core-transfer-declined-other-device = A másik eszközödön elutasítottad az átvitelt.

core-transfer-account-arrive-intact-nothing = A fiók sérülten érkezett meg, ezért semmit sem mentettünk. Próbáld újra.

core-transfer-number-entered-wrong-too = Túl sokszor adtál meg hibás számot. Kezdd újra.

core-transfer-something-went-wrong-between = Hiba történt a két eszköz között. Próbáld újra.

core-transfer-both-devices-same-side = Mindkét eszköz ugyanazt a szerepet kapta. Az egyiken már be kell jelentkezve lenned, a másiknak újnak kell lennie.

core-transfer-the-number-was-entered-wrong-too = A másik eszközödön túl sokszor adtál meg hibás számot. Kezdd újra.

core-transfer-other-device-stopped-waiting = A másik eszközöd már nem vár tovább. Kezdd újra.

core-transfer-cancelled-other-device = A másik eszközödön megszakítottad az átvitelt.

core-transfer-lost-connection-relays-check = Megszakadt a kapcsolat a relékkel. Ellenőrizd az internetkapcsolatot, és azt, hogy jól jár-e az eszköz órája.

core-transfer-nothing-happened-while-transfer = Egy ideje nem történt semmi, ezért az átvitel leállt. Kezdd újra, ha készen állsz.

core-transfer-code-expired-start-again = A kód lejárt. Kezdd újra, hogy újat kapj.

core-transfer-reach-relays-check-connection = Egy relé sem érhető el. Ellenőrizd az internetkapcsolatot, és próbáld újra.

core-network-valid-server-address = Ez nem érvényes szervercím.

core-network-enter-b32-i2p-address = Adj meg egy .b32.i2p címet.

core-network-enter-onion-address = Adj meg egy .onion címet.

core-network-addresses-supported-yet = Az ilyen címek még nem támogatottak: { $kind }.

core-network-already-running = Már fut egy hálózat.

core-network-add-up-8-outproxies = Legfeljebb 8 outproxyt adhatsz hozzá.

core-network-enter-name-up-32 = Adj meg egy legfeljebb 32 karakteres nevet.

core-network-enter-b32-i2p-i2p = Adj meg egy .b32.i2p vagy .i2p címet.

core-network-outproxy-already-list = Ez az outproxy már szerepel a listán.

core-network-keep-one-outproxy-turn = Hagyj bekapcsolva legalább egy outproxyt, vagy kapcsold be a „Csak I2P” lehetőséget.

core-network-save-applies-until-vector = Nem sikerült menteni. A Vector újraindításáig lesz érvényben.


core-network-vector-still-connecting = A Vector még csatlakozik.

core-network-still-connecting = Csatlakozás folyamatban: { $network }.

core-network-cant-reach-tor = A Tor nem érhető el itt: 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Ez az I2P-név nincs benne a routered címjegyzékében. Használd a .b32.i2p címet.

core-network-i2p-address-online-right = Ez az I2P-cím most nem érhető el.

core-network-outproxy-reach-server = Ez az outproxy nem érte el a szervert: { $name }.

core-network-no-outproxy-here-allows = Egyik outproxy sem engedi ezt a portot: { $port }.

core-network-timed-out = Nem érkezett válasz időben.

core-network-use-wss-ws-i2p = wss:// címet adj meg, .i2p vagy .onion esetén ws:// címet.

core-network-relay-url-must-include = A relé URL-jéből hiányzik a szerver neve

core-network-server-only-reachable-over = Ez a szerver csak ezen a hálózaton érhető el: { $network }.

core-network-vector-reach-addresses-yet = A Vector még nem éri el az ilyen címeket: { $network }.

core-network-i2p-only-server-off = A „Csak I2P” be van kapcsolva, ezért ez a szerver nem használható.

core-network-i2p-reach-bare-ip = Az I2P nem ér el sima IP-címeket.

core-network-local-addresses-reachable-over = Helyi címek I2P-n át nem érhetők el.

core-network-blocked = Letiltva: { $detail }

core-network-inside = Hálózaton belül: { $network }

core-network-through-onion-address = A saját onion címén keresztül
core-network-through-i2p-address = A saját I2P-címén keresztül

core-network-through-tor = Toron át

core-network-through-outproxy = Outproxyn át: { $name }

core-network-through-an-outproxy = Outproxyn át

core-network-build-include = Ebből a verzióból hiányzik: { $network }

core-network-look-up-i2p-only = „Csak I2P” módban nem kereshető meg.

core-network-relay-no-onion-address = Ez a relé nem adott meg onion címet.
core-network-relay-no-i2p-address = Ez a relé nem adott meg I2P-címet.

core-network-relay-onion-address = Ez a relé megadott egy onion címet.
core-network-relay-i2p-address = Ez a relé megadott egy I2P-címet.

core-network-checked-serves = Ellenőrizve, ehhez a szerverhez tartozik: { $host }.

core-network-address-serve-vector-use = Ez a cím nem ehhez a szerverhez tartozik: { $host }. A Vector nem fogja használni.

core-network-connect-check-address = A cím ellenőrzéséhez csatlakozz ehhez a hálózathoz: { $network }.

core-network-server-no-onion-address = Ennek a szervernek még nincs onion címe.
core-network-server-no-i2p-address = Ennek a szervernek még nincs I2P-címe.

core-network-cancelled = Megszakítva.

core-wallpaper-image-too-large-mb = A kép túl nagy ({ $size } MB). A háttérkép legfeljebb { $max } MB lehet.

core-wallpaper-wallpapers-must-image-files = A háttérkép csak képfájl lehet.

core-wallpaper-svg-too-complex-use = Ez az SVG túl összetett háttérképnek.

core-wallpaper-no-wallpaper-preview-publish = Még nincs mit közzétenni. Előbb válassz egy képet.

core-wallpaper-upload-failed = Nem sikerült feltölteni a háttérképet: { $error }

core-wallpaper-send-wallpaper-check-relays = Nem sikerült elküldeni a háttérképet. Ellenőrizd, hogy elérhetők-e a közös reléitek, majd próbáld újra. ({ $error })

core-wallpaper-download-failed = Nem sikerült letölteni a háttérképet: { $error }

core-wallpaper-remove-wallpaper-check-relays = Nem sikerült eltávolítani a háttérképet. Ellenőrizd, hogy elérhetők-e a közös reléitek, majd próbáld újra. ({ $error })

core-permission-read-clipboard = Vágólap olvasása

core-permission-write-clipboard = Vágólap írása

core-permission-autoplay-media = Automatikus lejátszás

core-permission-screen-capture = Képernyőfelvétel

core-permission-midi-devices = MIDI-eszközök

core-permission-keep-screen = Képernyő ébren tartása

core-permission-speaker-selection = Hangszóró kiválasztása

core-permission-light-sensor = Fényérzékelő

core-permission-access-microphone-voice-chat = A mikrofonod használata beszélgetéshez vagy felvételhez

core-permission-access-camera-video-calls = A kamerád használata videóhíváshoz vagy fényképezéshez

core-permission-access-device-location = Az eszközöd helyének lekérése

core-permission-read-text-from-clipboard = A vágólapon lévő szöveg olvasása

core-permission-copy-text-clipboard = Szöveg másolása a vágólapra

core-permission-enter-fullscreen-mode = Váltás teljes képernyőre

core-permission-automatically-play-audio-video = Hang és videó automatikus lejátszása

core-permission-capture-screen-window = A képernyőd vagy egy ablakod rögzítése

core-permission-connect-midi-instruments-controllers = Csatlakozás MIDI-hangszerekhez és vezérlőkhöz

core-permission-play-video-floating-window = Videó lejátszása lebegő ablakban

core-permission-prevent-screen-from-sleeping = A képernyő ébren tartása

core-permission-choose-which-speaker-use = A hangszóró kiválasztása, amelyen a hang szól

core-permission-detect-device-acceleration-movement = Az eszköz gyorsulásának és mozgásának érzékelése

core-permission-detect-device-rotation-orientation = Az eszköz forgásának és tájolásának érzékelése

core-permission-access-compass-magnetic-field = Az iránytű és a mágneses tér adatainak olvasása

core-permission-detect-ambient-light-levels = A környezet fényerejének érzékelése

core-permission-connect-bluetooth-devices = Csatlakozás Bluetooth-eszközökhöz

core-permission-camera = Kamera

core-permission-location = Hely

core-permission-fullscreen = Teljes képernyő

core-permission-accelerometer = Gyorsulásmérő

core-permission-gyroscope = Giroszkóp

core-permission-magnetometer = Magnetométer

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Az áruházi oldal App ID-ja nem változtatható meg

core-miniapp-only-publisher-edit-listing = Az áruházi oldalt csak a kiadója szerkesztheti

core-miniapp-realtime-unavailable = A valós idejű kapcsolat nem érhető el: { $error }

core-miniapp-not-community-channel = Nem közösségi csatorna

core-miniapp-invalid-mini-app = Érvénytelen miniapp: { $error }

core-miniapp-invalid-manifest-too-large = Érvénytelen manifest: túl nagy

core-miniapp-invalid-manifest = Érvénytelen manifest: { $error }

core-search-prepare-failed = Nem sikerült előkészíteni a keresést: { $error }

core-search-query-failed = Nem sikerült a keresés: { $error }
core-signer-not-answering = Az aláíród nem válaszol. Ellenőrizd, hogy meg van-e nyitva és online-e.
core-signer-undecided = Az aláíród nem kapott időben választ. Hagyd jóvá ott a kérést, majd próbáld újra.
core-signer-relays-unreachable = Nem sikerült elérni az aláíród egyik reléjét sem. Ellenőrizd a kapcsolatot.
core-signer-declined = Az aláíród ezt elutasította.
core-signer-dismissed = Az aláíród bezárult, mielőtt választ adott volna.
core-signer-needs-foreground = Az aláíródnak a jóváhagyásodra van szüksége. Nyisd meg a Vectort, és próbáld újra.
core-signer-missing = Az aláíró alkalmazás már nincs telepítve. Telepítsd újra, majd próbáld meg ismét.
