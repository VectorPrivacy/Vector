### af: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Oplaai het vasgehaak: { $server } het { $seconds } s lank niks aanvaar nie ({ $sent } van { $total } grepe gestuur)

core-upload-stalled-received-all-bytes = Oplaai het vasgehaak: { $server } het al { $total } grepe ontvang, maar het { $seconds } s lank nie geantwoord nie

core-upload-request-failed = Oplaaiversoek het misluk: { $error }

core-upload-no-upload-attempts-were = Geen oplaaipogings is aangewend nie

core-upload-accepted-upload-but-blob = { $server } het die oplaai aanvaar, maar die lêer kan nie teruggehaal word nie

core-upload-no-media-server-configured = Geen mediabediener is opgestel nie.

core-upload-accept-files = { $host } aanvaar nie { $kind }-lêers nie.

core-upload-refused-files-before = { $host } het al voorheen lêers van { $size } geweier.

core-upload-today-upload-allowance-used = Vandag se oplaaikwota van { $limit } op { $host } is op ({ $used } reeds opgelaai). Dit begin weer om middernag UTC.

core-upload-today-s-upload-allowance-on-is = Vandag se oplaaikwota op { $host } is op. Dit begin weer om middernag UTC.

core-upload-storage-full-delete-some = Jou berging op { $host } is vol ({ $used } van { $limit }). Vee ’n paar lêers daar uit, of gebruik ’n ander bediener.

core-upload-storage-full = Jou berging op { $host } is vol.

core-upload-allows-files-up-account = { $host } laat lêers van tot { $limit } vir jou rekening toe.

core-upload-accept-file-large = { $host } aanvaar nie so ’n groot lêer nie.

core-upload-accept-kind-file = { $host } aanvaar nie hierdie soort lêer nie.

core-upload-only-takes-uploads-from = { $host } aanvaar net oplaaie van Vector-rekeninge wat dit herken. { $detail }

core-upload-rate-limiting-try-again = { $host } beperk jou spoed; probeer oor { $seconds } s weer.

core-upload-is-rate-limiting-you-try-again = { $host } beperk jou spoed; probeer netnou weer.

core-upload-out-space = { $host } se spasie is op.

core-upload-blocked-file = { $host } het hierdie lêer geblokkeer.

core-upload-vector-checking-time-relays = Vector gaan die tyd met jou relês na; probeer oor ’n oomblik weer.

core-upload-turn-decentralised-clock-settings = Skakel Gedesentraliseerde klok in Instellings aan, of stel hierdie toestel se klok om outomaties by te werk.

core-upload-rejected-upload-signature-timestamp = { $host } het die oplaaihandtekening se tydstempel verwerp – hierdie toestel se klok is dalk verkeerd.

core-upload-rejected-upload-authorization = { $host } het die oplaaimagtiging verwerp ({ $detail }).

core-upload-hit-internal-error = { $host } het ’n interne fout gehad.

core-upload-refused-vector-upload-signature = { $host } het Vector se oplaaihandtekening geweier ({ $detail }).

core-upload-having-trouble-http = { $host } sukkel tans (HTTP { $status }).

core-upload-request-failed-short = Oplaaiversoek het misluk

core-upload-cancelled = Oplaai gekanselleer

core-upload-stalled = Oplaai het vasgehaak

core-upload-stopped-accepting-file-mid = { $host } het halfpad opgehou om die lêer te aanvaar.

core-upload-could-not-reached = { $host } kon nie bereik word nie.

core-upload-altered-file-instead-storing = { $host } het die lêer verander in plaas van dit te stoor.

core-upload-no-media-server-is-configured-add = Geen mediabediener is opgestel nie. Voeg een by in Instellings → Netwerk.

core-upload-no-media-server-accepted = Geen mediabediener het die lêer aanvaar nie:

core-upload-i2p-only-media-servers = Net I2P is aan, so jou mediabedieners is af.

core-upload-take-uploads-from-account = { $host } aanvaar nie oplaaie van hierdie rekening nie.

core-upload-allows-files-up = { $host } laat lêers van tot { $bytes } toe.

core-upload-invalid-server-url = Ongeldige bediener-URL: { $error }

core-upload-clock-slow = { $host } sê hierdie toestel se klok is ongeveer { $span } agter. { $hint }

core-upload-clock-fast = { $host } sê hierdie toestel se klok is ongeveer { $span } voor. { $hint }

core-span-seconds = { $count ->
    [one] { $count } sekonde
   *[other] { $count } sekondes
}

core-span-minutes = { $count ->
    [one] { $count } minuut
   *[other] { $count } minute
}

core-span-hours = { $count ->
    [one] { $count } uur
   *[other] { $count } uur
}

core-span-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dae
}

core-media-server-url-cannot-empty = URL kan nie leeg wees nie

core-media-server-url-must-use-https = URL moet https:// of http:// gebruik

core-media-server-url-must-include-host = URL moet ’n gasheer bevat

core-media-server-invalid-url = Ongeldige URL: { $error }

core-reaction-message-reached-reaction-limit = Hierdie boodskap kan nie nog reaksies kry nie

core-reaction-used-all-new-reactions = Jy het al jou nuwe reaksies op hierdie boodskap gebruik

core-call-calls-not-available = Oproepe is nie beskikbaar nie

core-call-voice-available-platform-yet = Stem is nog nie op hierdie platform beskikbaar nie

core-call-not-available-platform = Nie op hierdie platform beskikbaar nie

core-call-not-valid-npub = Nie ’n geldige npub nie

core-call-leave-voice-channel-first = Verlaat eers die stemkanaal

core-call-already-call = Reeds in ’n oproep

core-call-no-incoming-call-accept = Geen inkomende oproep om te aanvaar nie

core-call-no-call = Geen oproep nie

core-call-they-cannot-receive-video = Hulle kan nie video ontvang nie

core-call-their-vector-cannot-play = Hul Vector kan nie jou video speel nie. ’n Nuwer weergawe kan.

core-call-screen-recording-off-vector = Skermopname is vir Vector af in System Settings

core-voice-not-call = Nie in hierdie oproep nie

core-voice-unavailable = Stem nie beskikbaar nie: { $error }

core-voice-end-call-first = Beëindig eers jou oproep

core-voice-channel = Dit is nie ’n stemkanaal nie

core-voice-channel-key-hasn-arrived = Hierdie kanaal se sleutel het nog nie aangekom nie

core-voice-connect-channel = Jy kan nie met hierdie kanaal koppel nie

core-voice-share-video-channel = Jy kan nie video in hierdie kanaal deel nie

core-voice-not-in-that-call = Nie in daardie oproep nie

core-voice-moderator-muted-call = ’n Moderator het jou in hierdie oproep gedemp

core-voice-moderator-deafened-call = ’n Moderator het jou klank in hierdie oproep afgeskakel

core-voice-video-ready-call-yet = Video is nog nie gereed in hierdie oproep nie

core-voice-they-share-video-here = Hulle kan nie video hier deel nie

core-voice-no-such-channel = Geen sodanige kanaal nie

core-preset-one-message = { $count ->
    [one] { $count } treffer
   *[other] { $count } treffers
} in een boodskap

core-preset-window = { $count ->
    [one] { $count } treffer
   *[other] { $count } treffers
} binne die tydperk

core-preset-trips = Word geaktiveer by { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] { $count } woord
   *[other] { $count } woorde
} op die lys, as heel woorde gepas tensy jy dit tussen * plaas.

core-preset-link-domains = Skakeldomeine

core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } domein
   *[other] { $count } domeine
} geblokkeer, subdomeine ingesluit.

core-preset-same-message-repeated = Dieselfde boodskap herhaal

core-preset-one-account-posting-same = Een rekening wat binne { $minutes ->
    [one] { $minutes } minuut
   *[other] { $minutes } minute
} dieselfde ding oor en oor plaas. Hoofletters, leestekens en syfers word geïgnoreer, so dit help nie om dit te verander nie.

core-preset-one-account-posting-the-same-thing = Een rekening wat dieselfde ding oor en oor plaas. Hoofletters, leestekens en syfers word geïgnoreer, so dit help nie om dit te verander nie.

core-preset-posting-too-fast = Plaas te vinnig

core-preset-one-account-messages-counted = Een rekening se boodskappe, getel oor enige { $seconds ->
    [one] { $seconds } sekonde
   *[other] { $seconds } sekondes
}, wat ook al daarin staan.

core-preset-mass-tagging = Massavermeldings

core-preset-how-many-distinct-people = Hoeveel VERSKILLENDE mense een boodskap noem. As dieselfde persoon herhaaldelik genoem word, tel dit een keer.

core-preset-many-accounts-one-line = Baie rekeninge, een reël

core-preset-more-separate-accounts-posting = { $count } of meer aparte rekeninge wat gelyktydig dieselfde reël plaas. Só lyk ’n inval.

core-preset-join-flood = Vloed van nuwe lede

core-preset-more-joins-within-minutes = { $count } of meer mense sluit binne { $minutes ->
    [one] { $minutes } minuut
   *[other] { $minutes } minute
} aan.

core-preset-new-account = Nuwe rekening

core-preset-joined-less-than-hours = Het minder as { $hours ->
    [one] { $hours } uur
   *[other] { $hours } uur
} gelede aangesluit.

core-preset-barely-posted = Het skaars iets geplaas

core-preset-posted-most = Het hoogstens { $count ->
    [one] { $count } boodskap
   *[other] { $count } boodskappe
} geplaas.

core-preset-someone-posts-word-from = Iemand plaas ’n woord van jou lys.

core-preset-words-catch = Woorde om te vang

core-preset-one-per-line-use = Een per reël. Gebruik *woord* om binne langer woorde te soek.

core-preset-someone-posts-link-domain = Iemand plaas ’n skakel na ’n domein op jou lys.

core-preset-domains-block = Domeine om te blokkeer

core-preset-one-per-line-matches = Een per reël. Geld vir die domein en sy subdomeine.

core-preset-one-account-posting-same-thing-over-over = Een rekening wat binne ’n halfuur dieselfde ding oor en oor plaas. Hoofletters, leestekens en syfers word geïgnoreer, so dit help nie om dit te verander nie.

core-preset-one-message-naming-crowd = Een boodskap wat ’n hele skare noem. Dit tel verskillende mense, so twintig vermeldings van een persoon is een persoon – irriterend, maar nie ’n inval nie.

core-preset-one-account-posting-faster = Een rekening wat vinniger plaas as wat ’n mens redelikerwys kan tik, wat hulle ook al sê. Vang ’n strooiposter wat sy teks net genoeg verander om elke keer anders te lyk.

core-preset-over-how-many-seconds = Oor hoeveel sekondes

core-preset-span-counts-within-10 = Die tydperk waarbinne dit tel. 10 vang ’n kort vlaag; 60 vang ’n aanhoudende vloed.

core-preset-separate-accounts-posting-same = Aparte rekeninge wat gelyktydig dieselfde reël plaas. Só lyk ’n inval.

core-preset-vector-defaults = Vector se verstekbeleid

core-preset-raid-detection-running-here = Invalopsporing, wat reeds hier loop. Maak dit oop om elke reël te lees, of stoor jou eie weergawe.

core-preset-swarm-fresh-accounts-posting = ’n Swerm splinternuwe rekeninge wat een reël plaas

core-preset-built-anti-raid-policy = ’n Ingeboude beleid teen invalle: dit spoor invalle vroeg op en gee jou ’n lys verdagtes sodat jy vinnig kan optree.

core-preset-what-these-rules-do = Wat hierdie reëls doen

core-preset-every-rule-runs-here = Elke reël wat hier loop, in volgorde.

core-preset-how-much-takes-trip = Hoeveel nodig is om ’n reël te aktiveer, en hoe seker die resultaat is.

core-preset-scam-links = Bedrogskakels

core-preset-blocks-link-shorteners-redirectors = Blokkeer skakelverkorters en herleiers waaragter bedrieërs wegkruip.

core-preset-claim-airdrop-bit-ly = Eis jou airdrop by bit.ly/…

core-preset-only-catches-shorteners-bundled = Vang net die verkorters op die ingeboude lys, plus enige domein wat jy byvoeg.

core-preset-also-block-these-domains = Blokkeer ook hierdie domeine

core-preset-one-per-line-bundled = Een per reël. Die ingeboude lys van verkorters is altyd ingesluit.

core-preset-never-flag-these-domains = Merk nooit hierdie domeine nie

core-preset-own-links-docs-anything = Jou eie skakels, dokumente, enigiets wat jy vertrou.

core-preset-no-spam = Geen strooipos nie

core-preset-same-message-over-over = Dieselfde boodskap oor en oor, van een rekening of van baie.

core-preset-same-pitch-twelve-times = Dieselfde storie, twaalf keer

core-preset-counts-shapes-not-words = Kyk na patrone, nie na woorde nie: ander hoofletters, leestekens of syfers help nie ’n strooiposter nie.

core-preset-word-filter = Woordfilter

core-preset-any-list-words-choose = Enige lys woorde wat jy kies, met uitsonderings per kanaal.

core-preset-spoilers-slurs-scam-phrase = Bederwers, skelwoorde of ’n bedrogfrase

core-preset-whole-words-default-filtering = Heel woorde by verstek, so as jy “kat” filtreer, word “kategorie” uitgelos.

core-preset-allowed-these-channels = Toegelaat in hierdie kanale

core-preset-filter-ignores-these-channels = Die filter ignoreer hierdie kanale heeltemal.

core-preset-mass-tagging-name = Massavermeldings

core-preset-one-message-names-crowd = Een boodskap wat ’n skare noem, eerder as ’n persoon.

core-preset-post-tagging-twelve-people = ’n Plasing wat twaalf mense gelyk noem

core-preset-counts-distinct-people-per = Tel verskillende mense per boodskap: een persoon twintig keer noem, tel as een, want dit is een.

core-preset-announcement-channels-where-tagging = Aankondigingskanale waar dit juis die punt is om almal te noem.

core-preset-rate-limit = Spoedbeperking

core-preset-too-many-messages-too = Te veel boodskappe te vinnig van een rekening, wat hulle ook al sê.

core-preset-twelve-messages-ten-seconds = Twaalf boodskappe in tien sekondes

core-preset-counts-messages-not-content = Tel boodskappe, nie inhoud nie: ’n vinnige tikker in ’n lewendige kanaal kan dit aktiveer, so kyk na die voorskou voordat jy dit aanskakel.

core-preset-start-from-scratch = Begin van voor af

core-preset-empty-policy-name-add = ’n Leë beleid. Gee dit ’n naam, voeg die reëls by wat jy wil hê, en kyk na die voorskou voordat enigiets loop.

core-preset-whatever-community-actually-needs = Wat hierdie gemeenskap ook al regtig nodig het

core-preset-policy-no-rules-catches = ’n Beleid sonder reëls vang niks, en die voorskou sal dit vir jou sê.

core-preset-policy-name = Beleidsnaam

core-preset-what-will-see-list = Wat jy in die lys sal sien.

core-preset-add-many-like-any = Voeg soveel by as wat jy wil. Enigeen van hulle is op sy eie genoeg.

core-preset-these-channels-ignored-entirely = Hierdie kanale word heeltemal geïgnoreer.

core-preset-new-policy = Nuwe beleid

core-preset-words = Woorde

core-preset-patterns = Patrone

core-preset-rules = Reëls

core-preset-expressions = { $count ->
    [one] { $count } uitdrukking
   *[other] { $count } uitdrukkings
} teen elke boodskap getoets.

core-preset-hits = { $count ->
    [one] { $count } treffer
   *[other] { $count } treffers
}

core-preset-then = { $first }, dan { $next }

core-policy-posted-same-message-other = Het dieselfde boodskap as { $count } ander { $count ->
    [one] lid
   *[other] lede
} geplaas – “{ $quoted }”

core-policy-joined-burst = Het in ’n vlaag van { $count } aangesluit

core-policy-barely-posted = Het skaars iets geplaas

core-policy-repeated-one-message-times = Het een boodskap { $count ->
    [one] een keer
   *[other] { $count } keer
} herhaal

core-policy-posted-flagged-link = Het { $count ->
    [one] { $count } gemerkte skakel
   *[other] { $count } gemerkte skakels
} geplaas

core-policy-posted-flagged-link-s = Het { $count ->
    [one] { $count } gemerkte skakel
   *[other] { $count } gemerkte skakels
} geplaas: { $domains }

core-policy-used-time = Het { $name } gebruik { $count ->
    [one] (een keer)
   *[other] ({ $count } keer)
}

core-policy-matched-rule = Pas by reël { $rule }

core-policy-long-standing-member = Langdurige lid

core-policy-sent-messages = Het { $count ->
    [one] { $count } boodskap
   *[other] { $count } boodskappe
} in { $seconds } s gestuur

core-raid-community-owner = Gemeenskap se eienaar

core-raid-holds-role = Het ’n rol

core-raid-posted-same-message-other = Het dieselfde boodskap as { $count } ander { $count ->
    [one] lid
   *[other] lede
} geplaas

core-raid-joined-last-24h = Het in die afgelope 24 uur aangesluit

core-raid-never-posted = Het nog nooit iets geplaas nie

core-raid-only-message = Net { $count ->
    [one] { $count } boodskap
   *[other] { $count } boodskappe
}

core-raid-repeats-one-message = Herhaal een boodskap

core-raid-long-standing-active-member = Langdurige, aktiewe lid

core-raid-varied-conversation-history = Gevarieerde gespreksgeskiedenis

core-community-svg-supported-community-icons = SVG word nie vir gemeenskapsikone of -baniere ondersteun nie

core-community-relay-stopped-answering = Die relê het opgehou antwoord

core-community-still-connecting-wait-moment = { $network } is nog besig om te koppel. Wag ’n oomblik en probeer weer.

core-community-none-community-relays-reachable = Nie een van hierdie gemeenskap se relês is oor { $network } bereikbaar nie.

core-community-no-relay-accepted-event = Geen relê het die gebeurtenis aanvaar nie

core-community-no-relay-accepted-the-event-within = Geen relê het die gebeurtenis binne { $seconds } s aanvaar nie

core-community-only-community-staff-hold = Net die gemeenskap se personeel het hierdie gemeenskap se skryfsleutel; vra ’n admin om jou bevordering weer te stuur

core-community-already-invite-link-labeled = Jy het reeds ’n uitnodigingskakel met die etiket “{ $label }”. Kies ’n ander etiket.

core-community-needs-permission = { $action } vereis die toestemming { $permission }

core-community-category-needs-name = ’n Kategorie moet ’n naam hê

core-community-holds-most-categories = ’n Gemeenskap kan hoogstens { $max } kategorieë hê

core-community-no-room-another-category = Geen plek vir nog ’n kategorie nie

core-community-no-room-between-those = Geen plek tussen daardie kategorieë nie

core-community-no-room-between-those-channels = Geen plek tussen daardie kanale nie

core-community-category-sets-own-permissions = Hierdie kategorie stel sy eie toestemmings, so jy het Bestuur rolle nodig om ’n kanaal daarin te plaas

core-community-duplicate-private-channel-read = Jy kan nie ’n privaat kanaal dupliseer wat jy nie kan lees nie

core-community-channel-permissions-set-above = Hierdie kanaal het toestemmings wat bo jou rolle gestel is, so net iemand bo jou kan dit dupliseer

core-community-channel-made-but-not = Die kanaal is geskep, maar nie alles is daarheen gekopieer nie: { $error }

core-community-no-room-order-these = Geen plek om dit te orden nie

core-community-making-channel-private-needs = Om ’n kanaal privaat te maak, moet die gemeenskap die nuwe rolle gebruik

core-community-only-edit-private-channel = Jy kan net ’n privaat kanaal wysig wat jy kan lees
core-community-turn-view-channel-back = Skakel “Sien kanaal” weer vir almal aan voordat jy hierdie kanaal openbaar maak

core-community-channel-public-every-member = Kanaal is publiek: elke lid kan dit reeds lees

core-community-channel-is-public-every-member-already = Kanaal is publiek – elke lid kan dit reeds lees

core-community-not-authorized-manage-channel = Nie gemagtig om toegang tot hierdie kanaal te bestuur nie

core-community-channel-no-permission-less = Kanaal het geen toegangsrol sonder ander toestemmings om toe te ken nie

core-community-channel-public-there-no = Kanaal is publiek – daar is geen toegang om te herroep nie

core-community-owner-supreme-cannot-removed = Die eienaar staan bo almal en kan nie verwyder word nie

core-community-channel-access-role-not = Hierdie kanaal se toegangsrol is nog nie gereed nie – probeer weer wanneer die beheervlak dit het

core-community-we-hold-no-key = Ons het geen sleutel vir hierdie kanaal nie, so ons kan dit nie vervang nie

core-community-roster-read-whole-no = Die ledelys kon nie volledig gelees word nie, so geen kanaal se sleutel is al vervang nie

core-community-the-roster-couldn-t-be-read = Die ledelys kon nie volledig gelees word nie, so geen kanaal se sleutel is al vervang nie; dit word weer by die volgende sinkronisering probeer

core-community-too-many-invite-links = Te veel uitnodigingskakels om te sinkroniseer: herroep eers ’n paar, of laat hulle verval

core-community-private-channel-key-not = Hierdie privaat kanaal se sleutel het nog nie aangekom nie

core-community-copy-invite-list-read = ’n Kopie van jou uitnodigingslys kon nie gelees word nie, so dit word nie oorskryf nie: { $error }

core-community-channel-pins-sealed-under = Hierdie kanaal se vasgepende boodskappe is met ’n sleutel verseël wat jy nie het nie; as jy iets vaspen, word hulle uitgewis

core-community-channel-already-holds-pins = Hierdie kanaal het reeds { $max } vasgepende boodskappe; maak eers een los
core-dm-already-holds-pins = Hierdie klets het reeds { $max } vasgepende boodskappe. Maak eers een los.

core-community-message-not-found-device = Boodskap nie in hierdie toestel se geskiedenis gevind nie

core-community-message-wrap-no-longer = Hierdie gemeenskap se relês het nie meer die boodskap se omhulsel nie

core-community-message-from-key-epoch = Daardie boodskap is van ’n sleuteltydperk wat hierdie toestel nie meer het nie

core-community-message-seal-form-cannot = ’n Boodskap wat so verseël is, kan nie vasgepen word nie

core-community-message-proof-did-not = Hierdie boodskap se bewys kon nie bevestig word nie

core-community-message-from-root-epoch = Daardie boodskap is van ’n worteltydperk wat hierdie toestel nie meer het nie

core-community-no-invite-list-found = Geen uitnodigingslys gevind om van te herroep nie

core-community-control-plane-read-whole = Die beheervlak kon nie volledig gelees word nie

core-community-invite-expired = Hierdie uitnodiging het verval

core-community-invite-link-been-revoked = Hierdie uitnodigingskakel is herroep

core-community-invite-bundle-not-found = Uitnodigingspakket nie op relês gevind nie

core-community-timed-out-here-until = Jy is hier tot { $time } geskors

core-community-not-authorized-kick-member = Nie gemagtig om hierdie lid uit te skop nie

core-community-only-time-out-members = Jy kan net lede onder jou skors, met Skors lede tydelik

core-community-nickname-hold-line-breaks = ’n Bynaam kan nie reëlbreuke of beheerkarakters bevat nie

core-community-nickname-most-characters = ’n Bynaam kan hoogstens { $max } karakters lank wees

core-community-change-nickname-here = Jy kan nie jou bynaam hier verander nie

core-community-only-change-nicknames-members = Jy kan net die byname van lede onder jou verander, met Bestuur byname

core-community-do-not-outrank-member = Jy is nie hoër as hierdie lid nie

core-community-rescuing-stranded-members-requires = Om gestrande lede te red, moet jy sleutels mag vervang (eienaar of iemand met Verban lede)

core-community-rescue-requires-split-community = Redding werk net in ’n verdeelde gemeenskap (geen beheer-pk nie)

core-community-dissolved-accepts-no-new = Hierdie gemeenskap is ontbind – dit aanvaar geen nuwe modereringshandelinge nie

core-community-hide-message-channel = Jy kan nie daardie boodskap in hierdie kanaal versteek nie

core-community-hide-system-channel = Jy kan nie stelselboodskappe in hierdie kanaal versteek nie

core-community-only-owner-dissolve-community = Net die eienaar kan ’n gemeenskap ontbind

core-community-been-dissolved-cannot-founded = Hierdie gemeenskap is ontbind; dit kan nie weer gestig word nie

core-community-founding-requires-ban-permission = Om te herstig, moet jy die toestemming Verban lede hê en hoër as elke verwyderde lid wees

core-community-control-plane-too-deep = Die gemeenskap se beheervlak is op die oomblik te groot om volledig te lees; die herstigting is gestop sodat geen lid agterbly nie.

core-community-do-member = Jy kan dit nie aan hierdie lid doen nie

core-community-move-them-voice-channel = Skuif hulle na ’n stemkanaal

core-community-banned-from-community = Jy is uit hierdie gemeenskap verban

core-community-fragment-would-not-open = ’n Fragment wou nie oopmaak nie, en dit is dalk die nuutste kopie – daarom word niks geskryf nie

core-community-no-relay-we-write = Geen relê waarheen ons skryf, het die leesversoek beantwoord nie

core-community-hold-fragments-refusing-rewrite = Het { $count } van { $total } fragmente – ’n stel wat nog nie volledig gelees is nie, word nie oorskryf nie

core-community-tombstone-published-but-relays = Die ontbinding is gepubliseer, maar is nie op die relês nie

core-community-admin-rights-synced-device = Jou adminregte is nog nie op hierdie toestel gesinkroniseer nie – maak die gemeenskap weer oop en probeer weer

core-community-founded-mid-action-epoch = Die gemeenskap is tydens die handeling herstig (tydperk { $old } -> { $new }); probeer weer

core-community-hold-community-staff-write = Jy het nie hierdie gemeenskap se skryfsleutel vir personeel nie, so jy kan nog nie iemand tot personeel bevorder nie

core-community-held-staff-write-key = Hierdie gemeenskap se skryfsleutel vir personeel is beskadig; sinkroniseer weer voordat jy iemand bevorder

core-community-only-community-owner-grant = Net die gemeenskap se eienaar kan @admin toeken

core-community-only-community-owner-revoke = Net die gemeenskap se eienaar kan @admin herroep

core-community-managing-roles-needs-manage = Om rolle te bestuur, het jy die toestemming Bestuur rolle nodig

core-community-role-current-state-could = Hierdie rol se huidige stand kon nie gehaal word nie; probeer weer sodra die relês die beheervlak het

core-community-holds-most-roles = ’n Gemeenskap kan hoogstens { $max } rolle hê

core-community-there-no-room-beneath = Daar is nie plek onder jou rol vir ’n nuwe een nie; herrangskik eers die rolle

core-community-give-role-permissions-hold = Jy kan nie vir ’n rol toestemmings gee wat jy self nie het nie

core-community-only-edit-roles-beneath = Jy kan net rolle onder jou eie wysig

core-community-role-channel-changed-once = ’n Rol se kanaal kan nie verander word nadat dit geskep is nie

core-community-move-permissions-hold = Jy kan nie “{ $role }” skuif nie: dit het toestemmings wat jy nie het nie

core-community-still-uses-legacy-roster = Hierdie gemeenskap gebruik nog die ou ledelys

core-community-roles-read-try-again = Die gemeenskap se rolle kon nie gelees word nie; probeer weer

core-community-no-room-left-bottom = Geen plek onderaan oor nie; herrangskik eers die rolle

core-community-only-move-roles-beneath = Jy kan net rolle onder jou eie skuif, na ’n plek onder jou eie

core-community-no-room-between-those-roles-move = Geen plek tussen daardie rolle nie; skuif eers ’n rol langsaan

core-community-moving-there-would-take = As jy “{ $role }” daarheen skuif, verloor lede dit vir wie jy dit nie kan gee nie

core-community-only-delete-roles-beneath = Jy kan net rolle onder jou eie uitvee

core-community-give-everyone-permissions-hold = Jy kan nie vir almal toestemmings gee wat jy self nie het nie

core-community-only-channel-permissions-set = Net kanaaltoestemmings kan per kanaal gestel word

core-community-no-such-channel-category = Geen sodanige kanaal of kategorie nie

core-community-owner-holds-every-permission = Die eienaar het oral elke toestemming

core-community-only-set-permissions-hold = Jy kan net toestemmings stel wat jy self het, vir rolle en lede onder jou

core-community-syncing-swaps-permissions-set = Sinkronisering ruil toestemmings om wat jy nie kan stel nie; vra iemand wat kan

core-community-change-who-see-private = Jy kan nie verander wie hierdie privaat kanaal kan sien nie: jy het self nie toegang daartoe nie.

core-community-device-hold-channel-key = Hierdie toestel het nie daardie kanaal se sleutel nie

core-community-active-signer-account = Die aktiewe ondertekenaar is nie hierdie rekening nie

core-community-roster-read-whole-no-key-delivered = Die ledelys kon nie volledig gelees word nie; geen sleutel is afgelewer nie

core-community-only-owner-moves-community = Net die eienaar kan ’n gemeenskap na die nuwe rolle skuif

core-community-already-uses-new-roles = Hierdie gemeenskap gebruik reeds die nuwe rolle

core-community-moves-new-roles-most = ’n Gemeenskap kan met hoogstens { $max } kanale na die nuwe rolle skuif

core-community-too-many-roles-carry = Te veel rolle om oor te dra

core-community-the-control-plane-couldn-t-be = Die beheervlak kon nie volledig gelees word nie; niks is verander nie

core-community-member-holds-permissions-their = Hierdie lid het toestemmings wat jy nie het nie, so hul besluite kan nie behou word nie; vra iemand wat dit wel het

core-community-member-decided-more-than = Hierdie lid het meer besluit as wat een rekord kan hou; niks is verander nie

core-community-member-earlier-record-being = Hierdie lid se vorige rekord is nie nou beskikbaar nie; niks is verander nie, probeer netnou weer

core-community-only-owner-sets-owner = Net die eienaar stel die eienaar se rolle

core-community-owner-holds-roles-only = Die eienaar kan net met die nuwe rolle self rolle hê

core-community-only-change-roles-members = Jy kan net die rolle van lede onder jou verander

core-community-grant-beneath-own-role = Jy kan nie “{ $role }” toeken nie: dit is nie onder jou eie rol nie

core-community-remove-beneath-own-role = Jy kan nie “{ $role }” verwyder nie: dit is nie onder jou eie rol nie

core-community-member-holds-most-roles = ’n Lid kan hoogstens { $max } rolle hê

core-community-give-opens-access-someone = Jy kan nie { $what } gee nie: dit gee toegang tot { $channels } wat jy nie kan oopmaak nie. Iemand met toegang moet dit doen, of kry eers self toegang.

core-community-member-current-grant-could = Hierdie lid se huidige rolle kon nie gehaal word nie; probeer weer sodra die relês die beheervlak het

core-community-editing-banlist-needs-ban = Om die lys verbannings te wysig, het jy die toestemming Verban lede nodig

core-community-you-do-not-outrank-a-member = Jy is nie hoër as een van die lede wat hierdie verbanning raak nie

core-community-private-channel-details-sealed = Hierdie privaat kanaal se besonderhede is verseël met ’n sleutel wat hierdie toestel nie het nie

core-community-history-read-full-try = Hierdie gemeenskap se geskiedenis kon nie volledig gelees word nie; probeer oor ’n oomblik weer

core-move-relay-address = { $address } is nie ’n relê-adres nie

core-move-community-needs-least-one = ’n Gemeenskap het minstens een relê nodig

core-move-community-lists-most-relays = ’n Gemeenskap kan hoogstens { $max } relês hê

core-move-answer = { $relay } het nie geantwoord nie

core-move-account-changed-during-move = Die rekening het tydens die trek verander

core-move-accept-which-concord-community = { $relay } aanvaar nie { $what } nie, wat ’n Concord-gemeenskap nodig het, so niks is verander nie. Dit het gesê: { $error }

core-move-rate-limiting-check-relay = Dit het die toets se spoed beperk, en ’n relê wat onder druk laat val wat dit aanvaar, sal hierdie gemeenskap se plasings verloor wanneer dit besig is.

core-move-said-saved-test-but = { $relay } het gesê dit het ’n toets-{ $what } gestoor, maar gee dit nie terug nie, so niks is verander nie.{ $load }

core-move-only-reached-over-device = { $relay } is net oor { $kind } bereikbaar, en hierdie toestel gebruik nie nou { $kind } nie, so dit kon nie nagegaan word nie en niks is verander nie.

core-move-checking = Gaan { $relay } na

core-move-checking-relays = Gaan { $count ->
    [one] { $count } relê
   *[other] { $count } relês
} na

core-move-copying-message-history-far = Kopieer boodskapgeskiedenis ({ $count } tot dusver)

core-move-refused-some-message-history = { $relay } het ’n deel van die boodskapgeskiedenis geweier ({ $error })

core-move-catching-up-anything-posted = Haal in wat intussen geplaas is

core-move-channel-histories-read-whole = { $count ->
    [one] { $count } kanaal se geskiedenis
   *[other] { $count } kanale se geskiedenis
} kon nie volledig van die ou relês gelees word nie, so sommige ou plasings kan op die nuwes ontbreek

core-move-reading-community-from-relays = Lees die gemeenskap van sy relês af

core-move-none-relays-could-read = Nie een van sy relês kon gelees word nie

core-move-read-end = { $relay } kon nie tot die einde gelees word nie

core-move-read-whole = Dit kon nie volledig gelees word nie

core-move-community-rules-read-full = Hierdie gemeenskap se reëls kon nie volledig gelees word nie ({ $error }), so niks is verander nie.

core-move-parts-community-history-read = { $count ->
    [one] { $count } deel
   *[other] { $count } dele
} van die gemeenskap se geskiedenis kon nie volledig van sy ou relês gelees word nie

core-move-copying-community-structure = Kopieer die gemeenskap se struktuur

core-move-accept-all-community-events = { $relay } het nie al die gemeenskap se gebeurtenisse aanvaar nie, so niks is verander nie. Dit het gesê: { $error }

core-move-confirming-holds = Bevestig dat { $relay } dit het

core-move-accepted-community-events-but = { $relay } het die gemeenskap se gebeurtenisse aanvaar, maar gee nie almal terug nie, so niks is verander nie.

core-move-announcing-move = Kondig die trek aan

core-move-community-no-longer-held = Hierdie gemeenskap is nie meer op hierdie toestel nie

core-move-community-relays-changed-while = Die gemeenskap se relês het tydens die trek verander, so niks is aangekondig nie; probeer weer

core-move-none-current-relays-took = Nie een van die huidige relês het die aankondiging aanvaar nie, so lede sou nie van die trek geweet het nie en niks is verander nie ({ $error })

core-move-take-announcement = { $relay } het nie die aankondiging aanvaar nie ({ $error })

core-move-updating-community-list = Werk jou gemeenskapslys by

core-channel-join-calls-channel = Jy kan nie by oproepe in hierdie kanaal aansluit nie

core-channel-only-channel-writers-post = Net hierdie kanaal se skrywers kan hier plaas

core-crypto-account-changed-before-write = Die rekening het verander voordat dit gestoor is; sy sleutel is nie meer ontsluit nie

core-crypto-decryption-failed-wrong-key = Dekripsie het misluk (verkeerde sleutel of beskadigde data)

core-crypto-account-key-derivation-from = Hierdie rekening se sleutelafleiding kom van ’n nuwer Vector; werk by om dit te ontsluit

core-crypto-account-key-derivation-record = Hierdie rekening se sleutelafleidingsrekord is beskadig

core-crypto-account-encryption-changed-while = Hierdie rekening se enkripsie het tydens die ontsluiting verander; voer jou PIN weer in

core-crypto-incorrect-password = Verkeerde wagwoord

core-crypto-encryption-failed = Enkripsie het misluk: { $error }

core-crypto-file-too-large-encrypt = Lêer te groot om as een aanhegsel te enkripteer (meer as 64 GiB)

core-crypto-refusing-download-name-outside = Weier ’n aflaainaam buite die aflaaivouer

core-crypto-file-changed-while-being = Die lêer het verander terwyl dit gestuur is. Heg dit weer aan om dit te stuur.

core-delete-account-changed-before-deletion = Die rekening het verander voordat die uitvee-opdrag onderteken is

core-emoji-pack-not-found-any = Pakkie op geen relê gevind nie

core-emoji-equip-most-packs-remove = Jy kan hoogstens { $max } pakkies gebruik. Verwyder een om nog een by te voeg.

core-emoji-pack-hold-most-emojis = ’n Pakkie kan hoogstens { $max } emoji’s hê.

core-emoji-cannot-delete-pack-own = Jy kan nie ’n pakkie uitvee wat nie joune is nie

core-emoji-account-swapped-during-reorder = Rekening het tydens herrangskikking gewissel – gestop

core-send-too-large-send-once = Te groot om te stuur: { $size } nadat dit geënkripteer is, en relês aanvaar hoogstens 64 KB

core-send-read-file = Kon nie die lêer lees nie: { $error }

core-send-upload-failed = Oplaai het misluk:

core-send-upload-failed-error = Oplaai het misluk: { $error }

core-send-no-relay-accepted-message = Geen relê het die boodskap aanvaar nie.

core-send-failed-send-dm-after = Kon ná { $max } pogings nie die direkte boodskap stuur nie (geen relê het die geskenkomhulsel aanvaar nie)

core-send-invalid-npub = Ongeldige npub: { $error }

core-i2p-service-port-i2p-sam = Die diens op poort { $port } is nie ’n I2P SAM-brug nie.

core-i2p-sam-port = SAM { $version } op poort { $port }

core-i2p-not-answering = Antwoord nie

core-i2p-building = Bou… { $seconds } s

core-i2p-off-i2p-only = Af (net I2P)

core-i2p-no-outproxy-answering = Geen uitgaande instaanbediener antwoord nie

core-i2p-through = Deur { $name }

core-i2p-not-used-yet = Nog nie gebruik nie

core-i2p-reach-i2p-router-127 = Kan nie jou I2P-roeteerder by 127.0.0.1:{ $port } bereik nie.

core-i2p-router-open-session = Jou roeteerder kon nie ’n sessie oopmaak nie: { $error }

core-i2p-lost-i2p-session-reconnecting = I2P-sessie verloor. Koppel weer.

core-i2p-refused-port = Het poort { $port } geweier ({ $code })

core-i2p-busy = Besig ({ $code })

core-i2p-router-closed-session = Die roeteerder het die sessie gesluit

core-i2p-router-closed-connection = Die roeteerder het die verbinding gesluit

core-i2p-no-router-answered-port = Geen roeteerder het op poort { $port } geantwoord nie

core-i2p-found-router-sam = Roeteerder gevind. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Geen roeteerder het op hierdie poort geantwoord nie.

core-i2p-port-sam-bridge = Hierdie poort is nie ’n SAM-brug nie.

core-i2p-router-asks-sam-username = Jou roeteerder vra ’n SAM-gebruikersnaam en -wagwoord.

core-i2p-router-turned-down-sam = Jou roeteerder het die SAM-gebruikersnaam of -wagwoord geweier.

core-i2p-router-sam-too-old = Jou roeteerder se SAM is te oud. Vector het 3.2 of nuwer nodig.

core-i2p-router-speaks-sam-vector = Jou roeteerder gebruik SAM { $version }. Vector het 3.2 of nuwer nodig.

core-i2p-looking = Soek tans…

core-i2p-tunnels = Tonnels

core-i2p-ready = Gereed

core-i2p-waiting = Wag tans…

core-image-svg-images-supported-use = SVG-prente word nie ondersteun nie; gebruik PNG, JPEG, GIF of WebP

core-image-not-image-vector-read = Nie ’n prent wat Vector kan lees nie (PNG, JPEG, GIF of WebP)

core-image-read-strip-metadata = Hierdie { $format } kon nie gelees word om sy metadata te verwyder nie

core-image-x-too-many-pixels = Hierdie prent is { $width }x{ $height }: te veel piksels om weer te enkodeer

core-image-brought-under-kb = Hierdie prent kan nie kleiner as { $size } KB gemaak word nie

core-image-gif-declares-x-canvas = Hierdie GIF gee ’n doek van { $width }x{ $height } aan; hoogstens 4096x4096

core-inbox-i2p-only-their-inbox = Net I2P is aan, so hul inkassierelês is af.

core-inbox-their-inbox-relays-only = Hul inkassierelês is net oor { $network } bereikbaar.

core-inbox-none-their-inbox-relays = Nie een van hul inkassierelês is op hierdie netwerk bereikbaar nie.

core-inbox-i2p-only-vector-find = Net I2P is aan, so Vector kan nie hul inkassierelês vind nie.

core-inbox-vector-find-their-inbox = Vector kan nie hul inkassierelês op hierdie netwerk vind nie.

core-app-dms-no-per-message = Direkte boodskappe het nie ’n vervaltyd per boodskap nie

core-app-only-own-author-withdraw = Net die persoon wat gereageer het, kan ’n reaksie terugtrek

core-app-empty-image-file = Leë prentlêer

core-app-no-blossom-servers-configured = Geen Blossom-bedieners opgestel nie

core-app-not-vector-invite-link = Nie ’n Vector-uitnodigingskakel nie

core-app-community-been-dissolved-invite = Hierdie gemeenskap is ontbind – die uitnodiging is verwyder

core-app-npub-hex-pubkey = { $bot } is nie ’n npub of heksadesimale pubkey nie

core-app-empty-file = Leë lêer

core-app-community-been-dissolved = Hierdie gemeenskap is ontbind

core-app-reacted-message-not-found = Boodskap waarop gereageer is, nie gevind nie

core-app-message-not-found-already = Boodskap nie gevind nie (reeds uitgevee?)

core-app-no-such-channel-community = Geen sodanige kanaal in hierdie gemeenskap nie

core-app-private-channel-no-key = Hierdie privaat kanaal het nog geen sleutel nie (wag vir die nuwe sleutel)

core-app-moderation-tools-require-concord = Modereringsinstrumente werk net in ’n Concord v2-gemeenskap

core-app-policies-require-concord-v2 = Beleide werk net in ’n Concord v2-gemeenskap

core-app-policy-exceeds-maximum-document = Beleid is groter as wat toegelaat word

core-app-none-relays-answered = Nie een van jou relês het geantwoord nie

core-app-founding-requires-concord-v2 = Herstigting werk net in ’n Concord v2-gemeenskap

core-app-kicking-requires-concord-v2 = Uitskop werk net in ’n Concord v2-gemeenskap

core-app-pins-only-available-concord = Boodskappe kan net in Concord v2-gemeenskappe vasgepen word

core-app-message-not-pinned = Daardie boodskap is nie vasgepen nie

core-app-pin-carries-no-attachment = Hierdie vasgepende boodskap het geen aanhegsel nie

core-app-roles-need-concord-v2 = Rolle werk net in ’n Concord v2-gemeenskap

core-app-new-roles-channel-access = Met die nuwe rolle word kanaaltoegang by die kanaal self gestel

core-app-needs-concord-v2-community = Dit werk net in ’n Concord v2-gemeenskap

core-app-rescuing-requires-concord-v2 = Redding werk net in ’n Concord v2-gemeenskap

core-app-community-image-url-refused = URL van gemeenskapsprent geweier: { $error }

core-app-community-image-too-large = Gemeenskapsprent te groot

core-app-community-image-failed-integrity = Gemeenskapsprent het die integriteitstoets gedruip

core-app-relay-address = { $relay } is nie ’n relê-adres nie

core-app-voice-relay-https-address = { $relay }: ’n stemrelê is ’n https://-adres

core-app-most-voice-relays = Hoogstens { $max } stemrelês

core-app-join-leave-messages-go = Boodskappe oor wie kom en gaan verskyn in ’n tekskanaal

core-app-new-members-start-public = Nuwe lede begin in ’n publieke teks- of forumkanaal

core-app-send-uncompressed-share = { $error }; stuur dit ongekomprimeer om dit te deel soos dit is

core-app-invalid-nsec = Ongeldige nsec: { $error }

core-media-file-changed-while-being = Die lêer het verander terwyl dit ingeskuif is

core-media-keep-file = Kon nie die lêer hou nie: { $error }

core-net-only-http-urls-allowed = Net HTTP(S)-URL’e word toegelaat

core-net-private-internal-ip-addresses = Privaat/interne IP-adresse word nie toegelaat nie

core-net-local-hostnames-not-allowed = Plaaslike gasheername word nie toegelaat nie

core-net-vector-open-local-proxy = Vector kon nie sy plaaslike instaanbediener oopmaak nie.

core-net-network-changed = Die netwerk het verander.

core-embed-not-post-article-video = Nie ’n verwysing na ’n plasing, artikel of video nie

core-embed-not-found-any-relay = Op geen relê gevind nie

core-embed-repost-say-what-reposted = Hierdie herplasing sê nie wat herplaas is nie

core-embed-reposted-post-wasn-found = Die oorspronklike plasing is nie gevind nie

core-embed-unsupported-nostr-event-kind = Nostr-gebeurtenis word nie ondersteun nie (soort { $kind })

core-notify-sent-message = Het ’n boodskap gestuur

core-notify-sent-you-a-message = Het vir jou ’n boodskap gestuur

core-notify-new-message = Nuwe boodskap

core-notify-received-message = Jy het ’n boodskap ontvang

core-pins-pin-up-chats-unpin = Jy kan tot { $max } kletse vaspen – maak eers een los

core-pins-chat-not-pinned = Daardie klets is nie vasgepen nie

core-profile-relays-one-vector-read = Vector kan nie jou profiel op die relês lees nie, so dit is gelaat soos dit is

core-profile-find-profile-relays = Kon nie jou profiel op jou relês vind nie

core-profile-read-profile-from-relays = Kon nie jou profiel van jou relês af lees nie

core-rail-arranged-newer-version-vector = Hierdie kantbalk is deur ’n nuwer weergawe van Vector gerangskik

core-rail-holds-most-folders = ’n Kantbalk kan hoogstens { $max } vouers hê

core-rail-no-such-folder = Geen sodanige vouer nie

core-rail-no-such-row = Geen sodanige ry nie

core-rail-no-such-community = Geen sodanige gemeenskap nie

core-download-file-exceeds-maximum-download = Lêer is groter as die maksimum aflaaigrootte

core-download-cancelled = Aflaai gekanselleer

core-download-failed-prepare-download = Kon nie die aflaai voorberei nie

core-download-failed-save-download = Kon nie die aflaai stoor nie

core-expiry-message-already-expired = Daardie boodskap het reeds verval

core-signer-network-changed-try-again = Die netwerk het verander. Probeer weer.

core-signer-connected-yet = Jou ondertekenaar is nog nie gekoppel nie.

core-signer-invalid-bunker-url = Ongeldige bunker-URL: { $error }

core-start-pinned = Dit kan nie vasgepen word nie

core-start-pins-were-arranged-newer = Jou vasgepende items is deur ’n nuwer Vector gerangskik; werk by om dit te verander

core-start-holds-up-pins = Die hoofkieslys hou tot { $max } vasgepende items

core-sync-archive-full-chats = Die argief is vol ({ $max } kletse)

core-sync-still-syncing-settings-try = Jou instellings sinkroniseer nog, probeer oor ’n oomblik weer

core-sync-list-full-would-no = Hierdie lys is vol: dit sou nie meer in een gebeurtenis pas nie

core-tor-exit-timed-out-reaching = Die Tor-uitgang het te lank geneem om hierdie bediener te bereik.

core-tor-timed-out-building-path = Tor het te lank geneem om ’n roete te bou. Probeer weer.

core-tor-server-refused-connection-from = Hierdie bediener het die verbinding van Tor geweier.

core-tor-no-tor-exit-allows = Geen Tor-uitgang laat hierdie poort toe nie.

core-tor-exit-find-server = Die Tor-uitgang kon nie hierdie bediener vind nie.

core-tor-exit-reach-server = Die Tor-uitgang kon nie hierdie bediener bereik nie.

core-tor-server-closed-connection = Hierdie bediener het die verbinding gesluit.

core-tor-relays-busy-try-again = Tor-relês is besig. Probeer weer.

core-tor-onion-service-found = Hierdie onion-diens kan nie gevind word nie.

core-tor-onion-service-online-right = Hierdie onion-diens is nie nou aanlyn nie.

core-tor-reach-onion-service = Kon nie hierdie onion-diens bereik nie.

core-tor-onion-service-answered-incorrectly = Hierdie onion-diens het verkeerd geantwoord.

core-tor-onion-service-needs-key = Hierdie onion-diens vereis ’n sleutel wat Vector nie het nie.

core-tor-onion-address-valid = Daardie onion-adres is nie geldig nie.

core-tor-reach-server = Tor kon nie hierdie bediener bereik nie.

core-tor-needs-data-directories = Tor het sy datagidse nodig.

core-tor-timed-out-after = Tor het ná { $seconds } s opgehou probeer.

core-tor-closed-connection = Tor het die verbinding gesluit.

core-tor-program-port-tor = Die program op hierdie poort is nie Tor nie.

core-tor-refused-vector-connection = Tor het Vector se verbinding geweier.

core-tor-answered-incorrectly = Tor het verkeerd geantwoord.

core-tor-exit-policy-refused-connection = Tor se uitgangsbeleid het hierdie verbinding geweier.

core-tor-exit-reach-server-network = Die Tor-uitgang kon nie hierdie bediener se netwerk bereik nie.

core-tor-onion-service-descriptor-invalid = Hierdie onion-diens se beskrywing is ongeldig.

core-tor-waiting-tor-port-open = Wag vir Tor op poort { $port }. Maak Tor Browser oop of begin tor.

core-tor-waiting-tor-open-tor = Wag vir Tor. Maak Tor Browser oop of begin tor.

core-tor-vector-built-without-tor = Hierdie Vector is sonder die `tor`-funksie gebou.

core-tor-install-via-brew-install = Installeer met `brew install obfs4proxy`.

core-tor-install-via-apt-install = Installeer met `apt install obfs4proxy` (of jou distro se pakketbestuurder).

core-tor-download-obfs4proxy-exe-from = Laai `obfs4proxy.exe` van torproject.org af en voeg dit by PATH.

core-tor-obfs4-supported-android-yet = Obfs4 word nog nie op Android ondersteun nie.

core-tor-install-obfs4proxy-platform-add = Installeer `obfs4proxy` vir jou platform en voeg dit by PATH.

core-tor-obfs4-bridges-configured-but = Obfs4-brûe is opgestel, maar `obfs4proxy` (of `lyrebird`) is nie gevind nie. { $hint }

core-tor-not-running = Tor loop nie

core-transfer-code-look-right-number = Daardie kode lyk nie reg nie. Dit is ’n getal en drie woorde, soos 7-orbit-lemon-stage.

core-transfer-one-code-words-check = “{ $word }” is nie een van die kodewoorde nie. Kyk na die spelling.

core-transfer-account-no-key-device = Hierdie rekening het geen sleutel op hierdie toestel om oor te dra nie

core-transfer-newer-transfer-replaced-one = ’n Nuwer oordrag het hierdie een vervang

core-transfer-no-transfer-running = Geen oordrag is aan die gang nie

core-transfer-codes-match-check-code = Die kodes stem nie ooreen nie. Gaan die kode na en probeer weer.

core-transfer-another-device-tried-use = ’n Ander toestel het hierdie kode probeer gebruik, so die oordrag is gestop. Begin weer met ’n nuwe kode.

core-transfer-both-devices-signed-new = Albei toestelle is aangemeld. Kies Meld met ’n ander toestel aan op die nuwe toestel se aanmeldskerm.

core-transfer-neither-device-signed-signed = Nie een van die toestelle is aangemeld nie. Maak Instellings oop op die toestel waar jy aangemeld is en kies Meld op ’n ander toestel aan.

core-transfer-other-device-running-different = Die ander toestel het ’n ander weergawe van Vector. Werk albei by en probeer weer.

core-transfer-declined-other-device = Die oordrag is op jou ander toestel afgewys.

core-transfer-account-arrive-intact-nothing = Die rekening het nie heel aangekom nie, so niks is gestoor nie. Probeer weer.

core-transfer-number-entered-wrong-too = Die getal is te veel kere verkeerd ingevoer. Begin weer.

core-transfer-something-went-wrong-between = Iets het tussen die toestelle skeefgeloop. Probeer weer.

core-transfer-both-devices-same-side = Albei toestelle is aan dieselfde kant van die oordrag. Een moet aangemeld wees en die ander nuut.

core-transfer-the-number-was-entered-wrong-too = Die getal is te veel kere verkeerd op jou ander toestel ingevoer. Begin weer.

core-transfer-other-device-stopped-waiting = Jou ander toestel het opgehou wag. Begin weer.

core-transfer-cancelled-other-device = Die oordrag is op jou ander toestel gekanselleer.

core-transfer-lost-connection-relays-check = Verbinding met die relês verloor. Kyk of jy internet het en of die toestel se klok reg is.

core-transfer-nothing-happened-while-transfer = Niks het vir ’n ruk gebeur nie, so die oordrag is gestop. Begin weer wanneer jy gereed is.

core-transfer-code-expired-start-again = Die kode het verval. Begin weer vir ’n nuwe een.

core-transfer-reach-relays-check-connection = Kon nie die relês bereik nie. Gaan jou verbinding na en probeer weer.

core-network-valid-server-address = Dit is nie ’n geldige bedieneradres nie.

core-network-enter-b32-i2p-address = Voer ’n .b32.i2p-adres in.

core-network-enter-onion-address = Voer ’n .onion-adres in.

core-network-addresses-supported-yet = { $kind }-adresse word nog nie ondersteun nie.

core-network-already-running = ’n Netwerk loop reeds.

core-network-add-up-8-outproxies = Jy kan tot 8 uitgaande instaanbedieners byvoeg.

core-network-enter-name-up-32 = Voer ’n naam van hoogstens 32 karakters in.

core-network-enter-b32-i2p-i2p = Voer ’n .b32.i2p- of .i2p-adres in.

core-network-outproxy-already-list = Hierdie uitgaande instaanbediener is reeds op die lys.

core-network-keep-one-outproxy-turn = Hou een uitgaande instaanbediener aan, of skakel Net I2P aan.

core-network-save-applies-until-vector = Kon dit nie stoor nie. Dit geld totdat Vector herbegin.


core-network-vector-still-connecting = Vector is nog besig om te koppel.

core-network-still-connecting = { $network } is nog besig om te koppel.

core-network-cant-reach-tor = Kan Tor nie by 127.0.0.1:{ $port } bereik nie.

core-network-i2p-name-router-address = Hierdie I2P-naam is nie in jou roeteerder se adresboek nie. Gebruik sy .b32.i2p-adres.

core-network-i2p-address-online-right = Hierdie I2P-adres is nie nou aanlyn nie.

core-network-outproxy-reach-server = Die uitgaande instaanbediener { $name } kon nie hierdie bediener bereik nie.

core-network-no-outproxy-here-allows = Geen uitgaande instaanbediener hier laat poort { $port } toe nie.

core-network-timed-out = Het te lank geneem.

core-network-use-wss-ws-i2p = Gebruik wss://, of ws:// vir ’n .i2p- of .onion-adres.

core-network-relay-url-must-include = Relê-URL moet ’n gasheer bevat

core-network-server-only-reachable-over = Hierdie bediener is net oor { $network } bereikbaar.

core-network-vector-reach-addresses-yet = Vector kan nog nie { $network }-adresse bereik nie.

core-network-i2p-only-server-off = Net I2P is aan, so hierdie bediener is af.

core-network-i2p-reach-bare-ip = I2P kan nie ’n blote IP-adres bereik nie.

core-network-local-addresses-reachable-over = Plaaslike adresse is nie oor I2P bereikbaar nie.

core-network-blocked = Geblokkeer: { $detail }

core-network-inside = Binne { $network }

core-network-through-onion-address = Deur sy onion-adres
core-network-through-i2p-address = Deur sy I2P-adres

core-network-through-tor = Deur Tor

core-network-through-outproxy = Deur die uitgaande instaanbediener { $name }

core-network-through-an-outproxy = Deur ’n uitgaande instaanbediener

core-network-build-include = Hierdie weergawe sluit nie { $network } in nie.

core-network-look-up-i2p-only = Kan dit nie opsoek terwyl net I2P aan is nie.

core-network-relay-no-onion-address = Hierdie relê lys nie ’n onion-adres nie.
core-network-relay-no-i2p-address = Hierdie relê lys nie ’n I2P-adres nie.

core-network-relay-onion-address = Hierdie relê lys ’n onion-adres.
core-network-relay-i2p-address = Hierdie relê lys ’n I2P-adres.

core-network-checked-serves = Nagegaan. Dit bedien { $host }.

core-network-address-serve-vector-use = Hierdie adres bedien nie { $host } nie. Vector sal dit nie gebruik nie.

core-network-connect-check-address = Koppel aan { $network } om hierdie adres na te gaan.

core-network-server-no-onion-address = Hierdie bediener het nog geen onion-adres nie.
core-network-server-no-i2p-address = Hierdie bediener het nog geen I2P-adres nie.

core-network-cancelled = Gekanselleer.

core-wallpaper-image-too-large-mb = Prent is te groot ({ $size } MB). Muurpapiere kan hoogstens { $max } MB wees.

core-wallpaper-wallpapers-must-image-files = Muurpapiere moet prentlêers wees.

core-wallpaper-svg-too-complex-use = Daardie SVG is te ingewikkeld om as muurpapier te gebruik.

core-wallpaper-no-wallpaper-preview-publish = Geen muurpapier om te publiseer nie. Kies eers ’n prent.

core-wallpaper-upload-failed = Oplaai van muurpapier het misluk: { $error }

core-wallpaper-send-wallpaper-check-relays = Kon nie die muurpapier stuur nie. Kyk of die relês wat jy en jou kontak deel bereikbaar is, en probeer dan weer. ({ $error })

core-wallpaper-download-failed = Aflaai van muurpapier het misluk: { $error }

core-wallpaper-remove-wallpaper-check-relays = Kon nie die muurpapier verwyder nie. Kyk of die relês wat jy en jou kontak deel bereikbaar is, en probeer dan weer. ({ $error })

core-permission-read-clipboard = Lees knipbord

core-permission-write-clipboard = Skryf na knipbord

core-permission-autoplay-media = Speel media outomaties

core-permission-screen-capture = Skermopname

core-permission-midi-devices = MIDI-toestelle

core-permission-keep-screen = Hou skerm aan

core-permission-speaker-selection = Luidsprekerkeuse

core-permission-light-sensor = Ligsensor

core-permission-access-microphone-voice-chat = Gebruik jou mikrofoon vir stemklets of opnames

core-permission-access-camera-video-calls = Gebruik jou kamera vir video-oproepe of foto’s

core-permission-access-device-location = Gebruik jou toestel se ligging

core-permission-read-text-from-clipboard = Lees teks van jou knipbord

core-permission-copy-text-clipboard = Kopieer teks na jou knipbord

core-permission-enter-fullscreen-mode = Gaan na volskerm

core-permission-automatically-play-audio-video = Speel klank en video outomaties

core-permission-capture-screen-window = Neem jou skerm of venster op

core-permission-connect-midi-instruments-controllers = Koppel aan MIDI-instrumente en -kontroleerders

core-permission-play-video-floating-window = Speel video in ’n swewende venster

core-permission-prevent-screen-from-sleeping = Keer dat jou skerm aan die slaap raak

core-permission-choose-which-speaker-use = Kies watter luidspreker vir klank gebruik word

core-permission-detect-device-acceleration-movement = Bespeur versnelling en beweging van die toestel

core-permission-detect-device-rotation-orientation = Bespeur draaiing en oriëntasie van die toestel

core-permission-access-compass-magnetic-field = Gebruik kompas- en magneetvelddata

core-permission-detect-ambient-light-levels = Bespeur hoe lig dit in die omgewing is

core-permission-connect-bluetooth-devices = Koppel aan Bluetooth-toestelle

core-permission-camera = Kamera

core-permission-location = Ligging

core-permission-fullscreen = Volskerm

core-permission-accelerometer = Versnellingsmeter

core-permission-gyroscope = Giroskoop

core-permission-magnetometer = Magnetometer

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = ’n Inskrywing behou sy app-ID

core-miniapp-only-publisher-edit-listing = Net die uitgewer kan hierdie inskrywing wysig

core-miniapp-realtime-unavailable = Intydse verbinding nie beskikbaar nie: { $error }

core-miniapp-not-community-channel = Nie ’n gemeenskapskanaal nie

core-miniapp-invalid-mini-app = Ongeldige Mini-app: { $error }

core-miniapp-invalid-manifest-too-large = Ongeldige manifes: te groot

core-miniapp-invalid-manifest = Ongeldige manifes: { $error }

core-search-prepare-failed = Kon nie die soektog voorberei nie: { $error }

core-search-query-failed = Kon nie die soektog uitvoer nie: { $error }
core-signer-not-answering = Jou ondertekenaar antwoord nie. Maak seker dit is oop en aanlyn.
core-signer-undecided = Jou ondertekenaar het nie betyds ’n antwoord gekry nie. Keur die versoek daar goed en probeer dan weer.
core-signer-relays-unreachable = Kon nie een van jou ondertekenaar se relês bereik nie. Gaan jou verbinding na.
core-signer-declined = Jou ondertekenaar het dit geweier.
core-signer-dismissed = Jou ondertekenaar is toegemaak voordat dit geantwoord het.
core-signer-needs-foreground = Jou ondertekenaar het jou goedkeuring nodig. Maak Vector oop en probeer weer.
core-signer-missing = Jou ondertekenaar-app is nie meer geïnstalleer nie. Installeer dit weer en probeer dan weer.
