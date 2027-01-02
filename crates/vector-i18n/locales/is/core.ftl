### is: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Upphleðslan stöðvaðist: { $server } tók ekki við neinu í { $seconds } sek. (búið var að senda { $sent } af { $total } bætum)

core-upload-stalled-received-all-bytes = Upphleðslan stöðvaðist: { $server } tók við öllum { $total } bætunum en svaraði ekki innan { $seconds } sek.

core-upload-request-failed = Ekki tókst að hefja upphleðslu: { $error }

core-upload-no-upload-attempts-were = Engin tilraun var gerð til að hlaða upp

core-upload-accepted-upload-but-blob = { $server } tók við skránni en ekki er hægt að sækja hana þaðan aftur

core-upload-no-media-server-configured = Enginn gagnaþjónn er skráður.

core-upload-accept-files = { $host } tekur ekki við skrám af gerðinni { $kind }.

core-upload-refused-files-before = { $host } hefur áður hafnað skrám sem eru { $size }.

core-upload-today-upload-allowance-used = Kvóti dagsins hjá { $host } er búinn ({ $used } af { $limit }). Hann endurnýjast á miðnætti (UTC).

core-upload-today-s-upload-allowance-on-is = Kvóti dagsins hjá { $host } er búinn. Hann endurnýjast á miðnætti (UTC).

core-upload-storage-full-delete-some = Geymsluplássið þitt hjá { $host } er fullt ({ $used } af { $limit }). Eyddu einhverjum skrám þar eða notaðu annan netþjón.

core-upload-storage-full = Geymsluplássið þitt hjá { $host } er fullt.

core-upload-allows-files-up-account = { $host } leyfir skrár upp að { $limit } fyrir aðganginn þinn.

core-upload-accept-file-large = { $host } tekur ekki við svona stórri skrá.

core-upload-accept-kind-file = { $host } tekur ekki við skrám af þessari gerð.

core-upload-only-takes-uploads-from = { $host } tekur aðeins við skrám frá Vector-aðgöngum sem þjónninn þekkir. { $detail }

core-upload-rate-limiting-try-again = { $host } tekur ekki við fleiri beiðnum frá þér í bili. Reyndu aftur eftir { $seconds } sek.

core-upload-is-rate-limiting-you-try-again = { $host } tekur ekki við fleiri beiðnum frá þér í bili. Reyndu aftur eftir smástund.

core-upload-out-space = Allt pláss er búið hjá { $host }.

core-upload-blocked-file = { $host } hefur lokað á þessa skrá.

core-upload-vector-checking-time-relays = Vector er að bera klukkuna saman við endurvarpana þína. Reyndu aftur eftir augnablik.

core-upload-turn-decentralised-clock-settings = Kveiktu á „Dreifð klukka“ í stillingunum eða láttu tækið stilla klukkuna sjálfkrafa.

core-upload-rejected-upload-signature-timestamp = { $host } hafnaði tímanum á undirritun skrárinnar. Klukkan í þessu tæki gæti verið vitlaus.

core-upload-rejected-upload-authorization = { $host } leyfði ekki upphleðsluna ({ $detail }).

core-upload-hit-internal-error = Innri villa kom upp hjá { $host }.

core-upload-refused-vector-upload-signature = { $host } tók undirritun Vector ekki gilda ({ $detail }).

core-upload-having-trouble-http = { $host } á í vandræðum (HTTP { $status }).

core-upload-request-failed-short = Ekki tókst að hefja upphleðslu

core-upload-cancelled = Hætt við upphleðslu

core-upload-stalled = Upphleðslan stöðvaðist

core-upload-stopped-accepting-file-mid = { $host } hætti að taka við skránni í miðju kafi.

core-upload-could-not-reached = Ekki náðist samband við { $host }.

core-upload-altered-file-instead-storing = { $host } breytti skránni í stað þess að geyma hana óbreytta.

core-upload-no-media-server-is-configured-add = Enginn gagnaþjónn er skráður. Bættu honum við í Stillingar → Net.

core-upload-no-media-server-accepted = Enginn gagnaþjónn tók við skránni:

core-upload-i2p-only-media-servers = Slökkt er á gagnaþjónunum þínum á meðan kveikt er á „Aðeins I2P“.

core-upload-take-uploads-from-account = { $host } tekur ekki við skrám frá þessum aðgangi.

core-upload-allows-files-up = { $host } leyfir skrár upp að { $bytes }.

core-upload-invalid-server-url = Ógild vefslóð netþjóns: { $error }

core-upload-clock-slow = Samkvæmt { $host } er klukkan í þessu tæki um það bil { $span } of sein. { $hint }

core-upload-clock-fast = Samkvæmt { $host } er klukkan í þessu tæki um það bil { $span } of fljót. { $hint }

core-span-seconds = { $count ->
    [one] { $count } sekúndu
   *[other] { $count } sekúndum
}

core-span-minutes = { $count ->
    [one] { $count } mínútu
   *[other] { $count } mínútum
}

core-span-hours = { $count ->
    [one] { $count } klukkustund
   *[other] { $count } klukkustundum
}

core-span-days = { $count ->
    [one] { $count } degi
   *[other] { $count } dögum
}

core-media-server-url-cannot-empty = Það vantar vefslóð

core-media-server-url-must-use-https = Vefslóðin þarf að byrja á https:// eða http://

core-media-server-url-must-include-host = Það vantar hýsilheiti í vefslóðina

core-media-server-invalid-url = Ógild vefslóð: { $error }

core-reaction-message-reached-reaction-limit = Ekki er pláss fyrir fleiri viðbrögð við þessum skilaboðum

core-reaction-used-all-new-reactions = Þú getur ekki bætt fleiri nýjum viðbrögðum við þessi skilaboð

core-call-calls-not-available = Símtöl eru ekki í boði

core-call-voice-available-platform-yet = Símtöl eru ekki enn í boði á þessu stýrikerfi

core-call-not-available-platform = Ekki í boði á þessu stýrikerfi

core-call-not-valid-npub = Þetta er ekki gilt npub

core-call-leave-voice-channel-first = Farðu fyrst af raddrásinni

core-call-already-call = Þú ert nú þegar í símtali

core-call-no-incoming-call-accept = Það er ekkert símtal til að svara

core-call-no-call = Ekkert símtal

core-call-they-cannot-receive-video = Viðmælandinn getur ekki tekið á móti myndsímtali

core-call-their-vector-cannot-play = Viðmælandinn er með eldri útgáfu af Vector sem getur ekki spilað myndina frá þér.

core-call-screen-recording-off-vector = Kerfisstillingarnar leyfa Vector ekki að taka upp skjáinn

core-voice-not-call = Þú ert ekki í þessu símtali

core-voice-unavailable = Raddspjall er ekki í boði: { $error }

core-voice-end-call-first = Ljúktu símtalinu þínu fyrst

core-voice-channel = Þetta er ekki raddrás

core-voice-channel-key-hasn-arrived = Lykillinn að þessari rás hefur ekki borist enn

core-voice-connect-channel = Þú getur ekki tengst þessari rás

core-voice-share-video-channel = Þú getur ekki deilt mynd á þessari rás

core-voice-not-in-that-call = Þú ert ekki í því símtali

core-voice-moderator-muted-call = Umsjónarmaður slökkti á hljóðnemanum þínum í þessu símtali

core-voice-moderator-deafened-call = Umsjónarmaður slökkti á hljóðinu hjá þér í þessu símtali

core-voice-video-ready-call-yet = Myndin er ekki tilbúin í þessu símtali enn

core-voice-they-share-video-here = Þessi meðlimur getur ekki deilt mynd hér

core-voice-no-such-channel = Þessi rás er ekki til

core-preset-one-message = { $count ->
    [one] { $count } tilvik í einum skilaboðum
   *[other] { $count } tilvik í einum skilaboðum
}

core-preset-window = { $count ->
    [one] { $count } tilvik innan tímarammans
   *[other] { $count } tilvik innan tímarammans
}

core-preset-trips = Mörkin eru { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] { $count } orð á listanum. Aðeins heil orð teljast með nema * sé báðum megin við þau.
   *[other] { $count } orð á listanum. Aðeins heil orð teljast með nema * sé báðum megin við þau.
}

core-preset-link-domains = Lén í hlekkjum

core-preset-blocked-subdomains-included = { $count ->
    [one] Lokað á { $count } lén ásamt undirlénum.
   *[other] Lokað á { $count } lén ásamt undirlénum.
}

core-preset-same-message-repeated = Sömu skilaboðin endurtekin

core-preset-one-account-posting-same = Sami aðgangur sendir það sama aftur og aftur á { $minutes ->
    [one] { $minutes } mínútu
   *[other] { $minutes } mínútum
}. Það breytir engu að skipta út hástöfum, greinarmerkjum eða tölustöfum.

core-preset-one-account-posting-the-same-thing = Sami aðgangur sendir það sama aftur og aftur. Það breytir engu að skipta út hástöfum, greinarmerkjum eða tölustöfum.

core-preset-posting-too-fast = Sendir of ört

core-preset-one-account-messages-counted = Fjöldi skilaboða frá einum aðgangi á hverjum { $seconds ->
    [one] { $seconds } sekúndu
   *[other] { $seconds } sekúndum
}, sama hvað stendur í þeim.

core-preset-mass-tagging = Fjöldamerkingar

core-preset-how-many-distinct-people = Hve margir ÓLÍKIR meðlimir eru merktir í einum skilaboðum. Sami meðlimur telst bara einu sinni, þótt hann sé merktur oft.

core-preset-many-accounts-one-line = Margir aðgangar, sami textinn

core-preset-more-separate-accounts-posting = { $count } eða fleiri aðgangar senda sama textann á sama tíma. Dæmigert áhlaup.

core-preset-join-flood = Flóð nýrra meðlima

core-preset-more-joins-within-minutes = { $count } eða fleiri nýir meðlimir á { $minutes ->
    [one] { $minutes } mínútu
   *[other] { $minutes } mínútum
}.

core-preset-new-account = Nýr aðgangur

core-preset-joined-less-than-hours = Bættist við fyrir minna en { $hours ->
    [one] { $hours } klukkustund
   *[other] { $hours } klukkustundum
}.

core-preset-barely-posted = Hefur varla skrifað neitt

core-preset-posted-most = { $count ->
    [one] Hefur skrifað í mesta lagi { $count } skilaboð.
   *[other] Hefur skrifað í mesta lagi { $count } skilaboð.
}

core-preset-someone-posts-word-from = Einhver skrifar orð af listanum þínum.

core-preset-words-catch = Orð til að grípa

core-preset-one-per-line-use = Eitt í hverja línu. Skrifaðu *orð* til að finna það líka inni í lengri orðum.

core-preset-someone-posts-link-domain = Einhver sendir hlekk á lén á listanum þínum.

core-preset-domains-block = Lén til að loka á

core-preset-one-per-line-matches = Eitt í hverja línu. Gildir um lénið og öll undirlén þess.

core-preset-one-account-posting-same-thing-over-over = Sami aðgangur sendir það sama aftur og aftur innan sama hálftíma. Það breytir engu að skipta út hástöfum, greinarmerkjum eða tölustöfum.

core-preset-one-message-naming-crowd = Fjöldi fólks merktur í einum skilaboðum. Hver og einn telst einu sinni, svo tuttugu merkingar á sömu manneskjuna eru bara ein – pirrandi, en ekki áhlaup.

core-preset-one-account-posting-faster = Aðgangur sendir hraðar en eðlilegt er að fólk skrifi, sama hvað stendur í skilaboðunum. Grípur þá sem senda ruslpóst og breyta textanum rétt nóg til að hann virðist nýr í hvert sinn.

core-preset-over-how-many-seconds = Á hve mörgum sekúndum

core-preset-span-counts-within-10 = Tímabilið sem talningin nær yfir. 10 nær stuttri hrinu, 60 stöðugu flóði.

core-preset-separate-accounts-posting-same = Margir aðgangar senda sama textann á sama tíma. Dæmigert áhlaup.

core-preset-vector-defaults = Sjálfgefið í Vector

core-preset-raid-detection-running-here = Áhlaupsvörn sem er þegar í gangi hér. Opnaðu hana til að lesa allar reglurnar eða vistaðu þína eigin útgáfu.

core-preset-swarm-fresh-accounts-posting = Hópur glænýrra aðganga sendir allur sama textann

core-preset-built-anti-raid-policy = Innbyggð áhlaupsvörn sem kemur auga á áhlaup um leið og þau byrja og sýnir þér grunsamlega aðganga svo þú getir brugðist hratt við.

core-preset-what-these-rules-do = Hvað þessar reglur gera

core-preset-every-rule-runs-here = Allar reglur sem eru í gangi hér, í réttri röð.

core-preset-how-much-takes-trip = Hvað þarf til að regla grípi inn í og hversu örugg niðurstaðan er.

core-preset-scam-links = Svikahlekkir

core-preset-blocks-link-shorteners-redirectors = Lokar á hlekkjastytta og áframsendingar sem svikarar fela sig á bak við.

core-preset-claim-airdrop-bit-ly = Sæktu ókeypis rafmyntina þína á bit.ly/…

core-preset-only-catches-shorteners-bundled = Grípur aðeins hlekkjastytta á innbyggða listanum, auk þeirra léna sem þú bætir við.

core-preset-also-block-these-domains = Loka líka á þessi lén

core-preset-one-per-line-bundled = Eitt í hverja línu. Innbyggði listinn yfir hlekkjastytta fylgir alltaf með.

core-preset-never-flag-these-domains = Aldrei flagga þessi lén

core-preset-own-links-docs-anything = Þínir eigin hlekkir, leiðbeiningar og annað sem þú treystir.

core-preset-no-spam = Enginn ruslpóstur

core-preset-same-message-over-over = Sömu skilaboðin aftur og aftur, frá einum aðgangi eða mörgum.

core-preset-same-pitch-twelve-times = Sama auglýsingin, tólf sinnum

core-preset-counts-shapes-not-words = Horfir á mynstrið en ekki orðin: það dugar ekki að breyta hástöfum, greinarmerkjum eða tölustöfum.

core-preset-word-filter = Orðasía

core-preset-any-list-words-choose = Hvaða orð sem þú velur, með undantekningum fyrir einstakar rásir.

core-preset-spoilers-slurs-scam-phrase = Spillar, níðyrði eða svikafrasi

core-preset-whole-words-default-filtering = Heil orð eru sjálfgefin, svo „sól“ á listanum stöðvar ekki „sólarhring“.

core-preset-allowed-these-channels = Leyfilegt á þessum rásum

core-preset-filter-ignores-these-channels = Sían hunsar þessar rásir alveg.

core-preset-mass-tagging-name = Fjöldamerkingar

core-preset-one-message-names-crowd = Ein skilaboð sem merkja fjölda fólks í stað einnar manneskju.

core-preset-post-tagging-twelve-people = Skilaboð sem merkja tólf manns í einu

core-preset-counts-distinct-people-per = Telur hve margir eru merktir í hverjum skilaboðum: þótt sama manneskjan sé merkt tuttugu sinnum telst hún bara einu sinni.

core-preset-announcement-channels-where-tagging = Tilkynningarásir, þar sem tilgangurinn er að ná til allra.

core-preset-rate-limit = Hraðatakmörkun

core-preset-too-many-messages-too = Of mörg skilaboð of hratt frá einum aðgangi, sama hvað stendur í þeim.

core-preset-twelve-messages-ten-seconds = Tólf skilaboð á tíu sekúndum

core-preset-counts-messages-not-content = Telur skilaboðin en skoðar ekki innihaldið. Þau sem skrifa hratt á líflegri rás gætu lent í síunni, svo líttu á forskoðunina áður en þú kveikir á þessu.

core-preset-start-from-scratch = Byrja frá grunni

core-preset-empty-policy-name-add = Tómt reglusett. Gefðu því nafn, bættu við reglunum sem þú vilt og skoðaðu útkomuna áður en nokkuð fer í gang.

core-preset-whatever-community-actually-needs = Það sem þetta samfélag þarf í raun og veru

core-preset-policy-no-rules-catches = Reglusett án reglna grípur ekkert og það sést í forskoðuninni.

core-preset-policy-name = Heiti reglusetts

core-preset-what-will-see-list = Það sem þú sérð á listanum.

core-preset-add-many-like-any = Bættu við eins mörgum og þú vilt. Hver og ein dugar ein og sér til að flagga aðgang.

core-preset-these-channels-ignored-entirely = Þessar rásir eru alveg hunsaðar.

core-preset-new-policy = Nýtt reglusett

core-preset-words = Orð

core-preset-patterns = Mynstur

core-preset-rules = Reglur

core-preset-expressions = { $count ->
    [one] { $count } mynstur borið saman við öll skilaboð.
   *[other] { $count } mynstur borin saman við öll skilaboð.
}

core-preset-hits = { $count ->
    [one] { $count } tilvik
   *[other] { $count } tilvik
}

core-preset-then = { $first }, síðan { $next }

core-policy-posted-same-message-other = Sendi sömu skilaboð og { $count ->
    [one] { $count } annar meðlimur
   *[other] { $count } aðrir meðlimir
} – „{ $quoted }“

core-policy-joined-burst = Bættist við í hrinu nýrra meðlima ({ $count } alls)

core-policy-barely-posted = Hefur varla skrifað neitt

core-policy-repeated-one-message-times = Endurtók sömu skilaboðin { $count ->
    [1] einu sinni
    [one] { $count } sinni
   *[other] { $count } sinnum
}

core-policy-posted-flagged-link = Sendi { $count ->
    [one] { $count } flaggaðan hlekk
   *[other] { $count } flaggaða hlekki
}

core-policy-posted-flagged-link-s = Sendi { $count ->
    [one] { $count } flaggaðan hlekk
   *[other] { $count } flaggaða hlekki
}: { $domains }

core-policy-used-time = Notaði { $name } { $count ->
    [1] (einu sinni)
    [one] ({ $count } sinni)
   *[other] ({ $count } sinnum)
}

core-policy-matched-rule = Féll undir regluna { $rule }

core-policy-long-standing-member = Meðlimur til langs tíma

core-policy-sent-messages = Sendi { $count ->
    [one] { $count } skilaboð
   *[other] { $count } skilaboð
} á { $seconds } sek.

core-raid-community-owner = Eigandi samfélagsins

core-raid-holds-role = Er með hlutverk

core-raid-posted-same-message-other = Sendi sömu skilaboð og { $count ->
    [one] { $count } annar meðlimur
   *[other] { $count } aðrir meðlimir
}

core-raid-joined-last-24h = Bættist við síðasta sólarhringinn

core-raid-never-posted = Hefur aldrei skrifað neitt

core-raid-only-message = { $count ->
    [one] Aðeins { $count } skilaboð
   *[other] Aðeins { $count } skilaboð
}

core-raid-repeats-one-message = Endurtekur sömu skilaboðin

core-raid-long-standing-active-member = Virkur meðlimur til langs tíma

core-raid-varied-conversation-history = Fjölbreytt spjallsaga

core-community-svg-supported-community-icons = Ekki er hægt að nota SVG sem táknmynd eða forsíðumynd samfélags

core-community-relay-stopped-answering = Endurvarpinn hætti að svara

core-community-still-connecting-wait-moment = { $network } er enn að tengjast. Bíddu augnablik og reyndu aftur.

core-community-none-community-relays-reachable = Ekki næst samband við neinn af endurvörpum þessa samfélags í gegnum { $network }.

core-community-no-relay-accepted-event = Enginn endurvarpi tók við færslunni

core-community-no-relay-accepted-the-event-within = Enginn endurvarpi tók við færslunni innan { $seconds } sek.

core-community-only-community-staff-hold = Aðeins umsjónarteymið er með skriflykil samfélagsins. Biddu stjórnanda um að veita þér hlutverkið aftur

core-community-already-invite-link-labeled = Þú ert þegar með boðshlekk sem heitir „{ $label }“. Veldu annað heiti.

core-community-needs-permission = Heimildina „{ $permission }“ vantar: { $action }

core-community-category-needs-name = Flokkurinn þarf að heita eitthvað

core-community-holds-most-categories = Samfélag getur haft í mesta lagi { $max } flokka

core-community-no-room-another-category = Ekki er pláss fyrir fleiri flokka

core-community-no-room-between-those = Ekki er pláss á milli þessara flokka

core-community-no-room-between-those-channels = Ekki er pláss á milli þessara rása

core-community-category-sets-own-permissions = Þessi flokkur er með sínar eigin heimildir. Til að búa til rás í honum þarftu heimildina „Sýsla með hlutverk“ þar

core-community-duplicate-private-channel-read = Þú getur ekki afritað einkarás sem þú hefur ekki aðgang að

core-community-channel-permissions-set-above = Á þessari rás eru heimildir sem ná ofar en hlutverkin þín, svo aðeins einhver með hærra hlutverk getur afritað hana

core-community-channel-made-but-not = Rásin var búin til en ekki tókst að afrita allt yfir á hana: { $error }

core-community-no-room-order-these = Ekki er pláss til að raða þessu

core-community-making-channel-private-needs = Samfélagið þarf að nota nýju hlutverkin til að hægt sé að breyta rás í einkarás

core-community-only-edit-private-channel = Þú getur aðeins breytt einkarás sem þú hefur aðgang að
core-community-turn-view-channel-back = Kveiktu aftur á „Skoða rás“ fyrir alla áður en þú gerir þessa rás opinbera

core-community-channel-public-every-member = Rásin er opin: allir meðlimir geta þegar lesið hana

core-community-channel-is-public-every-member-already = Rásin er opin – allir meðlimir geta þegar lesið hana

core-community-not-authorized-manage-channel = Þú hefur ekki heimild til að stjórna aðgangi að þessari rás

core-community-channel-no-permission-less = Ekkert hlutverk veitir aðgang að rásinni án þess að aðrar heimildir fylgi

core-community-channel-public-there-no = Rásin er opin öllum, svo það er enginn aðgangur til að afturkalla

core-community-owner-supreme-cannot-removed = Enginn er ofar eigandanum og ekki er hægt að fjarlægja eigandann

core-community-channel-access-role-not = Aðgangshlutverk rásarinnar er ekki komið enn. Reyndu aftur þegar stjórngögn samfélagsins hafa borist

core-community-we-hold-no-key = Þetta tæki er ekki með lykil að rásinni og getur því ekki skipt um hann

core-community-roster-read-whole-no = Ekki tókst að lesa alla hlutverkaskrána og því var ekki skipt um lykla að neinni rás

core-community-the-roster-couldn-t-be-read = Ekki tókst að lesa alla hlutverkaskrána og því var ekki skipt um lykla að neinni rás. Reynt verður aftur við næstu samstillingu

core-community-too-many-invite-links = Boðshlekkirnir eru of margir til að samstilla: afturkallaðu einhverja eða láttu þá renna út

core-community-private-channel-key-not = Lykillinn að þessari einkarás hefur ekki borist enn

core-community-copy-invite-list-read = Eitt eintak af boðalistanum þínum er ólæsilegt og því var ekki skrifað yfir það: { $error }

core-community-channel-pins-sealed-under = Festu skilaboðin á þessari rás eru læst með lykli sem þú hefur ekki. Ef þú festir skilaboð núna þurrkast hin út

core-community-channel-already-holds-pins = { $max } skilaboð eru þegar fest á þessari rás. Losaðu ein þeirra fyrst

core-community-message-not-found-device = Skilaboðin fundust ekki í spjallsögunni á þessu tæki

core-community-message-wrap-no-longer = Endurvarpar samfélagsins eiga þessi skilaboð ekki lengur

core-community-message-from-key-epoch = Þessi skilaboð voru dulkóðuð með eldri lykli sem er ekki lengur á þessu tæki

core-community-message-seal-form-cannot = Ekki er hægt að festa skilaboð af þessari gerð

core-community-message-proof-did-not = Ekki tókst að staðfesta að þessi skilaboð séu ósvikin

core-community-message-from-root-epoch = Þessi skilaboð eru frá eldri aðallykli samfélagsins sem er ekki lengur á þessu tæki

core-community-no-invite-list-found = Enginn boðalisti fannst, svo ekkert var hægt að afturkalla

core-community-control-plane-read-whole = Ekki tókst að lesa öll stjórngögn samfélagsins

core-community-invite-expired = Þetta boð er útrunnið

core-community-invite-link-been-revoked = Þessi boðshlekkur hefur verið afturkallaður

core-community-invite-bundle-not-found = Boðið fannst ekki á endurvörpunum

core-community-timed-out-here-until = Þú ert í tímabundinni þöggun hér til { $time }

core-community-not-authorized-kick-member = Þú hefur ekki heimild til að reka þennan meðlim út

core-community-only-time-out-members = Þú getur aðeins þaggað tímabundið meðlimi sem eru neðar en þú og til þess þarftu heimildina „Þagga meðlimi tímabundið“

core-community-nickname-hold-line-breaks = Gælunafn má ekki innihalda línuskil eða stýritákn

core-community-nickname-most-characters = Gælunafn má í mesta lagi vera { $max } stafir

core-community-change-nickname-here = Þú getur ekki breytt gælunafninu þínu hér

core-community-only-change-nicknames-members = Þú getur aðeins breytt gælunöfnum meðlima sem eru neðar en þú og til þess þarftu heimildina „Sýsla með gælunöfn“

core-community-do-not-outrank-member = Þú ert ekki ofar en þessi meðlimur

core-community-rescuing-stranded-members-requires = Aðeins eigandinn og þau sem hafa heimildina „Banna meðlimi“ geta náð aftur í meðlimi sem urðu eftir

core-community-rescue-requires-split-community = Aðeins er hægt að ná aftur í meðlimi ef samfélagið hefur klofnað (lykill að stjórngögnum fannst ekki)

core-community-dissolved-accepts-no-new = Þetta samfélag hefur verið lagt niður – þar er ekki lengur hægt að sinna umsjón

core-community-hide-message-channel = Þú getur ekki falið þessi skilaboð á þessari rás

core-community-hide-system-channel = Þú getur ekki falið kerfisskilaboð á þessari rás

core-community-only-owner-dissolve-community = Aðeins eigandinn getur lagt samfélag niður

core-community-been-dissolved-cannot-founded = Þetta samfélag hefur verið lagt niður og ekki er hægt að skipta um lykla þess

core-community-founding-requires-ban-permission = Til að skipta um lykla samfélagsins þarftu heimildina „Banna meðlimi“ og þú þarft að vera ofar en allir sem á að fjarlægja

core-community-control-plane-too-deep = Stjórngögn samfélagsins eru of mikil til að lesa þau í heild eins og er. Hætt var við lyklaskiptin svo enginn meðlimur yrði skilinn eftir.

core-community-do-member = Þú getur ekki gert þetta við þennan meðlim

core-community-move-them-voice-channel = Veldu raddrás til að flytja viðkomandi á

core-community-banned-from-community = Þú ert í banni í þessu samfélagi

core-community-fragment-would-not-open = Hluti af gögnunum opnaðist ekki og gæti verið nýjasta eintakið, svo ekkert var skrifað

core-community-no-relay-we-write = Enginn þeirra endurvarpa sem Vector skrifar á svaraði

core-community-hold-fragments-refusing-rewrite = Aðeins { $count } af { $total } hlutum hafa borist. Vector skrifar ekki yfir gögn sem hafa ekki verið lesin til enda

core-community-tombstone-published-but-relays = Tilkynningin um að samfélagið hafi verið lagt niður var send en skilaði sér ekki á endurvarpana

core-community-admin-rights-synced-device = Stjórnandaréttindin þín eru ekki komin á þetta tæki enn. Opnaðu samfélagið aftur og reyndu á ný

core-community-founded-mid-action-epoch = Skipt var um lykla samfélagsins í miðju kafi (lyklaútgáfa { $old } -> { $new }). Reyndu aftur

core-community-hold-community-staff-write = Þú hefur ekki skriflykil umsjónarteymisins og getur því ekki bætt neinum í teymið enn

core-community-held-staff-write-key = Skriflykill umsjónarteymisins er skemmdur. Samstilltu samfélagið aftur áður en þú bætir fólki í teymið

core-community-only-community-owner-grant = Aðeins eigandi samfélagsins getur veitt @admin

core-community-only-community-owner-revoke = Aðeins eigandi samfélagsins getur tekið @admin af öðrum

core-community-managing-roles-needs-manage = Til að breyta hlutverkum þarf heimildina „Sýsla með hlutverk“

core-community-role-current-state-could = Ekki tókst að sækja nýjustu útgáfu hlutverksins. Reyndu aftur þegar stjórngögn samfélagsins hafa borist

core-community-holds-most-roles = Samfélag getur haft í mesta lagi { $max } hlutverk

core-community-there-no-room-beneath = Ekki er pláss fyrir nýtt hlutverk fyrir neðan þitt. Endurraðaðu hlutverkunum fyrst

core-community-give-role-permissions-hold = Þú getur ekki gefið hlutverki heimildir sem þú hefur ekki

core-community-only-edit-roles-beneath = Þú getur aðeins breytt hlutverkum sem eru neðar en þitt

core-community-role-channel-changed-once = Ekki er hægt að færa hlutverk yfir á aðra rás eftir að það er búið til

core-community-move-permissions-hold = Þú getur ekki fært „{ $role }“: hlutverkið er með heimildir sem þú hefur ekki

core-community-still-uses-legacy-roster = Þetta samfélag notar enn gamla hlutverkakerfið

core-community-roles-read-try-again = Ekki tókst að lesa hlutverk samfélagsins. Reyndu aftur

core-community-no-room-left-bottom = Ekkert pláss er eftir neðst. Endurraðaðu hlutverkunum fyrst

core-community-only-move-roles-beneath = Þú getur aðeins fært hlutverk sem eru neðar en þitt, og aðeins á stað fyrir neðan þitt

core-community-no-room-between-those-roles-move = Ekki er pláss á milli þessara hlutverka. Færðu annað þeirra fyrst

core-community-moving-there-would-take = Ef „{ $role }“ fer þangað missa meðlimir hlutverkið og þú getur ekki veitt þeim það aftur

core-community-only-delete-roles-beneath = Þú getur aðeins eytt hlutverkum sem eru neðar en þitt

core-community-give-everyone-permissions-hold = Þú getur ekki gefið öllum heimildir sem þú hefur ekki

core-community-only-channel-permissions-set = Aðeins er hægt að stilla rásarheimildir fyrir einstakar rásir

core-community-no-such-channel-category = Þessi rás eða flokkur er ekki til

core-community-owner-holds-every-permission = Eigandinn hefur allar heimildir alls staðar

core-community-only-set-permissions-hold = Þú getur aðeins stillt heimildir sem þú hefur, og aðeins fyrir hlutverk og meðlimi sem eru neðar en þú

core-community-syncing-swaps-permissions-set = Samstillingin myndi breyta heimildum sem þú mátt ekki stilla. Biddu einhvern sem má það

core-community-change-who-see-private = Þú getur ekki breytt því hverjir sjá þessa einkarás því þú hefur ekki aðgang að henni.

core-community-device-hold-channel-key = Þetta tæki er ekki með lykilinn að þeirri rás

core-community-active-signer-account = Undirritunarforritið sem er í notkun tilheyrir öðrum aðgangi

core-community-roster-read-whole-no-key-delivered = Ekki tókst að lesa alla hlutverkaskrána og því var enginn lykill afhentur

core-community-only-owner-moves-community = Aðeins eigandinn getur fært samfélag yfir í nýju hlutverkin

core-community-already-uses-new-roles = Þetta samfélag notar nýju hlutverkin nú þegar

core-community-moves-new-roles-most = Ekki er hægt að færa samfélag með fleiri en { $max } rásir yfir í nýju hlutverkin

core-community-too-many-roles-carry = Hlutverkin eru of mörg til að flytja yfir

core-community-the-control-plane-couldn-t-be = Ekki tókst að lesa öll stjórngögn samfélagsins og því var engu breytt

core-community-member-holds-permissions-their = Þessi meðlimur hefur heimildir sem þú hefur ekki og því tapast ákvarðanir viðkomandi. Biddu einhvern með þessar heimildir um að gera þetta

core-community-member-decided-more-than = Ákvarðanir þessa meðlims eru fleiri en komast fyrir í einni færslu og því var engu breytt

core-community-member-earlier-record-being = Endurvarparnir skila ekki eldri færslu um þennan meðlim og því var engu breytt. Reyndu aftur eftir smástund

core-community-only-owner-sets-owner = Aðeins eigandinn getur breytt sínum eigin hlutverkum

core-community-owner-holds-roles-only = Eigandinn getur aðeins verið með hlutverk ef samfélagið notar nýju hlutverkin

core-community-only-change-roles-members = Þú getur aðeins breytt hlutverkum meðlima sem eru neðar en þú

core-community-grant-beneath-own-role = Þú getur ekki veitt „{ $role }“: það er ekki neðar en þitt eigið hlutverk

core-community-remove-beneath-own-role = Þú getur ekki fjarlægt „{ $role }“: það er ekki neðar en þitt eigið hlutverk

core-community-member-holds-most-roles = Meðlimur getur haft í mesta lagi { $max } hlutverk

core-community-give-opens-access-someone = Þú getur ekki veitt þetta: { $what }. Þar með opnast rásir sem þú hefur ekki aðgang að ({ $channels }). Fáðu fyrst aðgang eða biddu einhvern sem hefur hann.

core-community-member-current-grant-could = Ekki tókst að sækja núverandi hlutverk meðlimsins. Reyndu aftur þegar stjórngögn samfélagsins hafa borist

core-community-editing-banlist-needs-ban = Til að breyta bannlistanum þarf heimildina „Banna meðlimi“

core-community-you-do-not-outrank-a-member = Þú ert ekki ofar en einn þeirra sem á að banna

core-community-private-channel-details-sealed = Upplýsingar um þessa einkarás eru læstar með lykli sem er ekki á þessu tæki

core-community-history-read-full-try = Ekki tókst að lesa alla sögu samfélagsins. Reyndu aftur eftir augnablik

core-move-relay-address = { $address } er ekki vistfang endurvarpa

core-move-community-needs-least-one = Samfélag þarf að minnsta kosti einn endurvarpa

core-move-community-lists-most-relays = Samfélag getur haft í mesta lagi { $max } endurvarpa

core-move-answer = { $relay } svaraði ekki

core-move-account-changed-during-move = Skipt var um aðgang á meðan á flutningnum stóð

core-move-accept-which-concord-community = { $relay } tekur ekki við þessu: { $what }. Concord-samfélög þurfa það og því var engu breytt. Svarið var: { $error }

core-move-rate-limiting-check-relay = Endurvarpinn takmarkaði fjölda beiðna í prófuninni. Ef hann týnir því sem hann tekur við undir álagi gætu innlegg samfélagsins tapast þegar mikið er um að vera.

core-move-said-saved-test-but = { $relay } sagðist hafa vistað prufufærslu ({ $what }) en skilar henni ekki aftur og því var engu breytt.{ $load }

core-move-only-reached-over-device = Aðeins er hægt að tengjast { $relay } í gegnum { $kind }. Þetta tæki notar ekki { $kind } eins og er, svo ekki var hægt að prófa endurvarpann og engu var breytt.

core-move-checking = Prófa { $relay }

core-move-checking-relays = { $count ->
    [one] Prófa { $count } endurvarpa
   *[other] Prófa { $count } endurvarpa
}

core-move-copying-message-history-far = Afrita spjallsöguna ({ $count } hingað til)

core-move-refused-some-message-history = { $relay } hafnaði hluta af spjallsögunni ({ $error })

core-move-catching-up-anything-posted = Sæki það sem bættist við á meðan

core-move-channel-histories-read-whole = { $count ->
    [one] Ekki tókst að lesa alla sögu { $count } rásar af gömlu endurvörpunum, svo einhver eldri innlegg gæti vantað á þá nýju
   *[other] Ekki tókst að lesa alla sögu { $count } rása af gömlu endurvörpunum, svo einhver eldri innlegg gæti vantað á þá nýju
}

core-move-reading-community-from-relays = Les samfélagið af endurvörpunum

core-move-none-relays-could-read = Ekki tókst að lesa neitt af endurvörpum samfélagsins

core-move-read-end = Ekki tókst að lesa { $relay } til enda

core-move-read-whole = Ekki tókst að lesa það allt

core-move-community-rules-read-full = Ekki tókst að lesa allar reglur samfélagsins ({ $error }) og því var engu breytt.

core-move-parts-community-history-read = { $count ->
    [one] Ekki tókst að lesa { $count } hluta af sögu samfélagsins að fullu af gömlu endurvörpunum
   *[other] Ekki tókst að lesa { $count } hluta af sögu samfélagsins að fullu af gömlu endurvörpunum
}

core-move-copying-community-structure = Afrita uppbyggingu samfélagsins

core-move-accept-all-community-events = { $relay } tók ekki við öllum færslum samfélagsins og því var engu breytt. Svarið var: { $error }

core-move-confirming-holds = Staðfesti að allt sé komið á { $relay }

core-move-accepted-community-events-but = { $relay } tók við færslum samfélagsins en skilar þeim ekki öllum aftur og því var engu breytt.

core-move-announcing-move = Tilkynni um flutninginn

core-move-community-no-longer-held = Þetta samfélag er ekki lengur á þessu tæki

core-move-community-relays-changed-while = Endurvörpum samfélagsins var breytt á meðan á flutningnum stóð og því var ekkert tilkynnt. Reyndu aftur

core-move-none-current-relays-took = Enginn af núverandi endurvörpum tók við tilkynningunni. Meðlimir hefðu því ekki frétt af flutningnum og engu var breytt ({ $error })

core-move-take-announcement = { $relay } tók ekki við tilkynningunni ({ $error })

core-move-updating-community-list = Uppfæri samfélagalistann þinn

core-channel-join-calls-channel = Þú getur ekki tekið þátt í símtölum á þessari rás

core-channel-only-channel-writers-post = Aðeins þau sem hafa skrifheimild á þessari rás geta skrifað hér

core-crypto-account-changed-before-write = Skipt var um aðgang áður en þetta var vistað og lykill hans er ekki lengur opinn

core-crypto-decryption-failed-wrong-key = Ekki tókst að afkóða (rangur lykill eða skemmd gögn)

core-crypto-account-key-derivation-from = Lás þessa aðgangs er úr nýrri útgáfu af Vector. Uppfærðu til að opna hann

core-crypto-account-key-derivation-record = Gögnin sem þarf til að opna lás þessa aðgangs eru skemmd

core-crypto-account-encryption-changed-while = Dulkóðun aðgangsins breyttist á meðan verið var að opna hann. Sláðu PIN-númerið aftur inn

core-crypto-incorrect-password = Rangt lykilorð

core-crypto-encryption-failed = Dulkóðun mistókst: { $error }

core-crypto-file-too-large-encrypt = Skráin er stærri en 64 GiB og því ekki hægt að dulkóða hana sem eitt viðhengi

core-crypto-refusing-download-name-outside = Skráarheiti sem vísar út fyrir niðurhalsmöppuna var hafnað

core-crypto-file-changed-while-being = Skráin breyttist á meðan verið var að senda hana. Hengdu hana aftur við til að senda hana.

core-delete-account-changed-before-deletion = Skipt var um aðgang áður en eyðingin var undirrituð

core-emoji-pack-not-found-any = Pakkinn fannst ekki á neinum endurvarpa

core-emoji-equip-most-packs-remove = Þú getur haft í mesta lagi { $max } pakka virka. Fjarlægðu einn til að bæta öðrum við.

core-emoji-pack-hold-most-emojis = Pakki rúmar í mesta lagi { $max } tjákn.

core-emoji-cannot-delete-pack-own = Þú getur ekki eytt pakka sem þú átt ekki

core-emoji-account-swapped-during-reorder = Skipt var um aðgang í miðri röðun og því var hætt við

core-send-too-large-send-once = Of stórt til að senda: { $size } eftir dulkóðun, en endurvarpar taka mest við 64 KB

core-send-read-file = Ekki tókst að lesa skrána: { $error }

core-send-upload-failed = Ekki tókst að hlaða upp:

core-send-upload-failed-error = Ekki tókst að hlaða upp: { $error }

core-send-no-relay-accepted-message = Enginn endurvarpi tók við skilaboðunum.

core-send-failed-send-dm-after = Ekki tókst að senda skilaboðin eftir { $max } tilraunir (enginn endurvarpi tók við þeim)

core-send-invalid-npub = Ógilt npub: { $error }

core-i2p-service-port-i2p-sam = Þjónustan á porti { $port } er ekki SAM-brú fyrir I2P.

core-i2p-sam-port = SAM { $version } á porti { $port }

core-i2p-not-answering = Svarar ekki

core-i2p-building = Byggi upp… { $seconds } sek.

core-i2p-off-i2p-only = Slökkt (Aðeins I2P)

core-i2p-no-outproxy-answering = Enginn útgangsþjónn svarar

core-i2p-through = Í gegnum { $name }

core-i2p-not-used-yet = Ekki notað enn

core-i2p-reach-i2p-router-127 = Ekki næst samband við I2P-beininn þinn á 127.0.0.1:{ $port }.

core-i2p-router-open-session = Beinirinn gat ekki opnað lotu: { $error }

core-i2p-lost-i2p-session-reconnecting = I2P-lotan rofnaði. Tengist aftur.

core-i2p-refused-port = Hafnaði porti { $port } ({ $code })

core-i2p-busy = Upptekið ({ $code })

core-i2p-router-closed-session = Beinirinn lokaði lotunni

core-i2p-router-closed-connection = Beinirinn lokaði tengingunni

core-i2p-no-router-answered-port = Enginn beinir svaraði á porti { $port }

core-i2p-found-router-sam = Beinir fannst. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Enginn beinir svaraði á þessu porti.

core-i2p-port-sam-bridge = Það er ekki SAM-brú á þessu porti.

core-i2p-router-asks-sam-username = Beinirinn biður um notandanafn og lykilorð fyrir SAM.

core-i2p-router-turned-down-sam = Beinirinn hafnaði notandanafninu eða lykilorðinu fyrir SAM.

core-i2p-router-sam-too-old = SAM-útgáfan í beininum er of gömul. Vector þarf 3.2 eða nýrri.

core-i2p-router-speaks-sam-vector = Beinirinn notar SAM { $version }. Vector þarf 3.2 eða nýrri.

core-i2p-looking = Leita…

core-i2p-tunnels = Göng

core-i2p-ready = Tilbúið

core-i2p-waiting = Bíð…

core-image-svg-images-supported-use = SVG-myndir eru ekki studdar. Notaðu PNG, JPEG, GIF eða WebP

core-image-not-image-vector-read = Þetta er ekki mynd sem Vector getur lesið (PNG, JPEG, GIF eða WebP)

core-image-read-strip-metadata = Ekki tókst að lesa þessa { $format }-mynd til að fjarlægja lýsigögnin

core-image-x-too-many-pixels = Þessi mynd er { $width }x{ $height } og því of stór til að hægt sé að umbreyta henni

core-image-brought-under-kb = Ekki er hægt að koma þessari mynd niður fyrir { $size } KB

core-image-gif-declares-x-canvas = Þessi GIF-mynd er { $width }x{ $height } en má ekki vera stærri en 4096x4096

core-inbox-i2p-only-their-inbox = Slökkt er á móttökuendurvörpum viðtakandans á meðan kveikt er á „Aðeins I2P“.

core-inbox-their-inbox-relays-only = Aðeins er hægt að tengjast móttökuendurvörpum viðtakandans í gegnum { $network }.

core-inbox-none-their-inbox-relays = Ekki næst samband við neinn af móttökuendurvörpum viðtakandans á þessu neti.

core-inbox-i2p-only-vector-find = Vector finnur ekki móttökuendurvarpa viðtakandans á meðan kveikt er á „Aðeins I2P“.

core-inbox-vector-find-their-inbox = Vector finnur ekki móttökuendurvarpa viðtakandans á þessu neti.

core-app-dms-no-per-message = Ekki er hægt að stilla eyðingartíma á einstök bein skilaboð

core-app-only-own-author-withdraw = Aðeins sá sem bætti viðbragðinu við getur dregið það til baka

core-app-empty-image-file = Myndskráin er tóm

core-app-no-blossom-servers-configured = Enginn Blossom-þjónn er skráður

core-app-not-vector-invite-link = Þetta er ekki boðshlekkur fyrir Vector

core-app-community-been-dissolved-invite = Þetta samfélag hefur verið lagt niður – boðið var fjarlægt

core-app-npub-hex-pubkey = { $bot } er hvorki npub né opinber lykill á hex-formi

core-app-empty-file = Skráin er tóm

core-app-community-been-dissolved = Þetta samfélag hefur verið lagt niður

core-app-reacted-message-not-found = Skilaboðin sem brugðist var við fundust ekki

core-app-message-not-found-already = Skilaboðin fundust ekki (var þeim kannski eytt?)

core-app-no-such-channel-community = Þessi rás er ekki til í samfélaginu

core-app-private-channel-no-key = Þessi einkarás er ekki með lykil enn (beðið er eftir nýjum lykli)

core-app-moderation-tools-require-concord = Umsjónartólin virka aðeins í Concord v2-samfélögum

core-app-policies-require-concord-v2 = Reglusett virka aðeins í Concord v2-samfélögum

core-app-policy-exceeds-maximum-document = Reglusettið er stærra en leyfilegt er

core-app-none-relays-answered = Enginn af endurvörpunum þínum svaraði

core-app-founding-requires-concord-v2 = Aðeins er hægt að skipta um lykla í Concord v2-samfélögum

core-app-kicking-requires-concord-v2 = Aðeins er hægt að reka út í Concord v2-samfélögum

core-app-pins-only-available-concord = Aðeins er hægt að festa skilaboð í Concord v2-samfélögum

core-app-message-not-pinned = Þessi skilaboð eru ekki fest

core-app-pin-carries-no-attachment = Ekkert viðhengi er í þessum festu skilaboðum

core-app-roles-need-concord-v2 = Hlutverk virka aðeins í Concord v2-samfélögum

core-app-new-roles-channel-access = Með nýju hlutverkunum er aðgangi að rás stjórnað á rásinni sjálfri

core-app-needs-concord-v2-community = Þetta virkar aðeins í Concord v2-samfélögum

core-app-rescuing-requires-concord-v2 = Aðeins er hægt að ná aftur í meðlimi í Concord v2-samfélögum

core-app-community-image-url-refused = Vefslóð myndar samfélagsins var hafnað: { $error }

core-app-community-image-too-large = Mynd samfélagsins er of stór

core-app-community-image-failed-integrity = Mynd samfélagsins er skemmd eða henni hefur verið breytt

core-app-relay-address = { $relay } er ekki vistfang endurvarpa

core-app-voice-relay-https-address = { $relay }: vistfang raddendurvarpa þarf að byrja á https://

core-app-most-voice-relays = Í mesta lagi { $max } raddendurvarpar

core-app-join-leave-messages-go = Skilaboð um komur og brottfarir þurfa að fara á spjallrás

core-app-new-members-start-public = Nýir meðlimir þurfa að byrja á opinni textarás eða spjallborði

core-app-send-uncompressed-share = { $error }. Sendu þetta óþjappað til að deila því eins og það er

core-app-invalid-nsec = Ógilt nsec: { $error }

core-media-file-changed-while-being = Skráin breyttist á meðan verið var að flytja hana inn

core-media-keep-file = Ekki tókst að geyma skrána: { $error }

core-net-only-http-urls-allowed = Aðeins HTTP(S)-vefslóðir eru leyfðar

core-net-private-internal-ip-addresses = IP-tölur á einkaneti eða innra neti eru ekki leyfðar

core-net-local-hostnames-not-allowed = Staðbundin hýsilheiti eru ekki leyfð

core-net-vector-open-local-proxy = Ekki tókst að ræsa innri milliþjón Vector.

core-net-network-changed = Skipt var um net.

core-embed-not-post-article-video = Þetta vísar ekki í færslu, grein eða myndband

core-embed-not-found-any-relay = Fannst ekki á neinum endurvarpa

core-embed-repost-say-what-reposted = Ekki kemur fram hvað var endurbirt hér

core-embed-reposted-post-wasn-found = Endurbirta færslan fannst ekki

core-embed-unsupported-nostr-event-kind = Óstudd Nostr-færsla (tegund { $kind })

core-notify-sent-message = Sendi skilaboð

core-notify-sent-you-a-message = Sendi þér skilaboð

core-notify-new-message = Ný skilaboð

core-notify-received-message = Þú fékkst skilaboð

core-pins-pin-up-chats-unpin = Þú getur fest allt að { $max } spjöll – losaðu eitt fyrst

core-pins-chat-not-pinned = Þetta spjall er ekki fest

core-profile-relays-one-vector-read = Vector getur ekki lesið prófílinn þinn eins og hann er á endurvörpunum og því var honum ekki breytt

core-profile-find-profile-relays = Prófíllinn þinn fannst ekki á endurvörpunum þínum

core-profile-read-profile-from-relays = Ekki tókst að lesa prófílinn þinn af endurvörpunum

core-rail-arranged-newer-version-vector = Þessari samfélagsstiku var raðað í nýrri útgáfu af Vector

core-rail-holds-most-folders = Samfélagsstikan rúmar í mesta lagi { $max } möppur

core-rail-no-such-folder = Þessi mappa er ekki til

core-rail-no-such-row = Þessi röð er ekki til

core-rail-no-such-community = Þetta samfélag er ekki til

core-download-file-exceeds-maximum-download = Skráin er stærri en leyfilegt er að sækja

core-download-cancelled = Hætt við niðurhal

core-download-failed-prepare-download = Ekki tókst að undirbúa niðurhalið

core-download-failed-save-download = Ekki tókst að vista niðurhalið

core-expiry-message-already-expired = Þessi skilaboð eru þegar horfin

core-signer-network-changed-try-again = Skipt var um net. Reyndu aftur.

core-signer-connected-yet = Undirritunarforritið þitt er ekki tengt enn.

core-signer-invalid-bunker-url = Ógild bunker-slóð: { $error }

core-start-pinned = Ekki er hægt að festa þetta

core-start-pins-were-arranged-newer = Því sem þú hefur fest var raðað í nýrri útgáfu af Vector. Uppfærðu til að breyta því

core-start-holds-up-pins = Hægt er að festa allt að { $max } atriði í aðalvalmyndina

core-sync-archive-full-chats = Geymslan er full ({ $max } spjöll)

core-sync-still-syncing-settings-try = Enn er verið að samstilla stillingarnar þínar. Reyndu aftur eftir augnablik

core-sync-list-full-would-no = Þessi listi er fullur. Meira kemst ekki fyrir í einni færslu

core-tor-exit-timed-out-reaching = Útgangshnútur Tor náði ekki sambandi við þennan netþjón í tæka tíð.

core-tor-timed-out-building-path = Tor tókst ekki að byggja upp leið í tæka tíð. Reyndu aftur.

core-tor-server-refused-connection-from = Þessi netþjónn hafnaði tengingunni frá Tor.

core-tor-no-tor-exit-allows = Enginn útgangshnútur Tor leyfir þetta port.

core-tor-exit-find-server = Útgangshnútur Tor fann ekki þennan netþjón.

core-tor-exit-reach-server = Útgangshnútur Tor náði ekki sambandi við þennan netþjón.

core-tor-server-closed-connection = Þessi netþjónn lokaði tengingunni.

core-tor-relays-busy-try-again = Mikið álag er á endurvörpum Tor. Reyndu aftur.

core-tor-onion-service-found = Þessi onion-þjónusta finnst ekki.

core-tor-onion-service-online-right = Þessi onion-þjónusta er ekki á netinu eins og er.

core-tor-reach-onion-service = Ekki náðist samband við þessa onion-þjónustu.

core-tor-onion-service-answered-incorrectly = Þessi onion-þjónusta svaraði ekki rétt.

core-tor-onion-service-needs-key = Þessi onion-þjónusta krefst lykils sem Vector hefur ekki.

core-tor-onion-address-valid = Þetta onion-vistfang er ekki gilt.

core-tor-reach-server = Tor náði ekki sambandi við þennan netþjón.

core-tor-needs-data-directories = Tor vantar gagnamöppurnar sínar.

core-tor-timed-out-after = Tor svaraði ekki innan { $seconds } sek.

core-tor-closed-connection = Tor lokaði tengingunni.

core-tor-program-port-tor = Forritið á þessu porti er ekki Tor.

core-tor-refused-vector-connection = Tor hafnaði tengingu Vector.

core-tor-answered-incorrectly = Tor svaraði ekki rétt.

core-tor-exit-policy-refused-connection = Útgangshnútur Tor leyfir ekki þessa tengingu.

core-tor-exit-reach-server-network = Útgangshnútur Tor náði ekki sambandi við net þessa netþjóns.

core-tor-onion-service-descriptor-invalid = Lýsing þessarar onion-þjónustu er ógild.

core-tor-waiting-tor-port-open = Bíð eftir Tor á porti { $port }. Opnaðu Tor Browser eða ræstu tor.

core-tor-waiting-tor-open-tor = Bíð eftir Tor. Opnaðu Tor Browser eða ræstu tor.

core-tor-vector-built-without-tor = Stuðningur við Tor (`tor`) fylgir ekki þessari útgáfu af Vector.

core-tor-install-via-brew-install = Settu upp með `brew install obfs4proxy`.

core-tor-install-via-apt-install = Settu upp með `apt install obfs4proxy` (eða pakkastjóra dreifingarinnar þinnar).

core-tor-download-obfs4proxy-exe-from = Sæktu `obfs4proxy.exe` á torproject.org og bættu því við PATH.

core-tor-obfs4-supported-android-yet = Obfs4 virkar ekki enn á Android.

core-tor-install-obfs4proxy-platform-add = Settu upp `obfs4proxy` fyrir stýrikerfið þitt og bættu því við PATH.

core-tor-obfs4-bridges-configured-but = Obfs4-brýr eru skráðar en `obfs4proxy` (eða `lyrebird`) fannst ekki. { $hint }

core-tor-not-running = Tor er ekki í gangi

core-transfer-code-look-right-number = Þessi kóði lítur ekki rétt út. Hann er tala og þrjú orð, til dæmis 7-orbit-lemon-stage.

core-transfer-one-code-words-check = „{ $word }“ er ekki eitt af kóðaorðunum. Athugaðu stafsetninguna.

core-transfer-account-no-key-device = Enginn lykill er á þessu tæki til að flytja þennan aðgang

core-transfer-newer-transfer-replaced-one = Nýrri flutningur tók við af þessum

core-transfer-no-transfer-running = Enginn flutningur er í gangi

core-transfer-codes-match-check-code = Kóðarnir pössuðu ekki saman. Athugaðu kóðann og reyndu aftur.

core-transfer-another-device-tried-use = Annað tæki reyndi að nota þennan kóða og því var flutningurinn stöðvaður. Byrjaðu aftur með nýjum kóða.

core-transfer-both-devices-signed-new = Bæði tækin eru skráð inn. Veldu „Skrá inn með öðru tæki“ á innskráningarskjánum í nýja tækinu.

core-transfer-neither-device-signed-signed = Hvorugt tækið er skráð inn. Opnaðu Stillingar í tækinu sem er skráð inn og veldu „Skrá inn á öðru tæki“.

core-transfer-other-device-running-different = Hitt tækið er með aðra útgáfu af Vector. Uppfærðu bæði og reyndu aftur.

core-transfer-declined-other-device = Flutningnum var hafnað í hinu tækinu.

core-transfer-account-arrive-intact-nothing = Aðgangurinn barst ekki heill og því var ekkert vistað. Reyndu aftur.

core-transfer-number-entered-wrong-too = Talan var slegin rangt inn of oft. Byrjaðu aftur.

core-transfer-something-went-wrong-between = Eitthvað fór úrskeiðis á milli tækjanna. Reyndu aftur.

core-transfer-both-devices-same-side = Bæði tækin eru sömu megin í flutningnum. Annað þarf að vera skráð inn og hitt nýtt.

core-transfer-the-number-was-entered-wrong-too = Talan var slegin rangt inn of oft í hinu tækinu. Byrjaðu aftur.

core-transfer-other-device-stopped-waiting = Hitt tækið hætti að bíða. Byrjaðu aftur.

core-transfer-cancelled-other-device = Hætt var við flutninginn í hinu tækinu.

core-transfer-lost-connection-relays-check = Sambandið við endurvarpana rofnaði. Athugaðu nettenginguna og hvort klukkan í tækinu sé rétt.

core-transfer-nothing-happened-while-transfer = Ekkert gerðist um stund og því var flutningurinn stöðvaður. Byrjaðu aftur þegar þér hentar.

core-transfer-code-expired-start-again = Kóðinn rann út. Byrjaðu aftur til að fá nýjan.

core-transfer-reach-relays-check-connection = Ekki náðist samband við endurvarpana. Athugaðu nettenginguna og reyndu aftur.

core-network-valid-server-address = Þetta er ekki gilt vistfang netþjóns.

core-network-enter-b32-i2p-address = Sláðu inn .b32.i2p-vistfang.

core-network-enter-onion-address = Sláðu inn .onion-vistfang.

core-network-addresses-supported-yet = Vector styður ekki { $kind }-vistföng enn.

core-network-already-running = Net er þegar í gangi.

core-network-add-up-8-outproxies = Þú getur bætt við allt að 8 útgangsþjónum.

core-network-enter-name-up-32 = Sláðu inn heiti, mest 32 stafi.

core-network-enter-b32-i2p-i2p = Sláðu inn .b32.i2p- eða .i2p-vistfang.

core-network-outproxy-already-list = Þessi útgangsþjónn er þegar á listanum.

core-network-keep-one-outproxy-turn = Hafðu kveikt á einum útgangsþjóni eða kveiktu á „Aðeins I2P“.

core-network-save-applies-until-vector = Ekki tókst að vista þetta, svo það gildir bara þar til Vector er endurræst.


core-network-vector-still-connecting = Vector er enn að tengjast.

core-network-still-connecting = { $network } er enn að tengjast.

core-network-cant-reach-tor = Ekki næst samband við Tor á 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Þetta I2P-heiti er ekki í vistfangaskrá beinisins þíns. Notaðu .b32.i2p-vistfangið.

core-network-i2p-address-online-right = Þetta I2P-vistfang er ekki á netinu eins og er.

core-network-outproxy-reach-server = Útgangsþjónninn { $name } náði ekki sambandi við þennan netþjón.

core-network-no-outproxy-here-allows = Enginn útgangsþjónn hér leyfir port { $port }.

core-network-timed-out = Rann út á tíma.

core-network-use-wss-ws-i2p = Notaðu wss://, eða ws:// fyrir .i2p- eða .onion-vistföng.

core-network-relay-url-must-include = Það vantar hýsilheiti í vefslóð endurvarpans

core-network-server-only-reachable-over = Aðeins er hægt að tengjast þessum netþjóni í gegnum { $network }.

core-network-vector-reach-addresses-yet = Vector getur ekki tengst { $network }-vistföngum enn.

core-network-i2p-only-server-off = Slökkt er á þessum netþjóni á meðan kveikt er á „Aðeins I2P“.

core-network-i2p-reach-bare-ip = I2P getur ekki tengst beint við IP-tölu.

core-network-local-addresses-reachable-over = Ekki er hægt að tengjast staðbundnum vistföngum í gegnum I2P.

core-network-blocked = Lokað á: { $detail }

core-network-inside = Innan { $network }

core-network-through-onion-address = Í gegnum onion-vistfang netþjónsins
core-network-through-i2p-address = Í gegnum I2P-vistfang netþjónsins

core-network-through-tor = Í gegnum Tor

core-network-through-outproxy = Í gegnum útgangsþjóninn { $name }

core-network-through-an-outproxy = Í gegnum útgangsþjón

core-network-build-include = { $network } er ekki með í þessari útgáfu.

core-network-look-up-i2p-only = Ekki er hægt að fletta þessu upp á meðan kveikt er á „Aðeins I2P“.

core-network-relay-no-onion-address = Þessi endurvarpi gefur ekki upp onion-vistfang.
core-network-relay-no-i2p-address = Þessi endurvarpi gefur ekki upp I2P-vistfang.

core-network-relay-onion-address = Þessi endurvarpi gefur upp onion-vistfang.
core-network-relay-i2p-address = Þessi endurvarpi gefur upp I2P-vistfang.

core-network-checked-serves = Athugað. Þetta er rétt vistfang fyrir { $host }.

core-network-address-serve-vector-use = Þetta vistfang tilheyrir ekki { $host }. Vector notar það ekki.

core-network-connect-check-address = Tengstu { $network } til að athuga þetta vistfang.

core-network-server-no-onion-address = Þessi netþjónn er ekki með onion-vistfang enn.
core-network-server-no-i2p-address = Þessi netþjónn er ekki með I2P-vistfang enn.

core-network-cancelled = Hætt við.

core-wallpaper-image-too-large-mb = Myndin er of stór ({ $size } MB). Bakgrunnur má mest vera { $max } MB.

core-wallpaper-wallpapers-must-image-files = Bakgrunnur þarf að vera myndskrá.

core-wallpaper-svg-too-complex-use = Þessi SVG-mynd er of flókin til að nota sem bakgrunn.

core-wallpaper-no-wallpaper-preview-publish = Enginn bakgrunnur er valinn. Veldu mynd fyrst.

core-wallpaper-upload-failed = Ekki tókst að hlaða bakgrunninum upp: { $error }

core-wallpaper-send-wallpaper-check-relays = Ekki tókst að senda bakgrunninn. Athugaðu hvort samband sé við endurvarpana sem þið notið bæði og reyndu svo aftur. ({ $error })

core-wallpaper-download-failed = Ekki tókst að sækja bakgrunninn: { $error }

core-wallpaper-remove-wallpaper-check-relays = Ekki tókst að fjarlægja bakgrunninn. Athugaðu hvort samband sé við endurvarpana sem þið notið bæði og reyndu svo aftur. ({ $error })

core-permission-read-clipboard = Lesa af klemmuspjaldi

core-permission-write-clipboard = Skrifa á klemmuspjald

core-permission-autoplay-media = Spila efni sjálfkrafa

core-permission-screen-capture = Skjáupptaka

core-permission-midi-devices = MIDI-tæki

core-permission-keep-screen = Halda skjánum vakandi

core-permission-speaker-selection = Val á hátalara

core-permission-light-sensor = Birtuskynjari

core-permission-access-microphone-voice-chat = Nota hljóðnemann fyrir raddspjall eða upptöku

core-permission-access-camera-video-calls = Nota myndavélina fyrir myndsímtöl eða myndatöku

core-permission-access-device-location = Sjá staðsetningu tækisins

core-permission-read-text-from-clipboard = Lesa texta af klemmuspjaldinu

core-permission-copy-text-clipboard = Afrita texta á klemmuspjaldið

core-permission-enter-fullscreen-mode = Fylla út í skjáinn

core-permission-automatically-play-audio-video = Spila hljóð og myndbönd sjálfkrafa

core-permission-capture-screen-window = Taka upp skjáinn eða glugga

core-permission-connect-midi-instruments-controllers = Tengjast MIDI-hljóðfærum og -stjórntækjum

core-permission-play-video-floating-window = Spila myndband í fljótandi glugga

core-permission-prevent-screen-from-sleeping = Koma í veg fyrir að skjárinn slökkvi á sér

core-permission-choose-which-speaker-use = Velja hvaða hátalari er notaður

core-permission-detect-device-acceleration-movement = Nema hröðun og hreyfingu tækisins

core-permission-detect-device-rotation-orientation = Nema snúning og stöðu tækisins

core-permission-access-compass-magnetic-field = Lesa úr áttavita og segulsviðsmæli

core-permission-detect-ambient-light-levels = Nema birtuna í kring

core-permission-connect-bluetooth-devices = Tengjast Bluetooth-tækjum

core-permission-camera = Myndavél

core-permission-location = Staðsetning

core-permission-fullscreen = Allur skjárinn

core-permission-accelerometer = Hröðunarmælir

core-permission-gyroscope = Snúðvísir

core-permission-magnetometer = Segulsviðsmælir

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Auðkenni apps í skráningu breytist aldrei

core-miniapp-only-publisher-edit-listing = Aðeins útgefandinn getur breytt þessari skráningu

core-miniapp-realtime-unavailable = Rauntímatenging er ekki í boði: { $error }

core-miniapp-not-community-channel = Þetta er ekki rás í samfélagi

core-miniapp-invalid-mini-app = Ógilt smáapp: { $error }

core-miniapp-invalid-manifest-too-large = Ógild upplýsingaskrá: of stór

core-miniapp-invalid-manifest = Ógild upplýsingaskrá: { $error }

core-search-prepare-failed = Ekki tókst að undirbúa leitina: { $error }

core-search-query-failed = Leitin mistókst: { $error }
core-signer-not-answering = Undirritunarforritið svarar ekki. Gakktu úr skugga um að það sé opið og nettengt.
core-signer-undecided = Undirritunarforritið fékk ekki svar í tæka tíð. Samþykktu beiðnina þar og reyndu svo aftur.
core-signer-relays-unreachable = Ekki náðist í neinn af endurvörpum undirritunarforritsins. Athugaðu tenginguna.
core-signer-declined = Undirritunarforritið hafnaði þessu.
core-signer-dismissed = Undirritunarforritinu var lokað áður en það svaraði.
core-signer-needs-foreground = Undirritunarforritið þarf samþykki þitt. Opnaðu Vector og reyndu aftur.
core-signer-missing = Undirritunarforritið er ekki lengur uppsett. Settu það upp aftur og reyndu svo aftur.

core-dm-already-holds-pins = { $max } skilaboð eru þegar fest í þessu spjalli. Losaðu ein þeirra fyrst.
