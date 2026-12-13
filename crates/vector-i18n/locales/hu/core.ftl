### hu: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = A feltöltés elakadt: a(z) { $server } { $seconds } mp-ig semmit sem fogadott el ({ $sent } / { $total } bájt elküldve)

core-upload-stalled-received-all-bytes = A feltöltés elakadt: a(z) { $server } megkapta mind a(z) { $total } bájtot, de { $seconds } mp-en belül nem válaszolt

core-upload-request-failed = A feltöltési kérés sikertelen: { $error }

core-upload-no-upload-attempts-were = Nem történt feltöltési kísérlet

core-upload-accepted-upload-but-blob = A(z) { $server } elfogadta a feltöltést, de a blob nem kérhető le

core-upload-no-media-server-configured = Nincs beállítva médiaszerver.

core-upload-accept-files = A(z) { $host } nem fogad el { $kind } fájlokat.

core-upload-refused-files-before = A(z) { $host } korábban elutasított { $size } méretű fájlokat.

core-upload-today-upload-allowance-used = A(z) { $host } mai { $limit } feltöltési kerete elfogyott (eddig { $used } feltöltve). UTC éjfélkor áll vissza.

core-upload-today-s-upload-allowance-on-is = A(z) { $host } mai feltöltési kerete elfogyott. UTC éjfélkor áll vissza.

core-upload-storage-full-delete-some = A tárhelyed megtelt itt: { $host } ({ $used } / { $limit }). Törölj ott néhány fájlt, vagy használj másik szervert.

core-upload-storage-full = A tárhelyed megtelt itt: { $host }.

core-upload-allows-files-up-account = A(z) { $host } legfeljebb { $limit } méretű fájlokat enged a fiókodnak.

core-upload-accept-file-large = A(z) { $host } nem fogad el ekkora fájlt.

core-upload-accept-kind-file = A(z) { $host } nem fogad el ilyen típusú fájlt.

core-upload-only-takes-uploads-from = A(z) { $host } csak az általa ismert Vector-fiókoktól fogad feltöltést. { $detail }

core-upload-rate-limiting-try-again = A(z) { $host } korlátozza a kéréseidet; próbáld újra { $seconds } mp múlva.

core-upload-is-rate-limiting-you-try-again = A(z) { $host } korlátozza a kéréseidet; próbáld újra egy kicsit később.

core-upload-out-space = A(z) { $host } elfogyott a tárhelye.

core-upload-blocked-file = A(z) { $host } letiltotta ezt a fájlt.

core-upload-vector-checking-time-relays = A Vector a reléiddel ellenőrzi az időt; próbáld újra egy pillanat múlva.

core-upload-turn-decentralised-clock-settings = Kapcsold be a Decentralizált órát a Beállításokban, vagy állítsd az eszköz óráját automatikus frissítésre.

core-upload-rejected-upload-signature-timestamp = A(z) { $host } elutasította a feltöltési aláírás időbélyegét — lehet, hogy az eszköz órája téves.

core-upload-rejected-upload-authorization = A(z) { $host } elutasította a feltöltési engedélyt ({ $detail }).

core-upload-hit-internal-error = A(z) { $host } belső hibába ütközött.

core-upload-refused-vector-upload-signature = A(z) { $host } elutasította a Vector feltöltési aláírását ({ $detail }).

core-upload-having-trouble-http = A(z) { $host } hibázik (HTTP { $status }).

core-upload-request-failed-short = A feltöltési kérés sikertelen

core-upload-cancelled = Feltöltés megszakítva

core-upload-stalled = A feltöltés elakadt

core-upload-stopped-accepting-file-mid = A(z) { $host } félúton abbahagyta a fájl fogadását.

core-upload-could-not-reached = A(z) { $host } nem érhető el.

core-upload-altered-file-instead-storing = A(z) { $host } módosította a fájlt a tárolás helyett.

core-upload-no-media-server-is-configured-add = Nincs beállítva médiaszerver. Adj hozzá egyet a Beállítások → Hálózat alatt.

core-upload-no-media-server-accepted = Egyetlen médiaszerver sem fogadta el a fájlt:

core-upload-i2p-only-media-servers = A Csak I2P be van kapcsolva, ezért a médiaszervereid ki vannak kapcsolva.

core-upload-take-uploads-from-account = A(z) { $host } nem fogad el feltöltést ettől a fióktól.

core-upload-allows-files-up = A(z) { $host } legfeljebb { $bytes } méretű fájlokat enged.

core-upload-invalid-server-url = Érvénytelen szerver-URL: { $error }

core-upload-clock-slow = A(z) { $host } szerint az eszköz órája körülbelül { $span } késik. { $hint }

core-upload-clock-fast = A(z) { $host } szerint az eszköz órája körülbelül { $span } siet. { $hint }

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

core-media-server-url-cannot-empty = Az URL nem lehet üres

core-media-server-url-must-use-https = Az URL-nek https:// vagy http:// előtaggal kell kezdődnie

core-media-server-url-must-include-host = Az URL-nek tartalmaznia kell gazdagépet

core-media-server-invalid-url = Érvénytelen URL: { $error }

core-reaction-message-reached-reaction-limit = Ez az üzenet elérte a reakciókorlátját

core-reaction-used-all-new-reactions = Ezen az üzeneten felhasználtad az összes új reakciódat

core-call-calls-not-available = A hívások nem érhetők el

core-call-voice-available-platform-yet = A hang ezen a platformon még nem érhető el

core-call-not-available-platform = Ezen a platformon nem érhető el

core-call-not-valid-npub = Nem érvényes npub

core-call-leave-voice-channel-first = Előbb lépj ki a hangcsatornából

core-call-already-call = Már hívásban vagy

core-call-no-incoming-call-accept = Nincs fogadható bejövő hívás

core-call-no-call = Nincs hívás

core-call-they-cannot-receive-video = Nem tudnak videót fogadni

core-call-screen-recording-off-vector = A képernyőfelvétel ki van kapcsolva a Vectornak a Rendszerbeállításokban

core-voice-not-call = Nem vagy ebben a hívásban

core-voice-unavailable = A hang nem érhető el: { $error }

core-voice-end-call-first = Előbb fejezd be a hívásodat

core-voice-channel = Ez nem hangcsatorna

core-voice-channel-key-hasn-arrived = Ennek a csatornának a kulcsa még nem érkezett meg

core-voice-connect-channel = Nem csatlakozhatsz ehhez a csatornához

core-voice-share-video-channel = Ebben a csatornában nem oszthatsz meg videót

core-voice-not-in-that-call = Nem vagy abban a hívásban

core-voice-moderator-muted-call = Egy moderátor elnémított ebben a hívásban

core-voice-moderator-deafened-call = Egy moderátor megsüketített ebben a hívásban

core-voice-video-ready-call-yet = A videó még nem áll készen ebben a hívásban

core-voice-they-share-video-here = Itt nem oszthatnak meg videót

core-voice-no-such-channel = Nincs ilyen csatorna

core-preset-one-message = { $count ->
    [one] { $count } találat
   *[other] { $count } találat
} egy üzenetben

core-preset-window = { $count ->
    [one] { $count } találat
   *[other] { $count } találat
} az ablakban

core-preset-trips = Kiváltódik: { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] { $count } szó
   *[other] { $count } szó
} a listán, egész szóként egyeztetve, hacsak *-gal körül nem veszed őket.

core-preset-link-domains = Link domainek

core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } domain
   *[other] { $count } domain
} letiltva, aldomainekkel együtt.

core-preset-same-message-repeated = Ismételt azonos üzenet

core-preset-one-account-posting-same = Egy fiók újra és újra ugyanazt posztolja { $minutes ->
    [one] { $minutes } percen
   *[other] { $minutes } percen
} belül. A kis- és nagybetűket, az írásjeleket és a számjegyeket figyelmen kívül hagyja, így azok megváltoztatása nem segít.

core-preset-one-account-posting-the-same-thing = Egy fiók újra és újra ugyanazt posztolja. A kis- és nagybetűket, az írásjeleket és a számjegyeket figyelmen kívül hagyja, így azok megváltoztatása nem segít.

core-preset-posting-too-fast = Túl gyors posztolás

core-preset-one-account-messages-counted = Egy fiók üzenetei bármely { $seconds ->
    [one] { $seconds } másodperces
   *[other] { $seconds } másodperces
} időszakban számolva, bármit írjanak is.

core-preset-mass-tagging = Tömeges megjelölés

core-preset-how-many-distinct-people = Hány KÜLÖNBÖZŐ személyt nevez meg egy üzenet. Ugyanazon személy ismételt megjelölése egyszer számít.

core-preset-many-accounts-one-line = Sok fiók, egy sor

core-preset-more-separate-accounts-posting = { $count } vagy több különálló fiók posztolja ugyanazt a sort egyszerre. Egy raid ismertetőjele.

core-preset-join-flood = Csatlakozási áradat

core-preset-more-joins-within-minutes = { $count } vagy több csatlakozás { $minutes ->
    [one] { $minutes } percen
   *[other] { $minutes } percen
} belül.

core-preset-new-account = Új fiók

core-preset-joined-less-than-hours = Kevesebb mint { $hours ->
    [one] { $hours } órája
   *[other] { $hours } órája
} csatlakozott.

core-preset-barely-posted = Alig posztolt

core-preset-posted-most = Legfeljebb { $count ->
    [one] { $count } üzenetet
   *[other] { $count } üzenetet
} posztolt.

core-preset-someone-posts-word-from = Valaki posztol egy szót a listádról.

core-preset-words-catch = Elkapandó szavak

core-preset-one-per-line-use = Soronként egy. Használd a *szó* alakot hosszabb szavakon belüli egyezéshez.

core-preset-someone-posts-link-domain = Valaki posztol egy linket a listádon lévő domainre.

core-preset-domains-block = Letiltandó domainek

core-preset-one-per-line-matches = Soronként egy. A domainre és az aldomainjeire egyezik.

core-preset-one-account-posting-same-thing-over-over = Egy fiók újra és újra ugyanazt posztolja fél órán belül. A kis- és nagybetűket, az írásjeleket és a számjegyeket figyelmen kívül hagyja, így azok megváltoztatása nem segít.

core-preset-one-message-naming-crowd = Egy üzenet, amely tömeget nevez meg. Különböző személyeket számol, így egy személy húsz megjelölése egy személy — idegesítő, de nem raid.

core-preset-one-account-posting-faster = Egy fiók gyorsabban posztol, mint amennyit egy ember észszerűen gépel, bármit is mond. Elkapja a spammert, aki épp annyira változtatja a szövegét, hogy mindig másnak tűnjön.

core-preset-over-how-many-seconds = Hány másodperc alatt

core-preset-span-counts-within-10 = Az időszak, amelyen belül számol. A 10 egy rohamot kap el; a 60 a tartós áradatot.

core-preset-separate-accounts-posting-same = Különálló fiókok ugyanazt a sort posztolják egyszerre. Egy raid ismertetőjele.

core-preset-vector-defaults = A Vector alapértelmezései

core-preset-raid-detection-running-here = Raid-észlelés, ami már fut itt. Nyisd meg az összes szabály elolvasásához, vagy mentsd el a saját változatodat.

core-preset-swarm-fresh-accounts-posting = Friss fiókok rajzása, amelyek egy sort posztolnak

core-preset-built-anti-raid-policy = Beépített raid elleni szabályzat: proaktívan észleli a raideket, és a gyanúsítottak listájával figyelmeztet a gyors kezeléshez.

core-preset-what-these-rules-do = Mit csinálnak ezek a szabályok

core-preset-every-rule-runs-here = Minden szabály, ami itt fut, sorrendben.

core-preset-how-much-takes-trip = Mennyi kell egy szabály kiváltásához, és mennyire biztos az eredmény.

core-preset-scam-links = Átverős linkek

core-preset-blocks-link-shorteners-redirectors = Letiltja a linkrövidítőket és átirányítókat, amik mögé az átverések bújnak.

core-preset-claim-airdrop-bit-ly = Vedd át az airdropod: bit.ly/…

core-preset-only-catches-shorteners-bundled = Csak a mellékelt listán lévő rövidítőket kapja el, plusz az általad hozzáadott domaineket.

core-preset-also-block-these-domains = Ezeket a domaineket is tiltsa

core-preset-one-per-line-bundled = Soronként egy. A mellékelt rövidítőlista mindig benne van.

core-preset-never-flag-these-domains = Ezeket a domaineket soha ne jelölje meg

core-preset-own-links-docs-anything = A saját linkjeid, dokumentumaid, bármi, amiben megbízol.

core-preset-no-spam = Spam tilos

core-preset-same-message-over-over = Ugyanaz az üzenet újra és újra, egy fiókról vagy sokról.

core-preset-same-pitch-twelve-times = Ugyanaz az ajánlat tizenkétszer

core-preset-counts-shapes-not-words = Mintákat számol, nem szavakat: a kis- és nagybetűk, írásjelek vagy számjegyek változtatása nem segít a spammernek.

core-preset-word-filter = Szószűrő

core-preset-any-list-words-choose = Bármilyen általad választott szólista, csatornánkénti kivételekkel.

core-preset-spoilers-slurs-scam-phrase = Spoilerek, sértések vagy egy átverős kifejezés

core-preset-whole-words-default-filtering = Alapból egész szavak, így az „art” szűrése békén hagyja a „start” szót.

core-preset-allowed-these-channels = Ezekben a csatornákban engedélyezett

core-preset-filter-ignores-these-channels = A szűrő ezeket a csatornákat teljesen figyelmen kívül hagyja.

core-preset-mass-tagging-name = Tömeges megjelölés

core-preset-one-message-names-crowd = Egy üzenet, amely tömeget nevez meg egy személy helyett.

core-preset-post-tagging-twelve-people = Egy poszt, amely tizenkét embert jelöl meg egyszerre

core-preset-counts-distinct-people-per = Üzenetenként különböző személyeket számol: egy személy húszszori megjelölése egynek számít, mert az is.

core-preset-announcement-channels-where-tagging = Bejelentéscsatornák, ahol mindenki megjelölése a lényeg.

core-preset-rate-limit = Sebességkorlát

core-preset-too-many-messages-too = Túl sok üzenet túl gyorsan egy fiókról, bármit írjon is.

core-preset-twelve-messages-ten-seconds = Tizenkét üzenet tíz másodperc alatt

core-preset-counts-messages-not-content = Üzeneteket számol, nem tartalmat: egy gyors gépelő egy élénk csatornában kiválthatja, ezért bekapcsolás előtt nézd meg az előnézetet.

core-preset-start-from-scratch = Kezdés a nulláról

core-preset-empty-policy-name-add = Egy üres szabályzat. Nevezd el, add hozzá a kívánt szabályokat, és nézd meg az előnézetet, mielőtt bármi lefut.

core-preset-whatever-community-actually-needs = Bármi, amire ennek a közösségnek valóban szüksége van

core-preset-policy-no-rules-catches = A szabály nélküli szabályzat semmit sem kap el, és az előnézet ezt meg is mondja.

core-preset-policy-name = Szabályzat neve

core-preset-what-will-see-list = Amit a listában látni fogsz.

core-preset-add-many-like-any = Adj hozzá annyit, amennyit szeretnél. Bármelyik önmagában is elítélhet.

core-preset-these-channels-ignored-entirely = Ezek a csatornák teljesen figyelmen kívül maradnak.

core-preset-new-policy = Új szabályzat

core-preset-words = Szavak

core-preset-patterns = Minták

core-preset-rules = Szabályok

core-preset-expressions = { $count ->
    [one] { $count } kifejezés
   *[other] { $count } kifejezés
} egyeztetve minden üzenettel.

core-preset-hits = { $count ->
    [one] { $count } találat
   *[other] { $count } találat
}

core-preset-then = { $first }, majd { $next }

core-policy-posted-same-message-other = Ugyanazt az üzenetet posztolta, mint { $count } másik { $count ->
    [one] tag
   *[other] tag
} — „{ $quoted }”

core-policy-joined-burst = { $count } fős rohamban csatlakozott

core-policy-barely-posted = Alig posztolt

core-policy-repeated-one-message-times = Egy üzenetet ismételt { $count ->
    [one] egyszer
   *[other] { $count } alkalommal
}

core-policy-posted-flagged-link = { $count ->
    [one] { $count } megjelölt linket
   *[other] { $count } megjelölt linket
} posztolt

core-policy-posted-flagged-link-s = { $count ->
    [one] { $count } megjelölt linket
   *[other] { $count } megjelölt linket
} posztolt: { $domains }

core-policy-used-time = Használta: { $name } { $count ->
    [one] (egyszer)
   *[other] ({ $count } alkalommal)
}

core-policy-matched-rule = Egyezett a szabállyal: { $rule }

core-policy-long-standing-member = Régóta tag

core-policy-sent-messages = { $count ->
    [one] { $count } üzenetet
   *[other] { $count } üzenetet
} küldött { $seconds } mp alatt

core-raid-community-owner = Közösség tulajdonosa

core-raid-holds-role = Van rangja

core-raid-posted-same-message-other = Ugyanazt az üzenetet posztolta, mint { $count } másik { $count ->
    [one] tag
   *[other] tag
}

core-raid-joined-last-24h = Az elmúlt 24 órában csatlakozott

core-raid-never-posted = Még soha nem posztolt

core-raid-only-message = Csak { $count ->
    [one] { $count } üzenet
   *[other] { $count } üzenet
}

core-raid-repeats-one-message = Egy üzenetet ismétel

core-raid-long-standing-active-member = Régóta aktív tag

core-raid-varied-conversation-history = Változatos beszélgetési előzmények

core-community-svg-supported-community-icons = Az SVG nem támogatott közösségi ikonoknál és szalagképeknél

core-community-relay-stopped-answering = A relé nem válaszol többé

core-community-still-connecting-wait-moment = A(z) { $network } még csatlakozik. Várj egy pillanatot, és próbáld újra.

core-community-none-community-relays-reachable = A közösség egyik reléje sem érhető el ezen: { $network }.

core-community-no-relay-accepted-event = Egy relé sem fogadta el az eseményt

core-community-no-relay-accepted-the-event-within = Egy relé sem fogadta el az eseményt { $seconds } mp-en belül

core-community-only-community-staff-hold = Csak a közösség stábja birtokolja a közösség írókulcsát; kérd meg egy adminisztrátort, hogy küldje újra az előléptetésedet

core-community-already-invite-link-labeled = Már van „{ $label }” címkéjű meghívó linked. Válassz másik címkét.

core-community-needs-permission = { $action } művelethez { $permission } jogosultság kell

core-community-category-needs-name = A kategóriának nevet kell adni

core-community-holds-most-categories = Egy közösségben legfeljebb { $max } kategória lehet

core-community-no-room-another-category = Nincs hely újabb kategóriának

core-community-no-room-between-those = Nincs hely e kategóriák között

core-community-no-room-between-those-channels = Nincs hely e csatornák között

core-community-category-sets-own-permissions = Ez a kategória saját jogosultságokat állít be, ezért az ebben lévő csatorna fölött a Rangok kezelése jogosultság dönt

core-community-duplicate-private-channel-read = Nem duplikálhatsz olyan privát csatornát, amelyet nem olvashatsz

core-community-channel-permissions-set-above = Ennek a csatornának a rangjaid felett beállított jogosultságai vannak, ezért csak nálad magasabban lévő duplikálhatja

core-community-channel-made-but-not = A csatorna létrejött, de nem minden másolódott át rá: { $error }

core-community-no-room-order-these = Nincs hely a sorba rendezésükhöz

core-community-making-channel-private-needs = A csatorna privátra állításához a közösségnek az új rangokon kell lennie

core-community-only-edit-private-channel = Csak olyan privát csatornát szerkeszthetsz, amelyet olvashatsz

core-community-channel-public-every-member = A csatorna nyilvános: minden tag már olvassa

core-community-channel-is-public-every-member-already = A csatorna nyilvános — minden tag már olvassa

core-community-not-authorized-manage-channel = Nincs jogosultságod a csatorna hozzáférésének kezeléséhez

core-community-channel-no-permission-less = A csatornának nincs jogosultság nélküli hozzáférési rangja, amit adhatnál

core-community-channel-public-there-no = A csatorna nyilvános — nincs visszavonható hozzáférés

core-community-owner-supreme-cannot-removed = A tulajdonos a legfőbb, és nem távolítható el

core-community-channel-access-role-not = A csatorna hozzáférési rangja még nem lett feldolgozva — próbáld újra, ha a vezérlősík már kiszolgálja

core-community-we-hold-no-key = Nincs kulcsunk ehhez a csatornához, ezért nem forgathatjuk

core-community-roster-read-whole-no = A névsort nem sikerült teljesen beolvasni, ezért még egy csatorna kulcsa sem lett forgatva

core-community-the-roster-couldn-t-be-read = A névsort nem sikerült teljesen beolvasni, ezért még egy csatorna kulcsa sem lett forgatva; a következő követéskor újrapróbáljuk

core-community-too-many-invite-links = Túl sok meghívó link a szinkronizáláshoz: előbb vonj vissza párat, vagy hagyd lejárni őket

core-community-private-channel-key-not = Ennek a privát csatornának a kulcsa még nem érkezett meg

core-community-copy-invite-list-read = A meghívólistád egy másolatát nem sikerült beolvasni, ezért nem lett felülírva: { $error }

core-community-channel-pins-sealed-under = Ennek a csatornának a kitűzései olyan kulccsal vannak lezárva, amit nem birtokolsz; a kitűzés törölné őket

core-community-channel-already-holds-pins = Ez a csatorna már { $max } kitűzést tartalmaz; előbb vegyél le egyet

core-community-message-not-found-device = Az üzenet nem található ezen az eszközön az előzmények között

core-community-message-wrap-no-longer = Az üzenet burkát a közösség relék már nem szolgálják ki

core-community-message-from-key-epoch = Az az üzenet olyan kulcskorszakból való, amelyet ez az eszköz már nem birtokol

core-community-message-seal-form-cannot = Ennek az üzenetnek a lezárt formája nem tűzhető ki

core-community-message-proof-did-not = Ennek az üzenetnek a bizonyítéka nem volt érvényes

core-community-message-from-root-epoch = Az az üzenet olyan gyökérkorszakból való, amelyet ez az eszköz már nem birtokol

core-community-no-invite-list-found = Nem található meghívólista, amelyből vissza lehetne vonni

core-community-control-plane-read-whole = A vezérlősíkot nem sikerült teljesen beolvasni

core-community-invite-expired = Ez a meghívó lejárt

core-community-invite-link-been-revoked = Ezt a meghívó linket visszavonták

core-community-invite-bundle-not-found = A meghívócsomag nem található aréléken

core-community-timed-out-here-until = Itt időkorlátozás alatt vagy eddig: { $time }

core-community-not-authorized-kick-member = Nincs jogosultságod ennek a tagnak a kirúgásához

core-community-only-time-out-members = Csak a nálad alacsonyabb tagokat korlátozhatod időben, a Tagok időkorlátozása jogosultsággal

core-community-nickname-hold-line-breaks = A becenév nem tartalmazhat sortöréseket vagy vezérlőkaraktereket

core-community-nickname-most-characters = A becenév legfeljebb { $max } karakteres lehet

core-community-change-nickname-here = Itt nem módosíthatod a beceneved

core-community-only-change-nicknames-members = Csak a nálad alacsonyabb tagok becenevét módosíthatod, a Becenevek kezelése jogosultsággal

core-community-do-not-outrank-member = Nem vagy magasabb rangú ennél a tagnál

core-community-rescuing-stranded-members-requires = A elakadt tagok megmentéséhez forgatási jogosultság kell (tulajdonos vagy BAN)

core-community-rescue-requires-split-community = A megmentéshez megosztott közösség kell (nincs birtokolt vezérlő publikus kulcs)

core-community-dissolved-accepts-no-new = Ez a közösség fel lett oszlatva — új moderációs műveletet nem fogad el

core-community-hide-message-channel = Ebben a csatornában nem rejtheted el ezt az üzenetet

core-community-only-owner-dissolve-community = Csak a tulajdonos oszlathat fel közösséget

core-community-been-dissolved-cannot-founded = Ez a közösség fel lett oszlatva; nem alapítható újra

core-community-founding-requires-ban-permission = Az újraalapításhoz BAN jogosultság kell, és az összes eltávolított tagnál magasabb rang

core-community-control-plane-too-deep = A közösség vezérlősíkja túl mély ahhoz, hogy most teljesen beolvasható legyen; az újraalapítás leállt, hogy egy tag se maradjon le.

core-community-do-member = Ezt nem teheted ezzel a taggal

core-community-move-them-voice-channel = Helyezd át őket egy hangcsatornába

core-community-banned-from-community = Ki vagy tiltva ebből a közösségből

core-community-fragment-would-not-open = Egy töredék nem nyílt meg, és lehet, hogy ez a legújabb másolat — az írást megtagadjuk

core-community-no-relay-we-write = Egyik relé sem válaszolt az olvasásra, amelyre írunk

core-community-hold-fragments-refusing-rewrite = { $total } töredékből { $count } van meg — nem írunk felül egy olyan halmazt, amit nem olvastunk végig

core-community-tombstone-published-but-relays = A síremlék közzé lett téve, de nincs a réléken

core-community-admin-rights-synced-device = Az admin jogosultságaid még nincsenek szinkronizálva ezen az eszközön — nyisd meg újra a közösséget, és próbáld újra

core-community-founded-mid-action-epoch = A közösség újraalapult a művelet közben ({ $old }. korszak -> { $new }.); próbáld újra

core-community-hold-community-staff-write = Nem birtokolod a közösség stáb írókulcsát, ezért még nem léptethetsz elő stábtaggá

core-community-held-staff-write-key = A közösség birtokolt stáb írókulcsa sérült; szinkronizálj újra az előléptetés előtt

core-community-only-community-owner-grant = Csak a közösség tulajdonosa adhat @admin rangot

core-community-only-community-owner-revoke = Csak a közösség tulajdonosa vonhat vissza @admin rangot

core-community-managing-roles-needs-manage = A rangok kezeléséhez Rangok kezelése jogosultság kell

core-community-role-current-state-could = A rang jelenlegi állapotát nem sikerült lekérni; próbáld újra, ha a relék már kiszolgálják a vezérlősíkot

core-community-holds-most-roles = Egy közösségben legfeljebb { $max } rang lehet

core-community-there-no-room-beneath = A rangod alatt nincs hely újnak; előbb rendezd át a rangokat

core-community-give-role-permissions-hold = Nem adhatsz egy rangnak olyan jogosultságokat, amelyekkel nem rendelkezel

core-community-only-edit-roles-beneath = Csak a sajátod alatti rangokat szerkesztheted

core-community-role-channel-changed-once = A rang csatornája létrehozás után nem módosítható

core-community-move-permissions-hold = Nem mozgathatod: „{ $role }”, mert olyan jogosultságai vannak, amelyekkel nem rendelkezel

core-community-still-uses-legacy-roster = Ez a közösség még a régi névsort használja

core-community-roles-read-try-again = A közösség rangjait nem sikerült beolvasni; próbáld újra

core-community-no-room-left-bottom = Nincs több hely alul; előbb rendezd át a rangokat

core-community-only-move-roles-beneath = Csak a sajátod alatti rangokat mozgathatod, a sajátod alatti helyre

core-community-no-room-between-those-roles-move = Nincs hely e rangok között; előbb mozgass egy szomszédot

core-community-moving-there-would-take = Ha a(z) „{ $role }” rangot oda mozgatod, elvennéd azoktól a tagoktól, akiknek nem adhatod

core-community-only-delete-roles-beneath = Csak a sajátod alatti rangokat törölheted

core-community-give-everyone-permissions-hold = Nem adhatsz mindenkinek olyan jogosultságokat, amelyekkel nem rendelkezel

core-community-only-channel-permissions-set = Csatornánként csak csatornajogosultságok állíthatók be

core-community-no-such-channel-category = Nincs ilyen csatorna vagy kategória

core-community-owner-holds-every-permission = A tulajdonos mindenhol minden jogosultsággal rendelkezik

core-community-only-set-permissions-hold = Csak olyan jogosultságokat állíthatsz be, amelyekkel rendelkezel, a nálad alacsonyabb rangokra és tagokra

core-community-syncing-swaps-permissions-set = A szinkronizálás olyan jogosultságokat cserél, amelyeket nem állíthatsz be; kérd meg valakit, aki tudja

core-community-change-who-see-private = Nem módosíthatod, ki látja ezt a privát csatornát: neked magadnak sincs hozzáférésed.

core-community-device-hold-channel-key = Ez az eszköz nem birtokolja annak a csatornának a kulcsát

core-community-active-signer-account = Az aktív aláíró nem ez a fiók

core-community-roster-read-whole-no-key-delivered = A névsort nem sikerült teljesen beolvasni; nem lett kulcs kézbesítve

core-community-only-owner-moves-community = Csak a tulajdonos viheti át a közösséget az új rangokra

core-community-already-uses-new-roles = Ez a közösség már az új rangokat használja

core-community-moves-new-roles-most = A közösség legfeljebb { $max } csatornával vihető át az új rangokra

core-community-too-many-roles-carry = Túl sok rang az átviteléhez

core-community-the-control-plane-couldn-t-be = A vezérlősíkot nem sikerült teljesen beolvasni; semmi sem változott

core-community-member-holds-permissions-their = Ennek a tagnak olyan jogosultságai vannak, amelyekkel te nem rendelkezel, ezért a döntései nem őrizhetők meg; kérd meg valakit, aki rendelkezik velük

core-community-member-decided-more-than = Ez a tag többről döntött, mint amennyit egy rekord megőrizhet; semmi sem változott

core-community-member-earlier-record-being = Ennek a tagnak a korábbi rekordját nem szolgálják ki; semmi sem változott, próbáld újra hamarosan

core-community-only-owner-sets-owner = Csak a tulajdonos állíthatja a tulajdonos rangjait

core-community-owner-holds-roles-only = A tulajdonosnak csak az új rangokon lehetnek rangjai

core-community-only-change-roles-members = Csak a nálad alacsonyabb tagok rangjait módosíthatod

core-community-grant-beneath-own-role = Nem adhatod a(z) „{ $role }” rangot: nincs a saját rangod alatt

core-community-remove-beneath-own-role = Nem veheted el a(z) „{ $role }” rangot: nincs a saját rangod alatt

core-community-member-holds-most-roles = Egy tagnak legfeljebb { $max } rangja lehet

core-community-give-opens-access-someone = Nem adhatod: { $what }, mert megnyitja ezt: { $channels }, amihez nincs hozzáférésed. Valakinek, akinek van, kell megadnia, vagy előbb szerezz hozzáférést.

core-community-member-current-grant-could = Ennek a tagnak a jelenlegi jogosultságát nem sikerült lekérni; próbáld újra, ha a relék már kiszolgálják a vezérlősíkot

core-community-editing-banlist-needs-ban = A tiltólista szerkesztéséhez BAN jogosultság kell

core-community-you-do-not-outrank-a-member = Nem vagy magasabb rangú annál a tagnál, akit ez a kitiltás érint

core-community-private-channel-details-sealed = Ennek a privát csatornának a részletei olyan kulccsal vannak lezárva, amely ennél az eszköznél nincs meg

core-community-history-read-full-try = A közösség előzményeit nem sikerült teljesen beolvasni; próbáld újra egy pillanat múlva

core-move-relay-address = A(z) { $address } nem relécím

core-move-community-needs-least-one = A közösségnek legalább egy relé kell

core-move-community-lists-most-relays = Egy közösség legfeljebb { $max } relét listázhat

core-move-answer = A(z) { $relay } nem válaszolt

core-move-account-changed-during-move = A fiók megváltozott a költözés közben

core-move-accept-which-concord-community = A(z) { $relay } nem fogadja el ezt: { $what }, amire egy Concord-közösségnek szüksége van, ezért semmi sem változott. Ezt válaszolta: { $error }

core-move-rate-limiting-check-relay = Korlátozta az ellenőrzést, és egy olyan relé, amely terhelés alatt eldobja, amit elfogadott, elveszítené a közösség posztjait, amikor nagy a forgalom.

core-move-said-saved-test-but = A(z) { $relay } azt mondta, hogy elmentett egy teszt { $what } eseményt, de nem szolgálja ki vissza, ezért semmi sem változott.{ $load }

core-move-only-reached-over-device = A(z) { $relay } csak ezen át érhető el: { $kind }, és ez az eszköz most nem használja ezt: { $kind }, ezért nem lehetett ellenőrizni, és semmi sem változott.

core-move-checking = A(z) { $relay } ellenőrzése

core-move-checking-relays = { $count ->
    [one] { $count } relé ellenőrzése
   *[other] { $count } relé ellenőrzése
}

core-move-copying-message-history-far = Üzenetelőzmények másolása (eddig { $count })

core-move-refused-some-message-history = A(z) { $relay } elutasított néhány üzenetelőzményt ({ $error })

core-move-catching-up-anything-posted = Közben posztoltak utolérése

core-move-channel-histories-read-whole = { $count ->
    [one] { $count } csatorna előzményeit
   *[other] { $count } csatorna előzményeit
} nem sikerült teljesen beolvasni a régi relékről, ezért néhány régi poszt hiányozhat az újakon

core-move-reading-community-from-relays = A közösség beolvasása a reléiről

core-move-none-relays-could-read = Egyik relé sem volt olvasható

core-move-read-end = A(z) { $relay } nem volt végig olvasható

core-move-read-whole = Nem lehetett teljesen beolvasni

core-move-community-rules-read-full = A közösség szabályait nem sikerült teljesen beolvasni ({ $error }), ezért semmi sem változott.

core-move-parts-community-history-read = A közösség előzményeinek { $count ->
    [one] { $count } részét
   *[other] { $count } részét
} nem sikerült teljesen beolvasni a régi reléiről

core-move-copying-community-structure = A közösség szerkezetének másolása

core-move-accept-all-community-events = A(z) { $relay } nem fogadta el a közösség összes eseményét, ezért semmi sem változott. Ezt válaszolta: { $error }

core-move-confirming-holds = Annak megerősítése, hogy a(z) { $relay } tárolja

core-move-accepted-community-events-but = A(z) { $relay } elfogadta a közösség eseményeit, de nem szolgálja ki mindet vissza, ezért semmi sem változott.

core-move-announcing-move = A költözés bejelentése

core-move-community-no-longer-held = Ezt a közösséget már nem birtokolod

core-move-community-relays-changed-while = A közösség relé megváltoztak a költözés futása közben, ezért semmi sem lett bejelentve; próbáld újra

core-move-none-current-relays-took = A jelenlegi relék egyike sem vette át a bejelentést, így a tagok nem értesülhettek a költözésről, és semmi sem változott ({ $error })

core-move-take-announcement = A(z) { $relay } nem vette át a bejelentést ({ $error })

core-move-updating-community-list = A közösséglistád frissítése

core-channel-join-calls-channel = Ebben a csatornában nem csatlakozhatsz hívásokhoz

core-channel-only-channel-writers-post = Itt csak a csatorna írói posztolhatnak

core-crypto-account-changed-before-write = A fiók megváltozott az írás előtt; a kulcsa már nincs feloldva

core-crypto-decryption-failed-wrong-key = A visszafejtés sikertelen (rossz kulcs vagy sérült adat)

core-crypto-account-key-derivation-from = A fiók kulcsszármaztatása egy újabb Vectortól származik; frissíts a feloldáshoz

core-crypto-account-key-derivation-record = A fiók kulcsszármaztatási rekordja sérült

core-crypto-account-encryption-changed-while = A fiók titkosítása megváltozott feloldás közben; add meg újra a PIN-t

core-crypto-incorrect-password = Helytelen jelszó

core-crypto-encryption-failed = A titkosítás sikertelen: { $error }

core-crypto-file-too-large-encrypt = A fájl túl nagy ahhoz, hogy egy mellékletként titkosítsuk (64 GiB felett)

core-crypto-refusing-download-name-outside = A letöltési mappán kívüli letöltési név elutasítva

core-crypto-file-changed-while-being = A fájl megváltozott küldés közben. Csatold újra a küldéshez.

core-delete-account-changed-before-deletion = A fiók megváltozott, mielőtt a törlés alá lett írva

core-emoji-pack-not-found-any = A csomag egyik réléen sem található

core-emoji-equip-most-packs-remove = Legfeljebb { $max } csomagot használhatsz. Távolíts el egyet egy újabb hozzáadásához.

core-emoji-pack-hold-most-emojis = Egy csomag legfeljebb { $max } emojit tartalmazhat.

core-emoji-cannot-delete-pack-own = Nem törölhetsz olyan csomagot, ami nem a tiéd

core-emoji-account-swapped-during-reorder = A fiók kicserélődött az átrendezés közben — megszakítva

core-send-too-large-send-once = Túl nagy a küldéshez: { $size } titkosítva, a relék legfeljebb 64 KB-ot fogadnak

core-send-read-file = Nem sikerült beolvasni a fájlt: { $error }

core-send-upload-failed = A feltöltés sikertelen:

core-send-upload-failed-error = A feltöltés sikertelen: { $error }

core-send-no-relay-accepted-message = Egy relé sem fogadta el az üzenetet.

core-send-failed-send-dm-after = A közvetlen üzenet küldése { $max } próbálkozás után sem sikerült (egy relé sem fogadta el az ajándékcsomagolást)

core-send-invalid-npub = Érvénytelen npub: { $error }

core-i2p-service-port-i2p-sam = A(z) { $port } porton lévő szolgáltatás nem I2P SAM híd.

core-i2p-sam-port = SAM { $version } a(z) { $port } porton

core-i2p-not-answering = Nem válaszol

core-i2p-building = Építés… { $seconds } mp

core-i2p-off-i2p-only = Ki (Csak I2P)

core-i2p-no-outproxy-answering = Egyik kimenő proxy sem válaszol

core-i2p-through = Ezen keresztül: { $name }

core-i2p-not-used-yet = Még nincs használatban

core-i2p-reach-i2p-router-127 = Nem érem el az I2P-routeredet itt: 127.0.0.1:{ $port }.

core-i2p-router-open-session = A routered nem tudott munkamenetet nyitni: { $error }

core-i2p-lost-i2p-session-reconnecting = Megszakadt az I2P-munkamenet. Újracsatlakozás.

core-i2p-refused-port = Elutasította a(z) { $port } portot ({ $code })

core-i2p-busy = Foglalt ({ $code })

core-i2p-router-closed-session = A router lezárta a munkamenetet

core-i2p-router-closed-connection = A router bontotta a kapcsolatot

core-i2p-no-router-answered-port = Egy router sem válaszolt a(z) { $port } porton

core-i2p-found-router-sam = Találtam egy routert. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Ezen a porton egy router sem válaszolt.

core-i2p-port-sam-bridge = Ez a port nem SAM-híd.

core-i2p-router-asks-sam-username = A routered SAM-felhasználónevet és jelszót kér.

core-i2p-router-turned-down-sam = A routered elutasította a SAM-felhasználónevet vagy jelszót.

core-i2p-router-sam-too-old = A routered SAM-je túl régi. A Vectorhoz 3.2-es vagy újabb kell.

core-i2p-router-speaks-sam-vector = A routered SAM { $version } verziót használ. A Vectorhoz 3.2-es vagy újabb kell.

core-i2p-looking = Keresés…

core-i2p-tunnels = Alagutak

core-i2p-ready = Kész

core-i2p-waiting = Várakozás…

core-image-svg-images-supported-use = Az SVG-képek nem támogatottak; használj PNG, JPEG, GIF vagy WebP formátumot

core-image-not-image-vector-read = Nem olyan kép, amit a Vector el tud olvasni (PNG, JPEG, GIF vagy WebP)

core-image-read-strip-metadata = Ezt a(z) { $format } fájlt nem sikerült beolvasni a metaadatai eltávolításához

core-image-x-too-many-pixels = A kép mérete { $width }x{ $height }: túl sok képpont az újrakódoláshoz

core-image-brought-under-kb = A kép nem csökkenthető { $size } KB alá

core-image-gif-declares-x-canvas = Ez a GIF { $width }x{ $height } méretű vásznat jelez; legfeljebb 4096x4096 lehet

core-inbox-i2p-only-their-inbox = Az Csak I2P mód be van kapcsolva, ezért a postafiók-relék ki vannak kapcsolva.

core-inbox-their-inbox-relays-only = A postafiók-relék csak ezen érhetők el: { $network }.

core-inbox-none-their-inbox-relays = A postafiók-relék egyike sem érhető el ezen a hálózaton.

core-inbox-i2p-only-vector-find = Az Csak I2P mód be van kapcsolva, ezért a Vector nem találja a postafiók-reléket.

core-inbox-vector-find-their-inbox = A Vector nem találja a postafiók-reléket ezen a hálózaton.

core-app-dms-no-per-message = A közvetlen üzeneteknek nincs üzenetenkénti lejárata

core-app-only-own-author-withdraw = Csak a szerzője vonhat vissza egy reakciót

core-app-empty-image-file = Üres képfájl

core-app-no-blossom-servers-configured = Nincs Blossom-szerver beállítva

core-app-not-vector-invite-link = Nem Vector-meghívólink

core-app-community-been-dissolved-invite = Ez a közösség megszűnt — a meghívó törölve lett

core-app-npub-hex-pubkey = A(z) { $bot } nem npub vagy hexadecimális nyilvános kulcs

core-app-empty-file = Üres fájl

core-app-community-been-dissolved = Ez a közösség megszűnt

core-app-reacted-message-not-found = A reakcióval jelölt üzenet nem található

core-app-message-not-found-already = Az üzenet nem található (talán már törölték?)

core-app-no-such-channel-community = Nincs ilyen csatorna ebben a közösségben

core-app-private-channel-no-key = Ennek a privát csatornának még nincs kulcsa (új kulcs kézbesítésére vár)

core-app-moderation-tools-require-concord = A moderálóeszközökhöz Concord v2 közösség kell

core-app-policies-require-concord-v2 = A szabályzatokhoz Concord v2 közösség kell

core-app-policy-exceeds-maximum-document = A szabályzat meghaladja a maximális dokumentumméretet

core-app-none-relays-answered = A relék egyike sem válaszolt

core-app-founding-requires-concord-v2 = Az újraalapításhoz Concord v2 közösség kell

core-app-kicking-requires-concord-v2 = A kirúgáshoz Concord v2 közösség kell

core-app-pins-only-available-concord = A kitűzések csak Concord v2 közösségekben érhetők el

core-app-message-not-pinned = Ez az üzenet nincs kitűzve

core-app-pin-carries-no-attachment = Ennek a kitűzésnek nincs melléklete

core-app-roles-need-concord-v2 = A rangokhoz Concord v2 közösség kell

core-app-new-roles-channel-access = Az új rangoknál a csatorna-hozzáférést magán a csatornán kell beállítani

core-app-needs-concord-v2-community = Ehhez Concord v2 közösség kell

core-app-rescuing-requires-concord-v2 = A mentéshez Concord v2 közösség kell

core-app-community-image-url-refused = A közösség képének URL-jét elutasították: { $error }

core-app-community-image-too-large = A közösség képe túl nagy

core-app-community-image-failed-integrity = A közösség képe nem felelt meg az integritásellenőrzésen

core-app-relay-address = A(z) { $relay } nem relécím

core-app-voice-relay-https-address = { $relay }: a hangrelé https:// cím

core-app-most-voice-relays = Legfeljebb { $max } hangrelé

core-app-join-leave-messages-go = A csatlakozási és kilépési üzenetek egy csevegőcsatornába kerülnek

core-app-new-members-start-public = Az új tagok egy nyilvános szöveges vagy fórumcsatornában kezdenek

core-app-send-uncompressed-share = { $error }; küldd tömörítetlenül, hogy úgy oszd meg, ahogy van

core-app-invalid-nsec = Érvénytelen nsec: { $error }

core-media-file-changed-while-being = A fájl megváltozott, miközben áthelyezték

core-media-keep-file = Nem sikerült megtartani a fájlt: { $error }

core-net-only-http-urls-allowed = Csak HTTP(S) URL-ek engedélyezettek

core-net-private-internal-ip-addresses = A privát/belső IP-címek nem engedélyezettek

core-net-local-hostnames-not-allowed = A helyi gépnevek nem engedélyezettek

core-net-vector-open-local-proxy = A Vector nem tudta megnyitni a helyi proxyját.

core-net-network-changed = A hálózat megváltozott.

core-embed-not-post-article-video = Nem bejegyzés-, cikk- vagy videóhivatkozás

core-embed-not-found-any-relay = Egyik relén sem található

core-embed-repost-say-what-reposted = Ez az újraosztás nem mondja meg, mit osztottak újra

core-embed-reposted-post-wasn-found = Az újraosztott bejegyzés nem található

core-embed-unsupported-nostr-event-kind = Nem támogatott Nostr-esemény (típus: { $kind })

core-notify-sent-message = Üzenetet küldött

core-notify-sent-you-a-message = Üzenetet küldött neked

core-notify-new-message = Új üzenet

core-notify-received-message = Üzenetet kaptál

core-pins-pin-up-chats-unpin = Legfeljebb { $max } csevegést tűzhetsz ki — előbb vegyél le egyet

core-pins-chat-not-pinned = Ez a csevegés nincs kitűzve

core-profile-relays-one-vector-read = A relékre mentett profilodat a Vector nem tudja olvasni, ezért érintetlenül hagyta

core-profile-find-profile-relays = Nem találtam a profilodat a reléiden

core-profile-read-profile-from-relays = Nem sikerült beolvasni a profilodat a reléidről

core-rail-arranged-newer-version-vector = Ezt a sávot a Vector egy újabb verziója rendezte el

core-rail-holds-most-folders = Egy sáv legfeljebb { $max } mappát tartalmazhat

core-rail-no-such-folder = Nincs ilyen mappa

core-rail-no-such-row = Nincs ilyen sor

core-rail-no-such-community = Nincs ilyen közösség

core-download-file-exceeds-maximum-download = A fájl meghaladja a maximális letöltési méretet

core-download-cancelled = Letöltés megszakítva

core-download-failed-prepare-download = Nem sikerült előkészíteni a letöltést

core-download-failed-save-download = Nem sikerült menteni a letöltést

core-expiry-message-already-expired = Ez az üzenet már lejárt

core-signer-network-changed-try-again = A hálózat megváltozott. Próbáld újra.

core-signer-connected-yet = Az aláíród még nincs csatlakoztatva.

core-signer-invalid-bunker-url = Érvénytelen bunker URL: { $error }

core-start-pinned = Ez nem tűzhető ki

core-start-pins-were-arranged-newer = A kitűzéseidet a Vector egy újabb verziója rendezte el; frissíts a módosításhoz

core-start-holds-up-pins = A Start legfeljebb { $max } kitűzést tárol

core-sync-archive-full-chats = Az archívum megtelt ({ $max } csevegés)

core-sync-still-syncing-settings-try = A beállításaid szinkronizálása még tart, próbáld újra egy pillanat múlva

core-sync-list-full-would-no = Ez a lista megtelt: már nem férne el egy eseményben

core-tor-exit-timed-out-reaching = A Tor kilépő csomópont időtúllépést kapott a szerver elérésekor.

core-tor-timed-out-building-path = A Tor időtúllépést kapott az útvonal építésekor. Próbáld újra.

core-tor-server-refused-connection-from = Ez a szerver elutasította a Tor felőli kapcsolatot.

core-tor-no-tor-exit-allows = Egy Tor kilépő csomópont sem engedi ezt a portot.

core-tor-exit-find-server = A Tor kilépő csomópont nem találta ezt a szervert.

core-tor-exit-reach-server = A Tor kilépő csomópont nem érte el ezt a szervert.

core-tor-server-closed-connection = Ez a szerver bontotta a kapcsolatot.

core-tor-relays-busy-try-again = A Tor-relék elfoglaltak. Próbáld újra.

core-tor-onion-service-found = Ez az onion szolgáltatás nem található.

core-tor-onion-service-online-right = Ez az onion szolgáltatás most nem elérhető.

core-tor-reach-onion-service = Nem sikerült elérni ezt az onion szolgáltatást.

core-tor-onion-service-answered-incorrectly = Ez az onion szolgáltatás hibásan válaszolt.

core-tor-onion-service-needs-key = Ehhez az onion szolgáltatáshoz olyan kulcs kell, amellyel a Vector nem rendelkezik.

core-tor-onion-address-valid = Ez az onion cím nem érvényes.

core-tor-reach-server = A Tor nem érte el ezt a szervert.

core-tor-needs-data-directories = A Tornak szüksége van az adatkönyvtáraira.

core-tor-timed-out-after = A Tor időtúllépést kapott { $seconds } mp után.

core-tor-closed-connection = A Tor bontotta a kapcsolatot.

core-tor-program-port-tor = Az ezen a porton futó program nem a Tor.

core-tor-refused-vector-connection = A Tor elutasította a Vector kapcsolatát.

core-tor-answered-incorrectly = A Tor hibásan válaszolt.

core-tor-exit-policy-refused-connection = A Tor kilépési szabályzata elutasította ezt a kapcsolatot.

core-tor-exit-reach-server-network = A Tor kilépő csomópont nem érte el ennek a szervernek a hálózatát.

core-tor-onion-service-descriptor-invalid = Ennek az onion szolgáltatásnak a leírója érvénytelen.

core-tor-waiting-tor-port-open = Várakozás a Torra a(z) { $port } porton. Nyisd meg a Tor Browsert, vagy indítsd el a tor-t.

core-tor-waiting-tor-open-tor = Várakozás a Torra. Nyisd meg a Tor Browsert, vagy indítsd el a tor-t.

core-tor-vector-built-without-tor = A Vector a `tor` funkció nélkül készült.

core-tor-install-via-brew-install = Telepítés: `brew install obfs4proxy`.

core-tor-install-via-apt-install = Telepítés: `apt install obfs4proxy` (vagy a disztribúciód csomagkezelőjével).

core-tor-download-obfs4proxy-exe-from = Töltsd le az `obfs4proxy.exe` fájlt a torproject.org oldalról, és add hozzá a PATH-hoz.

core-tor-obfs4-supported-android-yet = Az Obfs4 Androidon még nem támogatott.

core-tor-install-obfs4proxy-platform-add = Telepítsd az `obfs4proxy`-t a platformodhoz, és add hozzá a PATH-hoz.

core-tor-obfs4-bridges-configured-but = Obfs4 hidak vannak beállítva, de az `obfs4proxy` (vagy `lyrebird`) nem található. { $hint }

core-tor-not-running = A Tor nem fut

core-transfer-code-look-right-number = Ez a kód nem tűnik jónak. Egy szám és három szó, például 7-orbit-lemon-stage.

core-transfer-one-code-words-check = A(z) „{ $word }” nem szerepel a kódszavak között. Ellenőrizd a helyesírást.

core-transfer-account-no-key-device = Ehhez a fiókhoz nincs kulcs ezen az eszközön, amit át lehetne vinni

core-transfer-newer-transfer-replaced-one = Egy újabb átvitel leváltotta ezt

core-transfer-no-transfer-running = Nincs futó átvitel

core-transfer-codes-match-check-code = A kódok nem egyeztek. Ellenőrizd a kódot, és próbáld újra.

core-transfer-another-device-tried-use = Egy másik eszköz megpróbálta használni ezt a kódot, ezért az átvitel leállt. Kezdd újra egy új kóddal.

core-transfer-both-devices-signed-new = Mindkét eszközön be vagy jelentkezve. Az új eszközön a bejelentkezési képernyőn válaszd a Bejelentkezés másik eszközzel lehetőséget.

core-transfer-neither-device-signed-signed = Egyik eszközön sem vagy bejelentkezve. A bejelentkezett eszközön nyisd meg a Beállításokat, és válaszd a Bejelentkezés másik eszközön lehetőséget.

core-transfer-other-device-running-different = A másik eszközön a Vector más verziója fut. Frissítsd mindkettőt, és próbáld újra.

core-transfer-declined-other-device = Az átvitelt elutasítottad a másik eszközödön.

core-transfer-account-arrive-intact-nothing = A fiók nem érkezett meg sértetlenül, ezért semmi sem lett mentve. Próbáld újra.

core-transfer-number-entered-wrong-too = A számot túl sokszor adták meg hibásan. Kezdd újra.

core-transfer-something-went-wrong-between = Hiba történt az eszközök között. Próbáld újra.

core-transfer-both-devices-same-side = Mindkét eszköz az átvitel ugyanazon oldalán áll. Az egyiknek bejelentkezettnek, a másiknak újnak kell lennie.

core-transfer-the-number-was-entered-wrong-too = A számot túl sokszor adták meg hibásan a másik eszközödön. Kezdd újra.

core-transfer-other-device-stopped-waiting = A másik eszközöd már nem vár. Kezdd újra.

core-transfer-cancelled-other-device = Az átvitelt megszakítottad a másik eszközödön.

core-transfer-lost-connection-relays-check = Megszakadt a kapcsolat a relékkel. Ellenőrizd a kapcsolatot és az eszköz óráját.

core-transfer-nothing-happened-while-transfer = Egy ideig nem történt semmi, ezért az átvitel leállt. Kezdd újra, ha készen állsz.

core-transfer-code-expired-start-again = A kód lejárt. Kezdd újra egy újjal.

core-transfer-reach-relays-check-connection = Nem sikerült elérni a reléket. Ellenőrizd a kapcsolatot, és próbáld újra.

core-network-valid-server-address = Ez nem érvényes szervercím.

core-network-enter-b32-i2p-address = Adj meg egy .b32.i2p címet.

core-network-enter-onion-address = Adj meg egy .onion címet.

core-network-addresses-supported-yet = A(z) { $kind } címek még nem támogatottak.

core-network-already-running = Már fut egy hálózat.

core-network-add-up-8-outproxies = Legfeljebb 8 kimenő proxyt adhatsz hozzá.

core-network-enter-name-up-32 = Adj meg egy legfeljebb 32 karakteres nevet.

core-network-enter-b32-i2p-i2p = Adj meg egy .b32.i2p vagy .i2p címet.

core-network-outproxy-already-list = Ez a kimenő proxy már szerepel a listán.

core-network-keep-one-outproxy-turn = Hagyj bekapcsolva egy kimenő proxyt, vagy kapcsold be a Csak I2P módot.

core-network-save-applies-until-vector = Ezt nem sikerült menteni. A Vector újraindulásáig érvényes.

core-network-i2p-address = I2P-cím

core-network-vector-still-connecting = A Vector még csatlakozik.

core-network-still-connecting = A(z) { $network } még csatlakozik.

core-network-cant-reach-tor = A Tor nem érhető el itt: 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Ez az I2P-név nincs a routered címjegyzékében. Használd a .b32.i2p címét.

core-network-i2p-address-online-right = Ez az I2P-cím most nem elérhető.

core-network-outproxy-reach-server = A(z) { $name } kimenő proxy nem érte el ezt a szervert.

core-network-no-outproxy-here-allows = Egyik kimenő proxy sem engedi a(z) { $port } portot.

core-network-timed-out = Időtúllépés.

core-network-use-wss-ws-i2p = Használj wss://-t, vagy ws://-t .i2p vagy .onion cím esetén.

core-network-relay-url-must-include = A relé URL-jének tartalmaznia kell egy gazdagépet

core-network-server-only-reachable-over = Ez a szerver csak ezen érhető el: { $network }.

core-network-vector-reach-addresses-yet = A Vector még nem éri el a(z) { $network } címeket.

core-network-i2p-only-server-off = A Csak I2P mód be van kapcsolva, ezért ez a szerver ki van kapcsolva.

core-network-i2p-reach-bare-ip = Az I2P nem érhet el egy csupasz IP-címet.

core-network-local-addresses-reachable-over = A helyi címek nem érhetők el I2P-n keresztül.

core-network-blocked = Letiltva: { $detail }

core-network-inside = { $network } hálózaton belül

core-network-through = Ezen át: { $address }

core-network-through-tor = Toron keresztül

core-network-through-outproxy = A(z) { $name } kimenő proxyn keresztül

core-network-through-an-outproxy = Kimenő proxyn keresztül

core-network-build-include = Ez a build nem tartalmazza ezt: { $network }.

core-network-look-up-i2p-only = Csak I2P módban nem kereshető fel.

core-network-relay-list = Ez a relé nem listáz ilyet: { $noun }.

core-network-relay-lists = Ez a relé listáz ilyet: { $noun }.

core-network-checked-serves = Ellenőrizve. Ezt szolgálja ki: { $host }.

core-network-address-serve-vector-use = Ez a cím nem szolgálja ki ezt: { $host }. A Vector nem fogja használni.

core-network-connect-check-address = Csatlakozz ide: { $network }, hogy ellenőrizd a címet.

core-network-server-no-yet = Ennek a szervernek még nincs ilyenje: { $address }.

core-network-cancelled = Megszakítva.

core-wallpaper-image-too-large-mb = A kép túl nagy ({ $size } MB). A háttérképek legfeljebb { $max } MB-osak lehetnek.

core-wallpaper-wallpapers-must-image-files = A háttérkép csak képfájl lehet.

core-wallpaper-svg-too-complex-use = Ez az SVG túl összetett háttérképnek.

core-wallpaper-no-wallpaper-preview-publish = Nincs közzétehető háttérkép-előnézet. Előbb válassz egy képet.

core-wallpaper-upload-failed = A háttérkép feltöltése nem sikerült: { $error }

core-wallpaper-send-wallpaper-check-relays = Nem sikerült elküldeni a háttérképet. Ellenőrizd, hogy a közös reléitek elérhetők-e, majd próbáld újra. ({ $error })

core-wallpaper-download-failed = A háttérkép letöltése nem sikerült: { $error }

core-wallpaper-remove-wallpaper-check-relays = Nem sikerült eltávolítani a háttérképet. Ellenőrizd, hogy a közös reléitek elérhetők-e, majd próbáld újra. ({ $error })

core-permission-read-clipboard = Vágólap olvasása

core-permission-write-clipboard = Vágólap írása

core-permission-autoplay-media = Média automatikus lejátszása

core-permission-screen-capture = Képernyőrögzítés

core-permission-midi-devices = MIDI-eszközök

core-permission-keep-screen = Képernyő bekapcsolva tartása

core-permission-speaker-selection = Hangszóró kiválasztása

core-permission-light-sensor = Fényérzékelő

core-permission-access-microphone-voice-chat = Hozzáférés a mikrofonhoz hangcsevegéshez vagy felvételhez

core-permission-access-camera-video-calls = Hozzáférés a kamerához videohívásokhoz vagy fotókhoz

core-permission-access-device-location = Hozzáférés az eszközöd helyadataihoz

core-permission-read-text-from-clipboard = Szöveg olvasása a vágólapról

core-permission-copy-text-clipboard = Szöveg másolása a vágólapra

core-permission-enter-fullscreen-mode = Teljes képernyős mód bekapcsolása

core-permission-automatically-play-audio-video = Hang és videó automatikus lejátszása

core-permission-capture-screen-window = A képernyőd vagy ablakod rögzítése

core-permission-connect-midi-instruments-controllers = Csatlakozás MIDI-hangszerekhez és vezérlőkhöz

core-permission-play-video-floating-window = Videó lejátszása lebegő ablakban

core-permission-prevent-screen-from-sleeping = A képernyő elalvásának megakadályozása

core-permission-choose-which-speaker-use = A hanghoz használt hangszóró kiválasztása

core-permission-detect-device-acceleration-movement = Az eszköz gyorsulásának és mozgásának érzékelése

core-permission-detect-device-rotation-orientation = Az eszköz forgásának és tájolásának érzékelése

core-permission-access-compass-magnetic-field = Hozzáférés az iránytű- és mágneses tér adataihoz

core-permission-detect-ambient-light-levels = A környezeti fény szintjének érzékelése

core-permission-connect-bluetooth-devices = Csatlakozás Bluetooth-eszközökhöz

core-permission-camera = Kamera

core-permission-location = Helyadatok

core-permission-fullscreen = Teljes képernyő

core-permission-accelerometer = Gyorsulásmérő

core-permission-gyroscope = Giroszkóp

core-permission-magnetometer = Magnetométer

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = A listázás megtartja az App ID-ját

core-miniapp-only-publisher-edit-listing = Ezt a listázást csak a kiadója szerkesztheti

core-miniapp-realtime-unavailable = A valós idejű működés nem érhető el: { $error }

core-miniapp-not-community-channel = Nem közösségi csatorna

core-miniapp-invalid-mini-app = Érvénytelen Mini App: { $error }

core-miniapp-invalid-manifest-too-large = Érvénytelen manifest: túl nagy

core-miniapp-invalid-manifest = Érvénytelen manifest: { $error }

core-search-prepare-failed = Nem sikerült előkészíteni a keresési lekérdezést: { $error }

core-search-query-failed = Nem sikerült futtatni a keresési lekérdezést: { $error }
