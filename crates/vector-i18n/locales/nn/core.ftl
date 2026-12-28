### nn: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Opplastinga stoppa opp: { $server } tok ikkje imot noko på { $seconds } s ({ $sent } av { $total } byte sende)

core-upload-stalled-received-all-bytes = Opplastinga stoppa opp: { $server } fekk alle { $total } byte, men svarte ikkje innan { $seconds } s

core-upload-request-failed = Opplastinga feila: { $error }

core-upload-no-upload-attempts-were = Opplastinga blei aldri starta

core-upload-accepted-upload-but-blob = { $server } tok imot fila, men ho lèt seg ikkje hente ut igjen

core-upload-no-media-server-configured = Du har ikkje sett opp nokon medietenar.

core-upload-accept-files = { $host } tek ikkje imot filer av typen { $kind }.

core-upload-refused-files-before = { $host } har tidlegare avvist filer på { $size }.

core-upload-today-upload-allowance-used = Dagens kvote på { $limit } hos { $host } er brukt opp ({ $used } lasta opp så langt). Du får ny kvote ved midnatt UTC.

core-upload-today-s-upload-allowance-on-is = Dagens opplastingskvote hos { $host } er brukt opp. Du får ny kvote ved midnatt UTC.

core-upload-storage-full-delete-some = Lagringsplassen din hos { $host } er full ({ $used } av { $limit }). Slett nokre filer der, eller bruk ein annan tenar.

core-upload-storage-full = Lagringsplassen din hos { $host } er full.

core-upload-allows-files-up-account = { $host } tillèt filer på opptil { $limit } for kontoen din.

core-upload-accept-file-large = { $host } tek ikkje imot så store filer.

core-upload-accept-kind-file = { $host } tek ikkje imot denne typen filer.

core-upload-only-takes-uploads-from = { $host } tek berre imot opplastingar frå Vector-kontoar tenaren kjenner. { $detail }

core-upload-rate-limiting-try-again = Du sender for mykje til { $host } på kort tid. Prøv igjen om { $seconds } s.

core-upload-is-rate-limiting-you-try-again = Du sender for mykje til { $host } på kort tid. Prøv igjen om litt.

core-upload-out-space = { $host } har ikkje meir plass.

core-upload-blocked-file = { $host } har blokkert denne fila.

core-upload-vector-checking-time-relays = Vector sjekkar klokka mot reléa dine. Prøv igjen om litt.

core-upload-turn-decentralised-clock-settings = Slå på «Desentralisert klokke» i Innstillingar, eller la eininga stille klokka automatisk.

core-upload-rejected-upload-signature-timestamp = { $host } avviste tidsstempelet på opplastinga – klokka på denne eininga kan gå feil.

core-upload-rejected-upload-authorization = { $host } godkjende ikkje opplastinga ({ $detail }).

core-upload-hit-internal-error = Det oppstod ein intern feil hos { $host }.

core-upload-refused-vector-upload-signature = { $host } godtok ikkje Vector si signering av opplastinga ({ $detail }).

core-upload-having-trouble-http = { $host } har problem (HTTP { $status }).

core-upload-request-failed-short = Opplastinga feila

core-upload-cancelled = Opplastinga er avbroten

core-upload-stalled = Opplastinga stoppa opp

core-upload-stopped-accepting-file-mid = { $host } slutta å ta imot fila midt i opplastinga.

core-upload-could-not-reached = Fekk ikkje kontakt med { $host }.

core-upload-altered-file-instead-storing = { $host } endra fila i staden for å lagre henne som ho var.

core-upload-no-media-server-is-configured-add = Du har ikkje sett opp nokon medietenar. Legg til ein i Innstillingar → Nettverk.

core-upload-no-media-server-accepted = Ingen medietenarar tok imot fila:

core-upload-i2p-only-media-servers = «Berre I2P» er på, så medietenarane dine er slått av.

core-upload-take-uploads-from-account = { $host } tek ikkje imot opplastingar frå denne kontoen.

core-upload-allows-files-up = { $host } tillèt filer på opptil { $bytes }.

core-upload-invalid-server-url = Ugyldig tenaradresse: { $error }

core-upload-clock-slow = { $host } melder at klokka på denne eininga går om lag { $span } for seint. { $hint }

core-upload-clock-fast = { $host } melder at klokka på denne eininga går om lag { $span } for fort. { $hint }

core-span-seconds = { $count ->
    [one] { $count } sekund
   *[other] { $count } sekund
}

core-span-minutes = { $count ->
    [one] { $count } minutt
   *[other] { $count } minutt
}

core-span-hours = { $count ->
    [one] { $count } time
   *[other] { $count } timar
}

core-span-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dagar
}

core-media-server-url-cannot-empty = Du må skrive inn ei adresse

core-media-server-url-must-use-https = Adressa må byrje med https:// eller http://

core-media-server-url-must-include-host = Adressa må ha eit tenarnamn

core-media-server-invalid-url = Ugyldig adresse: { $error }

core-reaction-message-reached-reaction-limit = Denne meldinga har ikkje plass til fleire reaksjonar

core-reaction-used-all-new-reactions = Du kan ikkje legge til fleire nye reaksjonar på denne meldinga

core-call-calls-not-available = Samtalar er ikkje tilgjengelege

core-call-voice-available-platform-yet = Talesamtalar er ikkje tilgjengelege på denne plattforma enno

core-call-not-available-platform = Ikkje tilgjengeleg på denne plattforma

core-call-not-valid-npub = Ikkje ein gyldig npub

core-call-leave-voice-channel-first = Forlat talekanalen først

core-call-already-call = Du er alt i ein samtale

core-call-no-incoming-call-accept = Ingen innkommande samtale å svare på

core-call-no-call = Ingen samtale

core-call-they-cannot-receive-video = Den andre kan ikkje ta imot video

core-call-their-vector-cannot-play = Den andre har ein Vector-versjon som ikkje kan vise videoen din. Ein nyare versjon kan det.

core-call-screen-recording-off-vector = Skjermopptak er slått av for Vector i Systeminnstillingar

core-voice-not-call = Du er ikkje med i denne samtalen

core-voice-unavailable = Tale er ikkje tilgjengeleg: { $error }

core-voice-end-call-first = Avslutt samtalen din først

core-voice-channel = Det er ikkje ein talekanal

core-voice-channel-key-hasn-arrived = Nøkkelen til denne kanalen har ikkje kome enno

core-voice-connect-channel = Du kan ikkje kople deg til denne kanalen

core-voice-share-video-channel = Du kan ikkje dele video i denne kanalen

core-voice-not-in-that-call = Ikkje med i den samtalen

core-voice-moderator-muted-call = Ein moderator har slått av mikrofonen din i denne samtalen

core-voice-moderator-deafened-call = Ein moderator har slått av lyden for deg i denne samtalen

core-voice-video-ready-call-yet = Videoen er ikkje klar i denne samtalen enno

core-voice-they-share-video-here = Den andre kan ikkje dele video her

core-voice-no-such-channel = Kanalen finst ikkje

core-preset-one-message = { $count ->
    [one] { $count } treff
   *[other] { $count } treff
} i éi melding

core-preset-window = { $count ->
    [one] { $count } treff
   *[other] { $count } treff
} innanfor tidsrommet

core-preset-trips = Slår ut ved { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] { $count } ord
   *[other] { $count } ord
} på lista. Berre heile ord gir treff, med mindre du set * rundt dei.

core-preset-link-domains = Lenkjedomene

core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } domene er blokkert, også underdomena.
   *[other] { $count } domene er blokkerte, også underdomena.
}

core-preset-same-message-repeated = Same melding om igjen

core-preset-one-account-posting-same = Éin konto som legg ut det same om og om igjen innan { $minutes ->
    [one] { $minutes } minutt
   *[other] { $minutes } minutt
}. Store og små bokstavar, teikn og tal blir ikkje rekna med, så det hjelper ikkje å endre på dei.

core-preset-one-account-posting-the-same-thing = Éin konto som legg ut det same om og om igjen. Store og små bokstavar, teikn og tal blir ikkje rekna med, så det hjelper ikkje å endre på dei.

core-preset-posting-too-fast = Skriv for fort

core-preset-one-account-messages-counted = Tel meldingane frå éin konto innan { $seconds ->
    [one] { $seconds } sekund
   *[other] { $seconds } sekund
}, same kva som står i dei.

core-preset-mass-tagging = Massetagging

core-preset-how-many-distinct-people = Kor mange ULIKE personar éi melding nemner. Same person tagga fleire gonger tel som éin.

core-preset-many-accounts-one-line = Mange kontoar, éi melding

core-preset-more-separate-accounts-posting = { $count } eller fleire ulike kontoar som skriv det same samtidig. Slik ser eit raid ut.

core-preset-join-flood = Mange nye på ein gong

core-preset-more-joins-within-minutes = { $count } eller fleire nye medlemer innan { $minutes ->
    [one] { $minutes } minutt
   *[other] { $minutes } minutt
}.

core-preset-new-account = Ny konto

core-preset-joined-less-than-hours = Blei med for mindre enn { $hours ->
    [one] { $hours } time
   *[other] { $hours } timar
} sidan.

core-preset-barely-posted = Har knapt skrive noko

core-preset-posted-most = Har skrive høgst { $count ->
    [one] { $count } melding
   *[other] { $count } meldingar
}.

core-preset-someone-posts-word-from = Nokon skriv eit ord som står på lista di.

core-preset-words-catch = Ord som skal fangast opp

core-preset-one-per-line-use = Eitt per linje. Skriv *ord* for å få treff også inni lengre ord.

core-preset-someone-posts-link-domain = Nokon legg ut ei lenkje til eit domene som står på lista di.

core-preset-domains-block = Domene som skal blokkerast

core-preset-one-per-line-matches = Eitt per linje. Gjeld domenet og alle underdomene.

core-preset-one-account-posting-same-thing-over-over = Éin konto som legg ut det same om og om igjen innan ein halvtime. Store og små bokstavar, teikn og tal blir ikkje rekna med, så det hjelper ikkje å endre på dei.

core-preset-one-message-naming-crowd = Éi melding som nemner ein heil haug med folk. Berre ulike personar tel, så tjue taggar av same person er éin person – irriterande, men ikkje eit raid.

core-preset-one-account-posting-faster = Éin konto som skriv fortare enn eit menneske normalt greier, same kva som står der. Fangar opp spammarar som endrar teksten akkurat nok til at han ser ny ut kvar gong.

core-preset-over-how-many-seconds = I løpet av kor mange sekund

core-preset-span-counts-within-10 = Tidsrommet det blir talt innanfor. 10 fangar opp eit kort skred, 60 fangar opp ein jamn straum.

core-preset-separate-accounts-posting-same = Ulike kontoar som skriv det same samtidig. Slik ser eit raid ut.

core-preset-vector-defaults = Standardreglane i Vector

core-preset-raid-detection-running-here = Raidvarslinga som alt køyrer her. Opne henne for å lese alle reglane, eller lagre din eigen versjon.

core-preset-swarm-fresh-accounts-posting = Ein sverm av ferske kontoar som skriv det same

core-preset-built-anti-raid-policy = Innebygd vern mot raid: oppdagar raid tidleg og gir deg ei liste over mistenkte, så du kan rydde opp fort.

core-preset-what-these-rules-do = Kva desse reglane gjer

core-preset-every-rule-runs-here = Alle reglane som gjeld her, i rekkjefølgje.

core-preset-how-much-takes-trip = Kor mykje som skal til før ein regel slår ut, og kor sikkert resultatet er.

core-preset-scam-links = Svindellenkjer

core-preset-blocks-link-shorteners-redirectors = Blokkerer lenkjeforkortarar og vidaresendingar som svindlarar gøymer seg bak.

core-preset-claim-airdrop-bit-ly = Hent kryptogåva di på bit.ly/…

core-preset-only-catches-shorteners-bundled = Fangar berre opp lenkjeforkortarane på den innebygde lista og domene du sjølv legg til.

core-preset-also-block-these-domains = Blokker desse domena òg

core-preset-one-per-line-bundled = Eitt per linje. Den innebygde lista over lenkjeforkortarar er alltid med.

core-preset-never-flag-these-domains = Slepp alltid gjennom desse domena

core-preset-own-links-docs-anything = Dine eigne lenkjer, dokument og alt anna du stoler på.

core-preset-no-spam = Ingen spam

core-preset-same-message-over-over = Den same meldinga om og om igjen, frå éin eller mange kontoar.

core-preset-same-pitch-twelve-times = Den same reklamen, tolv gonger

core-preset-counts-shapes-not-words = Ser på mønsteret, ikkje orda: Det hjelper ikkje spammaren å endre store og små bokstavar, teikn eller tal.

core-preset-word-filter = Ordfilter

core-preset-any-list-words-choose = Ei liste med ord du vel sjølv, med unntak for enkelte kanalar.

core-preset-spoilers-slurs-scam-phrase = Spoilerar, skjellsord eller ein svindelfrase

core-preset-whole-words-default-filtering = Gjeld heile ord som standard, så om du filtrerer «art», får «start» vere i fred.

core-preset-allowed-these-channels = Tillate i desse kanalane

core-preset-filter-ignores-these-channels = Filteret ser heilt bort frå desse kanalane.

core-preset-mass-tagging-name = Massetagging

core-preset-one-message-names-crowd = Éi melding som nemner ein heil haug med folk, ikkje berre éin person.

core-preset-post-tagging-twelve-people = Ei melding som taggar tolv personar på ein gong

core-preset-counts-distinct-people-per = Tel ulike personar per melding: Å tagge éin person tjue gonger tel som éin, for det er det.

core-preset-announcement-channels-where-tagging = Kunngjeringskanalar der meininga er å tagge alle.

core-preset-rate-limit = Fartsgrense

core-preset-too-many-messages-too = For mange meldingar for fort frå éin konto, same kva som står i dei.

core-preset-twelve-messages-ten-seconds = Tolv meldingar på ti sekund

core-preset-counts-messages-not-content = Tel meldingar, ikkje innhald: Den som skriv fort i ein livleg kanal, kan få regelen til å slå ut, så ta ei førehandsvising før du slår han på.

core-preset-start-from-scratch = Start frå botnen av

core-preset-empty-policy-name-add = Eit tomt regelsett. Gi det eit namn, legg til reglane du vil ha, og sjå ei førehandsvising før noko blir sett i gang.

core-preset-whatever-community-actually-needs = Det dette fellesskapet faktisk treng

core-preset-policy-no-rules-catches = Eit regelsett utan reglar fangar ingenting, og det ser du i førehandsvisinga.

core-preset-policy-name = Namn på regelsettet

core-preset-what-will-see-list = Namnet du ser i lista.

core-preset-add-many-like-any = Legg til så mange du vil. Det er nok at éin av dei slår ut.

core-preset-these-channels-ignored-entirely = Regelsettet ser heilt bort frå desse kanalane.

core-preset-new-policy = Nytt regelsett

core-preset-words = Ord

core-preset-patterns = Mønster

core-preset-rules = Reglar

core-preset-expressions = { $count ->
    [one] { $count } uttrykk blir prøvd mot kvar melding.
   *[other] { $count } uttrykk blir prøvde mot kvar melding.
}

core-preset-hits = { $count ->
    [one] { $count } treff
   *[other] { $count } treff
}

core-preset-then = { $first }, deretter { $next }

core-policy-posted-same-message-other = { $count ->
    [one] Skreiv den same meldinga som { $count } annan medlem
   *[other] Skreiv den same meldinga som { $count } andre medlemer
} – «{ $quoted }»

core-policy-joined-burst = Blei med samtidig med mange andre ({ $count } i alt)

core-policy-barely-posted = Har knapt skrive noko

core-policy-repeated-one-message-times = { $count ->
    [one] Gjentok éi melding éin gong
   *[other] Gjentok éi melding { $count } gonger
}

core-policy-posted-flagged-link = La ut { $count ->
    [one] { $count } mistenkjeleg lenkje
   *[other] { $count } mistenkjelege lenkjer
}

core-policy-posted-flagged-link-s = La ut { $count ->
    [one] { $count } mistenkjeleg lenkje
   *[other] { $count } mistenkjelege lenkjer
}: { $domains }

core-policy-used-time = Skreiv { $name } { $count ->
    [one] (éin gong)
   *[other] ({ $count } gonger)
}

core-policy-matched-rule = Utløyste regelen { $rule }

core-policy-long-standing-member = Medlem i lang tid

core-policy-sent-messages = Sende { $count ->
    [one] { $count } melding
   *[other] { $count } meldingar
} på { $seconds } s

core-raid-community-owner = Eigar av fellesskapet

core-raid-holds-role = Har ei rolle

core-raid-posted-same-message-other = { $count ->
    [one] Skreiv den same meldinga som { $count } annan medlem
   *[other] Skreiv den same meldinga som { $count } andre medlemer
}

core-raid-joined-last-24h = Blei med det siste døgnet

core-raid-never-posted = Har aldri skrive noko

core-raid-only-message = Berre { $count ->
    [one] { $count } melding
   *[other] { $count } meldingar
}

core-raid-repeats-one-message = Gjentek éi og same melding

core-raid-long-standing-active-member = Aktiv medlem i lang tid

core-raid-varied-conversation-history = Har skrive om mykje ulikt

core-community-svg-supported-community-icons = Fellesskapsikon og banner kan ikkje vere SVG

core-community-relay-stopped-answering = Reléet slutta å svare

core-community-still-connecting-wait-moment = { $network } koplar framleis til. Vent litt og prøv igjen.

core-community-none-community-relays-reachable = Ingen av reléa til dette fellesskapet kan nåast via { $network }.

core-community-no-relay-accepted-event = Ingen relé godtok endringa

core-community-no-relay-accepted-the-event-within = Ingen relé godtok endringa innan { $seconds } s

core-community-only-community-staff-hold = Berre staben har skrivenøkkelen til dette fellesskapet. Be ein administrator om å gi deg rolla på nytt.

core-community-already-invite-link-labeled = Du har alt ei invitasjonslenkje med namnet «{ $label }». Vel eit anna namn.

core-community-needs-permission = { $action }: krev løyvet «{ $permission }»

core-community-category-needs-name = Kategorien må ha eit namn

core-community-holds-most-categories = Eit fellesskap kan ha høgst { $max } kategoriar

core-community-no-room-another-category = Det er ikkje plass til fleire kategoriar

core-community-no-room-between-those = Det er ikkje plass mellom dei kategoriane

core-community-no-room-between-those-channels = Det er ikkje plass mellom dei kanalane

core-community-category-sets-own-permissions = Denne kategorien har eigne løyve. For å lage ein kanal i han må du ha løyvet «Administrer roller» der.

core-community-duplicate-private-channel-read = Du kan ikkje duplisere ein privat kanal du ikkje kan lese

core-community-channel-permissions-set-above = Denne kanalen har løyve som er sette av nokon med høgare rolle enn deg, så berre nokon over deg kan duplisere han

core-community-channel-made-but-not = Kanalen er oppretta, men ikkje alt blei kopiert over: { $error }

core-community-no-room-order-these = Det er ikkje plass til å sortere desse

core-community-making-channel-private-needs = Fellesskapet må gå over til dei nye rollene før kanalar kan gjerast private

core-community-only-edit-private-channel = Du kan berre redigere private kanalar du kan lese
core-community-turn-view-channel-back = Slå på «Sjå kanalen» for alle att før du gjer denne kanalen offentleg

core-community-channel-public-every-member = Kanalen er open: Alle medlemer kan alt lese han

core-community-channel-is-public-every-member-already = Kanalen er open – alle medlemer kan alt lese han

core-community-not-authorized-manage-channel = Du har ikkje løyve til å styre tilgangen til denne kanalen

core-community-channel-no-permission-less = Kanalen har inga rolle som berre gir tilgang, så det er ikkje noko å tildele

core-community-channel-public-there-no = Kanalen er open – det finst ingen tilgang å trekke tilbake

core-community-owner-supreme-cannot-removed = Eigaren står over alle og kan ikkje fjernast

core-community-channel-access-role-not = Tilgangsrolla for denne kanalen er ikkje på plass enno – prøv igjen om litt

core-community-we-hold-no-key = Du har ikkje nøkkelen til denne kanalen, så han kan ikkje bytast

core-community-roster-read-whole-no = Fekk ikkje lese heile medlemsoversikta, så ingen kanalar har fått nye nøklar enno

core-community-the-roster-couldn-t-be-read = Fekk ikkje lese heile medlemsoversikta, så ingen kanalar har fått nye nøklar enno. Vector prøver igjen ved neste oppdatering.

core-community-too-many-invite-links = Det er for mange invitasjonslenkjer å synkronisere. Trekk tilbake nokre, eller vent til dei går ut.

core-community-private-channel-key-not = Nøkkelen til denne private kanalen har ikkje kome enno

core-community-copy-invite-list-read = Fekk ikkje lese ein kopi av invitasjonslista di, så han blir ikkje overskriven: { $error }

core-community-channel-pins-sealed-under = Dei festa meldingane i denne kanalen er låste med ein nøkkel du ikkje har. Om du festar noko no, blir dei sletta.

core-community-channel-already-holds-pins = Denne kanalen har alt { $max } festa meldingar. Løys ei av dei først.
core-dm-already-holds-pins = Denne chatten har alt { $max } festa meldingar. Løys ei av dei først.

core-community-message-not-found-device = Fann ikkje meldinga i loggen på denne eininga

core-community-message-wrap-no-longer = Reléa til fellesskapet har ikkje lenger originalen av denne meldinga

core-community-message-from-key-epoch = Meldinga er låst med ein eldre nøkkel som denne eininga ikkje lenger har

core-community-message-seal-form-cannot = Denne typen melding kan ikkje festast

core-community-message-proof-did-not = Klarte ikkje å stadfeste at denne meldinga er ekte

core-community-message-from-root-epoch = Meldinga er frå før eit nøkkelbyte i fellesskapet, og denne eininga har ikkje lenger den gamle nøkkelen

core-community-no-invite-list-found = Fann inga invitasjonsliste å trekke tilbake frå

core-community-control-plane-read-whole = Fekk ikkje lese alle styringsdataa til fellesskapet

core-community-invite-expired = Denne invitasjonen har gått ut

core-community-invite-link-been-revoked = Denne invitasjonslenkja er trekt tilbake

core-community-invite-bundle-not-found = Fann ikkje invitasjonen på reléa

core-community-timed-out-here-until = Du har timeout her til { $time }

core-community-not-authorized-kick-member = Du har ikkje løyve til å kaste ut denne medlemen

core-community-only-time-out-members = Du kan berre gi timeout til medlemer under deg, og du treng løyvet «Gi medlemer timeout»

core-community-nickname-hold-line-breaks = Kallenamn kan ikkje ha linjeskift eller kontrollteikn

core-community-nickname-most-characters = Kallenamn kan ha høgst { $max } teikn

core-community-change-nickname-here = Du kan ikkje endre kallenamnet ditt her

core-community-only-change-nicknames-members = Du kan berre endre kallenamnet til medlemer under deg, og du treng løyvet «Administrer kallenamn»

core-community-do-not-outrank-member = Du står ikkje over denne medlemen

core-community-rescuing-stranded-members-requires = Berre eigaren eller nokon med løyve til å utestenge kan hente tilbake medlemer som har falle ut

core-community-rescue-requires-split-community = Medlemer kan berre hentast tilbake når fellesskapet er delt i to

core-community-dissolved-accepts-no-new = Dette fellesskapet er oppløyst og kan ikkje modererast lenger

core-community-hide-message-channel = Du kan ikkje skjule den meldinga i denne kanalen

core-community-hide-system-channel = Du kan ikkje skjule systemmeldingar i denne kanalen

core-community-only-owner-dissolve-community = Berre eigaren kan løyse opp fellesskapet

core-community-been-dissolved-cannot-founded = Dette fellesskapet er oppløyst og kan ikkje få nye nøklar

core-community-founding-requires-ban-permission = For å byte alle nøklane må du ha løyve til å utestenge og stå over alle som blir fjerna

core-community-control-plane-too-deep = Fellesskapet har for mykje styringsdata til at alt kan lesast akkurat no. Nøkkelbytet er stoppa, så ingen medlemer fell ut.

core-community-do-member = Du kan ikkje gjere det med denne medlemen

core-community-move-them-voice-channel = Flytt til ein talekanal

core-community-banned-from-community = Du er utestengd frå dette fellesskapet

core-community-fragment-would-not-open = Ein del av dataa lét seg ikkje opne, og det kan vere den nyaste kopien – ingenting blei skrive

core-community-no-relay-we-write = Ingen av reléa du skriv til, svarte

core-community-hold-fragments-refusing-rewrite = Har { $count } av { $total } delar – skriv ikkje over data som ikkje er lesne ferdig

core-community-tombstone-published-but-relays = Slettemeldinga er send, men finst ikkje på reléa

core-community-admin-rights-synced-device = Administratorløyva dine er ikkje synkroniserte på denne eininga enno – opne fellesskapet på nytt og prøv igjen

core-community-founded-mid-action-epoch = Fellesskapet bytte nøklar undervegs (periode { $old } -> { $new }). Prøv igjen.

core-community-hold-community-staff-write = Du har ikkje skrivenøkkelen for staben i dette fellesskapet, så du kan ikkje ta nokon inn i staben enno

core-community-held-staff-write-key = Skrivenøkkelen for staben i dette fellesskapet er øydelagd. Synkroniser på nytt før du tek nokon inn i staben.

core-community-only-community-owner-grant = Berre eigaren av fellesskapet kan gi @admin

core-community-only-community-owner-revoke = Berre eigaren av fellesskapet kan ta frå nokon @admin

core-community-managing-roles-needs-manage = Du treng løyvet «Administrer roller» for å administrere roller

core-community-role-current-state-could = Fekk ikkje henta den siste versjonen av rolla. Prøv igjen når reléa svarar.

core-community-holds-most-roles = Eit fellesskap kan ha høgst { $max } roller

core-community-there-no-room-beneath = Det er ikkje plass til ei ny rolle under di. Endre rekkjefølgja på rollene først.

core-community-give-role-permissions-hold = Du kan ikkje gi ei rolle løyve du ikkje har sjølv

core-community-only-edit-roles-beneath = Du kan berre redigere roller under di eiga

core-community-role-channel-changed-once = Kanalen til ei rolle kan ikkje endrast etter at rolla er oppretta

core-community-move-permissions-hold = Du kan ikkje flytte «{ $role }»: Rolla har løyve du ikkje har

core-community-still-uses-legacy-roster = Dette fellesskapet bruker framleis det gamle rollesystemet

core-community-roles-read-try-again = Fekk ikkje lese rollene i fellesskapet. Prøv igjen.

core-community-no-room-left-bottom = Det er ikkje meir plass nedst. Endre rekkjefølgja på rollene først.

core-community-only-move-roles-beneath = Du kan berre flytte roller under di eiga, og berre til ein plass under di eiga

core-community-no-room-between-those-roles-move = Det er ikkje plass mellom dei rollene. Flytt ei av naborollene først.

core-community-moving-there-would-take = Viss du flyttar «{ $role }» dit, mistar medlemer rolla utan at du kan gi henne tilbake

core-community-only-delete-roles-beneath = Du kan berre slette roller under di eiga

core-community-give-everyone-permissions-hold = Du kan ikkje gi alle løyve du ikkje har sjølv

core-community-only-channel-permissions-set = Berre kanalløyve kan setjast per kanal

core-community-no-such-channel-category = Kanalen eller kategorien finst ikkje

core-community-owner-holds-every-permission = Eigaren har alle løyve overalt

core-community-only-set-permissions-hold = Du kan berre setje løyve du har sjølv, og berre for roller og medlemer under deg

core-community-syncing-swaps-permissions-set = Synkroniseringa ville endre løyve du ikkje kan setje. Spør nokon som kan.

core-community-change-who-see-private = Du kan ikkje endre kven som kan sjå denne private kanalen: Du har ikkje tilgang til han sjølv.

core-community-device-hold-channel-key = Denne eininga har ikkje nøkkelen til den kanalen

core-community-active-signer-account = Signeringsappen som er i bruk, høyrer til ein annan konto

core-community-roster-read-whole-no-key-delivered = Fekk ikkje lese heile medlemsoversikta, så ingen nøklar blei sende

core-community-only-owner-moves-community = Berre eigaren kan flytte fellesskapet over til dei nye rollene

core-community-already-uses-new-roles = Dette fellesskapet bruker alt dei nye rollene

core-community-moves-new-roles-most = Fellesskapet kan ha høgst { $max } kanalar når det skal gå over til dei nye rollene

core-community-too-many-roles-carry = Det er for mange roller å ta med over

core-community-the-control-plane-couldn-t-be = Fekk ikkje lese alle styringsdataa, så ingenting blei endra

core-community-member-holds-permissions-their = Denne medlemen har løyve du ikkje har, så du kan ikkje ta vare på avgjerdene deira. Spør nokon som har løyva.

core-community-member-decided-more-than = Denne medlemen har teke fleire avgjerder enn det er plass til å lagre, så ingenting blei endra

core-community-member-earlier-record-being = Reléa svarar ikkje med dei tidlegare dataa om denne medlemen, så ingenting blei endra. Prøv igjen om litt.

core-community-only-owner-sets-owner = Berre eigaren kan setje rollene til eigaren

core-community-owner-holds-roles-only = Eigaren kan berre ha roller når fellesskapet bruker dei nye rollene

core-community-only-change-roles-members = Du kan berre endre rollene til medlemer under deg

core-community-grant-beneath-own-role = Du kan ikkje gi rolla «{ $role }»: Ho er ikkje under di eiga rolle

core-community-remove-beneath-own-role = Du kan ikkje ta bort rolla «{ $role }»: Ho er ikkje under di eiga rolle

core-community-member-holds-most-roles = Ein medlem kan ha høgst { $max } roller

core-community-give-opens-access-someone = Du kan ikkje gi { $what }: Det opnar { $channels } som du ikkje har tilgang til. Be nokon med tilgang om å gjere det, eller skaff deg tilgang først.

core-community-member-current-grant-could = Fekk ikkje henta rollene denne medlemen har no. Prøv igjen når reléa svarar.

core-community-editing-banlist-needs-ban = Du må ha løyve til å utestenge for å redigere utestengingslista

core-community-you-do-not-outrank-a-member = Du står ikkje over alle medlemene du prøver å utestenge

core-community-private-channel-details-sealed = Detaljane om denne private kanalen er låste med ein nøkkel som denne eininga ikkje har

core-community-history-read-full-try = Fekk ikkje lese heile historikken til fellesskapet. Prøv igjen om litt.

core-move-relay-address = { $address } er ikkje ei reléadresse

core-move-community-needs-least-one = Eit fellesskap må ha minst eitt relé

core-move-community-lists-most-relays = Eit fellesskap kan ha høgst { $max } relé

core-move-answer = { $relay } svarte ikkje

core-move-account-changed-during-move = Kontoen blei bytt under flyttinga

core-move-accept-which-concord-community = { $relay } godtek ikkje { $what }, som eit Concord-fellesskap treng, så ingenting blei endra. Svaret var: { $error }

core-move-rate-limiting-check-relay = Reléet bremsa kontrollen fordi det fekk for mykje på ein gong. Eit relé som mistar det det har teke imot når det er travelt, ville miste innlegg frå fellesskapet.

core-move-said-saved-test-but = { $relay } sa at prøvedataa ({ $what }) var lagra, men gir dei ikkje tilbake, så ingenting blei endra.{ $load }

core-move-only-reached-over-device = { $relay } kan berre nåast via { $kind }, og denne eininga bruker ikkje { $kind } akkurat no. Reléet kunne derfor ikkje kontrollerast, og ingenting blei endra.

core-move-checking = Kontrollerer { $relay }

core-move-checking-relays = Kontrollerer { $count ->
    [one] { $count } relé
   *[other] { $count } relé
}

core-move-copying-message-history-far = Kopierer meldingshistorikken ({ $count } så langt)

core-move-refused-some-message-history = { $relay } avviste delar av meldingshistorikken ({ $error })

core-move-catching-up-anything-posted = Hentar det som er skrive i mellomtida

core-move-channel-histories-read-whole = { $count ->
    [one] Historikken i { $count } kanal kunne ikkje lesast fullt ut frå dei gamle reléa, så nokre gamle innlegg kan mangle på dei nye
   *[other] Historikken i { $count } kanalar kunne ikkje lesast fullt ut frå dei gamle reléa, så nokre gamle innlegg kan mangle på dei nye
}

core-move-reading-community-from-relays = Les fellesskapet frå reléa

core-move-none-relays-could-read = Fekk ikkje lese frå nokon av reléa

core-move-read-end = Fekk ikkje lese alt frå { $relay }

core-move-read-whole = Fekk ikkje lese alt

core-move-community-rules-read-full = Fekk ikkje lese alle reglane til fellesskapet ({ $error }), så ingenting blei endra.

core-move-parts-community-history-read = { $count ->
    [one] { $count } del av historikken til fellesskapet kunne ikkje lesast fullt ut frå dei gamle reléa
   *[other] { $count } delar av historikken til fellesskapet kunne ikkje lesast fullt ut frå dei gamle reléa
}

core-move-copying-community-structure = Kopierer oppbygginga av fellesskapet

core-move-accept-all-community-events = { $relay } godtok ikkje alle dataa til fellesskapet, så ingenting blei endra. Svaret var: { $error }

core-move-confirming-holds = Stadfestar at { $relay } har alt

core-move-accepted-community-events-but = { $relay } godtok dataa til fellesskapet, men gir ikkje alle tilbake, så ingenting blei endra.

core-move-announcing-move = Varslar om flyttinga

core-move-community-no-longer-held = Du er ikkje lenger med i dette fellesskapet

core-move-community-relays-changed-while = Reléa til fellesskapet blei endra medan flyttinga gjekk føre seg, så ingen blei varsla. Prøv igjen.

core-move-none-current-relays-took = Ingen av dei noverande reléa tok imot varselet, så medlemene ville ikkje ha fått vite om flyttinga. Ingenting blei endra ({ $error }).

core-move-take-announcement = { $relay } tok ikkje imot varselet ({ $error })

core-move-updating-community-list = Oppdaterer lista over fellesskapa dine

core-channel-join-calls-channel = Du kan ikkje bli med i samtalar i denne kanalen

core-channel-only-channel-writers-post = Berre dei som har skriveløyve i denne kanalen, kan legge ut noko her

core-crypto-account-changed-before-write = Kontoen blei bytt før dette blei lagra, og nøkkelen er ikkje lenger låst opp

core-crypto-decryption-failed-wrong-key = Dekrypteringa feila (feil nøkkel eller øydelagde data)

core-crypto-account-key-derivation-from = Kontoen er sikra med ein nyare versjon av Vector. Oppdater for å låse han opp.

core-crypto-account-key-derivation-record = Opplysningane som trengst for å låse opp denne kontoen, er skadde

core-crypto-account-encryption-changed-while = Krypteringa av kontoen blei endra under opplåsinga. Skriv inn PIN-koden på nytt.

core-crypto-incorrect-password = Feil passord

core-crypto-encryption-failed = Krypteringa feila: { $error }

core-crypto-file-too-large-encrypt = Fila er for stor til å krypterast som eitt vedlegg (over 64 GiB)

core-crypto-refusing-download-name-outside = Nedlastinga blei stoppa: Filnamnet peikar utanfor nedlastingsmappa

core-crypto-file-changed-while-being = Fila blei endra medan ho blei send. Legg henne ved på nytt for å sende henne.

core-delete-account-changed-before-deletion = Kontoen blei bytt før slettinga var signert

core-emoji-pack-not-found-any = Fann ikkje pakken på noko relé

core-emoji-equip-most-packs-remove = Du kan ha høgst { $max } pakkar i bruk. Fjern ein for å legge til ein annan.

core-emoji-pack-hold-most-emojis = Ein pakke kan ha høgst { $max } emojiar.

core-emoji-cannot-delete-pack-own = Du kan ikkje slette ein pakke som ikkje er din

core-emoji-account-swapped-during-reorder = Kontoen blei bytt under sorteringa – avbroten

core-send-too-large-send-once = For stor til å sende: { $size } etter kryptering, og reléa tek imot høgst 64 KB

core-send-read-file = Fekk ikkje lese fila: { $error }

core-send-upload-failed = Opplastinga feila:

core-send-upload-failed-error = Opplastinga feila: { $error }

core-send-no-relay-accepted-message = Ingen relé tok imot meldinga.

core-send-failed-send-dm-after = Direktemeldinga blei ikkje send etter { $max } forsøk (ingen relé tok imot henne)

core-send-invalid-npub = Ugyldig npub: { $error }

core-i2p-service-port-i2p-sam = Tenesta på port { $port } er ikkje ei SAM-bru for I2P.

core-i2p-sam-port = SAM { $version } på port { $port }

core-i2p-not-answering = Svarar ikkje

core-i2p-building = Byggjer… { $seconds } s

core-i2p-off-i2p-only = Av (berre I2P)

core-i2p-no-outproxy-answering = Ingen utgangsproxy svarar

core-i2p-through = Via { $name }

core-i2p-not-used-yet = Ikkje brukt enno

core-i2p-reach-i2p-router-127 = Får ikkje kontakt med I2P-ruteren din på 127.0.0.1:{ $port }.

core-i2p-router-open-session = Ruteren din klarte ikkje å opne ei økt: { $error }

core-i2p-lost-i2p-session-reconnecting = I2P-økta blei broten. Koplar til på nytt.

core-i2p-refused-port = Avviste port { $port } ({ $code })

core-i2p-busy = Oppteken ({ $code })

core-i2p-router-closed-session = Ruteren avslutta økta

core-i2p-router-closed-connection = Ruteren lukka tilkoplinga

core-i2p-no-router-answered-port = Ingen ruter svarte på port { $port }

core-i2p-found-router-sam = Fann ein ruter. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Ingen ruter svarte på denne porten.

core-i2p-port-sam-bridge = Denne porten er ikkje ei SAM-bru.

core-i2p-router-asks-sam-username = Ruteren din spør etter brukarnamn og passord for SAM.

core-i2p-router-turned-down-sam = Ruteren din godtok ikkje brukarnamnet eller passordet for SAM.

core-i2p-router-sam-too-old = SAM-versjonen i ruteren din er for gammal. Vector treng 3.2 eller nyare.

core-i2p-router-speaks-sam-vector = Ruteren din bruker SAM { $version }. Vector treng 3.2 eller nyare.

core-i2p-looking = Leitar…

core-i2p-tunnels = Tunnelar

core-i2p-ready = Klar

core-i2p-waiting = Ventar…

core-image-svg-images-supported-use = Du kan ikkje bruke SVG-bilete. Bruk PNG, JPEG, GIF eller WebP.

core-image-not-image-vector-read = Ikkje eit bilete Vector kan lese (PNG, JPEG, GIF eller WebP)

core-image-read-strip-metadata = Fekk ikkje lese biletet ({ $format }) for å fjerne metadata

core-image-x-too-many-pixels = Dette biletet er { $width }x{ $height }: for mange pikslar til å kode om

core-image-brought-under-kb = Får ikkje dette biletet ned under { $size } KB

core-image-gif-declares-x-canvas = Denne GIF-en oppgir storleiken { $width }x{ $height }. Grensa er 4096x4096.

core-inbox-i2p-only-their-inbox = «Berre I2P» er på, så innboksreléa til mottakaren er slått av.

core-inbox-their-inbox-relays-only = Innboksreléa til mottakaren kan berre nåast via { $network }.

core-inbox-none-their-inbox-relays = Ingen av innboksreléa til mottakaren kan nåast på dette nettverket.

core-inbox-i2p-only-vector-find = «Berre I2P» er på, så Vector kan ikkje finne innboksreléa til mottakaren.

core-inbox-vector-find-their-inbox = Vector finn ikkje innboksreléa til mottakaren på dette nettverket.

core-app-dms-no-per-message = Du kan ikkje setje utløpstid for enkeltmeldingar i direktemeldingar

core-app-only-own-author-withdraw = Berre den som la til reaksjonen, kan ta han bort

core-app-empty-image-file = Biletfila er tom

core-app-no-blossom-servers-configured = Ingen Blossom-tenarar er sette opp

core-app-not-vector-invite-link = Ikkje ei invitasjonslenkje til Vector

core-app-community-been-dissolved-invite = Dette fellesskapet er oppløyst – invitasjonen er fjerna

core-app-npub-hex-pubkey = { $bot } er ikkje ein npub eller ein offentleg nøkkel i hex

core-app-empty-file = Fila er tom

core-app-community-been-dissolved = Dette fellesskapet er oppløyst

core-app-reacted-message-not-found = Fann ikkje meldinga det blei reagert på

core-app-message-not-found-already = Fann ikkje meldinga (er ho alt sletta?)

core-app-no-such-channel-community = Kanalen finst ikkje i dette fellesskapet

core-app-private-channel-no-key = Denne private kanalen har ingen nøkkel enno (ventar på ny nøkkel)

core-app-moderation-tools-require-concord = Modereringsverktøya krev eit Concord v2-fellesskap

core-app-policies-require-concord-v2 = Regelsett krev eit Concord v2-fellesskap

core-app-policy-exceeds-maximum-document = Regelsettet er større enn det som er tillate

core-app-none-relays-answered = Ingen av reléa dine svarte

core-app-founding-requires-concord-v2 = Byte av alle nøklane krev eit Concord v2-fellesskap

core-app-kicking-requires-concord-v2 = Utkasting krev eit Concord v2-fellesskap

core-app-pins-only-available-concord = Festing er berre tilgjengeleg i Concord v2-fellesskap

core-app-message-not-pinned = Den meldinga er ikkje festa

core-app-pin-carries-no-attachment = Den festa meldinga har ikkje noko vedlegg

core-app-roles-need-concord-v2 = Roller krev eit Concord v2-fellesskap

core-app-new-roles-channel-access = Med dei nye rollene set du tilgangen på sjølve kanalen

core-app-needs-concord-v2-community = Dette krev eit Concord v2-fellesskap

core-app-rescuing-requires-concord-v2 = For å hente tilbake medlemer trengst eit Concord v2-fellesskap

core-app-community-image-url-refused = Biletadressa til fellesskapet blei avvist: { $error }

core-app-community-image-too-large = Biletet til fellesskapet er for stort

core-app-community-image-failed-integrity = Biletet til fellesskapet er skadd eller endra

core-app-relay-address = { $relay } er ikkje ei reléadresse

core-app-voice-relay-https-address = { $relay }: Eit talerelé må ha ei https://-adresse

core-app-most-voice-relays = Høgst { $max } talerelé

core-app-join-leave-messages-go = Meldingar om kven som blir med og forlèt fellesskapet, må gå til ein chattekanal

core-app-new-members-start-public = Nye medlemer må starte i ein open tekst- eller forumkanal

core-app-send-uncompressed-share = { $error }. Send utan komprimering for å dele som det er.

core-app-invalid-nsec = Ugyldig nsec: { $error }

core-media-file-changed-while-being = Fila blei endra medan ho blei flytta inn

core-media-keep-file = Fekk ikkje teke vare på fila: { $error }

core-net-only-http-urls-allowed = Berre HTTP- og HTTPS-adresser er tillatne

core-net-private-internal-ip-addresses = Private og interne IP-adresser er ikkje tillatne

core-net-local-hostnames-not-allowed = Lokale vertsnamn er ikkje tillatne

core-net-vector-open-local-proxy = Vector klarte ikkje å opne den lokale proxyen sin.

core-net-network-changed = Nettverket blei endra.

core-embed-not-post-article-video = Viser ikkje til eit innlegg, ein artikkel eller ein video

core-embed-not-found-any-relay = Ikkje funne på noko relé

core-embed-repost-say-what-reposted = Denne delinga seier ikkje kva som er delt vidare

core-embed-reposted-post-wasn-found = Fann ikkje innlegget som blei delt vidare

core-embed-unsupported-nostr-event-kind = Nostr-hendinga er ikkje støtta (type { $kind })

core-notify-sent-message = Sende ei melding

core-notify-sent-you-a-message = Sende deg ei melding

core-notify-new-message = Ny melding

core-notify-received-message = Du har fått ei melding

core-pins-pin-up-chats-unpin = Du kan feste opptil { $max } chattar – løys ein først

core-pins-chat-not-pinned = Den chatten er ikkje festa

core-profile-relays-one-vector-read = Vector kan ikkje lese versjonen av profilen din som ligg på reléa, så han blei ikkje endra

core-profile-find-profile-relays = Fann ikkje profilen din på reléa dine

core-profile-read-profile-from-relays = Fekk ikkje lese profilen din frå reléa dine

core-rail-arranged-newer-version-vector = Denne fellesskapslinja er sortert i ein nyare versjon av Vector

core-rail-holds-most-folders = Fellesskapslinja kan ha høgst { $max } mapper

core-rail-no-such-folder = Mappa finst ikkje

core-rail-no-such-row = Rada finst ikkje

core-rail-no-such-community = Fellesskapet finst ikkje

core-download-file-exceeds-maximum-download = Fila er større enn grensa for nedlasting

core-download-cancelled = Nedlastinga er avbroten

core-download-failed-prepare-download = Fekk ikkje gjort klar nedlastinga

core-download-failed-save-download = Fekk ikkje lagra nedlastinga

core-expiry-message-already-expired = Den meldinga har alt gått ut

core-signer-network-changed-try-again = Nettverket blei endra. Prøv igjen.

core-signer-connected-yet = Signeringsappen din er ikkje kopla til enno.

core-signer-invalid-bunker-url = Ugyldig bunker-adresse: { $error }

core-start-pinned = Dette kan ikkje festast

core-start-pins-were-arranged-newer = Festa element er sorterte i ein nyare versjon av Vector. Oppdater for å endre dei.

core-start-holds-up-pins = Hovudmenyen har plass til { $max } festa element

core-sync-archive-full-chats = Arkivet er fullt ({ $max } chattar)

core-sync-still-syncing-settings-try = Innstillingane dine blir framleis synkroniserte. Prøv igjen om litt.

core-sync-list-full-would-no = Denne lista er full: Ho har ikkje plass til meir i synkroniseringa

core-tor-exit-timed-out-reaching = Tor-utgangen fekk ikkje svar frå denne tenaren i tide.

core-tor-timed-out-building-path = Tor brukte for lang tid på å finne ein veg. Prøv igjen.

core-tor-server-refused-connection-from = Denne tenaren avviste tilkoplinga frå Tor.

core-tor-no-tor-exit-allows = Ingen Tor-utgangar tillèt denne porten.

core-tor-exit-find-server = Tor-utgangen fann ikkje denne tenaren.

core-tor-exit-reach-server = Tor-utgangen fekk ikkje kontakt med denne tenaren.

core-tor-server-closed-connection = Denne tenaren lukka tilkoplinga.

core-tor-relays-busy-try-again = Tor-reléa har mykje å gjere. Prøv igjen.

core-tor-onion-service-found = Finn ikkje denne onion-tenesta.

core-tor-onion-service-online-right = Denne onion-tenesta er ikkje på nett akkurat no.

core-tor-reach-onion-service = Fekk ikkje kontakt med denne onion-tenesta.

core-tor-onion-service-answered-incorrectly = Denne onion-tenesta svarte feil.

core-tor-onion-service-needs-key = Denne onion-tenesta krev ein nøkkel som Vector ikkje har.

core-tor-onion-address-valid = Den onion-adressa er ikkje gyldig.

core-tor-reach-server = Tor fekk ikkje kontakt med denne tenaren.

core-tor-needs-data-directories = Tor treng datamappene sine.

core-tor-timed-out-after = Tor svarte ikkje innan { $seconds } s.

core-tor-closed-connection = Tor lukka tilkoplinga.

core-tor-program-port-tor = Programmet på denne porten er ikkje Tor.

core-tor-refused-vector-connection = Tor avviste tilkoplinga frå Vector.

core-tor-answered-incorrectly = Tor svarte feil.

core-tor-exit-policy-refused-connection = Reglane til Tor-utgangen tillèt ikkje denne tilkoplinga.

core-tor-exit-reach-server-network = Tor-utgangen fekk ikkje kontakt med nettverket til denne tenaren.

core-tor-onion-service-descriptor-invalid = Opplysningane om denne onion-tenesta er ugyldige.

core-tor-waiting-tor-port-open = Ventar på Tor på port { $port }. Opne Tor Browser eller start tor.

core-tor-waiting-tor-open-tor = Ventar på Tor. Opne Tor Browser eller start tor.

core-tor-vector-built-without-tor = Denne Vector-versjonen er bygd utan funksjonen `tor`.

core-tor-install-via-brew-install = Installer med `brew install obfs4proxy`.

core-tor-install-via-apt-install = Installer med `apt install obfs4proxy` (eller pakkehandteraren i distribusjonen din).

core-tor-download-obfs4proxy-exe-from = Last ned `obfs4proxy.exe` frå torproject.org og legg fila til i PATH.

core-tor-obfs4-supported-android-yet = Obfs4 er ikkje støtta på Android enno.

core-tor-install-obfs4proxy-platform-add = Installer `obfs4proxy` for plattforma di og legg programmet til i PATH.

core-tor-obfs4-bridges-configured-but = Obfs4-bruer er sette opp, men `obfs4proxy` (eller `lyrebird`) blei ikkje funne. { $hint }

core-tor-not-running = Tor køyrer ikkje

core-transfer-code-look-right-number = Den koden ser ikkje rett ut. Han er eit tal og tre ord, som 7-orbit-lemon-stage.

core-transfer-one-code-words-check = «{ $word }» er ikkje eitt av kodeorda. Sjekk skrivemåten.

core-transfer-account-no-key-device = Denne kontoen har ingen nøkkel på denne eininga som kan flyttast

core-transfer-newer-transfer-replaced-one = Ei nyare overføring har teke over for denne

core-transfer-no-transfer-running = Inga overføring er i gang

core-transfer-codes-match-check-code = Kodane stemde ikkje overeins. Sjekk koden og prøv igjen.

core-transfer-another-device-tried-use = Ei anna eining prøvde å bruke denne koden, så overføringa blei stoppa. Start på nytt med ein ny kode.

core-transfer-both-devices-signed-new = Begge einingane er logga inn. Vel «Logg inn med ei anna eining» på innloggingsskjermen på den nye eininga.

core-transfer-neither-device-signed-signed = Ingen av einingane er logga inn. Opne Innstillingar på eininga der du er logga inn, og vel «Logg inn på ei anna eining».

core-transfer-other-device-running-different = Den andre eininga har ein annan versjon av Vector. Oppdater begge og prøv igjen.

core-transfer-declined-other-device = Overføringa blei avvist på den andre eininga di.

core-transfer-account-arrive-intact-nothing = Kontoen kom ikkje fram uskadd, så ingenting blei lagra. Prøv igjen.

core-transfer-number-entered-wrong-too = Talet blei skrive feil for mange gonger. Start på nytt.

core-transfer-something-went-wrong-between = Noko gjekk gale mellom einingane. Prøv igjen.

core-transfer-both-devices-same-side = Begge einingane er på same side av overføringa. Den eine må vere logga inn, og den andre må vere ny.

core-transfer-the-number-was-entered-wrong-too = Talet blei skrive feil for mange gonger på den andre eininga di. Start på nytt.

core-transfer-other-device-stopped-waiting = Den andre eininga di slutta å vente. Start på nytt.

core-transfer-cancelled-other-device = Overføringa blei avbroten på den andre eininga di.

core-transfer-lost-connection-relays-check = Mista kontakten med reléa. Sjekk at du har nett, og at klokka på eininga går rett.

core-transfer-nothing-happened-while-transfer = Ingenting skjedde på ei stund, så overføringa blei stoppa. Start på nytt når du er klar.

core-transfer-code-expired-start-again = Koden har gått ut. Start på nytt for å få ein ny.

core-transfer-reach-relays-check-connection = Fekk ikkje kontakt med reléa. Sjekk nettilkoplinga og prøv igjen.

core-network-valid-server-address = Det er ikkje ei gyldig tenaradresse.

core-network-enter-b32-i2p-address = Skriv inn ei .b32.i2p-adresse.

core-network-enter-onion-address = Skriv inn ei .onion-adresse.

core-network-addresses-supported-yet = Adresser av typen { $kind } er ikkje støtta enno.

core-network-already-running = Eit nettverk er alt i gang.

core-network-add-up-8-outproxies = Du kan legge til opptil 8 utgangsproxyar.

core-network-enter-name-up-32 = Skriv inn eit namn på opptil 32 teikn.

core-network-enter-b32-i2p-i2p = Skriv inn ei .b32.i2p- eller .i2p-adresse.

core-network-outproxy-already-list = Denne utgangsproxyen står alt i lista.

core-network-keep-one-outproxy-turn = Ha minst éin utgangsproxy på, eller slå på «Berre I2P».

core-network-save-applies-until-vector = Fekk ikkje lagra dette. Det gjeld til Vector startar på nytt.


core-network-vector-still-connecting = Vector koplar framleis til.

core-network-still-connecting = { $network } koplar framleis til.

core-network-cant-reach-tor = Får ikkje kontakt med Tor på 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Dette I2P-namnet står ikkje i adresseboka til ruteren din. Bruk .b32.i2p-adressa.

core-network-i2p-address-online-right = Denne I2P-adressa er ikkje på nett akkurat no.

core-network-outproxy-reach-server = Utgangsproxyen { $name } fekk ikkje kontakt med denne tenaren.

core-network-no-outproxy-here-allows = Ingen utgangsproxy her tillèt port { $port }.

core-network-timed-out = Det tok for lang tid.

core-network-use-wss-ws-i2p = Bruk wss://, eller ws:// for ei .i2p- eller .onion-adresse.

core-network-relay-url-must-include = Reléadressa må ha eit tenarnamn

core-network-server-only-reachable-over = Denne tenaren kan berre nåast via { $network }.

core-network-vector-reach-addresses-yet = Vector kan ikkje nå { $network }-adresser enno.

core-network-i2p-only-server-off = «Berre I2P» er på, så denne tenaren er slått av.

core-network-i2p-reach-bare-ip = I2P kan ikkje nå ei rein IP-adresse.

core-network-local-addresses-reachable-over = Lokale adresser kan ikkje nåast via I2P.

core-network-blocked = Blokkert: { $detail }

core-network-inside = Inne i { $network }

core-network-through-onion-address = Via onion-adressa
core-network-through-i2p-address = Via I2P-adressa

core-network-through-tor = Via Tor

core-network-through-outproxy = Via utgangsproxyen { $name }

core-network-through-an-outproxy = Via ein utgangsproxy

core-network-build-include = Denne utgåva har ikkje med { $network }.

core-network-look-up-i2p-only = Kan ikkje slå opp adressa når «Berre I2P» er på.

core-network-relay-no-onion-address = Dette reléet har ikkje oppgitt noka onion-adresse.
core-network-relay-no-i2p-address = Dette reléet har ikkje oppgitt noka I2P-adresse.

core-network-relay-onion-address = Dette reléet har oppgitt ei onion-adresse.
core-network-relay-i2p-address = Dette reléet har oppgitt ei I2P-adresse.

core-network-checked-serves = Kontrollert. Adressa høyrer til { $host }.

core-network-address-serve-vector-use = Denne adressa høyrer ikkje til { $host }, så Vector bruker henne ikkje.

core-network-connect-check-address = Kople til { $network } for å kontrollere denne adressa.

core-network-server-no-onion-address = Denne tenaren har inga onion-adresse enno.
core-network-server-no-i2p-address = Denne tenaren har inga I2P-adresse enno.

core-network-cancelled = Avbrote.

core-wallpaper-image-too-large-mb = Biletet er for stort ({ $size } MB). Bakgrunnar kan vere på høgst { $max } MB.

core-wallpaper-wallpapers-must-image-files = Bakgrunnen må vere ei biletfil.

core-wallpaper-svg-too-complex-use = Den SVG-fila er for komplisert til å brukast som bakgrunn.

core-wallpaper-no-wallpaper-preview-publish = Det finst inga førehandsvising å legge ut. Vel eit bilete først.

core-wallpaper-upload-failed = Opplastinga av bakgrunnen feila: { $error }

core-wallpaper-send-wallpaper-check-relays = Fekk ikkje sendt bakgrunnen. Sjekk at reléa du og kontakten din har felles, er på nett, og prøv igjen. ({ $error }).

core-wallpaper-download-failed = Nedlastinga av bakgrunnen feila: { $error }

core-wallpaper-remove-wallpaper-check-relays = Fekk ikkje fjerna bakgrunnen. Sjekk at reléa du og kontakten din har felles, er på nett, og prøv igjen. ({ $error }).

core-permission-read-clipboard = Lese utklippstavla

core-permission-write-clipboard = Skrive til utklippstavla

core-permission-autoplay-media = Automatisk avspeling

core-permission-screen-capture = Skjermopptak

core-permission-midi-devices = MIDI-einingar

core-permission-keep-screen = Halde skjermen på

core-permission-speaker-selection = Val av høgtalar

core-permission-light-sensor = Lyssensor

core-permission-access-microphone-voice-chat = Bruke mikrofonen til talechat eller opptak

core-permission-access-camera-video-calls = Bruke kameraet til videosamtalar eller bilete

core-permission-access-device-location = Sjå kvar eininga er

core-permission-read-text-from-clipboard = Lese tekst frå utklippstavla

core-permission-copy-text-clipboard = Kopiere tekst til utklippstavla

core-permission-enter-fullscreen-mode = Bruke fullskjerm

core-permission-automatically-play-audio-video = Spele av lyd og video automatisk

core-permission-capture-screen-window = Ta opp skjermen eller eit vindauge

core-permission-connect-midi-instruments-controllers = Kople til MIDI-instrument og -kontrollarar

core-permission-play-video-floating-window = Spele av video i eit flytande vindauge

core-permission-prevent-screen-from-sleeping = Hindre at skjermen slår seg av

core-permission-choose-which-speaker-use = Velje kva for ein høgtalar lyden skal kome frå

core-permission-detect-device-acceleration-movement = Registrere akselerasjon og rørsle

core-permission-detect-device-rotation-orientation = Registrere rotasjon og retning

core-permission-access-compass-magnetic-field = Bruke kompasset og data om magnetfelt

core-permission-detect-ambient-light-levels = Måle lyset rundt eininga

core-permission-connect-bluetooth-devices = Kople til Bluetooth-einingar

core-permission-camera = Kamera

core-permission-location = Posisjon

core-permission-fullscreen = Fullskjerm

core-permission-accelerometer = Akselerometer

core-permission-gyroscope = Gyroskop

core-permission-magnetometer = Magnetometer

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Ei oppføring kan ikkje få ny app-ID

core-miniapp-only-publisher-edit-listing = Berre utgivaren kan redigere denne oppføringa

core-miniapp-realtime-unavailable = Sanntid er ikkje tilgjengeleg: { $error }

core-miniapp-not-community-channel = Ikkje ein kanal i eit fellesskap

core-miniapp-invalid-mini-app = Ugyldig miniapp: { $error }

core-miniapp-invalid-manifest-too-large = Ugyldig manifest: for stort

core-miniapp-invalid-manifest = Ugyldig manifest: { $error }

core-search-prepare-failed = Fekk ikkje gjort klar søket: { $error }

core-search-query-failed = Søket feila: { $error }
core-signer-not-answering = Signeringsappen svarer ikkje. Sjekk at han er open og pålogga.
core-signer-undecided = Signeringsappen fekk ikkje svar i tide. Godkjenn førespurnaden der, og prøv igjen.
core-signer-relays-unreachable = Får ikkje kontakt med nokon av reléa til signeringsappen. Sjekk tilkoplinga di.
core-signer-declined = Signeringsappen avslo dette.
core-signer-dismissed = Signeringsappen blei lukka før han rakk å svare.
core-signer-needs-foreground = Signeringsappen treng godkjenninga di. Opne Vector og prøv igjen.
core-signer-missing = Signeringsappen er ikkje installert lenger. Installer han på nytt og prøv igjen.
