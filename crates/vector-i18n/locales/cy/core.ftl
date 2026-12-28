### cy: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Mae’r uwchlwytho wedi stopio: dydy { $server } ddim wedi derbyn dim ers { $seconds } eiliad (anfonwyd { $sent } o { $total } beit)

core-upload-stalled-received-all-bytes = Mae’r uwchlwytho wedi stopio: derbyniodd { $server } bob un o’r { $total } beit ond doedd dim ateb o fewn { $seconds } eiliad

core-upload-request-failed = Methu anfon y cais uwchlwytho: { $error }

core-upload-no-upload-attempts-were = Wnaed dim ymgais i uwchlwytho

core-upload-accepted-upload-but-blob = Derbyniodd { $server } y ffeil, ond does dim modd ei nôl oddi yno

core-upload-no-media-server-configured = Does dim gweinydd cyfryngau wedi’i osod.

core-upload-accept-files = Dydy { $host } ddim yn derbyn ffeiliau { $kind }.

core-upload-refused-files-before = Mae { $host } wedi gwrthod ffeiliau { $size } o’r blaen.

core-upload-today-upload-allowance-used = Rydych chi wedi defnyddio eich lwfans uwchlwytho o { $limit } ar { $host } am heddiw ({ $used } hyd yma). Bydd yn ailddechrau am hanner nos UTC.

core-upload-today-s-upload-allowance-on-is = Rydych chi wedi defnyddio eich lwfans uwchlwytho ar { $host } am heddiw. Bydd yn ailddechrau am hanner nos UTC.

core-upload-storage-full-delete-some = Mae eich lle storio ar { $host } yn llawn ({ $used } o { $limit }). Dilëwch rai ffeiliau yno, neu defnyddiwch weinydd arall.

core-upload-storage-full = Mae eich lle storio ar { $host } yn llawn.

core-upload-allows-files-up-account = Mae { $host } yn caniatáu ffeiliau hyd at { $limit } ar gyfer eich cyfrif.

core-upload-accept-file-large = Dydy { $host } ddim yn derbyn ffeil mor fawr â hon.

core-upload-accept-kind-file = Dydy { $host } ddim yn derbyn y math hwn o ffeil.

core-upload-only-takes-uploads-from = Dim ond gan gyfrifon Vector cyfarwydd y mae { $host } yn derbyn ffeiliau. { $detail }

core-upload-rate-limiting-try-again = Rydych chi wedi anfon gormod o geisiadau at { $host }. Rhowch gynnig arall arni ymhen { $seconds } eiliad.

core-upload-is-rate-limiting-you-try-again = Rydych chi wedi anfon gormod o geisiadau at { $host }. Rhowch gynnig arall arni cyn hir.

core-upload-out-space = Does dim lle ar ôl ar { $host }.

core-upload-blocked-file = Mae { $host } wedi blocio’r ffeil hon.

core-upload-vector-checking-time-relays = Mae Vector yn gwirio’r amser gyda’ch releiau. Rhowch gynnig arall arni mewn munud.

core-upload-turn-decentralised-clock-settings = Trowch y Cloc datganoledig ymlaen yn y Gosodiadau, neu gosodwch gloc y ddyfais hon i ddiweddaru’n awtomatig.

core-upload-rejected-upload-signature-timestamp = Gwrthododd { $host } amser y llofnod uwchlwytho. Efallai fod cloc y ddyfais hon yn anghywir.

core-upload-rejected-upload-authorization = Wnaeth { $host } ddim caniatáu’r uwchlwythiad ({ $detail }).

core-upload-hit-internal-error = Cafodd { $host } wall mewnol.

core-upload-refused-vector-upload-signature = Gwrthododd { $host } lofnod uwchlwytho Vector ({ $detail }).

core-upload-having-trouble-http = Mae { $host } yn cael trafferthion (HTTP { $status }).

core-upload-request-failed-short = Methu anfon y cais uwchlwytho

core-upload-cancelled = Uwchlwytho wedi’i ganslo

core-upload-stalled = Mae’r uwchlwytho wedi stopio

core-upload-stopped-accepting-file-mid = Stopiodd { $host } dderbyn y ffeil hanner ffordd drwodd.

core-upload-could-not-reached = Methu cyrraedd { $host }.

core-upload-altered-file-instead-storing = Newidiodd { $host } y ffeil yn lle ei storio fel yr oedd.

core-upload-no-media-server-is-configured-add = Does dim gweinydd cyfryngau wedi’i osod. Ychwanegwch un yn y Gosodiadau → Rhwydwaith.

core-upload-no-media-server-accepted = Wnaeth dim un gweinydd cyfryngau dderbyn y ffeil:

core-upload-i2p-only-media-servers = Mae “I2P yn unig” ymlaen, felly mae eich gweinyddion cyfryngau wedi’u diffodd.

core-upload-take-uploads-from-account = Dydy { $host } ddim yn derbyn ffeiliau gan y cyfrif hwn.

core-upload-allows-files-up = Mae { $host } yn caniatáu ffeiliau hyd at { $bytes }.

core-upload-invalid-server-url = Cyfeiriad gweinydd annilys: { $error }

core-upload-clock-slow = Yn ôl { $host }, mae cloc y ddyfais hon tua { $span } ar ei hôl hi. { $hint }

core-upload-clock-fast = Yn ôl { $host }, mae cloc y ddyfais hon tua { $span } ar y blaen. { $hint }

core-span-seconds = { $count } eiliad

core-span-minutes = { $count ->
    [zero] { $count } munud
    [one] { $count } munud
    [two] { $count } funud
    [few] { $count } munud
    [many] { $count } munud
   *[other] { $count } munud
}

core-span-hours = { $count } awr

core-span-days = { $count ->
    [zero] { $count } diwrnod
    [one] { $count } diwrnod
    [two] { $count } ddiwrnod
    [few] { $count } diwrnod
    [many] { $count } diwrnod
   *[other] { $count } diwrnod
}

core-media-server-url-cannot-empty = Rhaid rhoi cyfeiriad

core-media-server-url-must-use-https = Rhaid i’r cyfeiriad ddechrau gyda https:// neu http://

core-media-server-url-must-include-host = Rhaid i’r cyfeiriad gynnwys enw gweinydd

core-media-server-invalid-url = Cyfeiriad annilys: { $error }

core-reaction-message-reached-reaction-limit = Mae’r neges hon wedi cyrraedd ei therfyn adweithiau

core-reaction-used-all-new-reactions = Rydych chi wedi defnyddio eich holl adweithiau newydd ar y neges hon

core-call-calls-not-available = Dydy galwadau ddim ar gael

core-call-voice-available-platform-yet = Dydy llais ddim ar gael ar y system hon eto

core-call-not-available-platform = Ddim ar gael ar y system hon

core-call-not-valid-npub = Dydy hwn ddim yn npub dilys

core-call-leave-voice-channel-first = Gadewch y sianel lais yn gyntaf

core-call-already-call = Rydych chi mewn galwad yn barod

core-call-no-incoming-call-accept = Does dim galwad i’w hateb

core-call-no-call = Dim galwad

core-call-they-cannot-receive-video = Dydyn nhw ddim yn gallu derbyn fideo

core-call-their-vector-cannot-play = Dydy eu fersiwn nhw o Vector ddim yn gallu chwarae eich fideo. Mae fersiwn mwy newydd yn gallu.

core-call-screen-recording-off-vector = Dydy Vector ddim yn cael recordio’r sgrin yng ngosodiadau’r system

core-voice-not-call = Dydych chi ddim yn yr alwad hon

core-voice-unavailable = Llais ddim ar gael: { $error }

core-voice-end-call-first = Gorffennwch eich galwad yn gyntaf

core-voice-channel = Nid sianel lais yw honno

core-voice-channel-key-hasn-arrived = Dydy allwedd y sianel hon ddim wedi cyrraedd eto

core-voice-connect-channel = Allwch chi ddim cysylltu â’r sianel hon

core-voice-share-video-channel = Allwch chi ddim rhannu fideo yn y sianel hon

core-voice-not-in-that-call = Dydych chi ddim yn yr alwad honno

core-voice-moderator-muted-call = Mae cymedrolwr wedi eich tewi yn yr alwad hon

core-voice-moderator-deafened-call = Mae cymedrolwr wedi eich byddaru yn yr alwad hon

core-voice-video-ready-call-yet = Dydy fideo ddim yn barod yn yr alwad hon eto

core-voice-they-share-video-here = Dydyn nhw ddim yn cael rhannu fideo yma

core-voice-no-such-channel = Does dim sianel o’r fath

core-preset-one-message = { $count } enghraifft mewn un neges

core-preset-window = { $count } enghraifft yn y cyfnod

core-preset-trips = Yn sbarduno ar ôl { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [zero] { $count } gair ar y rhestr. Dim ond geiriau cyfan sy’n cyfri, oni bai eich bod yn rhoi * bob ochr iddyn nhw.
    [one] { $count } gair ar y rhestr. Dim ond geiriau cyfan sy’n cyfri, oni bai eich bod yn rhoi * bob ochr iddyn nhw.
    [two] { $count } air ar y rhestr. Dim ond geiriau cyfan sy’n cyfri, oni bai eich bod yn rhoi * bob ochr iddyn nhw.
    [few] { $count } gair ar y rhestr. Dim ond geiriau cyfan sy’n cyfri, oni bai eich bod yn rhoi * bob ochr iddyn nhw.
    [many] { $count } gair ar y rhestr. Dim ond geiriau cyfan sy’n cyfri, oni bai eich bod yn rhoi * bob ochr iddyn nhw.
   *[other] { $count } gair ar y rhestr. Dim ond geiriau cyfan sy’n cyfri, oni bai eich bod yn rhoi * bob ochr iddyn nhw.
}

core-preset-link-domains = Parthau dolenni

core-preset-blocked-subdomains-included = { $count ->
    [zero] Yn blocio { $count } parth, gan gynnwys is-barthau.
    [one] Yn blocio { $count } parth, gan gynnwys is-barthau.
    [two] Yn blocio { $count } barth, gan gynnwys is-barthau.
    [few] Yn blocio { $count } pharth, gan gynnwys is-barthau.
    [many] Yn blocio { $count } pharth, gan gynnwys is-barthau.
   *[other] Yn blocio { $count } parth, gan gynnwys is-barthau.
}

core-preset-same-message-repeated = Ailadrodd yr un neges

core-preset-one-account-posting-same = Un cyfrif yn postio’r un peth drosodd a throsodd o fewn { $minutes ->
    [zero] { $minutes } munud
    [one] { $minutes } munud
    [two] { $minutes } funud
    [few] { $minutes } munud
    [many] { $minutes } munud
   *[other] { $minutes } munud
}. Dydy priflythrennau, atalnodi a rhifau ddim yn cyfri, felly fydd eu newid ddim yn helpu.

core-preset-one-account-posting-the-same-thing = Un cyfrif yn postio’r un peth drosodd a throsodd. Dydy priflythrennau, atalnodi a rhifau ddim yn cyfri, felly fydd eu newid ddim yn helpu.

core-preset-posting-too-fast = Postio’n rhy gyflym

core-preset-one-account-messages-counted = Yn cyfri negeseuon un cyfrif dros unrhyw { $seconds } eiliad, beth bynnag maen nhw’n ei ddweud.

core-preset-mass-tagging = Tagio torfol

core-preset-how-many-distinct-people = Faint o bobl WAHANOL sydd wedi’u tagio mewn un neges. Dim ond unwaith mae tagio’r un person dro ar ôl tro yn cyfri.

core-preset-many-accounts-one-line = Llawer o gyfrifon, un llinell

core-preset-more-separate-accounts-posting = { $count } neu ragor o gyfrifon gwahanol yn postio’r un llinell ar yr un pryd. Dyna sut mae cyrch yn edrych.

core-preset-join-flood = Llif o aelodau newydd

core-preset-more-joins-within-minutes = { $count } neu ragor yn ymuno o fewn { $minutes ->
    [zero] { $minutes } munud
    [one] { $minutes } munud
    [two] { $minutes } funud
    [few] { $minutes } munud
    [many] { $minutes } munud
   *[other] { $minutes } munud
}.

core-preset-new-account = Cyfrif newydd

core-preset-joined-less-than-hours = Wedi ymuno lai na { $hours } awr yn ôl.

core-preset-barely-posted = Prin wedi postio

core-preset-posted-most = Wedi postio { $count } neges ar y mwyaf.

core-preset-someone-posts-word-from = Rhywun yn postio gair o’ch rhestr.

core-preset-words-catch = Geiriau i’w dal

core-preset-one-per-line-use = Un ar bob llinell. Defnyddiwch *gair* i’w ddal y tu mewn i eiriau hirach hefyd.

core-preset-someone-posts-link-domain = Rhywun yn postio dolen i barth sydd ar eich rhestr.

core-preset-domains-block = Parthau i’w blocio

core-preset-one-per-line-matches = Un ar bob llinell. Mae’n dal y parth a’i is-barthau.

core-preset-one-account-posting-same-thing-over-over = Un cyfrif yn postio’r un peth drosodd a throsodd o fewn hanner awr. Dydy priflythrennau, atalnodi a rhifau ddim yn cyfri, felly fydd eu newid ddim yn helpu.

core-preset-one-message-naming-crowd = Un neges yn tagio criw mawr. Pobl wahanol sy’n cyfri, felly un person yw tagio’r un person ugain gwaith: niwsans, ond nid cyrch.

core-preset-one-account-posting-faster = Un cyfrif yn postio’n gyflymach nag y gallai neb deipio, beth bynnag mae’n ei ddweud. Mae’n dal sbamwyr sy’n newid ychydig ar eu testun bob tro.

core-preset-over-how-many-seconds = Dros faint o eiliadau

core-preset-span-counts-within-10 = Y cyfnod i gyfri ynddo. Mae 10 yn dal pwl sydyn; mae 60 yn dal llif cyson.

core-preset-separate-accounts-posting-same = Cyfrifon gwahanol yn postio’r un llinell ar yr un pryd. Dyna sut mae cyrch yn edrych.

core-preset-vector-defaults = Rheolau diofyn Vector

core-preset-raid-detection-running-here = Canfod cyrchoedd, ar waith yma’n barod. Agorwch i ddarllen pob rheol, neu i gadw eich fersiwn eich hun.

core-preset-swarm-fresh-accounts-posting = Haid o gyfrifon newydd yn postio’r un llinell

core-preset-built-anti-raid-policy = Polisi parod yn erbyn cyrchoedd: mae’n canfod cyrchoedd yn gynnar ac yn rhoi rhestr o’r cyfrifon amheus i chi ddelio â nhw’n gyflym.

core-preset-what-these-rules-do = Beth mae’r rheolau hyn yn ei wneud

core-preset-every-rule-runs-here = Pob rheol sydd ar waith yma, yn eu trefn.

core-preset-how-much-takes-trip = Faint sydd ei angen i sbarduno rheol, a pha mor sicr yw’r canlyniad.

core-preset-scam-links = Dolenni sgam

core-preset-blocks-link-shorteners-redirectors = Yn blocio’r gwasanaethau byrhau ac ailgyfeirio dolenni y mae sgamiau’n cuddio y tu ôl iddyn nhw.

core-preset-claim-airdrop-bit-ly = Hawliwch eich airdrop yn bit.ly/…

core-preset-only-catches-shorteners-bundled = Dim ond y gwasanaethau byrhau dolenni ar y rhestr barod y mae’n eu dal, ac unrhyw barth y byddwch chi’n ei ychwanegu.

core-preset-also-block-these-domains = Blocio’r parthau hyn hefyd

core-preset-one-per-line-bundled = Un ar bob llinell. Mae’r rhestr barod bob amser yn cael ei chynnwys.

core-preset-never-flag-these-domains = Byth yn dal y parthau hyn

core-preset-own-links-docs-anything = Eich dolenni a’ch dogfennau eich hun, unrhyw beth rydych chi’n ymddiried ynddo.

core-preset-no-spam = Dim sbam

core-preset-same-message-over-over = Yr un neges drosodd a throsodd, gan un cyfrif neu gan lawer.

core-preset-same-pitch-twelve-times = Yr un hysbyseb, ddeuddeg gwaith

core-preset-counts-shapes-not-words = Yn edrych ar batrwm y neges, nid y geiriau: fydd newid priflythrennau, atalnodi neu rifau ddim yn helpu sbamwyr.

core-preset-word-filter = Hidlydd geiriau

core-preset-any-list-words-choose = Unrhyw restr o eiriau, gydag eithriadau ar gyfer rhai sianeli.

core-preset-spoilers-slurs-scam-phrase = Sbwylwyr, geiriau sarhaus, neu ymadrodd o sgam

core-preset-whole-words-default-filtering = Geiriau cyfan sy’n cyfri oni bai eich bod yn dewis fel arall, felly fydd hidlo “dyn” ddim yn effeithio ar “wedyn”.

core-preset-allowed-these-channels = Caniatáu yn y sianeli hyn

core-preset-filter-ignores-these-channels = Mae’r hidlydd yn anwybyddu’r sianeli hyn yn llwyr.

core-preset-mass-tagging-name = Tagio torfol

core-preset-one-message-names-crowd = Un neges sy’n tagio criw mawr yn hytrach nag un person.

core-preset-post-tagging-twelve-people = Neges yn tagio deuddeg o bobl ar unwaith

core-preset-counts-distinct-people-per = Yn cyfri pobl wahanol ym mhob neges: mae tagio un person ugain gwaith yn cyfri fel un, achos dim ond un sydd.

core-preset-announcement-channels-where-tagging = Sianeli cyhoeddiadau, lle mae tagio pawb yn fwriadol.

core-preset-rate-limit = Terfyn negeseuon

core-preset-too-many-messages-too = Gormod o negeseuon yn rhy gyflym gan un cyfrif, beth bynnag maen nhw’n ei ddweud.

core-preset-twelve-messages-ten-seconds = Deuddeg neges mewn deg eiliad

core-preset-counts-messages-not-content = Yn cyfri negeseuon, nid eu cynnwys: gall rhywun sy’n teipio’n gyflym mewn sianel fywiog ei sbarduno, felly edrychwch ar y rhagolwg cyn galluogi.

core-preset-start-from-scratch = Dechrau o’r dechrau

core-preset-empty-policy-name-add = Polisi gwag. Rhowch enw iddo, ychwanegwch y rheolau rydych chi eu heisiau, ac edrychwch ar y rhagolwg cyn i ddim ddechrau rhedeg.

core-preset-whatever-community-actually-needs = Beth bynnag sydd ei angen ar y Gymuned hon

core-preset-policy-no-rules-catches = Dydy polisi heb reolau’n dal dim, a bydd y rhagolwg yn dweud hynny wrthoch chi.

core-preset-policy-name = Enw’r polisi

core-preset-what-will-see-list = Beth fyddwch chi’n ei weld yn y rhestr.

core-preset-add-many-like-any = Ychwanegwch faint fynnwch chi. Mae unrhyw un ohonyn nhw’n ddigon ar ei phen ei hun.

core-preset-these-channels-ignored-entirely = Bydd y sianeli hyn yn cael eu hanwybyddu’n llwyr.

core-preset-new-policy = Polisi newydd

core-preset-words = Geiriau

core-preset-patterns = Patrymau

core-preset-rules = Rheolau

core-preset-expressions = { $count ->
    [zero] Yn cymharu pob neges â { $count } patrwm.
    [one] Yn cymharu pob neges â { $count } patrwm.
    [two] Yn cymharu pob neges â { $count } batrwm.
    [few] Yn cymharu pob neges â { $count } phatrwm.
    [many] Yn cymharu pob neges â { $count } phatrwm.
   *[other] Yn cymharu pob neges â { $count } patrwm.
}

core-preset-hits = { $count } enghraifft

core-preset-then = { $first }, wedyn { $next }

core-policy-posted-same-message-other = Wedi postio’r un neges â { $count } aelod arall: “{ $quoted }”

core-policy-joined-burst = Wedi ymuno mewn criw o { $count }

core-policy-barely-posted = Prin wedi postio

core-policy-repeated-one-message-times = { $count ->
    [zero] Wedi ailadrodd un neges { $count } gwaith
    [one] Wedi ailadrodd un neges unwaith
    [two] Wedi ailadrodd un neges ddwywaith
    [few] Wedi ailadrodd un neges { $count } gwaith
    [many] Wedi ailadrodd un neges { $count } gwaith
   *[other] Wedi ailadrodd un neges { $count } gwaith
}

core-policy-posted-flagged-link = { $count ->
    [zero] Wedi postio { $count } dolen amheus
    [one] Wedi postio { $count } ddolen amheus
    [two] Wedi postio { $count } ddolen amheus
    [few] Wedi postio { $count } dolen amheus
    [many] Wedi postio { $count } dolen amheus
   *[other] Wedi postio { $count } dolen amheus
}

core-policy-posted-flagged-link-s = { $count ->
    [zero] Wedi postio { $count } dolen amheus: { $domains }
    [one] Wedi postio { $count } ddolen amheus: { $domains }
    [two] Wedi postio { $count } ddolen amheus: { $domains }
    [few] Wedi postio { $count } dolen amheus: { $domains }
    [many] Wedi postio { $count } dolen amheus: { $domains }
   *[other] Wedi postio { $count } dolen amheus: { $domains }
}

core-policy-used-time = { $count ->
    [zero] Wedi defnyddio { $name } ({ $count } gwaith)
    [one] Wedi defnyddio { $name } (unwaith)
    [two] Wedi defnyddio { $name } (ddwywaith)
    [few] Wedi defnyddio { $name } ({ $count } gwaith)
    [many] Wedi defnyddio { $name } ({ $count } gwaith)
   *[other] Wedi defnyddio { $name } ({ $count } gwaith)
}

core-policy-matched-rule = Wedi sbarduno’r rheol { $rule }

core-policy-long-standing-member = Aelod ers tro

core-policy-sent-messages = Wedi anfon { $count } neges mewn { $seconds } eiliad

core-raid-community-owner = Perchennog y Gymuned

core-raid-holds-role = Â rôl yn y Gymuned

core-raid-posted-same-message-other = Wedi postio’r un neges â { $count } aelod arall

core-raid-joined-last-24h = Wedi ymuno yn y 24 awr diwethaf

core-raid-never-posted = Erioed wedi postio

core-raid-only-message = Dim ond { $count } neges

core-raid-repeats-one-message = Yn ailadrodd un neges

core-raid-long-standing-active-member = Aelod gweithgar ers tro

core-raid-varied-conversation-history = Hanes o sgwrsio amrywiol

core-community-svg-supported-community-icons = Does dim modd defnyddio SVG ar gyfer eicon na baner Cymuned

core-community-relay-stopped-answering = Mae’r relái wedi stopio ateb

core-community-still-connecting-wait-moment = Mae { $network } yn dal i gysylltu. Arhoswch funud a rhowch gynnig arall arni.

core-community-none-community-relays-reachable = Does dim modd cyrraedd yr un o releiau’r Gymuned hon drwy { $network }.

core-community-no-relay-accepted-event = Wnaeth dim un relái dderbyn y newid

core-community-no-relay-accepted-the-event-within = Wnaeth dim un relái dderbyn y newid o fewn { $seconds } eiliad

core-community-only-community-staff-hold = Dim ond tîm y Gymuned sydd ag allwedd olygu’r Gymuned hon. Gofynnwch i weinyddwr ailanfon eich dyrchafiad

core-community-already-invite-link-labeled = Mae gennych chi ddolen wahodd o’r enw “{ $label }” yn barod. Dewiswch enw arall.

core-community-needs-permission = { $action }: mae angen y caniatâd “{ $permission }”

core-community-category-needs-name = Rhaid rhoi enw i’r categori

core-community-holds-most-categories = Gall Cymuned gael hyd at { $max } categori

core-community-no-room-another-category = Does dim lle i gategori arall

core-community-no-room-between-those = Does dim lle rhwng y categorïau hynny

core-community-no-room-between-those-channels = Does dim lle rhwng y sianeli hynny

core-community-category-sets-own-permissions = Mae gan y categori hwn ei ganiatadau ei hun, felly mae angen “Rheoli rolau” arnoch i roi sianel ynddo

core-community-duplicate-private-channel-read = Allwch chi ddim dyblygu sianel breifat nad ydych chi’n gallu ei darllen

core-community-channel-permissions-set-above = Mae rhywun â rôl uwch na chi wedi gosod caniatadau ar y sianel hon, felly dim ond rhywun uwch na chi all ei dyblygu

core-community-channel-made-but-not = Cafodd y sianel ei chreu, ond chafodd popeth mo’i gopïo iddi: { $error }

core-community-no-room-order-these = Does dim lle i osod y rhain mewn trefn

core-community-making-channel-private-needs = Rhaid i’r Gymuned newid i’r rolau newydd cyn gwneud sianel yn breifat

core-community-only-edit-private-channel = Dim ond sianel breifat rydych chi’n gallu ei darllen y gallwch chi ei golygu
core-community-turn-view-channel-back = Trowch “Gweld y sianel” ymlaen eto i bawb cyn gwneud y sianel hon yn gyhoeddus

core-community-channel-public-every-member = Mae’r sianel yn gyhoeddus: mae pob aelod yn gallu ei darllen yn barod

core-community-channel-is-public-every-member-already = Mae’r sianel yn gyhoeddus: mae pob aelod yn gallu ei darllen yn barod

core-community-not-authorized-manage-channel = Does gennych chi ddim hawl i reoli mynediad i’r sianel hon

core-community-channel-no-permission-less = Does gan y sianel ddim rôl fynediad heb ganiatadau eraill i’w rhoi

core-community-channel-public-there-no = Mae’r sianel yn gyhoeddus, felly does dim mynediad i’w dynnu

core-community-owner-supreme-cannot-removed = Does dim modd tynnu’r perchennog

core-community-channel-access-role-not = Dydy rôl fynediad y sianel hon ddim wedi cyrraedd eto. Rhowch gynnig arall arni cyn hir

core-community-we-hold-no-key = Does gennych chi ddim allwedd i’r sianel hon, felly does dim modd ei hadnewyddu

core-community-roster-read-whole-no = Doedd dim modd darllen y rhestr rolau yn llawn, felly dydy allwedd yr un sianel wedi’i hadnewyddu eto

core-community-the-roster-couldn-t-be-read = Doedd dim modd darllen y rhestr rolau yn llawn, felly dydy allwedd yr un sianel wedi’i hadnewyddu eto. Bydd Vector yn ceisio eto y tro nesaf

core-community-too-many-invite-links = Mae gormod o ddolenni gwahodd i’w cysoni. Dirymwch rai, neu arhoswch iddyn nhw ddod i ben, yn gyntaf

core-community-private-channel-key-not = Dydy allwedd y sianel breifat hon ddim wedi cyrraedd eto

core-community-copy-invite-list-read = Doedd dim modd darllen copi o’ch rhestr wahoddiadau, felly chafodd dim ei ysgrifennu drosto: { $error }

core-community-channel-pins-sealed-under = Mae’r negeseuon sydd wedi’u pinio yn y sianel hon wedi’u cloi ag allwedd sydd ddim gennych chi. Byddai pinio un arall yn eu dileu

core-community-channel-already-holds-pins = Mae { $max } neges wedi’u pinio yn y sianel hon yn barod. Dad-biniwch un yn gyntaf
core-dm-already-holds-pins = Mae { $max } neges wedi’u pinio yn y sgwrs hon yn barod. Dad-biniwch un yn gyntaf.

core-community-message-not-found-device = Dydy’r neges ddim yn yr hanes ar y ddyfais hon

core-community-message-wrap-no-longer = Dydy’r neges ddim ar releiau’r Gymuned hon mwyach

core-community-message-from-key-epoch = Mae’r neges honno wedi’i chloi â hen allwedd sydd ddim ar y ddyfais hon mwyach

core-community-message-seal-form-cannot = Does dim modd pinio’r math hwn o neges

core-community-message-proof-did-not = Doedd dim modd cadarnhau bod y neges hon yn ddilys

core-community-message-from-root-epoch = Mae’r neges honno wedi’i chloi â hen allwedd Gymuned sydd ddim ar y ddyfais hon mwyach

core-community-no-invite-list-found = Doedd dim rhestr wahoddiadau i’w defnyddio

core-community-control-plane-read-whole = Doedd dim modd darllen data rheoli’r Gymuned yn llawn

core-community-invite-expired = Mae’r gwahoddiad hwn wedi dod i ben

core-community-invite-link-been-revoked = Mae’r ddolen wahodd hon wedi’i dirymu

core-community-invite-bundle-not-found = Doedd y gwahoddiad ddim ar y releiau

core-community-timed-out-here-until = Rydych chi ar saib yma tan { $time }

core-community-not-authorized-kick-member = Does gennych chi ddim hawl i gicio’r aelod hwn allan

core-community-only-time-out-members = Dim ond i aelodau â rôl is na chi y gallwch roi saib, gyda’r caniatâd “Rhoi saib i aelodau”

core-community-nickname-hold-line-breaks = All llysenw ddim cynnwys toriadau llinell na nodau rheoli

core-community-nickname-most-characters = Gall llysenw fod hyd at { $max } nod

core-community-change-nickname-here = Allwch chi ddim newid eich llysenw yma

core-community-only-change-nicknames-members = Dim ond llysenwau aelodau â rôl is na chi y gallwch eu newid, gyda’r caniatâd “Rheoli llysenwau”

core-community-do-not-outrank-member = Dydy eich rôl ddim yn uwch na rôl yr aelod hwn

core-community-rescuing-stranded-members-requires = I achub aelodau sydd wedi’u gadael ar ôl, rhaid bod yn berchennog neu gael y caniatâd “Gwahardd aelodau”

core-community-rescue-requires-split-community = Dim ond mewn Cymuned sydd wedi hollti y mae modd achub aelodau

core-community-dissolved-accepts-no-new = Mae’r Gymuned hon wedi’i diddymu, felly does dim modd cymedroli ynddi mwyach

core-community-hide-message-channel = Allwch chi ddim cuddio’r neges honno yn y sianel hon

core-community-hide-system-channel = Allwch chi ddim cuddio negeseuon system yn y sianel hon

core-community-only-owner-dissolve-community = Dim ond y perchennog all ddiddymu Cymuned

core-community-been-dissolved-cannot-founded = Mae’r Gymuned hon wedi’i diddymu. Does dim modd ei hailsefydlu

core-community-founding-requires-ban-permission = I ailsefydlu’r Gymuned, rhaid cael y caniatâd “Gwahardd aelodau” a rôl uwch na phob aelod sy’n cael ei dynnu

core-community-control-plane-too-deep = Mae gormod o ddata rheoli gan y Gymuned i’w ddarllen yn llawn ar hyn o bryd. Stopiodd yr ailsefydlu rhag gadael aelodau ar ôl.

core-community-do-member = Allwch chi ddim gwneud hynny i’r aelod hwn

core-community-move-them-voice-channel = Symudwch nhw i sianel lais

core-community-banned-from-community = Rydych chi wedi’ch gwahardd o’r Gymuned hon

core-community-fragment-would-not-open = Doedd dim modd agor rhan o’r data, ac efallai mai dyna’r copi diweddaraf. Chafodd dim ei newid

core-community-no-relay-we-write = Wnaeth dim un o’r releiau rydych chi’n ysgrifennu iddyn nhw ateb

core-community-hold-fragments-refusing-rewrite = Dim ond { $count } o { $total } rhan sydd wedi cyrraedd, felly chafodd dim ei newid cyn darllen y cyfan

core-community-tombstone-published-but-relays = Cyhoeddwyd bod y Gymuned wedi’i diddymu, ond dydy hynny ddim ar y releiau

core-community-admin-rights-synced-device = Dydy eich hawliau gweinyddwr ddim wedi cysoni ar y ddyfais hon eto. Ailagorwch y Gymuned a rhowch gynnig arall arni

core-community-founded-mid-action-epoch = Cafodd y Gymuned ei hailsefydlu ar ganol y gwaith (allweddi { $old } -> { $new }). Rhowch gynnig arall arni

core-community-hold-community-staff-write = Does gennych chi ddim allwedd olygu tîm y Gymuned hon, felly allwch chi ddim dyrchafu neb i’r tîm eto

core-community-held-staff-write-key = Mae allwedd olygu tîm y Gymuned hon wedi’i difrodi. Cysonwch eto cyn dyrchafu neb

core-community-only-community-owner-grant = Dim ond perchennog y Gymuned all roi @admin

core-community-only-community-owner-revoke = Dim ond perchennog y Gymuned all dynnu @admin

core-community-managing-roles-needs-manage = I reoli rolau, mae angen y caniatâd “Rheoli rolau”

core-community-role-current-state-could = Methu nôl manylion diweddaraf y rôl hon. Rhowch gynnig arall arni pan fydd y releiau’n ateb

core-community-holds-most-roles = Gall Cymuned gael hyd at { $max } rôl

core-community-there-no-room-beneath = Does dim lle i rôl newydd o dan eich un chi. Aildrefnwch y rolau yn gyntaf

core-community-give-role-permissions-hold = Allwch chi ddim rhoi caniatadau i rôl os nad ydyn nhw gennych chi

core-community-only-edit-roles-beneath = Dim ond rolau is na’ch un chi y gallwch eu golygu

core-community-role-channel-changed-once = Does dim modd newid sianel rôl ar ôl ei chreu

core-community-move-permissions-hold = Allwch chi ddim symud “{ $role }”: mae ganddi ganiatadau sydd ddim gennych chi

core-community-still-uses-legacy-roster = Mae’r Gymuned hon yn dal i ddefnyddio’r hen rolau

core-community-roles-read-try-again = Methu darllen rolau’r Gymuned. Rhowch gynnig arall arni

core-community-no-room-left-bottom = Does dim lle ar ôl ar y gwaelod. Aildrefnwch y rolau yn gyntaf

core-community-only-move-roles-beneath = Dim ond rolau is na’ch un chi y gallwch eu symud, a dim ond i le sy’n is na’ch un chi

core-community-no-room-between-those-roles-move = Does dim lle rhwng y rolau hynny. Symudwch un o’r rolau cyfagos yn gyntaf

core-community-moving-there-would-take = Byddai symud “{ $role }” yno’n ei thynnu oddi ar aelodau na allwch chi ei rhoi iddyn nhw

core-community-only-delete-roles-beneath = Dim ond rolau is na’ch un chi y gallwch eu dileu

core-community-give-everyone-permissions-hold = Allwch chi ddim rhoi caniatadau i bawb os nad ydyn nhw gennych chi

core-community-only-channel-permissions-set = Dim ond caniatadau sianel y mae modd eu gosod fesul sianel

core-community-no-such-channel-category = Does dim sianel na chategori o’r fath

core-community-owner-holds-every-permission = Mae gan y perchennog bob caniatâd ym mhobman

core-community-only-set-permissions-hold = Dim ond caniatadau sydd gennych chi y gallwch eu gosod, a dim ond ar gyfer rolau ac aelodau is na chi

core-community-syncing-swaps-permissions-set = Byddai cysoni’n newid caniatadau na allwch chi eu gosod. Gofynnwch i rywun sy’n gallu

core-community-change-who-see-private = Allwch chi ddim newid pwy sy’n gweld y sianel breifat hon: does gennych chi ddim mynediad iddi eich hun.

core-community-device-hold-channel-key = Dydy allwedd y sianel honno ddim ar y ddyfais hon

core-community-active-signer-account = Nid y cyfrif hwn sydd yn yr ap llofnodi ar hyn o bryd

core-community-roster-read-whole-no-key-delivered = Doedd dim modd darllen y rhestr rolau yn llawn, felly chafodd dim un allwedd ei hanfon

core-community-only-owner-moves-community = Dim ond y perchennog all newid Cymuned i’r rolau newydd

core-community-already-uses-new-roles = Mae’r Gymuned hon yn defnyddio’r rolau newydd yn barod

core-community-moves-new-roles-most = Gall Cymuned newid i’r rolau newydd os oes ganddi hyd at { $max } sianel

core-community-too-many-roles-carry = Mae gormod o rolau i’w symud draw

core-community-the-control-plane-couldn-t-be = Doedd dim modd darllen data rheoli’r Gymuned yn llawn, felly chafodd dim ei newid

core-community-member-holds-permissions-their = Mae gan yr aelod hwn ganiatadau sydd ddim gennych chi, felly does dim modd cadw ei benderfyniadau. Gofynnwch i rywun sydd â nhw

core-community-member-decided-more-than = Mae’r aelod hwn wedi gwneud mwy o benderfyniadau nag y gall un cofnod eu cadw. Chafodd dim ei newid

core-community-member-earlier-record-being = Dydy cofnod blaenorol yr aelod hwn ddim ar gael gan y releiau. Chafodd dim ei newid; rhowch gynnig arall arni cyn hir

core-community-only-owner-sets-owner = Dim ond y perchennog all osod rolau’r perchennog

core-community-owner-holds-roles-only = Dim ond gyda’r rolau newydd y gall y perchennog gael rolau

core-community-only-change-roles-members = Dim ond rolau aelodau â rôl is na chi y gallwch eu newid

core-community-grant-beneath-own-role = Allwch chi ddim rhoi “{ $role }”: dydy hi ddim yn is na’ch rôl chi

core-community-remove-beneath-own-role = Allwch chi ddim tynnu “{ $role }”: dydy hi ddim yn is na’ch rôl chi

core-community-member-holds-most-roles = Gall aelod gael hyd at { $max } rôl

core-community-give-opens-access-someone = Allwch chi ddim rhoi { $what }: mae’n agor { $channels }, a does gennych chi ddim mynediad yno. Gofynnwch i rywun sydd â mynediad, neu gofynnwch am fynediad yn gyntaf.

core-community-member-current-grant-could = Methu nôl rolau presennol yr aelod hwn. Rhowch gynnig arall arni pan fydd y releiau’n ateb

core-community-editing-banlist-needs-ban = I olygu’r rhestr waharddiadau, mae angen y caniatâd “Gwahardd aelodau”

core-community-you-do-not-outrank-a-member = Dydy eich rôl ddim yn uwch na rôl pawb rydych chi’n ceisio eu gwahardd

core-community-private-channel-details-sealed = Mae manylion y sianel breifat hon wedi’u cloi ag allwedd sydd ddim ar y ddyfais hon

core-community-history-read-full-try = Doedd dim modd darllen hanes y Gymuned hon yn llawn. Rhowch gynnig arall arni mewn munud

core-move-relay-address = Dydy { $address } ddim yn gyfeiriad relái

core-move-community-needs-least-one = Mae angen o leiaf un relái ar Gymuned

core-move-community-lists-most-relays = Gall Cymuned gael hyd at { $max } relái

core-move-answer = Wnaeth { $relay } ddim ateb

core-move-account-changed-during-move = Newidiodd y cyfrif yn ystod y symud

core-move-accept-which-concord-community = Dydy { $relay } ddim yn derbyn { $what }, ac mae angen hynny ar Gymuned Concord, felly chafodd dim ei newid. Dywedodd: { $error }

core-move-rate-limiting-check-relay = Roedd yn cyfyngu ar nifer y ceisiadau yn ystod y prawf. Byddai relái sy’n gollwng data dan bwysau yn colli postiadau’r Gymuned hon pan mae’n brysur.

core-move-said-saved-test-but = Dywedodd { $relay } ei fod wedi cadw { $what } prawf, ond dydy e ddim yn ei anfon yn ôl, felly chafodd dim ei newid.{ $load }

core-move-only-reached-over-device = Dim ond drwy { $kind } y mae modd cyrraedd { $relay }, a dydy’r ddyfais hon ddim yn defnyddio { $kind } ar hyn o bryd. Doedd dim modd ei wirio, felly chafodd dim ei newid.

core-move-checking = Wrthi’n gwirio { $relay }

core-move-checking-relays = Wrthi’n gwirio { $count } relái

core-move-copying-message-history-far = Wrthi’n copïo hanes y negeseuon ({ $count } hyd yma)

core-move-refused-some-message-history = Gwrthododd { $relay } rywfaint o hanes y negeseuon ({ $error })

core-move-catching-up-anything-posted = Wrthi’n nôl beth gafodd ei bostio yn y cyfamser

core-move-channel-histories-read-whole = Doedd dim modd darllen hanes { $count } sianel yn llawn o’r hen releiau, felly efallai y bydd rhai hen bostiadau ar goll ar y rhai newydd

core-move-reading-community-from-relays = Wrthi’n darllen y Gymuned o’i releiau

core-move-none-relays-could-read = Doedd dim modd darllen yr un o’i releiau

core-move-read-end = Doedd dim modd darllen { $relay } hyd y diwedd

core-move-read-whole = Doedd dim modd ei ddarllen yn llawn

core-move-community-rules-read-full = Doedd dim modd darllen rheolau’r Gymuned hon yn llawn ({ $error }), felly chafodd dim ei newid.

core-move-parts-community-history-read = { $count ->
    [zero] Doedd dim modd darllen { $count } rhan o hanes y Gymuned yn llawn o’i hen releiau
    [one] Doedd dim modd darllen { $count } rhan o hanes y Gymuned yn llawn o’i hen releiau
    [two] Doedd dim modd darllen { $count } ran o hanes y Gymuned yn llawn o’i hen releiau
    [few] Doedd dim modd darllen { $count } rhan o hanes y Gymuned yn llawn o’i hen releiau
    [many] Doedd dim modd darllen { $count } rhan o hanes y Gymuned yn llawn o’i hen releiau
   *[other] Doedd dim modd darllen { $count } rhan o hanes y Gymuned yn llawn o’i hen releiau
}

core-move-copying-community-structure = Wrthi’n copïo strwythur y Gymuned

core-move-accept-all-community-events = Wnaeth { $relay } ddim derbyn holl ddata’r Gymuned, felly chafodd dim ei newid. Dywedodd: { $error }

core-move-confirming-holds = Wrthi’n cadarnhau bod y cyfan ar { $relay }

core-move-accepted-community-events-but = Derbyniodd { $relay } ddata’r Gymuned ond dydy e ddim yn anfon y cyfan yn ôl, felly chafodd dim ei newid.

core-move-announcing-move = Wrthi’n cyhoeddi’r symud

core-move-community-no-longer-held = Dydych chi ddim yn y Gymuned hon mwyach

core-move-community-relays-changed-while = Newidiodd releiau’r Gymuned yn ystod y symud, felly chafodd dim ei gyhoeddi. Rhowch gynnig arall arni

core-move-none-current-relays-took = Wnaeth dim un o’r releiau presennol dderbyn y cyhoeddiad. Fyddai’r aelodau ddim wedi clywed am y symud, felly chafodd dim ei newid ({ $error })

core-move-take-announcement = Wnaeth { $relay } ddim derbyn y cyhoeddiad ({ $error })

core-move-updating-community-list = Wrthi’n diweddaru eich rhestr Cymunedau

core-channel-join-calls-channel = Allwch chi ddim ymuno â galwadau yn y sianel hon

core-channel-only-channel-writers-post = Dim ond y bobl sy’n cael ysgrifennu yn y sianel hon all bostio yma

core-crypto-account-changed-before-write = Newidiodd y cyfrif cyn i hyn gael ei gadw, ac mae wedi’i gloi erbyn hyn

core-crypto-decryption-failed-wrong-key = Methu dadgryptio (allwedd anghywir neu ddata wedi’i ddifrodi)

core-crypto-account-key-derivation-from = Mae’r cyfrif hwn wedi’i gloi gan fersiwn mwy newydd o Vector. Diweddarwch i’w ddatgloi

core-crypto-account-key-derivation-record = Mae’r data sydd ei angen i ddatgloi’r cyfrif hwn wedi’i ddifrodi

core-crypto-account-encryption-changed-while = Newidiodd amgryptiad y cyfrif hwn wrth ei ddatgloi. Rhowch eich PIN eto

core-crypto-incorrect-password = Cyfrinair anghywir

core-crypto-encryption-failed = Methu amgryptio: { $error }

core-crypto-file-too-large-encrypt = Mae’r ffeil yn rhy fawr i’w hamgryptio fel un atodiad (dros 64 GiB)

core-crypto-refusing-download-name-outside = Gwrthodwyd enw ffeil sy’n pwyntio y tu allan i’r ffolder lawrlwytho

core-crypto-file-changed-while-being = Newidiodd y ffeil wrth iddi gael ei hanfon. Atodwch hi eto i’w hanfon.

core-delete-account-changed-before-deletion = Newidiodd y cyfrif cyn i’r dileu gael ei lofnodi

core-emoji-pack-not-found-any = Doedd y pecyn ddim ar unrhyw relái

core-emoji-equip-most-packs-remove = Gallwch ddefnyddio hyd at { $max } pecyn ar y tro. Tynnwch un i ychwanegu un arall.

core-emoji-pack-hold-most-emojis = Gall pecyn gynnwys hyd at { $max } emoji.

core-emoji-cannot-delete-pack-own = Allwch chi ddim dileu pecyn rhywun arall

core-emoji-account-swapped-during-reorder = Newidiodd y cyfrif yn ystod yr aildrefnu, felly cafodd ei ganslo

core-send-too-large-send-once = Rhy fawr i’w hanfon: { $size } ar ôl ei hamgryptio, a dim ond hyd at 64 KB y mae releiau’n ei dderbyn

core-send-read-file = Methu darllen y ffeil: { $error }

core-send-upload-failed = Methu uwchlwytho:

core-send-upload-failed-error = Methu uwchlwytho: { $error }

core-send-no-relay-accepted-message = Wnaeth dim un relái dderbyn y neges.

core-send-failed-send-dm-after = Methu anfon y neges uniongyrchol ar ôl ceisio { $max } gwaith (wnaeth dim un relái ei derbyn)

core-send-invalid-npub = npub annilys: { $error }

core-i2p-service-port-i2p-sam = Nid pont SAM I2P yw’r gwasanaeth ar borth { $port }.

core-i2p-sam-port = SAM { $version } ar borth { $port }

core-i2p-not-answering = Ddim yn ateb

core-i2p-building = Wrthi’n adeiladu… { $seconds } eiliad

core-i2p-off-i2p-only = Wedi’i ddiffodd (I2P yn unig)

core-i2p-no-outproxy-answering = Dim dirprwy allanol yn ateb

core-i2p-through = Drwy { $name }

core-i2p-not-used-yet = Heb ei ddefnyddio eto

core-i2p-reach-i2p-router-127 = Methu cyrraedd eich llwybrydd I2P yn 127.0.0.1:{ $port }.

core-i2p-router-open-session = Methodd eich llwybrydd agor sesiwn: { $error }

core-i2p-lost-i2p-session-reconnecting = Collwyd y sesiwn I2P. Wrthi’n ailgysylltu.

core-i2p-refused-port = Gwrthodwyd porth { $port } ({ $code })

core-i2p-busy = Prysur ({ $code })

core-i2p-router-closed-session = Caeodd y llwybrydd y sesiwn

core-i2p-router-closed-connection = Caeodd y llwybrydd y cysylltiad

core-i2p-no-router-answered-port = Wnaeth dim llwybrydd ateb ar borth { $port }

core-i2p-found-router-sam = Wedi dod o hyd i lwybrydd. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Wnaeth dim llwybrydd ateb ar y porth hwn.

core-i2p-port-sam-bridge = Dydy’r porth hwn ddim yn bont SAM.

core-i2p-router-asks-sam-username = Mae eich llwybrydd yn gofyn am enw defnyddiwr a chyfrinair SAM.

core-i2p-router-turned-down-sam = Gwrthododd eich llwybrydd yr enw defnyddiwr neu’r cyfrinair SAM.

core-i2p-router-sam-too-old = Mae SAM eich llwybrydd yn rhy hen. Mae angen 3.2 neu fwy newydd ar Vector.

core-i2p-router-speaks-sam-vector = Mae eich llwybrydd yn defnyddio SAM { $version }. Mae angen 3.2 neu fwy newydd ar Vector.

core-i2p-looking = Wrthi’n chwilio…

core-i2p-tunnels = Twneli

core-i2p-ready = Yn barod

core-i2p-waiting = Wrthi’n aros…

core-image-svg-images-supported-use = Does dim modd defnyddio lluniau SVG. Defnyddiwch PNG, JPEG, GIF neu WebP

core-image-not-image-vector-read = Dydy hwn ddim yn llun y gall Vector ei ddarllen (PNG, JPEG, GIF neu WebP)

core-image-read-strip-metadata = Methu darllen y ffeil { $format } hon i dynnu ei metadata

core-image-x-too-many-pixels = Mae’r llun hwn yn { $width }x{ $height }: gormod o bicseli i’w ailamgodio

core-image-brought-under-kb = Does dim modd cael y llun hwn o dan { $size } KB

core-image-gif-declares-x-canvas = Mae’r GIF hwn yn { $width }x{ $height }. 4096x4096 yw’r mwyaf posib

core-inbox-i2p-only-their-inbox = Mae “I2P yn unig” ymlaen, felly mae eu releiau mewnflwch wedi’u diffodd.

core-inbox-their-inbox-relays-only = Dim ond drwy { $network } y mae modd cyrraedd eu releiau mewnflwch.

core-inbox-none-their-inbox-relays = Does dim modd cyrraedd yr un o’u releiau mewnflwch ar y rhwydwaith hwn.

core-inbox-i2p-only-vector-find = Mae “I2P yn unig” ymlaen, felly all Vector ddim dod o hyd i’w releiau mewnflwch.

core-inbox-vector-find-their-inbox = All Vector ddim dod o hyd i’w releiau mewnflwch ar y rhwydwaith hwn.

core-app-dms-no-per-message = Does dim modd gosod amser dod i ben ar un neges uniongyrchol

core-app-only-own-author-withdraw = Dim ond y sawl a ychwanegodd adwaith all ei dynnu

core-app-empty-image-file = Ffeil llun wag

core-app-no-blossom-servers-configured = Does dim gweinyddion Blossom wedi’u gosod

core-app-not-vector-invite-link = Dydy hon ddim yn ddolen wahodd Vector

core-app-community-been-dissolved-invite = Mae’r Gymuned hon wedi’i diddymu, felly tynnwyd y gwahoddiad

core-app-npub-hex-pubkey = Dydy { $bot } ddim yn npub nac yn allwedd gyhoeddus hex

core-app-empty-file = Ffeil wag

core-app-community-been-dissolved = Mae’r Gymuned hon wedi’i diddymu

core-app-reacted-message-not-found = Methu dod o hyd i’r neges ar gyfer yr adwaith

core-app-message-not-found-already = Methu dod o hyd i’r neges (wedi’i dileu, efallai?)

core-app-no-such-channel-community = Does dim sianel o’r fath yn y Gymuned hon

core-app-private-channel-no-key = Does dim allwedd ar gyfer y sianel breifat hon eto. Mae ar ei ffordd

core-app-moderation-tools-require-concord = Dim ond mewn Cymuned Concord v2 y mae offer cymedroli ar gael

core-app-policies-require-concord-v2 = Dim ond mewn Cymuned Concord v2 y mae polisïau ar gael

core-app-policy-exceeds-maximum-document = Mae’r polisi’n rhy fawr i’w gadw

core-app-none-relays-answered = Wnaeth dim un o’ch releiau ateb

core-app-founding-requires-concord-v2 = Dim ond Cymuned Concord v2 y mae modd ei hailsefydlu

core-app-kicking-requires-concord-v2 = Dim ond o Gymuned Concord v2 y mae modd cicio aelodau allan

core-app-pins-only-available-concord = Dim ond mewn Cymuned Concord v2 y mae modd pinio negeseuon

core-app-message-not-pinned = Dydy’r neges honno ddim wedi’i phinio

core-app-pin-carries-no-attachment = Does dim atodiad ar y neges hon sydd wedi’i phinio

core-app-roles-need-concord-v2 = Dim ond mewn Cymuned Concord v2 y mae rolau ar gael

core-app-new-roles-channel-access = Gyda’r rolau newydd, ar y sianel ei hun mae gosod pwy sy’n cael mynediad iddi

core-app-needs-concord-v2-community = Mae angen Cymuned Concord v2 ar gyfer hyn

core-app-rescuing-requires-concord-v2 = Dim ond mewn Cymuned Concord v2 y mae modd achub aelodau

core-app-community-image-url-refused = Gwrthodwyd cyfeiriad llun y Gymuned: { $error }

core-app-community-image-too-large = Mae llun y Gymuned yn rhy fawr

core-app-community-image-failed-integrity = Mae llun y Gymuned wedi’i ddifrodi neu wedi’i newid

core-app-relay-address = Dydy { $relay } ddim yn gyfeiriad relái

core-app-voice-relay-https-address = { $relay }: rhaid i gyfeiriad relái llais ddechrau gyda https://

core-app-most-voice-relays = Hyd at { $max } relái llais

core-app-join-leave-messages-go = Rhaid i negeseuon ymuno a gadael fynd i sianel sgwrsio

core-app-new-members-start-public = Rhaid i aelodau newydd ddechrau mewn sianel destun neu fforwm gyhoeddus

core-app-send-uncompressed-share = { $error }. Anfonwch heb gywasgu i’w rhannu fel y mae

core-app-invalid-nsec = nsec annilys: { $error }

core-media-file-changed-while-being = Newidiodd y ffeil wrth iddi gael ei symud i mewn

core-media-keep-file = Methu cadw’r ffeil: { $error }

core-net-only-http-urls-allowed = Dim ond cyfeiriadau HTTP(S) sy’n cael eu caniatáu

core-net-private-internal-ip-addresses = Dydy cyfeiriadau IP preifat neu fewnol ddim yn cael eu caniatáu

core-net-local-hostnames-not-allowed = Dydy enwau gwesteiwyr lleol ddim yn cael eu caniatáu

core-net-vector-open-local-proxy = Methodd Vector agor ei ddirprwy lleol.

core-net-network-changed = Newidiodd y rhwydwaith.

core-embed-not-post-article-video = Dydy hwn ddim yn cyfeirio at bostiad, erthygl na fideo

core-embed-not-found-any-relay = Ddim ar unrhyw relái

core-embed-repost-say-what-reposted = Dydy’r ailbostiad hwn ddim yn dweud beth gafodd ei ailbostio

core-embed-reposted-post-wasn-found = Methu dod o hyd i’r postiad gwreiddiol

core-embed-unsupported-nostr-event-kind = All Vector ddim dangos y math hwn o ddigwyddiad Nostr (math { $kind })

core-notify-sent-message = Wedi anfon neges

core-notify-sent-you-a-message = Wedi anfon neges atoch

core-notify-new-message = Neges newydd

core-notify-received-message = Mae gennych chi neges newydd

core-pins-pin-up-chats-unpin = Gallwch binio hyd at { $max } sgwrs. Dad-biniwch un yn gyntaf

core-pins-chat-not-pinned = Dydy’r sgwrs honno ddim wedi’i phinio

core-profile-relays-one-vector-read = All Vector ddim darllen eich proffil ar y releiau, felly chafodd dim ei newid

core-profile-find-profile-relays = Methu dod o hyd i’ch proffil ar eich releiau

core-profile-read-profile-from-relays = Methu darllen eich proffil o’ch releiau

core-rail-arranged-newer-version-vector = Cafodd y bar hwn ei drefnu gan fersiwn mwy newydd o Vector

core-rail-holds-most-folders = Gall y bar gynnwys hyd at { $max } ffolder

core-rail-no-such-folder = Does dim ffolder o’r fath

core-rail-no-such-row = Does dim rhes o’r fath

core-rail-no-such-community = Does dim Cymuned o’r fath

core-download-file-exceeds-maximum-download = Mae’r ffeil yn rhy fawr i’w lawrlwytho

core-download-cancelled = Lawrlwytho wedi’i ganslo

core-download-failed-prepare-download = Methu paratoi’r lawrlwythiad

core-download-failed-save-download = Methu cadw’r lawrlwythiad

core-expiry-message-already-expired = Mae’r neges honno wedi diflannu yn barod

core-signer-network-changed-try-again = Newidiodd y rhwydwaith. Rhowch gynnig arall arni.

core-signer-connected-yet = Dydy eich ap llofnodi ddim wedi’i gysylltu eto.

core-signer-invalid-bunker-url = Cyfeiriad bunker annilys: { $error }

core-start-pinned = Does dim modd pinio hwnnw

core-start-pins-were-arranged-newer = Cafodd eich pinnau eu trefnu gan fersiwn mwy newydd o Vector. Diweddarwch i’w newid

core-start-holds-up-pins = Gallwch binio hyd at { $max } eitem yn y brif ddewislen

core-sync-archive-full-chats = Mae’r archif yn llawn ({ $max } sgwrs)

core-sync-still-syncing-settings-try = Mae eich gosodiadau’n dal i gysoni. Rhowch gynnig arall arni mewn munud

core-sync-list-full-would-no = Mae’r rhestr hon yn llawn: byddai’n rhy fawr i’w chysoni

core-tor-exit-timed-out-reaching = Cymerodd allanfa Tor ormod o amser i gyrraedd y gweinydd hwn.

core-tor-timed-out-building-path = Cymerodd Tor ormod o amser i adeiladu llwybr. Rhowch gynnig arall arni.

core-tor-server-refused-connection-from = Gwrthododd y gweinydd hwn y cysylltiad o Tor.

core-tor-no-tor-exit-allows = Does dim un allanfa Tor yn caniatáu’r porth hwn.

core-tor-exit-find-server = Methodd allanfa Tor ddod o hyd i’r gweinydd hwn.

core-tor-exit-reach-server = Methodd allanfa Tor gyrraedd y gweinydd hwn.

core-tor-server-closed-connection = Caeodd y gweinydd hwn y cysylltiad.

core-tor-relays-busy-try-again = Mae releiau Tor yn brysur. Rhowch gynnig arall arni.

core-tor-onion-service-found = Does dim modd dod o hyd i’r gwasanaeth onion hwn.

core-tor-onion-service-online-right = Dydy’r gwasanaeth onion hwn ddim ar-lein ar hyn o bryd.

core-tor-reach-onion-service = Methu cyrraedd y gwasanaeth onion hwn.

core-tor-onion-service-answered-incorrectly = Rhoddodd y gwasanaeth onion hwn ateb anghywir.

core-tor-onion-service-needs-key = Mae angen allwedd ar gyfer y gwasanaeth onion hwn, a dydy hi ddim gan Vector.

core-tor-onion-address-valid = Dydy’r cyfeiriad onion hwnnw ddim yn ddilys.

core-tor-reach-server = Methodd Tor gyrraedd y gweinydd hwn.

core-tor-needs-data-directories = Mae angen ei ffolderi data ar Tor.

core-tor-timed-out-after = Rhoddodd Tor y gorau iddi ar ôl { $seconds } eiliad.

core-tor-closed-connection = Caeodd Tor y cysylltiad.

core-tor-program-port-tor = Nid Tor yw’r rhaglen ar y porth hwn.

core-tor-refused-vector-connection = Gwrthododd Tor gysylltiad Vector.

core-tor-answered-incorrectly = Rhoddodd Tor ateb anghywir.

core-tor-exit-policy-refused-connection = Gwrthodwyd y cysylltiad hwn gan bolisi allanfa Tor.

core-tor-exit-reach-server-network = Methodd allanfa Tor gyrraedd rhwydwaith y gweinydd hwn.

core-tor-onion-service-descriptor-invalid = Mae disgrifydd y gwasanaeth onion hwn yn annilys.

core-tor-waiting-tor-port-open = Wrthi’n aros am Tor ar borth { $port }. Agorwch Tor Browser neu gychwyn tor.

core-tor-waiting-tor-open-tor = Wrthi’n aros am Tor. Agorwch Tor Browser neu gychwyn tor.

core-tor-vector-built-without-tor = Cafodd y fersiwn hwn o Vector ei adeiladu heb y nodwedd `tor`.

core-tor-install-via-brew-install = Gosodwch drwy `brew install obfs4proxy`.

core-tor-install-via-apt-install = Gosodwch drwy `apt install obfs4proxy` (neu reolwr pecynnau eich system).

core-tor-download-obfs4proxy-exe-from = Lawrlwythwch `obfs4proxy.exe` o torproject.org a’i ychwanegu at PATH.

core-tor-obfs4-supported-android-yet = Dydy Obfs4 ddim ar gael ar Android eto.

core-tor-install-obfs4proxy-platform-add = Gosodwch `obfs4proxy` ar gyfer eich system a’i ychwanegu at PATH.

core-tor-obfs4-bridges-configured-but = Mae pontydd Obfs4 wedi’u gosod, ond doedd dim modd dod o hyd i `obfs4proxy` (na `lyrebird`). { $hint }

core-tor-not-running = Dydy Tor ddim yn rhedeg

core-transfer-code-look-right-number = Dydy’r cod hwnnw ddim yn edrych yn iawn. Rhif a thri gair ydy e, fel 7-orbit-lemon-stage.

core-transfer-one-code-words-check = Dydy “{ $word }” ddim yn un o eiriau’r cod. Gwiriwch y sillafu.

core-transfer-account-no-key-device = Does gan y cyfrif hwn ddim allwedd ar y ddyfais hon i’w symud

core-transfer-newer-transfer-replaced-one = Mae trosglwyddiad mwy newydd wedi cymryd lle hwn

core-transfer-no-transfer-running = Does dim trosglwyddo ar waith

core-transfer-codes-match-check-code = Doedd y codau ddim yn cyfateb. Gwiriwch y cod a rhowch gynnig arall arni.

core-transfer-another-device-tried-use = Ceisiodd dyfais arall ddefnyddio’r cod hwn, felly stopiodd y trosglwyddo. Dechreuwch eto gyda chod newydd.

core-transfer-both-devices-signed-new = Mae’r ddwy ddyfais wedi mewngofnodi. Ar y ddyfais newydd, dewiswch “Mewngofnodi â dyfais arall” ar y sgrin mewngofnodi.

core-transfer-neither-device-signed-signed = Does dim un o’r dyfeisiau wedi mewngofnodi. Ar y ddyfais sydd wedi mewngofnodi, agorwch y Gosodiadau a dewiswch “Mewngofnodi ar ddyfais arall”.

core-transfer-other-device-running-different = Mae fersiwn gwahanol o Vector ar y ddyfais arall. Diweddarwch y ddwy a rhowch gynnig arall arni.

core-transfer-declined-other-device = Gwrthodwyd y trosglwyddo ar eich dyfais arall.

core-transfer-account-arrive-intact-nothing = Wnaeth y cyfrif ddim cyrraedd yn gyfan, felly chafodd dim ei gadw. Rhowch gynnig arall arni.

core-transfer-number-entered-wrong-too = Cafodd y rhif anghywir ei roi ormod o weithiau. Dechreuwch eto.

core-transfer-something-went-wrong-between = Aeth rhywbeth o’i le rhwng y dyfeisiau. Rhowch gynnig arall arni.

core-transfer-both-devices-same-side = Mae’r ddwy ddyfais ar yr un ochr i’r trosglwyddo. Rhaid i un fod wedi mewngofnodi a’r llall fod yn newydd.

core-transfer-the-number-was-entered-wrong-too = Cafodd y rhif anghywir ei roi ormod o weithiau ar eich dyfais arall. Dechreuwch eto.

core-transfer-other-device-stopped-waiting = Stopiodd eich dyfais arall aros. Dechreuwch eto.

core-transfer-cancelled-other-device = Cafodd y trosglwyddo ei ganslo ar eich dyfais arall.

core-transfer-lost-connection-relays-check = Collwyd y cysylltiad â’r releiau. Gwiriwch eich cysylltiad a bod cloc y ddyfais yn gywir.

core-transfer-nothing-happened-while-transfer = Ddigwyddodd dim byd am dipyn, felly stopiodd y trosglwyddo. Dechreuwch eto pan fyddwch chi’n barod.

core-transfer-code-expired-start-again = Mae’r cod wedi dod i ben. Dechreuwch eto i gael un newydd.

core-transfer-reach-relays-check-connection = Methu cyrraedd y releiau. Gwiriwch eich cysylltiad a rhowch gynnig arall arni.

core-network-valid-server-address = Dydy hwnnw ddim yn gyfeiriad gweinydd dilys.

core-network-enter-b32-i2p-address = Rhowch gyfeiriad .b32.i2p.

core-network-enter-onion-address = Rhowch gyfeiriad .onion.

core-network-addresses-supported-yet = Dydy cyfeiriadau { $kind } ddim ar gael eto.

core-network-already-running = Mae rhwydwaith yn rhedeg yn barod.

core-network-add-up-8-outproxies = Gallwch ychwanegu hyd at 8 dirprwy allanol.

core-network-enter-name-up-32 = Rhowch enw o hyd at 32 nod.

core-network-enter-b32-i2p-i2p = Rhowch gyfeiriad .b32.i2p neu .i2p.

core-network-outproxy-already-list = Mae’r dirprwy allanol hwn yn y rhestr yn barod.

core-network-keep-one-outproxy-turn = Cadwch o leiaf un dirprwy allanol ymlaen, neu trowch “I2P yn unig” ymlaen.

core-network-save-applies-until-vector = Methu cadw hyn. Bydd yn para nes i Vector ailgychwyn.


core-network-vector-still-connecting = Mae Vector yn dal i gysylltu.

core-network-still-connecting = Mae { $network } yn dal i gysylltu.

core-network-cant-reach-tor = Methu cyrraedd Tor yn 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Dydy’r enw I2P hwn ddim yn llyfr cyfeiriadau eich llwybrydd. Defnyddiwch ei gyfeiriad .b32.i2p.

core-network-i2p-address-online-right = Dydy’r cyfeiriad I2P hwn ddim ar-lein ar hyn o bryd.

core-network-outproxy-reach-server = Methodd y dirprwy allanol { $name } gyrraedd y gweinydd hwn.

core-network-no-outproxy-here-allows = Does dim un dirprwy allanol yma’n caniatáu porth { $port }.

core-network-timed-out = Cymerodd ormod o amser.

core-network-use-wss-ws-i2p = Defnyddiwch wss://, neu ws:// ar gyfer cyfeiriad .i2p neu .onion.

core-network-relay-url-must-include = Rhaid i gyfeiriad y relái gynnwys enw gweinydd

core-network-server-only-reachable-over = Dim ond drwy { $network } y mae modd cyrraedd y gweinydd hwn.

core-network-vector-reach-addresses-yet = All Vector ddim cyrraedd cyfeiriadau { $network } eto.

core-network-i2p-only-server-off = Mae “I2P yn unig” ymlaen, felly mae’r gweinydd hwn wedi’i ddiffodd.

core-network-i2p-reach-bare-ip = All I2P ddim cyrraedd cyfeiriad IP moel.

core-network-local-addresses-reachable-over = Does dim modd cyrraedd cyfeiriadau lleol dros I2P.

core-network-blocked = Wedi’i flocio: { $detail }

core-network-inside = O fewn { $network }

core-network-through-onion-address = Drwy ei gyfeiriad onion
core-network-through-i2p-address = Drwy ei gyfeiriad I2P

core-network-through-tor = Drwy Tor

core-network-through-outproxy = Drwy’r dirprwy allanol { $name }

core-network-through-an-outproxy = Drwy ddirprwy allanol

core-network-build-include = Dydy’r fersiwn hwn ddim yn cynnwys { $network }.

core-network-look-up-i2p-only = Does dim modd chwilio amdano yn y modd “I2P yn unig”.

core-network-relay-no-onion-address = Dydy’r relái hwn ddim yn rhestru cyfeiriad onion.
core-network-relay-no-i2p-address = Dydy’r relái hwn ddim yn rhestru cyfeiriad I2P.

core-network-relay-onion-address = Mae’r relái hwn yn rhestru cyfeiriad onion.
core-network-relay-i2p-address = Mae’r relái hwn yn rhestru cyfeiriad I2P.

core-network-checked-serves = Wedi’i wirio. Mae’n gwasanaethu { $host }.

core-network-address-serve-vector-use = Dydy’r cyfeiriad hwn ddim yn gwasanaethu { $host }. Fydd Vector ddim yn ei ddefnyddio.

core-network-connect-check-address = Cysylltwch â { $network } i wirio’r cyfeiriad hwn.

core-network-server-no-onion-address = Does gan y gweinydd hwn ddim cyfeiriad onion eto.
core-network-server-no-i2p-address = Does gan y gweinydd hwn ddim cyfeiriad I2P eto.

core-network-cancelled = Wedi’i ganslo.

core-wallpaper-image-too-large-mb = Mae’r llun yn rhy fawr ({ $size } MB). { $max } MB yw’r mwyaf ar gyfer papur wal.

core-wallpaper-wallpapers-must-image-files = Rhaid i bapur wal fod yn ffeil llun.

core-wallpaper-svg-too-complex-use = Mae’r SVG hwnnw’n rhy gymhleth i fod yn bapur wal.

core-wallpaper-no-wallpaper-preview-publish = Does dim rhagolwg o bapur wal i’w gyhoeddi. Dewiswch lun yn gyntaf.

core-wallpaper-upload-failed = Methu uwchlwytho’r papur wal: { $error }

core-wallpaper-send-wallpaper-check-relays = Methu anfon y papur wal. Gwiriwch fod modd cyrraedd y releiau rydych chi a’ch cyswllt yn eu rhannu, a rhowch gynnig arall arni. ({ $error })

core-wallpaper-download-failed = Methu lawrlwytho’r papur wal: { $error }

core-wallpaper-remove-wallpaper-check-relays = Methu tynnu’r papur wal. Gwiriwch fod modd cyrraedd y releiau rydych chi a’ch cyswllt yn eu rhannu, a rhowch gynnig arall arni. ({ $error })

core-permission-read-clipboard = Darllen y clipfwrdd

core-permission-write-clipboard = Copïo i’r clipfwrdd

core-permission-autoplay-media = Chwarae’n awtomatig

core-permission-screen-capture = Recordio’r sgrin

core-permission-midi-devices = Dyfeisiau MIDI

core-permission-keep-screen = Cadw’r sgrin ymlaen

core-permission-speaker-selection = Dewis seinydd

core-permission-light-sensor = Synhwyrydd golau

core-permission-access-microphone-voice-chat = Defnyddio eich meicroffon i sgwrsio neu recordio

core-permission-access-camera-video-calls = Defnyddio eich camera ar gyfer galwadau fideo neu luniau

core-permission-access-device-location = Gweld lleoliad eich dyfais

core-permission-read-text-from-clipboard = Darllen testun o’ch clipfwrdd

core-permission-copy-text-clipboard = Copïo testun i’ch clipfwrdd

core-permission-enter-fullscreen-mode = Llenwi’r sgrin gyfan

core-permission-automatically-play-audio-video = Chwarae sain a fideo’n awtomatig

core-permission-capture-screen-window = Recordio eich sgrin neu ffenestr

core-permission-connect-midi-instruments-controllers = Cysylltu ag offerynnau a rheolyddion MIDI

core-permission-play-video-floating-window = Chwarae fideo mewn ffenestr arnofiol

core-permission-prevent-screen-from-sleeping = Atal eich sgrin rhag cysgu

core-permission-choose-which-speaker-use = Dewis pa seinydd i’w ddefnyddio

core-permission-detect-device-acceleration-movement = Synhwyro cyflymiad a symudiad y ddyfais

core-permission-detect-device-rotation-orientation = Synhwyro cylchdro a chyfeiriad y ddyfais

core-permission-access-compass-magnetic-field = Defnyddio data’r cwmpawd a’r maes magnetig

core-permission-detect-ambient-light-levels = Synhwyro faint o olau sydd o’ch cwmpas

core-permission-connect-bluetooth-devices = Cysylltu â dyfeisiau Bluetooth

core-permission-camera = Camera

core-permission-location = Lleoliad

core-permission-fullscreen = Sgrin lawn

core-permission-accelerometer = Mesurydd cyflymiad

core-permission-gyroscope = Gyrosgop

core-permission-magnetometer = Magnetomedr

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Does dim modd newid ID ap sydd wedi’i restru

core-miniapp-only-publisher-edit-listing = Dim ond y cyhoeddwr all olygu’r cofnod hwn

core-miniapp-realtime-unavailable = Cysylltiad amser real ddim ar gael: { $error }

core-miniapp-not-community-channel = Nid sianel mewn Cymuned yw hon

core-miniapp-invalid-mini-app = Ap Mini annilys: { $error }

core-miniapp-invalid-manifest-too-large = Maniffest annilys: rhy fawr

core-miniapp-invalid-manifest = Maniffest annilys: { $error }

core-search-prepare-failed = Methu paratoi’r chwiliad: { $error }

core-search-query-failed = Methu chwilio: { $error }
core-signer-not-answering = Dydy eich llofnodwr ddim yn ateb. Gwnewch yn siŵr ei fod ar agor ac ar-lein.
core-signer-undecided = Chafodd eich llofnodwr ddim ateb mewn pryd. Cymeradwywch y cais yno, yna rhowch gynnig arall arni.
core-signer-relays-unreachable = Methu cyrraedd yr un o releiau eich llofnodwr. Gwiriwch eich cysylltiad.
core-signer-declined = Gwrthododd eich llofnodwr hyn.
core-signer-dismissed = Caewyd eich llofnodwr cyn iddo ateb.
core-signer-needs-foreground = Mae angen eich cymeradwyaeth ar eich llofnodwr. Agorwch Vector a rhowch gynnig arall arni.
core-signer-missing = Dydy eich ap llofnodi ddim wedi’i osod mwyach. Ailosodwch ef, yna rhowch gynnig arall arni.
