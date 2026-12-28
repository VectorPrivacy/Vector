### nb: machine-drafted, awaiting review by native speakers.
core-upload-stalled-accepted-nothing-bytes = Opplastingen stoppet opp: { $server } tok ikke imot noe på { $seconds } s ({ $sent } av { $total } byte sendt)
core-upload-stalled-received-all-bytes = Opplastingen stoppet opp: { $server } fikk alle { $total } byte, men svarte ikke innen { $seconds } s
core-upload-request-failed = Kunne ikke starte opplastingen: { $error }
core-upload-no-upload-attempts-were = Opplastingen ble aldri forsøkt
core-upload-accepted-upload-but-blob = { $server } tok imot opplastingen, men filen kan ikke hentes igjen
core-upload-no-media-server-configured = Ingen medieserver er satt opp.
core-upload-accept-files = { $host } tar ikke imot { $kind }-filer.
core-upload-refused-files-before = { $host } har avvist filer på { $size } tidligere.
core-upload-today-upload-allowance-used = Du har brukt opp dagens opplastingskvote på { $limit } hos { $host } ({ $used } lastet opp så langt). Den nullstilles ved midnatt UTC.
core-upload-today-s-upload-allowance-on-is = Du har brukt opp dagens opplastingskvote hos { $host }. Den nullstilles ved midnatt UTC.
core-upload-storage-full-delete-some = Lagringsplassen din hos { $host } er full ({ $used } av { $limit }). Slett noen filer der, eller bruk en annen server.
core-upload-storage-full = Lagringsplassen din hos { $host } er full.
core-upload-allows-files-up-account = { $host } tillater filer på opptil { $limit } for kontoen din.
core-upload-accept-file-large = { $host } tar ikke imot en så stor fil.
core-upload-accept-kind-file = { $host } tar ikke imot denne typen filer.
core-upload-only-takes-uploads-from = { $host } tar bare imot opplastinger fra Vector-kontoer den kjenner igjen. { $detail }
core-upload-rate-limiting-try-again = { $host } bremser deg fordi det har gått for fort. Prøv igjen om { $seconds } s.
core-upload-is-rate-limiting-you-try-again = { $host } bremser deg fordi det har gått for fort. Prøv igjen om litt.
core-upload-out-space = { $host } har ikke mer plass.
core-upload-blocked-file = { $host } har blokkert denne filen.
core-upload-vector-checking-time-relays = Vector sjekker klokkeslettet med reléene dine. Prøv igjen om et øyeblikk.
core-upload-turn-decentralised-clock-settings = Slå på Desentralisert klokke i innstillingene, eller sett klokken på denne enheten til å oppdatere seg automatisk.
core-upload-rejected-upload-signature-timestamp = { $host } avviste tidsstempelet i opplastingssignaturen. Klokken på denne enheten går kanskje feil.
core-upload-rejected-upload-authorization = { $host } ga ikke tillatelse til opplastingen ({ $detail }).
core-upload-hit-internal-error = Det oppstod en intern feil hos { $host }.
core-upload-refused-vector-upload-signature = { $host } avviste opplastingssignaturen fra Vector ({ $detail }).
core-upload-having-trouble-http = { $host } har problemer (HTTP { $status }).
core-upload-request-failed-short = Kunne ikke starte opplastingen
core-upload-cancelled = Opplastingen ble avbrutt
core-upload-stalled = Opplastingen stoppet opp
core-upload-stopped-accepting-file-mid = { $host } sluttet å ta imot filen midtveis.
core-upload-could-not-reached = Fikk ikke kontakt med { $host }.
core-upload-altered-file-instead-storing = { $host } endret filen i stedet for å lagre den.
core-upload-no-media-server-is-configured-add = Ingen medieserver er satt opp. Legg til en i Innstillinger → Nettverk.
core-upload-no-media-server-accepted = Ingen medieservere tok imot filen:
core-upload-i2p-only-media-servers = «Bare I2P» er på, så medieserverne dine er av.
core-upload-take-uploads-from-account = { $host } tar ikke imot opplastinger fra denne kontoen.
core-upload-allows-files-up = { $host } tillater filer på opptil { $bytes }.
core-upload-invalid-server-url = Ugyldig server-URL: { $error }
core-upload-clock-slow = { $host } sier at klokken på denne enheten går omtrent { $span } for sakte. { $hint }
core-upload-clock-fast = { $host } sier at klokken på denne enheten går omtrent { $span } for fort. { $hint }
core-span-seconds = { $count ->
    [one] { $count } sekund
   *[other] { $count } sekunder
}
core-span-minutes = { $count ->
    [one] { $count } minutt
   *[other] { $count } minutter
}
core-span-hours = { $count ->
    [one] { $count } time
   *[other] { $count } timer
}
core-span-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dager
}

core-media-server-url-cannot-empty = URL-en kan ikke være tom
core-media-server-url-must-use-https = URL-en må begynne med https:// eller http://
core-media-server-url-must-include-host = URL-en må inneholde et vertsnavn
core-media-server-invalid-url = Ugyldig URL: { $error }

core-reaction-message-reached-reaction-limit = Denne meldingen har nådd grensen for reaksjoner
core-reaction-used-all-new-reactions = Du har brukt opp de nye reaksjonene dine på denne meldingen

core-call-calls-not-available = Anrop er ikke tilgjengelig
core-call-voice-available-platform-yet = Taleanrop er ikke tilgjengelig på denne plattformen ennå
core-call-not-available-platform = Ikke tilgjengelig på denne plattformen
core-call-not-valid-npub = Ikke en gyldig npub
core-call-leave-voice-channel-first = Forlat talekanalen først
core-call-already-call = Allerede i et anrop
core-call-no-incoming-call-accept = Ingen innkommende anrop å svare på
core-call-no-call = Ikke noe anrop
core-call-they-cannot-receive-video = Den andre kan ikke ta imot video
core-call-their-vector-cannot-play = Den andre har en Vector-versjon som ikke kan spille av videoen din. En nyere versjon kan det.
core-call-screen-recording-off-vector = Vector har ikke tilgang til skjermopptak i Systeminnstillinger

core-voice-not-call = Ikke i dette anropet
core-voice-unavailable = Lyden er ikke tilgjengelig: { $error }
core-voice-end-call-first = Avslutt anropet du er i, først
core-voice-channel = Det er ikke en talekanal
core-voice-channel-key-hasn-arrived = Nøkkelen til denne kanalen har ikke kommet ennå
core-voice-connect-channel = Du kan ikke koble til denne kanalen
core-voice-share-video-channel = Du kan ikke dele video i denne kanalen
core-voice-not-in-that-call = Ikke i det anropet
core-voice-moderator-muted-call = En moderator dempet deg i dette anropet
core-voice-moderator-deafened-call = En moderator slo av lyden for deg i dette anropet
core-voice-video-ready-call-yet = Video er ikke klar i dette anropet ennå
core-voice-they-share-video-here = Personen kan ikke dele video her
core-voice-no-such-channel = Fant ikke kanalen

core-preset-one-message = { $count ->
    [one] { $count } treff
   *[other] { $count } treff
} i én melding
core-preset-window = { $count ->
    [one] { $count } treff
   *[other] { $count } treff
} i tidsrommet
core-preset-trips = Utløses ved { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } ord
   *[other] { $count } ord
} på listen. Bare hele ord gir treff, med mindre du setter dem mellom *.
core-preset-link-domains = Lenkedomener
core-preset-blocked-subdomains-included = Blokkerer { $count ->
    [one] { $count } domene
   *[other] { $count } domener
}, også underdomener.
core-preset-same-message-repeated = Samme melding om igjen
core-preset-one-account-posting-same = Én konto skriver det samme om og om igjen innen { $minutes ->
    [one] { $minutes } minutt
   *[other] { $minutes } minutter
}. Store og små bokstaver, tegnsetting og tall ignoreres, så det hjelper ikke å endre på dem.
core-preset-one-account-posting-the-same-thing = Én konto skriver det samme om og om igjen. Store og små bokstaver, tegnsetting og tall ignoreres, så det hjelper ikke å endre på dem.
core-preset-posting-too-fast = Skriver for fort
core-preset-one-account-messages-counted = Meldinger fra én konto i løpet av { $seconds ->
    [one] { $seconds } sekund
   *[other] { $seconds } sekunder
}, uansett innhold.
core-preset-mass-tagging = Massetagging
core-preset-how-many-distinct-people = Hvor mange FORSKJELLIGE personer én melding tagger. Den samme personen telles bare én gang.
core-preset-many-accounts-one-line = Mange kontoer, samme tekst
core-preset-more-separate-accounts-posting = { $count } eller flere kontoer skriver det samme samtidig. Slik ser et raid ut.
core-preset-join-flood = Mange nye på én gang
core-preset-more-joins-within-minutes = { $count } eller flere blir med innen { $minutes ->
    [one] { $minutes } minutt
   *[other] { $minutes } minutter
}.
core-preset-new-account = Ny konto
core-preset-joined-less-than-hours = Ble med for mindre enn { $hours ->
    [one] { $hours } time
   *[other] { $hours } timer
} siden.
core-preset-barely-posted = Har knapt skrevet noe
core-preset-posted-most = Har ikke skrevet mer enn { $count ->
    [one] { $count } melding
   *[other] { $count } meldinger
}.
core-preset-someone-posts-word-from = Noen skriver et ord på listen din.
core-preset-words-catch = Ord som skal fanges
core-preset-one-per-line-use = Ett per linje. Skriv *ord* for å fange det inne i lengre ord også.
core-preset-someone-posts-link-domain = Noen legger ut en lenke til et domene på listen din.
core-preset-domains-block = Domener som skal blokkeres
core-preset-one-per-line-matches = Ett per linje. Gjelder domenet og alle underdomener.
core-preset-one-account-posting-same-thing-over-over = Én konto skriver det samme om og om igjen innen en halvtime. Store og små bokstaver, tegnsetting og tall ignoreres, så det hjelper ikke å endre på dem.
core-preset-one-message-naming-crowd = Én melding som tagger en hel gjeng. Vi teller forskjellige personer, så tjue tagginger av samme person er bare én – plagsomt, men ikke et raid.
core-preset-one-account-posting-faster = Én konto skriver raskere enn noe menneske klarer, uansett innhold. Fanger spammere som varierer teksten akkurat nok til at den ser ny ut hver gang.
core-preset-over-how-many-seconds = Over hvor mange sekunder
core-preset-span-counts-within-10 = Tidsrommet det telles over. 10 fanger et kort utbrudd, 60 fanger en vedvarende flom.
core-preset-separate-accounts-posting-same = Forskjellige kontoer skriver det samme samtidig. Slik ser et raid ut.
core-preset-vector-defaults = Vectors standardregler
core-preset-raid-detection-running-here = Oppdager raid, og kjører allerede her. Åpne for å lese alle reglene, eller lagre din egen versjon.
core-preset-swarm-fresh-accounts-posting = En sverm av nye kontoer som skriver det samme
core-preset-built-anti-raid-policy = Et innebygd regelsett mot raid: Det oppdager raid tidlig og varsler deg med en liste over mistenkte, så du kan ta affære raskt.
core-preset-what-these-rules-do = Hva disse reglene gjør
core-preset-every-rule-runs-here = Alle reglene som kjører her, i rekkefølge.
core-preset-how-much-takes-trip = Hvor mye som skal til for å utløse en regel, og hvor sikkert resultatet er.
core-preset-scam-links = Svindellenker
core-preset-blocks-link-shorteners-redirectors = Blokkerer lenkeforkortere og omdirigeringer som svindlere gjemmer seg bak.
core-preset-claim-airdrop-bit-ly = Hent airdropen din på bit.ly/…
core-preset-only-catches-shorteners-bundled = Fanger bare forkorterne på den medfølgende listen, pluss domenene du legger til.
core-preset-also-block-these-domains = Blokker også disse domenene
core-preset-one-per-line-bundled = Ett per linje. Den medfølgende listen over forkortere er alltid med.
core-preset-never-flag-these-domains = Flagg aldri disse domenene
core-preset-own-links-docs-anything = Dine egne lenker, dokumenter og alt annet du stoler på.
core-preset-no-spam = Ingen spam
core-preset-same-message-over-over = Den samme meldingen om og om igjen, fra én konto eller flere.
core-preset-same-pitch-twelve-times = Den samme reklamen tolv ganger
core-preset-counts-shapes-not-words = Ser på mønsteret, ikke ordene: Det hjelper ikke spammere å endre store bokstaver, tegnsetting eller tall.
core-preset-word-filter = Ordfilter
core-preset-any-list-words-choose = Din egen liste med ord, med unntak for enkelte kanaler.
core-preset-spoilers-slurs-scam-phrase = Spoilere, skjellsord eller en typisk svindelfrase
core-preset-whole-words-default-filtering = Bare hele ord som standard, så «art» treffer ikke «start».
core-preset-allowed-these-channels = Tillatt i disse kanalene
core-preset-filter-ignores-these-channels = Filteret ignorerer disse kanalene helt.
core-preset-mass-tagging-name = Massetagging
core-preset-one-message-names-crowd = Én melding som tagger en hel gjeng i stedet for én person.
core-preset-post-tagging-twelve-people = Et innlegg som tagger tolv personer på én gang
core-preset-counts-distinct-people-per = Teller forskjellige personer per melding: Å tagge én person tjue ganger regnes som én.
core-preset-announcement-channels-where-tagging = Kunngjøringskanaler der hele poenget er å tagge alle.
core-preset-rate-limit = Fartsgrense
core-preset-too-many-messages-too = For mange meldinger på kort tid fra én konto, uansett innhold.
core-preset-twelve-messages-ten-seconds = Tolv meldinger på ti sekunder
core-preset-counts-messages-not-content = Teller meldinger, ikke innhold: En som skriver fort i en livlig kanal, kan utløse den, så se forhåndsvisningen før du slår den på.
core-preset-start-from-scratch = Start fra bunnen av
core-preset-empty-policy-name-add = Et tomt regelsett. Gi det et navn, legg til reglene du vil ha, og se forhåndsvisningen før noe kjører.
core-preset-whatever-community-actually-needs = Det fellesskapet ditt faktisk trenger
core-preset-policy-no-rules-catches = Et regelsett uten regler fanger ingenting, og det ser du i forhåndsvisningen.
core-preset-policy-name = Navn på regelsettet
core-preset-what-will-see-list = Dette er navnet du ser i listen.
core-preset-add-many-like-any = Legg til så mange du vil. Hver av dem kan slå ut på egen hånd.
core-preset-these-channels-ignored-entirely = Disse kanalene ignoreres helt.
core-preset-new-policy = Nytt regelsett
core-preset-words = Ord
core-preset-patterns = Mønstre
core-preset-rules = Regler
core-preset-expressions = Hver melding sjekkes mot { $count ->
    [one] { $count } uttrykk
   *[other] { $count } uttrykk
}.
core-preset-hits = { $count ->
    [one] { $count } treff
   *[other] { $count } treff
}
core-preset-then = { $first }, deretter { $next }

core-policy-posted-same-message-other = Skrev det samme som { $count } { $count ->
    [one] annet medlem
   *[other] andre medlemmer
} – «{ $quoted }»
core-policy-joined-burst = Ble med samtidig med mange andre ({ $count })
core-policy-barely-posted = Har knapt skrevet noe
core-policy-repeated-one-message-times = Skrev den samme meldingen { $count ->
    [one] én gang til
   *[other] { $count } ganger til
}
core-policy-posted-flagged-link = La ut { $count ->
    [one] { $count } flagget lenke
   *[other] { $count } flaggede lenker
}
core-policy-posted-flagged-link-s = La ut { $count ->
    [one] { $count } flagget lenke
   *[other] { $count } flaggede lenker
}: { $domains }
core-policy-used-time = Brukte { $name } { $count ->
    [one] (én gang)
   *[other] ({ $count } ganger)
}
core-policy-matched-rule = Traff regelen { $rule }
core-policy-long-standing-member = Mangeårig medlem
core-policy-sent-messages = Sendte { $count ->
    [one] { $count } melding
   *[other] { $count } meldinger
} på { $seconds } s

core-raid-community-owner = Eier av fellesskapet
core-raid-holds-role = Har en rolle
core-raid-posted-same-message-other = Skrev det samme som { $count } { $count ->
    [one] annet medlem
   *[other] andre medlemmer
}
core-raid-joined-last-24h = Ble med i løpet av det siste døgnet
core-raid-never-posted = Har aldri skrevet noe
core-raid-only-message = Bare { $count ->
    [one] { $count } melding
   *[other] { $count } meldinger
}
core-raid-repeats-one-message = Gjentar den samme meldingen
core-raid-long-standing-active-member = Mangeårig, aktivt medlem
core-raid-varied-conversation-history = Variert samtalehistorikk

core-community-svg-supported-community-icons = SVG støttes ikke for ikoner eller bannere til fellesskap
core-community-relay-stopped-answering = Reléet sluttet å svare
core-community-still-connecting-wait-moment = { $network } kobler fortsatt til. Vent et øyeblikk og prøv igjen.
core-community-none-community-relays-reachable = Ingen av reléene til dette fellesskapet kan nås på { $network }.
core-community-no-relay-accepted-event = Ingen reléer godtok hendelsen
core-community-no-relay-accepted-the-event-within = Ingen reléer godtok hendelsen innen { $seconds } s
core-community-only-community-staff-hold = Bare staben har skrivenøkkelen til dette fellesskapet. Be en administrator gi deg rollen på nytt.
core-community-already-invite-link-labeled = Du har allerede en invitasjonslenke med navnet «{ $label }». Velg et annet navn.
core-community-needs-permission = { $action } krever tillatelsen «{ $permission }»
core-community-category-needs-name = En kategori må ha et navn
core-community-holds-most-categories = Et fellesskap kan ha maks { $max } kategorier
core-community-no-room-another-category = Det er ikke plass til flere kategorier
core-community-no-room-between-those = Det er ikke plass mellom de kategoriene
core-community-no-room-between-those-channels = Det er ikke plass mellom de kanalene
core-community-category-sets-own-permissions = Denne kategorien har sine egne tillatelser, så du trenger «Administrer roller» for å legge en kanal i den
core-community-duplicate-private-channel-read = Du kan ikke duplisere en privat kanal du ikke har tilgang til
core-community-channel-permissions-set-above = Denne kanalen har tillatelser satt over rollene dine, så bare noen over deg kan duplisere den
core-community-channel-made-but-not = Kanalen ble opprettet, men ikke alt ble kopiert over: { $error }
core-community-no-room-order-these = Det er ikke plass til å sortere disse
core-community-making-channel-private-needs = For å gjøre en kanal privat må fellesskapet bruke de nye rollene
core-community-only-edit-private-channel = Du kan bare redigere private kanaler du har tilgang til
core-community-turn-view-channel-back = Slå på «Se kanalen» for alle igjen før du gjør denne kanalen offentlig
core-community-channel-public-every-member = Kanalen er offentlig, så alle medlemmer kan allerede lese den
core-community-channel-is-public-every-member-already = Kanalen er offentlig, så alle medlemmer kan allerede lese den
core-community-not-authorized-manage-channel = Du har ikke lov til å administrere tilgangen til denne kanalen
core-community-channel-no-permission-less = Kanalen har ingen ren tilgangsrolle som kan gis
core-community-channel-public-there-no = Kanalen er offentlig, så det er ingen tilgang å trekke tilbake
core-community-owner-supreme-cannot-removed = Eieren står øverst og kan ikke fjernes
core-community-channel-access-role-not = Tilgangsrollen til denne kanalen er ikke klar ennå. Prøv igjen når reléene har sendt kontrolldataene.
core-community-we-hold-no-key = Vi har ikke nøkkelen til denne kanalen, så vi kan ikke bytte den
core-community-roster-read-whole-no = Fikk ikke lest hele medlemslisten, så ingen kanalnøkler er byttet ennå
core-community-the-roster-couldn-t-be-read = Fikk ikke lest hele medlemslisten, så ingen kanalnøkler er byttet ennå. Vector prøver igjen ved neste synkronisering.
core-community-too-many-invite-links = For mange invitasjonslenker til å synkronisere. Trekk tilbake noen eller la dem utløpe først.
core-community-private-channel-key-not = Nøkkelen til denne private kanalen har ikke kommet ennå
core-community-copy-invite-list-read = Kunne ikke lese en kopi av invitasjonslisten din, så den blir ikke overskrevet: { $error }
core-community-channel-pins-sealed-under = De festede meldingene i denne kanalen er låst med en nøkkel du ikke har. Hvis du fester noe, blir de slettet.
core-community-channel-already-holds-pins = Denne kanalen har allerede { $max } festede meldinger. Løsne én først.
core-dm-already-holds-pins = Denne chatten har allerede { $max } festede meldinger. Løsne én først.
core-community-message-not-found-device = Fant ikke meldingen i historikken på denne enheten
core-community-message-wrap-no-longer = Meldingens krypterte innpakning finnes ikke lenger på reléene til fellesskapet
core-community-message-from-key-epoch = Meldingen ble låst med en eldre nøkkel som denne enheten ikke lenger har
core-community-message-seal-form-cannot = Meldingen er forseglet på en måte som ikke kan festes
core-community-message-proof-did-not = Kunne ikke bekrefte at meldingen er ekte
core-community-message-from-root-epoch = Meldingen ble låst med en eldre fellesskapsnøkkel som denne enheten ikke lenger har
core-community-no-invite-list-found = Fant ingen invitasjonsliste å trekke tilbake fra
core-community-control-plane-read-whole = Fikk ikke lest alle kontrolldataene
core-community-invite-expired = Invitasjonen er utløpt
core-community-invite-link-been-revoked = Invitasjonslenken er trukket tilbake
core-community-invite-bundle-not-found = Fant ikke invitasjonspakken på reléene
core-community-timed-out-here-until = Du har timeout her til { $time }
core-community-not-authorized-kick-member = Du har ikke lov til å kaste ut dette medlemmet
core-community-only-time-out-members = Du kan bare gi timeout til medlemmer med lavere rolle enn deg, og du trenger tillatelsen «Gi medlemmer timeout»
core-community-nickname-hold-line-breaks = Et kallenavn kan ikke inneholde linjeskift eller kontrolltegn
core-community-nickname-most-characters = Et kallenavn kan ha maks { $max } tegn
core-community-change-nickname-here = Du kan ikke endre kallenavnet ditt her
core-community-only-change-nicknames-members = Du kan bare endre kallenavnet til medlemmer med lavere rolle enn deg, og du trenger tillatelsen «Administrer kallenavn»
core-community-do-not-outrank-member = Du har ikke høyere rolle enn dette medlemmet
core-community-rescuing-stranded-members-requires = For å hente tilbake medlemmer som har falt ut, må du kunne bytte nøkler (eier eller «Utesteng medlemmer»)
core-community-rescue-requires-split-community = Dette virker bare for et fellesskap som er delt i to (mangler offentlig kontrollnøkkel)
core-community-dissolved-accepts-no-new = Dette fellesskapet er oppløst og kan ikke modereres lenger
core-community-hide-message-channel = Du kan ikke skjule den meldingen i denne kanalen
core-community-hide-system-channel = Du kan ikke skjule systemmeldinger i denne kanalen
core-community-only-owner-dissolve-community = Bare eieren kan oppløse et fellesskap
core-community-been-dissolved-cannot-founded = Dette fellesskapet er oppløst og kan ikke fornyes
core-community-founding-requires-ban-permission = For å fornye fellesskapet trenger du tillatelsen «Utesteng medlemmer» og en høyere rolle enn alle som fjernes
core-community-control-plane-too-deep = Kontrolldataene til fellesskapet er for omfattende til å leses helt akkurat nå. Fornyelsen ble stoppet, så ingen medlemmer faller ut.
core-community-do-member = Du kan ikke gjøre det med dette medlemmet
core-community-move-them-voice-channel = Flytt personen til en talekanal
core-community-banned-from-community = Du er utestengt fra dette fellesskapet
core-community-fragment-would-not-open = En del av dataene kunne ikke åpnes, og det kan være den nyeste kopien, så ingenting ble skrevet
core-community-no-relay-we-write = Ingen av reléene vi skriver til, svarte
core-community-hold-fragments-refusing-rewrite = Har bare { $count } av { $total } deler, så ingenting ble skrevet over
core-community-tombstone-published-but-relays = Slettemarkeringen ble sendt, men finnes ikke på reléene
core-community-admin-rights-synced-device = Administratorrettighetene dine er ikke synkronisert til denne enheten ennå. Åpne fellesskapet på nytt og prøv igjen.
core-community-founded-mid-action-epoch = Fellesskapet fikk nye nøkler mens dette pågikk (epoke { $old } -> { $new }). Prøv igjen.
core-community-hold-community-staff-write = Du har ikke stabens skrivenøkkel for dette fellesskapet, så du kan ikke ta andre inn i staben ennå
core-community-held-staff-write-key = Stabens skrivenøkkel for dette fellesskapet er skadet. Synkroniser på nytt før du tar noen inn i staben.
core-community-only-community-owner-grant = Bare eieren av fellesskapet kan gi @admin
core-community-only-community-owner-revoke = Bare eieren av fellesskapet kan ta fra noen @admin
core-community-managing-roles-needs-manage = Du trenger tillatelsen «Administrer roller» for å administrere roller
core-community-role-current-state-could = Kunne ikke hente hvordan rollen er nå. Prøv igjen når reléene har sendt kontrolldataene.
core-community-holds-most-roles = Et fellesskap kan ha maks { $max } roller
core-community-there-no-room-beneath = Det er ikke plass til en ny rolle under din. Endre rekkefølgen på rollene først.
core-community-give-role-permissions-hold = Du kan ikke gi en rolle tillatelser du ikke selv har
core-community-only-edit-roles-beneath = Du kan bare redigere roller under din egen
core-community-role-channel-changed-once = Kanalen til en rolle kan ikke endres etter at den er opprettet
core-community-move-permissions-hold = Du kan ikke flytte «{ $role }», for den har tillatelser du ikke har
core-community-still-uses-legacy-roster = Dette fellesskapet bruker fortsatt den gamle medlemslisten
core-community-roles-read-try-again = Kunne ikke lese rollene i fellesskapet. Prøv igjen.
core-community-no-room-left-bottom = Det er ikke mer plass nederst. Endre rekkefølgen på rollene først.
core-community-only-move-roles-beneath = Du kan bare flytte roller som er under din egen, og bare til et sted under din egen
core-community-no-room-between-those-roles-move = Det er ikke plass mellom de rollene. Flytt en av dem først.
core-community-moving-there-would-take = Hvis du flytter «{ $role }» dit, mister noen medlemmer den, og du kan ikke gi dem den tilbake
core-community-only-delete-roles-beneath = Du kan bare slette roller under din egen
core-community-give-everyone-permissions-hold = Du kan ikke gi alle tillatelser du ikke selv har
core-community-only-channel-permissions-set = Bare kanaltillatelser kan angis per kanal
core-community-no-such-channel-category = Fant ingen slik kanal eller kategori
core-community-owner-holds-every-permission = Eieren har alle tillatelser overalt
core-community-only-set-permissions-hold = Du kan bare angi tillatelser du selv har, og bare for roller og medlemmer under deg
core-community-syncing-swaps-permissions-set = Synkronisering vil endre tillatelser du ikke kan angi. Spør noen som kan.
core-community-change-who-see-private = Du kan ikke endre hvem som ser denne private kanalen, for du har ikke tilgang til den selv.
core-community-device-hold-channel-key = Denne enheten har ikke nøkkelen til den kanalen
core-community-active-signer-account = Den aktive signeringsappen tilhører en annen konto
core-community-roster-read-whole-no-key-delivered = Fikk ikke lest hele medlemslisten, så ingen nøkler ble delt ut
core-community-only-owner-moves-community = Bare eieren kan flytte et fellesskap over til de nye rollene
core-community-already-uses-new-roles = Dette fellesskapet bruker allerede de nye rollene
core-community-moves-new-roles-most = Fellesskapet kan ikke ha mer enn { $max } kanaler når det går over til de nye rollene
core-community-too-many-roles-carry = For mange roller til å ta med over
core-community-the-control-plane-couldn-t-be = Fikk ikke lest alle kontrolldataene, så ingenting ble endret
core-community-member-holds-permissions-their = Dette medlemmet har tillatelser du ikke har, så du kan ikke beholde det medlemmet har bestemt. Spør noen som har dem.
core-community-member-decided-more-than = Dette medlemmet har bestemt mer enn det er plass til i én oppføring, så ingenting ble endret
core-community-member-earlier-record-being = Reléene sender ikke den tidligere oppføringen til dette medlemmet, så ingenting ble endret. Prøv igjen om litt.
core-community-only-owner-sets-owner = Bare eieren kan endre rollene til eieren
core-community-owner-holds-roles-only = Eieren kan bare ha roller når fellesskapet bruker de nye rollene
core-community-only-change-roles-members = Du kan bare endre rollene til medlemmer under deg
core-community-grant-beneath-own-role = Du kan ikke gi «{ $role }», for den er ikke under din egen rolle
core-community-remove-beneath-own-role = Du kan ikke fjerne «{ $role }», for den er ikke under din egen rolle
core-community-member-holds-most-roles = Et medlem kan ha maks { $max } roller
core-community-give-opens-access-someone = Du kan ikke gi { $what }, for det åpner { $channels } som du ikke har tilgang til. Få tilgang først, eller la noen med tilgang gjøre det.
core-community-member-current-grant-could = Kunne ikke hente rollene medlemmet har nå. Prøv igjen når reléene har sendt kontrolldataene.
core-community-editing-banlist-needs-ban = Du trenger tillatelsen «Utesteng medlemmer» for å redigere listen over utestengte
core-community-you-do-not-outrank-a-member = Du har ikke høyere rolle enn et av medlemmene denne utestengelsen gjelder
core-community-private-channel-details-sealed = Detaljene for denne private kanalen er låst med en nøkkel denne enheten mangler
core-community-history-read-full-try = Fikk ikke lest hele historikken til fellesskapet. Prøv igjen om et øyeblikk.

core-move-relay-address = { $address } er ikke en relé-adresse
core-move-community-needs-least-one = Et fellesskap trenger minst ett relé
core-move-community-lists-most-relays = Et fellesskap kan ha maks { $max } reléer
core-move-answer = { $relay } svarte ikke
core-move-account-changed-during-move = Kontoen ble endret under flyttingen
core-move-accept-which-concord-community = { $relay } godtar ikke { $what }, og det må et Concord-fellesskap ha, så ingenting ble endret. Svaret var: { $error }
core-move-rate-limiting-check-relay = Reléet bremset oss under sjekken. Et relé som mister ting det har tatt imot, kan miste innlegg i fellesskapet når det er travelt.
core-move-said-saved-test-but = { $relay } sa at det lagret en test ({ $what }), men sender den ikke tilbake, så ingenting ble endret.{ $load }
core-move-only-reached-over-device = { $relay } kan bare nås via { $kind }, og denne enheten bruker ikke { $kind } akkurat nå. Reléet kunne derfor ikke sjekkes, og ingenting ble endret.
core-move-checking = Sjekker { $relay }
core-move-checking-relays = Sjekker { $count ->
    [one] { $count } relé
   *[other] { $count } reléer
}
core-move-copying-message-history-far = Kopierer meldingshistorikk ({ $count } så langt)
core-move-refused-some-message-history = { $relay } tok ikke imot all meldingshistorikken ({ $error })
core-move-catching-up-anything-posted = Henter det som er skrevet i mellomtiden
core-move-channel-histories-read-whole = Fikk ikke lest hele historikken til { $count ->
    [one] { $count } kanal
   *[other] { $count } kanaler
} fra de gamle reléene, så noen gamle innlegg kan mangle på de nye
core-move-reading-community-from-relays = Leser fellesskapet fra reléene
core-move-none-relays-could-read = Kunne ikke lese noen av reléene
core-move-read-end = Fikk ikke lest { $relay } helt til slutten
core-move-read-whole = Fikk ikke lest alt
core-move-community-rules-read-full = Fikk ikke lest alle reglene i fellesskapet ({ $error }), så ingenting ble endret.
core-move-parts-community-history-read = Fikk ikke lest hele { $count ->
    [one] { $count } del
   *[other] { $count } deler
} av historikken til fellesskapet fra de gamle reléene
core-move-copying-community-structure = Kopierer oppsettet til fellesskapet
core-move-accept-all-community-events = { $relay } tok ikke imot alle hendelsene i fellesskapet, så ingenting ble endret. Svaret var: { $error }
core-move-confirming-holds = Sjekker at { $relay } har alt
core-move-accepted-community-events-but = { $relay } tok imot hendelsene i fellesskapet, men sender ikke alle tilbake, så ingenting ble endret.
core-move-announcing-move = Kunngjør flyttingen
core-move-community-no-longer-held = Dette fellesskapet finnes ikke lenger her
core-move-community-relays-changed-while = Reléene til fellesskapet ble endret mens flyttingen pågikk, så ingenting ble kunngjort. Prøv igjen.
core-move-none-current-relays-took = Ingen av de nåværende reléene tok imot kunngjøringen. Medlemmene ville ikke fått vite om flyttingen, så ingenting ble endret ({ $error }).
core-move-take-announcement = { $relay } tok ikke imot kunngjøringen ({ $error })
core-move-updating-community-list = Oppdaterer fellesskapslisten din

core-channel-join-calls-channel = Du kan ikke bli med i anrop i denne kanalen
core-channel-only-channel-writers-post = Bare de som har skrivetilgang i denne kanalen, kan skrive her

core-crypto-account-changed-before-write = Kontoen ble endret før dette ble lagret, og nøkkelen er ikke lenger låst opp
core-crypto-decryption-failed-wrong-key = Kunne ikke dekryptere (feil nøkkel eller ødelagte data)
core-crypto-account-key-derivation-from = Denne kontoen er låst av en nyere versjon av Vector. Oppdater for å låse den opp.
core-crypto-account-key-derivation-record = Nøkkeldataene til denne kontoen er skadet
core-crypto-account-encryption-changed-while = Krypteringen av denne kontoen ble endret under opplåsingen. Skriv inn PIN-koden på nytt.
core-crypto-incorrect-password = Feil passord
core-crypto-encryption-failed = Kunne ikke kryptere: { $error }
core-crypto-file-too-large-encrypt = Filen er for stor til å krypteres som ett vedlegg (over 64 GiB)
core-crypto-refusing-download-name-outside = Filnavnet peker utenfor nedlastingsmappen, så nedlastingen ble avvist
core-crypto-file-changed-while-being = Filen ble endret mens den ble sendt. Legg den ved på nytt for å sende den.

core-delete-account-changed-before-deletion = Kontoen ble endret før slettingen var signert

core-emoji-pack-not-found-any = Fant ikke pakken på noen reléer
core-emoji-equip-most-packs-remove = Du kan bruke maks { $max } pakker. Fjern én for å legge til en ny.
core-emoji-pack-hold-most-emojis = En pakke kan ha maks { $max } emojier.
core-emoji-cannot-delete-pack-own = Du kan ikke slette en pakke du ikke eier
core-emoji-account-swapped-during-reorder = Avbrutt fordi kontoen ble byttet mens rekkefølgen ble endret

core-send-too-large-send-once = For stor til å sendes: { $size } etter kryptering. Reléer tar imot maks 64 KB.
core-send-read-file = Kunne ikke lese filen: { $error }
core-send-upload-failed = Kunne ikke laste opp:
core-send-upload-failed-error = Kunne ikke laste opp: { $error }
core-send-no-relay-accepted-message = Ingen reléer tok imot meldingen.
core-send-failed-send-dm-after = Kunne ikke sende direktemeldingen etter { $max } forsøk (ingen reléer tok imot den)
core-send-invalid-npub = Ugyldig npub: { $error }

core-i2p-service-port-i2p-sam = Tjenesten på port { $port } er ikke en I2P SAM-bro.
core-i2p-sam-port = SAM { $version } på port { $port }
core-i2p-not-answering = Svarer ikke
core-i2p-building = Bygger … { $seconds } s
core-i2p-off-i2p-only = Av (bare I2P)
core-i2p-no-outproxy-answering = Får ikke svar fra noen outproxy
core-i2p-through = Via { $name }
core-i2p-not-used-yet = Ikke brukt ennå
core-i2p-reach-i2p-router-127 = Får ikke kontakt med I2P-ruteren din på 127.0.0.1:{ $port }.
core-i2p-router-open-session = Ruteren din kunne ikke åpne en økt: { $error }
core-i2p-lost-i2p-session-reconnecting = Mistet I2P-økten. Kobler til igjen.
core-i2p-refused-port = Avviste port { $port } ({ $code })
core-i2p-busy = Opptatt ({ $code })
core-i2p-router-closed-session = Ruteren lukket økten
core-i2p-router-closed-connection = Ruteren lukket tilkoblingen
core-i2p-no-router-answered-port = Ingen ruter svarte på port { $port }
core-i2p-found-router-sam = Fant en ruter. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Ingen ruter svarte på denne porten.
core-i2p-port-sam-bridge = Denne porten er ikke en SAM-bro.
core-i2p-router-asks-sam-username = Ruteren din ber om brukernavn og passord for SAM.
core-i2p-router-turned-down-sam = Ruteren din avviste brukernavnet eller passordet for SAM.
core-i2p-router-sam-too-old = SAM-versjonen på ruteren din er for gammel. Vector trenger 3.2 eller nyere.
core-i2p-router-speaks-sam-vector = Ruteren din bruker SAM { $version }. Vector trenger 3.2 eller nyere.
core-i2p-looking = Leter …
core-i2p-tunnels = Tunneler
core-i2p-ready = Klar
core-i2p-waiting = Venter …

core-image-svg-images-supported-use = SVG-bilder støttes ikke. Bruk PNG, JPEG, GIF eller WebP.
core-image-not-image-vector-read = Vector kan ikke lese dette bildet (bruk PNG, JPEG, GIF eller WebP)
core-image-read-strip-metadata = Kunne ikke lese { $format }-filen for å fjerne metadataene
core-image-x-too-many-pixels = Bildet er { $width }x{ $height } og har for mange piksler til å kodes på nytt
core-image-brought-under-kb = Kunne ikke få bildet under { $size } KB
core-image-gif-declares-x-canvas = GIF-en er { $width }x{ $height }. Maks størrelse er 4096x4096.

core-inbox-i2p-only-their-inbox = «Bare I2P» er på, så innboksreléene til mottakeren er av.
core-inbox-their-inbox-relays-only = Innboksreléene til mottakeren kan bare nås via { $network }.
core-inbox-none-their-inbox-relays = Ingen av innboksreléene til mottakeren kan nås på dette nettverket.
core-inbox-i2p-only-vector-find = «Bare I2P» er på, så Vector finner ikke innboksreléene til mottakeren.
core-inbox-vector-find-their-inbox = Vector finner ikke innboksreléene til mottakeren på dette nettverket.

core-app-dms-no-per-message = Direktemeldinger kan ikke ha egen utløpstid
core-app-only-own-author-withdraw = Bare den som har sendt en reaksjon, kan trekke den tilbake
core-app-empty-image-file = Tom bildefil
core-app-no-blossom-servers-configured = Ingen Blossom-servere er satt opp
core-app-not-vector-invite-link = Ikke en Vector-invitasjonslenke
core-app-community-been-dissolved-invite = Dette fellesskapet er oppløst, så invitasjonen ble fjernet
core-app-npub-hex-pubkey = { $bot } er ikke en npub eller en offentlig nøkkel i hex
core-app-empty-file = Tom fil
core-app-community-been-dissolved = Dette fellesskapet er oppløst
core-app-reacted-message-not-found = Fant ikke meldingen reaksjonen gjelder
core-app-message-not-found-already = Fant ikke meldingen (allerede slettet?)
core-app-no-such-channel-community = Fant ikke kanalen i dette fellesskapet
core-app-private-channel-no-key = Denne private kanalen har ingen nøkkel ennå (venter på en ny)
core-app-moderation-tools-require-concord = Modereringsverktøy krever et Concord v2-fellesskap
core-app-policies-require-concord-v2 = Regelsett krever et Concord v2-fellesskap
core-app-policy-exceeds-maximum-document = Regelsettet er større enn det som er tillatt
core-app-none-relays-answered = Ingen av reléene dine svarte
core-app-founding-requires-concord-v2 = Fornyelse krever et Concord v2-fellesskap
core-app-kicking-requires-concord-v2 = Å kaste ut medlemmer krever et Concord v2-fellesskap
core-app-pins-only-available-concord = Festede meldinger er bare tilgjengelig i Concord v2-fellesskap
core-app-message-not-pinned = Den meldingen er ikke festet
core-app-pin-carries-no-attachment = Den festede meldingen har ikke noe vedlegg
core-app-roles-need-concord-v2 = Roller krever et Concord v2-fellesskap
core-app-new-roles-channel-access = Med de nye rollene styres tilgangen i selve kanalen
core-app-needs-concord-v2-community = Dette krever et Concord v2-fellesskap
core-app-rescuing-requires-concord-v2 = Å hente tilbake medlemmer krever et Concord v2-fellesskap
core-app-community-image-url-refused = URL-en til fellesskapsbildet ble avvist: { $error }
core-app-community-image-too-large = Fellesskapsbildet er for stort
core-app-community-image-failed-integrity = Fellesskapsbildet besto ikke integritetskontrollen
core-app-relay-address = { $relay } er ikke en relé-adresse
core-app-voice-relay-https-address = { $relay }: et talerelé er en https://-adresse
core-app-most-voice-relays = Maks { $max } talereléer
core-app-join-leave-messages-go = Meldinger om hvem som kommer og går, må sendes til en chatkanal
core-app-new-members-start-public = Nye medlemmer må starte i en offentlig tekst- eller forumkanal
core-app-send-uncompressed-share = { $error }. Send filen ukomprimert for å dele den som den er.
core-app-invalid-nsec = Ugyldig nsec: { $error }

core-media-file-changed-while-being = Filen ble endret mens den ble flyttet inn
core-media-keep-file = Kunne ikke beholde filen: { $error }

core-net-only-http-urls-allowed = Bare HTTP(S)-URL-er er tillatt
core-net-private-internal-ip-addresses = Private/interne IP-adresser er ikke tillatt
core-net-local-hostnames-not-allowed = Lokale vertsnavn er ikke tillatt
core-net-vector-open-local-proxy = Vector kunne ikke åpne sin lokale proxy.
core-net-network-changed = Nettverket er endret.

core-embed-not-post-article-video = Ikke en henvisning til et innlegg, en artikkel eller en video
core-embed-not-found-any-relay = Ikke funnet på noen reléer
core-embed-repost-say-what-reposted = Det går ikke frem hva denne reposten gjelder
core-embed-reposted-post-wasn-found = Fant ikke innlegget som ble repostet
core-embed-unsupported-nostr-event-kind = Nostr-hendelse som ikke støttes (type { $kind })

core-notify-sent-message = Sendte en melding
core-notify-sent-you-a-message = Sendte deg en melding
core-notify-new-message = Ny melding
core-notify-received-message = Du har fått en melding

core-pins-pin-up-chats-unpin = Du kan feste opptil { $max } chatter. Løsne én først.
core-pins-chat-not-pinned = Den chatten er ikke festet

core-profile-relays-one-vector-read = Vector kan ikke lese profilen din på reléene, så den fikk stå som den er
core-profile-find-profile-relays = Fant ikke profilen din på reléene dine
core-profile-read-profile-from-relays = Kunne ikke lese profilen din fra reléene dine

core-rail-arranged-newer-version-vector = Dette sidefeltet er satt opp av en nyere versjon av Vector
core-rail-holds-most-folders = Et sidefelt kan ha maks { $max } mapper
core-rail-no-such-folder = Fant ikke mappen
core-rail-no-such-row = Fant ikke raden
core-rail-no-such-community = Fant ikke fellesskapet

core-download-file-exceeds-maximum-download = Filen er større enn det som kan lastes ned
core-download-cancelled = Nedlastingen ble avbrutt
core-download-failed-prepare-download = Kunne ikke klargjøre nedlastingen
core-download-failed-save-download = Kunne ikke lagre nedlastingen

core-expiry-message-already-expired = Meldingen har allerede utløpt

core-signer-network-changed-try-again = Nettverket ble endret. Prøv igjen.
core-signer-connected-yet = Signeringsappen er ikke koblet til ennå.
core-signer-invalid-bunker-url = Ugyldig bunker-URL: { $error }

core-start-pinned = Det kan ikke festes
core-start-pins-were-arranged-newer = Det du har festet, er satt opp av en nyere versjon av Vector. Oppdater for å endre det.
core-start-holds-up-pins = Start har plass til { $max } festede ting

core-sync-archive-full-chats = Arkivet er fullt ({ $max } chatter)
core-sync-still-syncing-settings-try = Innstillingene dine synkroniseres fortsatt. Prøv igjen om et øyeblikk.
core-sync-list-full-would-no = Listen er full og har ikke plass til mer

core-tor-exit-timed-out-reaching = Det tok for lang tid å nå denne serveren gjennom Tor.
core-tor-timed-out-building-path = Tor brukte for lang tid på å finne en rute. Prøv igjen.
core-tor-server-refused-connection-from = Denne serveren avviste tilkoblingen fra Tor.
core-tor-no-tor-exit-allows = Ingen Tor-utganger tillater denne porten.
core-tor-exit-find-server = Tor-utgangen fant ikke denne serveren.
core-tor-exit-reach-server = Tor-utgangen fikk ikke kontakt med denne serveren.
core-tor-server-closed-connection = Denne serveren lukket tilkoblingen.
core-tor-relays-busy-try-again = Tor-reléene er opptatt. Prøv igjen.
core-tor-onion-service-found = Fant ikke denne onion-tjenesten.
core-tor-onion-service-online-right = Denne onion-tjenesten er ikke på nett akkurat nå.
core-tor-reach-onion-service = Fikk ikke kontakt med denne onion-tjenesten.
core-tor-onion-service-answered-incorrectly = Denne onion-tjenesten ga et ugyldig svar.
core-tor-onion-service-needs-key = Denne onion-tjenesten trenger en nøkkel Vector ikke har.
core-tor-onion-address-valid = Onion-adressen er ikke gyldig.
core-tor-reach-server = Tor fikk ikke kontakt med denne serveren.
core-tor-needs-data-directories = Tor mangler datamappene sine.
core-tor-timed-out-after = Tor svarte ikke innen { $seconds } s.
core-tor-closed-connection = Tor lukket tilkoblingen.
core-tor-program-port-tor = Programmet på denne porten er ikke Tor.
core-tor-refused-vector-connection = Tor avviste tilkoblingen fra Vector.
core-tor-answered-incorrectly = Tor ga et ugyldig svar.
core-tor-exit-policy-refused-connection = Reglene til Tor-utgangen tillater ikke denne tilkoblingen.
core-tor-exit-reach-server-network = Tor-utgangen fikk ikke kontakt med nettverket til denne serveren.
core-tor-onion-service-descriptor-invalid = Beskrivelsen til denne onion-tjenesten er ugyldig.
core-tor-waiting-tor-port-open = Venter på Tor på port { $port }. Åpne Tor Browser eller start tor.
core-tor-waiting-tor-open-tor = Venter på Tor. Åpne Tor Browser eller start tor.
core-tor-vector-built-without-tor = Vector ble bygget uten `tor`-funksjonen.
core-tor-install-via-brew-install = Installer med `brew install obfs4proxy`.
core-tor-install-via-apt-install = Installer med `apt install obfs4proxy` (eller pakkebehandleren i distroen din).
core-tor-download-obfs4proxy-exe-from = Last ned `obfs4proxy.exe` fra torproject.org og legg den til i PATH.
core-tor-obfs4-supported-android-yet = Obfs4 støttes ikke på Android ennå.
core-tor-install-obfs4proxy-platform-add = Installer `obfs4proxy` for plattformen din og legg den til i PATH.
core-tor-obfs4-bridges-configured-but = Obfs4-broer er satt opp, men fant ikke `obfs4proxy` (eller `lyrebird`). { $hint }
core-tor-not-running = Tor kjører ikke

core-transfer-code-look-right-number = Koden ser ikke riktig ut. Den består av et tall og tre ord, som 7-orbit-lemon-stage.
core-transfer-one-code-words-check = «{ $word }» er ikke et av kodeordene. Sjekk at det er riktig skrevet.
core-transfer-account-no-key-device = Kontoen har ingen nøkkel på denne enheten som kan flyttes
core-transfer-newer-transfer-replaced-one = En nyere overføring erstattet denne
core-transfer-no-transfer-running = Ingen overføring pågår
core-transfer-codes-match-check-code = Kodene stemte ikke. Sjekk koden og prøv igjen.
core-transfer-another-device-tried-use = En annen enhet prøvde å bruke koden, så overføringen stoppet. Start på nytt med en ny kode.
core-transfer-both-devices-signed-new = Begge enhetene er logget inn. På den nye enheten velger du «Logg inn med en annen enhet» på innloggingsskjermen.
core-transfer-neither-device-signed-signed = Ingen av enhetene er logget inn. På enheten du er logget inn på, åpner du Innstillinger og velger «Logg inn på en annen enhet».
core-transfer-other-device-running-different = Den andre enheten har en annen versjon av Vector. Oppdater begge og prøv igjen.
core-transfer-declined-other-device = Overføringen ble avslått på den andre enheten.
core-transfer-account-arrive-intact-nothing = Kontoen kom ikke frem i ett stykke, så ingenting ble lagret. Prøv igjen.
core-transfer-number-entered-wrong-too = Tallet ble skrevet feil for mange ganger. Start på nytt.
core-transfer-something-went-wrong-between = Noe gikk galt mellom enhetene. Prøv igjen.
core-transfer-both-devices-same-side = Begge enhetene har samme rolle i overføringen. Den ene må være logget inn og den andre ny.
core-transfer-the-number-was-entered-wrong-too = Tallet ble skrevet feil for mange ganger på den andre enheten. Start på nytt.
core-transfer-other-device-stopped-waiting = Den andre enheten sluttet å vente. Start på nytt.
core-transfer-cancelled-other-device = Overføringen ble avbrutt på den andre enheten.
core-transfer-lost-connection-relays-check = Mistet forbindelsen til reléene. Sjekk nettilgangen og at klokken på enheten går riktig.
core-transfer-nothing-happened-while-transfer = Det skjedde ingenting på en stund, så overføringen stoppet. Start på nytt når du er klar.
core-transfer-code-expired-start-again = Koden har utløpt. Start på nytt for å få en ny.
core-transfer-reach-relays-check-connection = Fikk ikke kontakt med reléene. Sjekk nettilgangen og prøv igjen.

core-network-valid-server-address = Serveradressen er ikke gyldig.
core-network-enter-b32-i2p-address = Skriv inn en .b32.i2p-adresse.
core-network-enter-onion-address = Skriv inn en .onion-adresse.
core-network-addresses-supported-yet = { $kind }-adresser støttes ikke ennå.
core-network-already-running = Et nettverk kjører allerede.
core-network-add-up-8-outproxies = Du kan legge til opptil 8 outproxyer.
core-network-enter-name-up-32 = Skriv inn et navn på opptil 32 tegn.
core-network-enter-b32-i2p-i2p = Skriv inn en .b32.i2p- eller .i2p-adresse.
core-network-outproxy-already-list = Denne outproxyen er allerede i listen.
core-network-keep-one-outproxy-turn = La minst én outproxy stå på, eller slå på «Bare I2P».
core-network-save-applies-until-vector = Kunne ikke lagre dette. Det gjelder til Vector starter på nytt.
core-network-vector-still-connecting = Vector kobler fortsatt til.
core-network-still-connecting = { $network } kobler fortsatt til.
core-network-cant-reach-tor = Får ikke kontakt med Tor på 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Dette I2P-navnet finnes ikke i adresseboken til ruteren din. Bruk .b32.i2p-adressen.
core-network-i2p-address-online-right = Denne I2P-adressen er ikke på nett akkurat nå.
core-network-outproxy-reach-server = Outproxyen { $name } fikk ikke kontakt med denne serveren.
core-network-no-outproxy-here-allows = Ingen av outproxyene her tillater port { $port }.
core-network-timed-out = Det tok for lang tid.
core-network-use-wss-ws-i2p = Bruk wss://, eller ws:// for en .i2p- eller .onion-adresse.
core-network-relay-url-must-include = Relé-URL-en må inneholde et vertsnavn
core-network-server-only-reachable-over = Denne serveren kan bare nås via { $network }.
core-network-vector-reach-addresses-yet = Vector støtter ikke { $network }-adresser ennå.
core-network-i2p-only-server-off = «Bare I2P» er på, så denne serveren er av.
core-network-i2p-reach-bare-ip = I2P kan ikke koble til rene IP-adresser.
core-network-local-addresses-reachable-over = Lokale adresser kan ikke nås via I2P.
core-network-blocked = Blokkert: { $detail }
core-network-inside = Innenfor { $network }
core-network-through-onion-address = Via onion-adressen
core-network-through-i2p-address = Via I2P-adressen
core-network-through-tor = Via Tor
core-network-through-outproxy = Via outproxyen { $name }
core-network-through-an-outproxy = Via en outproxy
core-network-build-include = { $network } følger ikke med i denne versjonen.
core-network-look-up-i2p-only = Kan ikke slås opp når «Bare I2P» er på.
core-network-relay-no-onion-address = Dette reléet har ikke oppgitt noen onion-adresse.
core-network-relay-no-i2p-address = Dette reléet har ikke oppgitt noen I2P-adresse.
core-network-relay-onion-address = Dette reléet har oppgitt en onion-adresse.
core-network-relay-i2p-address = Dette reléet har oppgitt en I2P-adresse.
core-network-checked-serves = Sjekket. Adressen tilhører { $host }.
core-network-address-serve-vector-use = Denne adressen tilhører ikke { $host }, så Vector bruker den ikke.
core-network-connect-check-address = Koble til { $network } for å sjekke denne adressen.
core-network-server-no-onion-address = Denne serveren har ingen onion-adresse ennå.
core-network-server-no-i2p-address = Denne serveren har ingen I2P-adresse ennå.
core-network-cancelled = Avbrutt.

core-wallpaper-image-too-large-mb = Bildet er for stort ({ $size } MB). Bakgrunnsbilder kan være på maks { $max } MB.
core-wallpaper-wallpapers-must-image-files = Bakgrunnsbildet må være en bildefil.
core-wallpaper-svg-too-complex-use = SVG-filen er for kompleks til å brukes som bakgrunnsbilde.
core-wallpaper-no-wallpaper-preview-publish = Det er ikke noe bakgrunnsbilde å sende. Velg et bilde først.
core-wallpaper-upload-failed = Kunne ikke laste opp bakgrunnsbildet: { $error }
core-wallpaper-send-wallpaper-check-relays = Kunne ikke sende bakgrunnsbildet. Sjekk at du får kontakt med reléene du og kontakten har felles, og prøv igjen. ({ $error })
core-wallpaper-download-failed = Kunne ikke laste ned bakgrunnsbildet: { $error }
core-wallpaper-remove-wallpaper-check-relays = Kunne ikke fjerne bakgrunnsbildet. Sjekk at du får kontakt med reléene du og kontakten har felles, og prøv igjen. ({ $error })

core-permission-read-clipboard = Lese utklippstavlen
core-permission-write-clipboard = Skrive til utklippstavlen
core-permission-autoplay-media = Spille av medier automatisk
core-permission-screen-capture = Skjermopptak
core-permission-midi-devices = MIDI-enheter
core-permission-keep-screen = Holde skjermen på
core-permission-speaker-selection = Valg av høyttaler
core-permission-light-sensor = Lyssensor
core-permission-access-microphone-voice-chat = Bruke mikrofonen til talechat eller opptak
core-permission-access-camera-video-calls = Bruke kameraet til videoanrop eller bilder
core-permission-access-device-location = Se hvor enheten din er
core-permission-read-text-from-clipboard = Lese tekst fra utklippstavlen
core-permission-copy-text-clipboard = Kopiere tekst til utklippstavlen
core-permission-enter-fullscreen-mode = Bruke hele skjermen
core-permission-automatically-play-audio-video = Spille av lyd og video automatisk
core-permission-capture-screen-window = Ta opp skjermen eller vinduet
core-permission-connect-midi-instruments-controllers = Koble til MIDI-instrumenter og -kontrollere
core-permission-play-video-floating-window = Spille av video i et flytende vindu
core-permission-prevent-screen-from-sleeping = Hindre at skjermen slås av
core-permission-choose-which-speaker-use = Velge hvilken høyttaler som brukes til lyd
core-permission-detect-device-acceleration-movement = Registrere akselerasjon og bevegelse
core-permission-detect-device-rotation-orientation = Registrere rotasjon og hvilken vei enheten vender
core-permission-access-compass-magnetic-field = Lese av kompasset og magnetfeltet
core-permission-detect-ambient-light-levels = Registrere hvor lyst det er rundt deg
core-permission-connect-bluetooth-devices = Koble til Bluetooth-enheter
core-permission-camera = Kamera
core-permission-location = Posisjon
core-permission-fullscreen = Fullskjerm
core-permission-accelerometer = Akselerometer
core-permission-gyroscope = Gyroskop
core-permission-magnetometer = Magnetometer
core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = App-ID-en kan ikke endres etter publisering
core-miniapp-only-publisher-edit-listing = Bare utgiveren kan redigere denne oppføringen
core-miniapp-realtime-unavailable = Sanntid er ikke tilgjengelig: { $error }
core-miniapp-not-community-channel = Ikke en fellesskapskanal
core-miniapp-invalid-mini-app = Ugyldig miniapp: { $error }
core-miniapp-invalid-manifest-too-large = Ugyldig manifest: for stort
core-miniapp-invalid-manifest = Ugyldig manifest: { $error }
core-search-prepare-failed = Kunne ikke klargjøre søket: { $error }
core-search-query-failed = Kunne ikke kjøre søket: { $error }
core-signer-not-answering = Signeringsappen svarer ikke. Sjekk at den er åpen og tilkoblet.
core-signer-undecided = Signeringsappen fikk ikke svar i tide. Godkjenn forespørselen der, og prøv igjen.
core-signer-relays-unreachable = Får ikke kontakt med noen av reléene til signeringsappen. Sjekk tilkoblingen din.
core-signer-declined = Signeringsappen avslo dette.
core-signer-dismissed = Signeringsappen ble lukket før den rakk å svare.
core-signer-needs-foreground = Signeringsappen trenger godkjenningen din. Åpne Vector og prøv igjen.
core-signer-missing = Signeringsappen er ikke lenger installert. Installer den på nytt og prøv igjen.
