core-upload-stalled-accepted-nothing-bytes = Opplastingen stoppet opp: { $server } godtok ingenting på { $seconds } s ({ $sent } av { $total } byte sendt)
core-upload-stalled-received-all-bytes = Opplastingen stoppet opp: { $server } mottok alle { $total } byte, men svarte ikke innen { $seconds } s
core-upload-request-failed = Opplastingsforespørselen mislyktes: { $error }
core-upload-no-upload-attempts-were = Ingen opplastingsforsøk ble gjort
core-upload-accepted-upload-but-blob = { $server } godtok opplastingen, men blobben kan ikke hentes
core-upload-no-media-server-configured = Ingen medieserver er satt opp.
core-upload-accept-files = { $host } tar ikke imot { $kind }-filer.
core-upload-refused-files-before = { $host } har avvist filer på { $size } tidligere.
core-upload-today-upload-allowance-used = Dagens opplastingskvote på { $limit } hos { $host } er brukt opp ({ $used } lastet opp så langt). Den nullstilles ved midnatt UTC.
core-upload-today-s-upload-allowance-on-is = Dagens opplastingskvote hos { $host } er brukt opp. Den nullstilles ved midnatt UTC.
core-upload-storage-full-delete-some = Lagringsplassen din hos { $host } er full ({ $used } av { $limit }). Slett noen filer der, eller bruk en annen server.
core-upload-storage-full = Lagringsplassen din hos { $host } er full.
core-upload-allows-files-up-account = { $host } tillater filer på opptil { $limit } for kontoen din.
core-upload-accept-file-large = { $host } tar ikke imot en så stor fil.
core-upload-accept-kind-file = { $host } tar ikke imot denne typen filer.
core-upload-only-takes-uploads-from = { $host } tar bare imot opplastinger fra Vector-kontoer den kjenner igjen. { $detail }
core-upload-rate-limiting-try-again = { $host } begrenser hastigheten din; prøv igjen om { $seconds } s.
core-upload-is-rate-limiting-you-try-again = { $host } begrenser hastigheten din; prøv igjen om litt.
core-upload-out-space = { $host } er tom for plass.
core-upload-blocked-file = { $host } har blokkert denne filen.
core-upload-vector-checking-time-relays = Vector sjekker klokkeslettet med reléene dine; prøv igjen om et øyeblikk.
core-upload-turn-decentralised-clock-settings = Slå på Desentralisert klokke i innstillingene, eller sett klokken på denne enheten til å oppdatere seg automatisk.
core-upload-rejected-upload-signature-timestamp = { $host } avviste tidsstempelet i opplastingssignaturen – klokken på denne enheten kan gå feil.
core-upload-rejected-upload-authorization = { $host } avviste opplastingsautorisasjonen ({ $detail }).
core-upload-hit-internal-error = { $host } fikk en intern feil.
core-upload-refused-vector-upload-signature = { $host } avviste opplastingssignaturen fra Vector ({ $detail }).
core-upload-having-trouble-http = { $host } har problemer (HTTP { $status }).
core-upload-request-failed-short = Opplastingsforespørselen mislyktes
core-upload-cancelled = Opplastingen ble avbrutt
core-upload-stalled = Opplastingen stoppet opp
core-upload-stopped-accepting-file-mid = { $host } sluttet å ta imot filen midt i.
core-upload-could-not-reached = Kunne ikke nå { $host }.
core-upload-altered-file-instead-storing = { $host } endret filen i stedet for å lagre den.
core-upload-no-media-server-is-configured-add = Ingen medieserver er satt opp. Legg til en i Innstillinger → Nettverk.
core-upload-no-media-server-accepted = Ingen medieserver godtok filen:
core-upload-i2p-only-media-servers = Bare I2P er på, så medieserverne dine er av.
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
core-media-server-url-must-use-https = URL-en må bruke https:// eller http://
core-media-server-url-must-include-host = URL-en må inneholde en vert
core-media-server-invalid-url = Ugyldig URL: { $error }

core-reaction-message-reached-reaction-limit = Denne meldingen har nådd grensen for reaksjoner
core-reaction-used-all-new-reactions = Du har brukt opp alle de nye reaksjonene dine på denne meldingen

core-call-calls-not-available = Anrop er ikke tilgjengelig
core-call-voice-available-platform-yet = Tale er ikke tilgjengelig på denne plattformen ennå
core-call-not-available-platform = Ikke tilgjengelig på denne plattformen
core-call-not-valid-npub = Ikke en gyldig npub
core-call-leave-voice-channel-first = Forlat talekanalen først
core-call-already-call = Allerede i et anrop
core-call-no-incoming-call-accept = Ingen innkommende anrop å svare på
core-call-no-call = Ingen anrop
core-call-they-cannot-receive-video = Personen kan ikke motta video
core-call-screen-recording-off-vector = Skjermopptak er slått av for Vector i Systeminnstillinger

core-voice-not-call = Ikke i dette anropet
core-voice-unavailable = Tale utilgjengelig: { $error }
core-voice-end-call-first = Avslutt anropet ditt først
core-voice-channel = Det er ikke en talekanal
core-voice-channel-key-hasn-arrived = Nøkkelen til denne kanalen har ikke kommet ennå
core-voice-connect-channel = Du kan ikke koble til denne kanalen
core-voice-share-video-channel = Du kan ikke dele video i denne kanalen
core-voice-not-in-that-call = Ikke i det anropet
core-voice-moderator-muted-call = En moderator dempet deg i dette anropet
core-voice-moderator-deafened-call = En moderator slo av innkommende lyd for deg i dette anropet
core-voice-video-ready-call-yet = Video er ikke klar i dette anropet ennå
core-voice-they-share-video-here = Personen kan ikke dele video her
core-voice-no-such-channel = Finner ikke den kanalen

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
} på listen, matchet som hele ord med mindre du omgir dem med *.
core-preset-link-domains = Lenkedomener
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } domene
   *[other] { $count } domener
} blokkert, underdomener inkludert.
core-preset-same-message-repeated = Samme melding gjentatt
core-preset-one-account-posting-same = Én konto som skriver det samme om og om igjen innen { $minutes ->
    [one] { $minutes } minutt
   *[other] { $minutes } minutter
}. Store og små bokstaver, tegnsetting og sifre ignoreres, så det hjelper ikke å endre dem.
core-preset-one-account-posting-the-same-thing = Én konto som skriver det samme om og om igjen. Store og små bokstaver, tegnsetting og sifre ignoreres, så det hjelper ikke å endre dem.
core-preset-posting-too-fast = Skriver for fort
core-preset-one-account-messages-counted = Meldingene fra én konto, talt innenfor et hvilket som helst tidsrom på { $seconds ->
    [one] { $seconds } sekund
   *[other] { $seconds } sekunder
}, uansett hva de sier.
core-preset-mass-tagging = Massemerking
core-preset-how-many-distinct-people = Hvor mange FORSKJELLIGE personer én melding nevner. Å merke den samme personen flere ganger teller som én.
core-preset-many-accounts-one-line = Mange kontoer, én linje
core-preset-more-separate-accounts-posting = { $count } eller flere separate kontoer som skriver den samme linjen samtidig. Slik ser et raid ut.
core-preset-join-flood = Innmeldingsflom
core-preset-more-joins-within-minutes = { $count } eller flere innmeldinger innen { $minutes ->
    [one] { $minutes } minutt
   *[other] { $minutes } minutter
}.
core-preset-new-account = Ny konto
core-preset-joined-less-than-hours = Ble med for mindre enn { $hours ->
    [one] { $hours } time
   *[other] { $hours } timer
} siden.
core-preset-barely-posted = Har knapt skrevet noe
core-preset-posted-most = Har skrevet høyst { $count ->
    [one] { $count } melding
   *[other] { $count } meldinger
}.
core-preset-someone-posts-word-from = Noen skriver et ord fra listen din.
core-preset-words-catch = Ord som skal fanges
core-preset-one-per-line-use = Ett per linje. Bruk *ord* for å treffe inni lengre ord.
core-preset-someone-posts-link-domain = Noen skriver en lenke til et domene på listen din.
core-preset-domains-block = Domener som skal blokkeres
core-preset-one-per-line-matches = Ett per linje. Treffer domenet og underdomenene.
core-preset-one-account-posting-same-thing-over-over = Én konto som skriver det samme om og om igjen innen en halvtime. Store og små bokstaver, tegnsetting og sifre ignoreres, så det hjelper ikke å endre dem.
core-preset-one-message-naming-crowd = Én melding som nevner en hel gjeng. Teller forskjellige personer, så tjue varsler til én person er én person – plagsomt, men ikke et raid.
core-preset-one-account-posting-faster = Én konto som skriver raskere enn et menneske rimelig kan skrive, uansett hva de sier. Fanger en spammer som varierer teksten akkurat nok til å se ulik ut hver gang.
core-preset-over-how-many-seconds = Over hvor mange sekunder
core-preset-span-counts-within-10 = Tidsrommet det telles innenfor. 10 fanger et utbrudd; 60 fanger en vedvarende flom.
core-preset-separate-accounts-posting-same = Separate kontoer som skriver den samme linjen samtidig. Slik ser et raid ut.
core-preset-vector-defaults = Vectors standardvalg
core-preset-raid-detection-running-here = Raid-gjenkjenning, som allerede kjører her. Åpne den for å lese hver regel, eller lagre din egen versjon.
core-preset-swarm-fresh-accounts-posting = En sverm av nye kontoer som skriver én linje
core-preset-built-anti-raid-policy = En innebygd anti-raid-policy: oppdager raid på forhånd og varsler deg med en liste over mistenkte for rask håndtering.
core-preset-what-these-rules-do = Hva disse reglene gjør
core-preset-every-rule-runs-here = Alle regler som kjører her, i rekkefølge.
core-preset-how-much-takes-trip = Hvor mye som skal til for å utløse en regel, og hvor sikkert resultatet er.
core-preset-scam-links = Svindellenker
core-preset-blocks-link-shorteners-redirectors = Blokkerer lenkeforkortere og viderekoblinger som svindel gjemmer seg bak.
core-preset-claim-airdrop-bit-ly = Hent airdropen din på bit.ly/…
core-preset-only-catches-shorteners-bundled = Fanger bare forkortere på den medfølgende listen, pluss alle domener du legger til.
core-preset-also-block-these-domains = Blokker også disse domenene
core-preset-one-per-line-bundled = Ett per linje. Den medfølgende listen over forkortere er alltid med.
core-preset-never-flag-these-domains = Aldri flagg disse domenene
core-preset-own-links-docs-anything = Dine egne lenker, dokumenter, alt du stoler på.
core-preset-no-spam = Ingen spam
core-preset-same-message-over-over = Den samme meldingen om og om igjen, fra én konto eller flere.
core-preset-same-pitch-twelve-times = Den samme salgspraten, tolv ganger
core-preset-counts-shapes-not-words = Teller mønstre, ikke ord: å endre store og små bokstaver, tegnsetting eller sifre hjelper ikke en spammer.
core-preset-word-filter = Ordfilter
core-preset-any-list-words-choose = En hvilken som helst liste med ord du velger, med unntak per kanal.
core-preset-spoilers-slurs-scam-phrase = Spoilere, slengord eller en svindelfrase
core-preset-whole-words-default-filtering = Hele ord som standard, så filtrering av «art» lar «start» være i fred.
core-preset-allowed-these-channels = Tillatt i disse kanalene
core-preset-filter-ignores-these-channels = Filteret ignorerer disse kanalene helt.
core-preset-mass-tagging-name = Massemerking
core-preset-one-message-names-crowd = Én melding som nevner en gjeng i stedet for en person.
core-preset-post-tagging-twelve-people = Et innlegg som merker tolv personer samtidig
core-preset-counts-distinct-people-per = Teller forskjellige personer per melding: å pinge én person tjue ganger regnes som én, for det er det.
core-preset-announcement-channels-where-tagging = Kunngjøringskanaler der hele poenget er å merke alle.
core-preset-rate-limit = Hastighetsgrense
core-preset-too-many-messages-too = For mange meldinger for fort fra én konto, uansett hva de sier.
core-preset-twelve-messages-ten-seconds = Tolv meldinger på ti sekunder
core-preset-counts-messages-not-content = Teller meldinger, ikke innhold: en rask skribent i en livlig kanal kan utløse den, så forhåndsvis før du slår den på.
core-preset-start-from-scratch = Start fra bunnen av
core-preset-empty-policy-name-add = En tom policy. Gi den et navn, legg til reglene du vil ha, og forhåndsvis før noe kjører.
core-preset-whatever-community-actually-needs = Det dette fellesskapet faktisk trenger
core-preset-policy-no-rules-catches = En policy uten regler fanger ingenting, og forhåndsvisningen vil fortelle deg det.
core-preset-policy-name = Policynavn
core-preset-what-will-see-list = Det du ser i listen.
core-preset-add-many-like-any = Legg til så mange du vil. Hver av dem kan felle på egen hånd.
core-preset-these-channels-ignored-entirely = Disse kanalene ignoreres helt.
core-preset-new-policy = Ny policy
core-preset-words = Ord
core-preset-patterns = Mønstre
core-preset-rules = Regler
core-preset-expressions = { $count ->
    [one] { $count } uttrykk
   *[other] { $count } uttrykk
} matchet mot hver melding.
core-preset-hits = { $count ->
    [one] { $count } treff
   *[other] { $count } treff
}
core-preset-then = { $first }, deretter { $next }

core-policy-posted-same-message-other = Skrev den samme meldingen som { $count } andre { $count ->
    [one] medlem
   *[other] medlemmer
} – «{ $quoted }»
core-policy-joined-burst = Ble med i et utbrudd på { $count }
core-policy-barely-posted = Har knapt skrevet noe
core-policy-repeated-one-message-times = Gjentok én melding { $count ->
    [one] én gang
   *[other] { $count } ganger
}
core-policy-posted-flagged-link = Skrev { $count ->
    [one] { $count } flagget lenke
   *[other] { $count } flaggede lenker
}
core-policy-posted-flagged-link-s = Skrev { $count ->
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
core-raid-posted-same-message-other = Skrev den samme meldingen som { $count } andre { $count ->
    [one] medlem
   *[other] medlemmer
}
core-raid-joined-last-24h = Ble med de siste 24 timene
core-raid-never-posted = Har aldri skrevet noe
core-raid-only-message = Bare { $count ->
    [one] { $count } melding
   *[other] { $count } meldinger
}
core-raid-repeats-one-message = Gjentar én melding
core-raid-long-standing-active-member = Mangeårig, aktivt medlem
core-raid-varied-conversation-history = Variert samtalehistorikk

core-community-svg-supported-community-icons = SVG støttes ikke for ikoner eller bannere til fellesskap
core-community-relay-stopped-answering = Reléet sluttet å svare
core-community-still-connecting-wait-moment = { $network } kobler fortsatt til. Vent et øyeblikk og prøv igjen.
core-community-none-community-relays-reachable = Ingen av reléene til dette fellesskapet kan nås på { $network }.
core-community-no-relay-accepted-event = Ingen relé godtok hendelsen
core-community-no-relay-accepted-the-event-within = Ingen relé godtok hendelsen innen { $seconds } s
core-community-only-community-staff-hold = Bare staben i fellesskapet har skrivenøkkelen til dette fellesskapet; be en administrator sende opprykket ditt på nytt
core-community-already-invite-link-labeled = Du har allerede en invitasjonslenke med navnet «{ $label }». Velg et annet navn.
core-community-needs-permission = { $action } krever tillatelsen { $permission }
core-community-category-needs-name = En kategori må ha et navn
core-community-holds-most-categories = Et fellesskap kan ha maks { $max } kategorier
core-community-no-room-another-category = Det er ikke plass til enda en kategori
core-community-no-room-between-those = Det er ikke plass mellom de kategoriene
core-community-no-room-between-those-channels = Det er ikke plass mellom de kanalene
core-community-category-sets-own-permissions = Denne kategorien har sine egne tillatelser, så en kanal i den trenger Administrere roller for å endre dem
core-community-duplicate-private-channel-read = Du kan ikke duplisere en privat kanal du ikke kan lese
core-community-channel-permissions-set-above = Denne kanalen har tillatelser satt over rollene dine, så bare noen over deg kan duplisere den
core-community-channel-made-but-not = Kanalen ble opprettet, men ikke alt ble kopiert over: { $error }
core-community-no-room-order-these = Det er ikke plass til å ordne disse
core-community-making-channel-private-needs = For å gjøre en kanal privat må fellesskapet bruke de nye rollene
core-community-only-edit-private-channel = Du kan bare redigere en privat kanal du kan lese
core-community-channel-public-every-member = Kanalen er offentlig: alle medlemmer leser den allerede
core-community-channel-is-public-every-member-already = Kanalen er offentlig – alle medlemmer leser den allerede
core-community-not-authorized-manage-channel = Du har ikke tillatelse til å administrere tilgangen til denne kanalen
core-community-channel-no-permission-less = Kanalen har ingen tilgangsrolle uten tillatelser å gi
core-community-channel-public-there-no = Kanalen er offentlig – det finnes ingen tilgang å trekke tilbake
core-community-owner-supreme-cannot-removed = Eieren står øverst og kan ikke fjernes
core-community-channel-access-role-not = Tilgangsrollen til denne kanalen er ikke brettet sammen ennå – prøv igjen når kontrollplanet leverer den
core-community-we-hold-no-key = Vi har ingen nøkkel til denne kanalen, så vi kan ikke bytte den
core-community-roster-read-whole-no = Medlemslisten kunne ikke leses i sin helhet, så ingen kanal ble byttet ennå
core-community-the-roster-couldn-t-be-read = Medlemslisten kunne ikke leses i sin helhet, så ingen kanal ble byttet ennå; prøver igjen ved neste oppfølging
core-community-too-many-invite-links = For mange invitasjonslenker å synkronisere: trekk tilbake noen eller la dem utløpe først
core-community-private-channel-key-not = Nøkkelen til denne private kanalen har ikke kommet ennå
core-community-copy-invite-list-read = En kopi av invitasjonslisten din kunne ikke leses, så den overskrives ikke: { $error }
core-community-channel-pins-sealed-under = De festede meldingene i denne kanalen er forseglet under en nøkkel du ikke har; å feste ville slettet dem
core-community-channel-already-holds-pins = Denne kanalen har allerede { $max } festede meldinger; løsne én først
core-community-message-not-found-device = Fant ikke meldingen i historikken på denne enheten
core-community-message-wrap-no-longer = Meldingens innpakning leveres ikke lenger av reléene til dette fellesskapet
core-community-message-from-key-epoch = Den meldingen er fra en nøkkelepoke denne enheten ikke lenger har
core-community-message-seal-form-cannot = Denne meldingens forseglede form kan ikke festes
core-community-message-proof-did-not = Beviset for denne meldingen ble ikke bekreftet
core-community-message-from-root-epoch = Den meldingen er fra en rotepoke denne enheten ikke lenger har
core-community-no-invite-list-found = Fant ingen invitasjonsliste å trekke tilbake fra
core-community-control-plane-read-whole = Kontrollplanet kunne ikke leses i sin helhet
core-community-invite-expired = Denne invitasjonen er utløpt
core-community-invite-link-been-revoked = Denne invitasjonslenken er trukket tilbake
core-community-invite-bundle-not-found = Fant ikke invitasjonspakken på reléene
core-community-timed-out-here-until = Du har tidsavbrudd her til { $time }
core-community-not-authorized-kick-member = Du har ikke tillatelse til å kaste ut dette medlemmet
core-community-only-time-out-members = Du kan bare gi tidsavbrudd til medlemmer under deg, med tillatelsen Gi medlemmer tidsavbrudd
core-community-nickname-hold-line-breaks = Et kallenavn kan ikke inneholde linjeskift eller kontrolltegn
core-community-nickname-most-characters = Et kallenavn kan ha maks { $max } tegn
core-community-change-nickname-here = Du kan ikke endre kallenavnet ditt her
core-community-only-change-nicknames-members = Du kan bare endre kallenavnene til medlemmer under deg, med tillatelsen Administrere kallenavn
core-community-do-not-outrank-member = Du står ikke over dette medlemmet
core-community-rescuing-stranded-members-requires = Å redde strandede medlemmer krever myndighet til å bytte nøkler (eier eller BAN)
core-community-rescue-requires-split-community = Redning krever et delt fellesskap (ingen kontrollnøkkel (pk) er hos oss)
core-community-dissolved-accepts-no-new = Dette fellesskapet er oppløst – det tar ikke imot flere modereringshandlinger
core-community-hide-message-channel = Du kan ikke skjule den meldingen i denne kanalen
core-community-only-owner-dissolve-community = Bare eieren kan oppløse et fellesskap
core-community-been-dissolved-cannot-founded = Dette fellesskapet er oppløst; det kan ikke stiftes på nytt
core-community-founding-requires-ban-permission = Ny stiftelse krever tillatelsen BAN og at du står over alle fjernede medlemmer
core-community-control-plane-too-deep = Kontrollplanet til fellesskapet er for dypt til å leses i sin helhet akkurat nå; ny stiftelse ble stoppet slik at ingen medlemmer blir igjen.
core-community-do-member = Du kan ikke gjøre det mot dette medlemmet
core-community-move-them-voice-channel = Flytt dem til en talekanal
core-community-banned-from-community = Du er utestengt fra dette fellesskapet
core-community-fragment-would-not-open = Et fragment lot seg ikke åpne, og det kan være den nyeste kopien – nekter å skrive
core-community-no-relay-we-write = Ingen relé vi skriver til, svarte på lesingen
core-community-hold-fragments-refusing-rewrite = Har { $count } av { $total } fragmenter – nekter å skrive om et sett vi ikke har lest fullstendig
core-community-tombstone-published-but-relays = Gravsteinen ble publisert, men finnes ikke på reléene
core-community-admin-rights-synced-device = Administratorrettighetene dine er ikke synkronisert på denne enheten ennå – åpne fellesskapet på nytt og prøv igjen
core-community-founded-mid-action-epoch = Fellesskapet ble stiftet på nytt midt i handlingen (epoke { $old } -> { $new }); prøv igjen
core-community-hold-community-staff-write = Du har ikke skrivenøkkelen til staben i dette fellesskapet, så du kan ikke gjøre noen til stab ennå
core-community-held-staff-write-key = Skrivenøkkelen til staben i dette fellesskapet er ødelagt; synkroniser på nytt før du gir opprykk
core-community-only-community-owner-grant = Bare eieren av fellesskapet kan gi @admin
core-community-only-community-owner-revoke = Bare eieren av fellesskapet kan trekke tilbake @admin
core-community-managing-roles-needs-manage = For å administrere roller trengs tillatelsen Administrere roller
core-community-role-current-state-could = Den nåværende tilstanden til denne rollen kunne ikke hentes; prøv igjen når reléene leverer kontrollplanet
core-community-holds-most-roles = Et fellesskap kan ha maks { $max } roller
core-community-there-no-room-beneath = Det er ikke plass under rollen din til en ny; endre rekkefølgen på rollene først
core-community-give-role-permissions-hold = Du kan ikke gi en rolle tillatelser du ikke har selv
core-community-only-edit-roles-beneath = Du kan bare redigere roller under din egen
core-community-role-channel-changed-once = Kanalen til en rolle kan ikke endres etter at den er opprettet
core-community-move-permissions-hold = Du kan ikke flytte «{ $role }»: den har tillatelser du ikke har
core-community-still-uses-legacy-roster = Dette fellesskapet bruker fortsatt den gamle medlemslisten
core-community-roles-read-try-again = Rollene i fellesskapet kunne ikke leses; prøv igjen
core-community-no-room-left-bottom = Det er ikke mer plass nederst; endre rekkefølgen på rollene først
core-community-only-move-roles-beneath = Du kan bare flytte roller under din egen, til et sted under din egen
core-community-no-room-between-those-roles-move = Det er ikke plass mellom de rollene; flytt en nabo først
core-community-moving-there-would-take = Å flytte «{ $role }» dit ville ta den fra medlemmer du ikke kan gi den til
core-community-only-delete-roles-beneath = Du kan bare slette roller under din egen
core-community-give-everyone-permissions-hold = Du kan ikke gi alle tillatelser du ikke har selv
core-community-only-channel-permissions-set = Bare kanaltillatelser kan settes per kanal
core-community-no-such-channel-category = Finner ingen slik kanal eller kategori
core-community-owner-holds-every-permission = Eieren har alle tillatelser overalt
core-community-only-set-permissions-hold = Du kan bare sette tillatelser du har selv, for roller og medlemmer under deg
core-community-syncing-swaps-permissions-set = Synkronisering bytter ut tillatelser du ikke kan sette; spør noen som kan
core-community-change-who-see-private = Du kan ikke endre hvem som kan se denne private kanalen: du har ikke tilgang til den selv.
core-community-device-hold-channel-key = Denne enheten har ikke nøkkelen til den kanalen
core-community-active-signer-account = Den aktive signereren er ikke denne kontoen
core-community-roster-read-whole-no-key-delivered = Medlemslisten kunne ikke leses i sin helhet; ingen nøkkel ble levert
core-community-only-owner-moves-community = Bare eieren kan flytte et fellesskap over til de nye rollene
core-community-already-uses-new-roles = Dette fellesskapet bruker allerede de nye rollene
core-community-moves-new-roles-most = Et fellesskap kan flyttes til de nye rollene med maks { $max } kanaler
core-community-too-many-roles-carry = For mange roller å ta med over
core-community-the-control-plane-couldn-t-be = Kontrollplanet kunne ikke leses i sin helhet; ingenting ble endret
core-community-member-holds-permissions-their = Dette medlemmet har tillatelser du ikke har, så avgjørelsene deres kan ikke beholdes; spør noen som har dem
core-community-member-decided-more-than = Dette medlemmet har bestemt mer enn én post kan romme; ingenting ble endret
core-community-member-earlier-record-being = Den tidligere posten til dette medlemmet leveres ikke; ingenting ble endret, prøv igjen om litt
core-community-only-owner-sets-owner = Bare eieren kan sette rollene til eieren
core-community-owner-holds-roles-only = Eieren har bare roller på de nye rollene
core-community-only-change-roles-members = Du kan bare endre rollene til medlemmer under deg
core-community-grant-beneath-own-role = Du kan ikke gi «{ $role }»: den er ikke under din egen rolle
core-community-remove-beneath-own-role = Du kan ikke fjerne «{ $role }»: den er ikke under din egen rolle
core-community-member-holds-most-roles = Et medlem kan ha maks { $max } roller
core-community-give-opens-access-someone = Du kan ikke gi { $what }: det gir tilgang til { $channels } du ikke har tilgang til. Noen med tilgang må gjøre det, eller du må få tilgang først.
core-community-member-current-grant-could = Den nåværende tildelingen til dette medlemmet kunne ikke hentes; prøv igjen når reléene leverer kontrollplanet
core-community-editing-banlist-needs-ban = For å redigere utestengelseslisten trengs tillatelsen BAN
core-community-you-do-not-outrank-a-member = Du står ikke over et medlem denne utestengelsen gjelder
core-community-private-channel-details-sealed = Detaljene til denne private kanalen er forseglet under en nøkkel denne enheten mangler
core-community-history-read-full-try = Historikken til dette fellesskapet kunne ikke leses i sin helhet; prøv igjen om et øyeblikk

core-move-relay-address = { $address } er ikke en relé-adresse
core-move-community-needs-least-one = Et fellesskap trenger minst ett relé
core-move-community-lists-most-relays = Et fellesskap kan ha maks { $max } reléer
core-move-answer = { $relay } svarte ikke
core-move-account-changed-during-move = Kontoen ble endret under flyttingen
core-move-accept-which-concord-community = { $relay } godtar ikke { $what }, som et Concord-fellesskap trenger, så ingenting ble endret. Den svarte: { $error }
core-move-rate-limiting-check-relay = Den begrenset hastigheten på sjekken, og et relé som slipper det det har godtatt under belastning, ville miste innlegg i dette fellesskapet når det er travelt.
core-move-said-saved-test-but = { $relay } sa at den lagret en test { $what }, men leverer den ikke tilbake, så ingenting ble endret.{ $load }
core-move-only-reached-over-device = { $relay } kan bare nås via { $kind }, og denne enheten bruker ikke { $kind } akkurat nå, så det kunne ikke sjekkes og ingenting ble endret.
core-move-checking = Sjekker { $relay }
core-move-checking-relays = Sjekker { $count ->
    [one] { $count } relé
   *[other] { $count } reléer
}
core-move-copying-message-history-far = Kopierer meldingshistorikk ({ $count } så langt)
core-move-refused-some-message-history = { $relay } avviste noe av meldingshistorikken ({ $error })
core-move-catching-up-anything-posted = Tar igjen alt som er skrevet i mellomtiden
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } kanalhistorikk
   *[other] { $count } kanalhistorikker
} kunne ikke leses i sin helhet fra de gamle reléene, så noen gamle innlegg kan mangle på de nye
core-move-reading-community-from-relays = Leser fellesskapet fra reléene
core-move-none-relays-could-read = Ingen av reléene kunne leses
core-move-read-end = { $relay } kunne ikke leses til slutten
core-move-read-whole = Det kunne ikke leses i sin helhet
core-move-community-rules-read-full = Reglene til dette fellesskapet kunne ikke leses i sin helhet ({ $error }), så ingenting ble endret.
core-move-parts-community-history-read = { $count ->
    [one] { $count } del
   *[other] { $count } deler
} av historikken til fellesskapet kunne ikke leses i sin helhet fra de gamle reléene
core-move-copying-community-structure = Kopierer strukturen til fellesskapet
core-move-accept-all-community-events = { $relay } godtok ikke alle hendelsene i fellesskapet, så ingenting ble endret. Den svarte: { $error }
core-move-confirming-holds = Bekrefter at { $relay } har det
core-move-accepted-community-events-but = { $relay } godtok hendelsene i fellesskapet, men leverer ikke alle tilbake, så ingenting ble endret.
core-move-announcing-move = Kunngjør flyttingen
core-move-community-no-longer-held = Dette fellesskapet er ikke lenger lagret
core-move-community-relays-changed-while = Reléene til fellesskapet ble endret mens flyttingen pågikk, så ingenting ble kunngjort; prøv igjen
core-move-none-current-relays-took = Ingen av de nåværende reléene tok imot kunngjøringen, så medlemmene kunne ikke få vite om flyttingen, og ingenting ble endret ({ $error })
core-move-take-announcement = { $relay } tok ikke imot kunngjøringen ({ $error })
core-move-updating-community-list = Oppdaterer fellesskapslisten din

core-channel-join-calls-channel = Du kan ikke bli med i anrop i denne kanalen
core-channel-only-channel-writers-post = Bare de som skriver i denne kanalen, kan skrive her

core-crypto-account-changed-before-write = Kontoen ble endret før denne skrivingen; nøkkelen er ikke lenger låst opp
core-crypto-decryption-failed-wrong-key = Dekrypteringen mislyktes (feil nøkkel eller ødelagte data)
core-crypto-account-key-derivation-from = Nøkkelavledningen til denne kontoen er fra en nyere Vector; oppdater for å låse den opp
core-crypto-account-key-derivation-record = Nøkkelavledningsposten til denne kontoen er skadet
core-crypto-account-encryption-changed-while = Krypteringen til denne kontoen ble endret under opplåsing; skriv inn PIN-koden på nytt
core-crypto-incorrect-password = Feil passord
core-crypto-encryption-failed = Krypteringen mislyktes: { $error }
core-crypto-file-too-large-encrypt = Filen er for stor til å krypteres som ett vedlegg (over 64 GiB)
core-crypto-refusing-download-name-outside = Nekter et nedlastingsnavn utenfor nedlastingsmappen
core-crypto-file-changed-while-being = Filen ble endret mens den ble sendt. Legg den ved på nytt for å sende den.

core-delete-account-changed-before-deletion = Kontoen ble endret før slettingen ble signert

core-emoji-pack-not-found-any = Fant ikke pakken på noe relé
core-emoji-equip-most-packs-remove = Du kan ha på maks { $max } pakker. Fjern én for å legge til en annen.
core-emoji-pack-hold-most-emojis = En pakke kan ha maks { $max } emojier.
core-emoji-cannot-delete-pack-own = Kan ikke slette en pakke du ikke eier
core-emoji-account-swapped-during-reorder = Kontoen ble byttet under omorganiseringen – avbrutt

core-send-too-large-send-once = For stor til å sendes: { $size } etter kryptering, reléer tar imot maks 64 KB
core-send-read-file = Kunne ikke lese filen: { $error }
core-send-upload-failed = Opplastingen mislyktes:
core-send-upload-failed-error = Opplastingen mislyktes: { $error }
core-send-no-relay-accepted-message = Ingen relé godtok meldingen.
core-send-failed-send-dm-after = Kunne ikke sende direktemeldingen etter { $max } forsøk (ingen relé godtok gift-wrap)
core-send-invalid-npub = Ugyldig npub: { $error }

core-i2p-service-port-i2p-sam = Tjenesten på port { $port } er ikke en I2P SAM-bro.
core-i2p-sam-port = SAM { $version } på port { $port }
core-i2p-not-answering = Svarer ikke
core-i2p-building = Bygger … { $seconds } s
core-i2p-off-i2p-only = Av (bare I2P)
core-i2p-no-outproxy-answering = Ingen outproxy svarer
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
core-i2p-router-sam-too-old = SAM på ruteren din er for gammel. Vector trenger 3.2 eller nyere.
core-i2p-router-speaks-sam-vector = Ruteren din snakker SAM { $version }. Vector trenger 3.2 eller nyere.
core-i2p-looking = Leter …
core-i2p-tunnels = Tunneler
core-i2p-ready = Klar
core-i2p-waiting = Venter …

core-image-svg-images-supported-use = SVG-bilder støttes ikke; bruk PNG, JPEG, GIF eller WebP
core-image-not-image-vector-read = Ikke et bilde Vector kan lese (PNG, JPEG, GIF eller WebP)
core-image-read-strip-metadata = Denne { $format }-filen kunne ikke leses for å fjerne metadataene
core-image-x-too-many-pixels = Dette bildet er { $width }x{ $height }: for mange piksler til å kodes på nytt
core-image-brought-under-kb = Dette bildet kan ikke komprimeres under { $size } KB
core-image-gif-declares-x-canvas = Denne GIF-en oppgir et lerret på { $width }x{ $height }; maks 4096x4096

core-inbox-i2p-only-their-inbox = Bare I2P er på, så innboksreléene deres er av.
core-inbox-their-inbox-relays-only = Innboksreléene deres kan bare nås via { $network }.
core-inbox-none-their-inbox-relays = Ingen av innboksreléene deres kan nås på dette nettverket.
core-inbox-i2p-only-vector-find = Bare I2P er på, så Vector finner ikke innboksreléene deres.
core-inbox-vector-find-their-inbox = Vector finner ikke innboksreléene deres på dette nettverket.

core-app-dms-no-per-message = Direktemeldinger har ikke utløp per melding
core-app-only-own-author-withdraw = Bare den som har sendt en reaksjon, kan trekke den tilbake
core-app-empty-image-file = Tom bildefil
core-app-no-blossom-servers-configured = Ingen Blossom-servere er satt opp
core-app-not-vector-invite-link = Ikke en Vector-invitasjonslenke
core-app-community-been-dissolved-invite = Dette fellesskapet er oppløst – invitasjonen ble fjernet
core-app-npub-hex-pubkey = { $bot } er ikke en npub eller hex-pubkey
core-app-empty-file = Tom fil
core-app-community-been-dissolved = Dette fellesskapet er oppløst
core-app-reacted-message-not-found = Fant ikke meldingen det ble reagert på
core-app-message-not-found-already = Fant ikke meldingen (allerede slettet?)
core-app-no-such-channel-community = Finner ingen slik kanal i dette fellesskapet
core-app-private-channel-no-key = Denne private kanalen har ingen nøkkel ennå (venter på levering av ny nøkkel)
core-app-moderation-tools-require-concord = Modereringsverktøy krever et Concord v2-fellesskap
core-app-policies-require-concord-v2 = Policyer krever et Concord v2-fellesskap
core-app-policy-exceeds-maximum-document = Policyen overskrider maksimal dokumentstørrelse
core-app-none-relays-answered = Ingen av reléene dine svarte
core-app-founding-requires-concord-v2 = Ny stiftelse krever et Concord v2-fellesskap
core-app-kicking-requires-concord-v2 = Utkasting krever et Concord v2-fellesskap
core-app-pins-only-available-concord = Festede meldinger er bare tilgjengelig i Concord v2-fellesskap
core-app-message-not-pinned = Den meldingen er ikke festet
core-app-pin-carries-no-attachment = Denne festede meldingen har ikke noe vedlegg
core-app-roles-need-concord-v2 = Roller krever et Concord v2-fellesskap
core-app-new-roles-channel-access = Med de nye rollene settes kanaltilgang på kanalen
core-app-needs-concord-v2-community = Dette krever et Concord v2-fellesskap
core-app-rescuing-requires-concord-v2 = Redning krever et Concord v2-fellesskap
core-app-community-image-url-refused = URL-en til fellesskapsbildet ble avvist: { $error }
core-app-community-image-too-large = Fellesskapsbildet er for stort
core-app-community-image-failed-integrity = Fellesskapsbildet besto ikke integritetskontrollen
core-app-relay-address = { $relay } er ikke en relé-adresse
core-app-voice-relay-https-address = { $relay }: et talerelé er en https://-adresse
core-app-most-voice-relays = Maks { $max } talereléer
core-app-join-leave-messages-go = Meldinger om at noen blir med eller forlater, går til en chatkanal
core-app-new-members-start-public = Nye medlemmer starter i en offentlig tekst- eller forumkanal
core-app-send-uncompressed-share = { $error }; send den ukomprimert for å dele den som den er
core-app-invalid-nsec = Ugyldig nsec: { $error }

core-media-file-changed-while-being = Filen ble endret mens den ble flyttet inn
core-media-keep-file = Kunne ikke beholde filen: { $error }

core-net-only-http-urls-allowed = Bare HTTP(S)-URL-er er tillatt
core-net-private-internal-ip-addresses = Private/interne IP-adresser er ikke tillatt
core-net-local-hostnames-not-allowed = Lokale vertsnavn er ikke tillatt
core-net-vector-open-local-proxy = Vector kunne ikke åpne sin lokale proxy.
core-net-network-changed = Nettverket ble endret.

core-embed-not-post-article-video = Ikke en referanse til et innlegg, en artikkel eller en video
core-embed-not-found-any-relay = Ikke funnet på noe relé
core-embed-repost-say-what-reposted = Denne reposten sier ikke hva den repostet
core-embed-reposted-post-wasn-found = Fant ikke innlegget som ble repostet
core-embed-unsupported-nostr-event-kind = Nostr-hendelse som ikke støttes (type { $kind })

core-notify-sent-message = Sendte en melding
core-notify-sent-you-a-message = Sendte deg en melding
core-notify-new-message = Ny melding
core-notify-received-message = Du har fått en melding

core-pins-pin-up-chats-unpin = Du kan feste opptil { $max } chatter – løsne én først
core-pins-chat-not-pinned = Den chatten er ikke festet

core-profile-relays-one-vector-read = Profilen din på reléene er ikke en Vector kan lese, så den ble latt være som den er
core-profile-find-profile-relays = Fant ikke profilen din på reléene dine
core-profile-read-profile-from-relays = Kunne ikke lese profilen din fra reléene dine

core-rail-arranged-newer-version-vector = Dette sidefeltet ble ordnet av en nyere versjon av Vector
core-rail-holds-most-folders = Et sidefelt kan ha maks { $max } mapper
core-rail-no-such-folder = Finner ingen slik mappe
core-rail-no-such-row = Finner ingen slik rad
core-rail-no-such-community = Finner ikke det fellesskapet

core-download-file-exceeds-maximum-download = Filen overskrider maksimal nedlastingsstørrelse
core-download-cancelled = Nedlastingen ble avbrutt
core-download-failed-prepare-download = Kunne ikke forberede nedlastingen
core-download-failed-save-download = Kunne ikke lagre nedlastingen

core-expiry-message-already-expired = Den meldingen har allerede utløpt

core-signer-network-changed-try-again = Nettverket ble endret. Prøv igjen.
core-signer-connected-yet = Signereren din er ikke tilkoblet ennå.
core-signer-invalid-bunker-url = Ugyldig bunker-URL: { $error }

core-start-pinned = Det kan ikke festes
core-start-pins-were-arranged-newer = Festingene dine ble ordnet av en nyere Vector; oppdater for å endre dem
core-start-holds-up-pins = Start har plass til opptil { $max } festede

core-sync-archive-full-chats = Arkivet er fullt ({ $max } chatter)
core-sync-still-syncing-settings-try = Synkroniserer fortsatt innstillingene dine, prøv igjen om et øyeblikk
core-sync-list-full-would-no = Denne listen er full: den ville ikke lenger passet i én hendelse

core-tor-exit-timed-out-reaching = Tor-utgangen fikk tidsavbrudd under forsøket på å nå denne serveren.
core-tor-timed-out-building-path = Tor fikk tidsavbrudd under bygging av en rute. Prøv igjen.
core-tor-server-refused-connection-from = Denne serveren avviste tilkoblingen fra Tor.
core-tor-no-tor-exit-allows = Ingen Tor-utgang tillater denne porten.
core-tor-exit-find-server = Tor-utgangen fant ikke denne serveren.
core-tor-exit-reach-server = Tor-utgangen kunne ikke nå denne serveren.
core-tor-server-closed-connection = Denne serveren lukket tilkoblingen.
core-tor-relays-busy-try-again = Tor-reléene er opptatt. Prøv igjen.
core-tor-onion-service-found = Denne onion-tjenesten ble ikke funnet.
core-tor-onion-service-online-right = Denne onion-tjenesten er ikke på nett akkurat nå.
core-tor-reach-onion-service = Kunne ikke nå denne onion-tjenesten.
core-tor-onion-service-answered-incorrectly = Denne onion-tjenesten svarte feil.
core-tor-onion-service-needs-key = Denne onion-tjenesten trenger en nøkkel Vector ikke har.
core-tor-onion-address-valid = Den onion-adressen er ikke gyldig.
core-tor-reach-server = Tor kunne ikke nå denne serveren.
core-tor-needs-data-directories = Tor trenger datamappene sine.
core-tor-timed-out-after = Tor fikk tidsavbrudd etter { $seconds } s.
core-tor-closed-connection = Tor lukket tilkoblingen.
core-tor-program-port-tor = Programmet på denne porten er ikke Tor.
core-tor-refused-vector-connection = Tor avviste tilkoblingen fra Vector.
core-tor-answered-incorrectly = Tor svarte feil.
core-tor-exit-policy-refused-connection = Utgangspolicyen til Tor avviste denne tilkoblingen.
core-tor-exit-reach-server-network = Tor-utgangen kunne ikke nå nettverket til denne serveren.
core-tor-onion-service-descriptor-invalid = Beskrivelsen av denne onion-tjenesten er ugyldig.
core-tor-waiting-tor-port-open = Venter på Tor på port { $port }. Åpne Tor Browser eller start tor.
core-tor-waiting-tor-open-tor = Venter på Tor. Åpne Tor Browser eller start tor.
core-tor-vector-built-without-tor = Vector ble bygget uten `tor`-funksjonen.
core-tor-install-via-brew-install = Installer via `brew install obfs4proxy`.
core-tor-install-via-apt-install = Installer via `apt install obfs4proxy` (eller pakkebehandleren i distroen din).
core-tor-download-obfs4proxy-exe-from = Last ned `obfs4proxy.exe` fra torproject.org og legg den til i PATH.
core-tor-obfs4-supported-android-yet = Obfs4 støttes ikke på Android ennå.
core-tor-install-obfs4proxy-platform-add = Installer `obfs4proxy` for plattformen din og legg den til i PATH.
core-tor-obfs4-bridges-configured-but = Obfs4-broer er satt opp, men `obfs4proxy` (eller `lyrebird`) ble ikke funnet. { $hint }
core-tor-not-running = Tor kjører ikke

core-transfer-code-look-right-number = Den koden ser ikke riktig ut. Den er et tall og tre ord, som 7-orbit-lemon-stage.
core-transfer-one-code-words-check = «{ $word }» er ikke et av kodeordene. Sjekk stavemåten.
core-transfer-account-no-key-device = Denne kontoen har ingen nøkkel på denne enheten å flytte
core-transfer-newer-transfer-replaced-one = En nyere overføring erstattet denne
core-transfer-no-transfer-running = Ingen overføring pågår
core-transfer-codes-match-check-code = Kodene stemte ikke. Sjekk koden og prøv igjen.
core-transfer-another-device-tried-use = En annen enhet prøvde å bruke denne koden, så overføringen stoppet. Start på nytt med en ny kode.
core-transfer-both-devices-signed-new = Begge enhetene er logget inn. Velg Logg inn med en annen enhet på innloggingsskjermen på den nye enheten.
core-transfer-neither-device-signed-signed = Ingen av enhetene er logget inn. Åpne Innstillinger på enheten som er logget inn, og velg Logg inn på en annen enhet.
core-transfer-other-device-running-different = Den andre enheten kjører en annen versjon av Vector. Oppdater begge og prøv igjen.
core-transfer-declined-other-device = Overføringen ble avslått på den andre enheten din.
core-transfer-account-arrive-intact-nothing = Kontoen kom ikke fram intakt, så ingenting ble lagret. Prøv igjen.
core-transfer-number-entered-wrong-too = Tallet ble skrevet inn feil for mange ganger. Start på nytt.
core-transfer-something-went-wrong-between = Noe gikk galt mellom enhetene. Prøv igjen.
core-transfer-both-devices-same-side = Begge enhetene er på samme side av overføringen. Én må være logget inn og den andre ny.
core-transfer-the-number-was-entered-wrong-too = Tallet ble skrevet inn feil for mange ganger på den andre enheten din. Start på nytt.
core-transfer-other-device-stopped-waiting = Den andre enheten din sluttet å vente. Start på nytt.
core-transfer-cancelled-other-device = Overføringen ble avbrutt på den andre enheten din.
core-transfer-lost-connection-relays-check = Mistet forbindelsen til reléene. Sjekk tilkoblingen din og at klokken på enheten går riktig.
core-transfer-nothing-happened-while-transfer = Ingenting skjedde på en stund, så overføringen stoppet. Start på nytt når du er klar.
core-transfer-code-expired-start-again = Koden har utløpt. Start på nytt for å få en ny.
core-transfer-reach-relays-check-connection = Kunne ikke nå reléene. Sjekk tilkoblingen din og prøv igjen.

core-network-valid-server-address = Det er ikke en gyldig serveradresse.
core-network-enter-b32-i2p-address = Skriv inn en .b32.i2p-adresse.
core-network-enter-onion-address = Skriv inn en .onion-adresse.
core-network-addresses-supported-yet = { $kind }-adresser støttes ikke ennå.
core-network-already-running = Et nettverk kjører allerede.
core-network-add-up-8-outproxies = Du kan legge til opptil 8 outproxyer.
core-network-enter-name-up-32 = Skriv inn et navn på opptil 32 tegn.
core-network-enter-b32-i2p-i2p = Skriv inn en .b32.i2p- eller .i2p-adresse.
core-network-outproxy-already-list = Denne outproxyen er allerede i listen.
core-network-keep-one-outproxy-turn = Behold én outproxy på, eller slå på bare I2P.
core-network-save-applies-until-vector = Kunne ikke lagre dette. Det gjelder til Vector starter på nytt.
core-network-i2p-address = I2P-adresse
core-network-vector-still-connecting = Vector kobler fortsatt til.
core-network-still-connecting = { $network } kobler fortsatt til.
core-network-cant-reach-tor = Får ikke kontakt med Tor på 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Dette I2P-navnet finnes ikke i adresseboken til ruteren din. Bruk .b32.i2p-adressen.
core-network-i2p-address-online-right = Denne I2P-adressen er ikke på nett akkurat nå.
core-network-outproxy-reach-server = Outproxyen { $name } kunne ikke nå denne serveren.
core-network-no-outproxy-here-allows = Ingen outproxy her tillater port { $port }.
core-network-timed-out = Tidsavbrudd.
core-network-use-wss-ws-i2p = Bruk wss://, eller ws:// for en .i2p- eller .onion-adresse.
core-network-relay-url-must-include = Relé-URL-en må inneholde en vert
core-network-server-only-reachable-over = Denne serveren kan bare nås via { $network }.
core-network-vector-reach-addresses-yet = Vector kan ikke nå { $network }-adresser ennå.
core-network-i2p-only-server-off = Bare I2P er på, så denne serveren er av.
core-network-i2p-reach-bare-ip = I2P kan ikke nå en bar IP-adresse.
core-network-local-addresses-reachable-over = Lokale adresser kan ikke nås via I2P.
core-network-blocked = Blokkert: { $detail }
core-network-inside = Inne i { $network }
core-network-through = Via { $address }
core-network-through-tor = Via Tor
core-network-through-outproxy = Via outproxyen { $name }
core-network-through-an-outproxy = Via en outproxy
core-network-build-include = Denne versjonen inneholder ikke { $network }.
core-network-look-up-i2p-only = Kan ikke slås opp i modusen Bare I2P.
core-network-relay-list = Dette reléet oppgir ikke { $noun }.
core-network-relay-lists = Dette reléet oppgir { $noun }.
core-network-checked-serves = Sjekket. Den betjener { $host }.
core-network-address-serve-vector-use = Denne adressen betjener ikke { $host }. Vector bruker den ikke.
core-network-connect-check-address = Koble til { $network } for å sjekke denne adressen.
core-network-server-no-yet = Denne serveren har ingen { $address } ennå.
core-network-cancelled = Avbrutt.

core-wallpaper-image-too-large-mb = Bildet er for stort ({ $size } MB). Bakgrunnsbilder kan være maks { $max } MB.
core-wallpaper-wallpapers-must-image-files = Bakgrunnsbilder må være bildefiler.
core-wallpaper-svg-too-complex-use = Den SVG-en er for kompleks til å brukes som bakgrunnsbilde.
core-wallpaper-no-wallpaper-preview-publish = Ingen forhåndsvisning av bakgrunnsbilde å publisere. Velg et bilde først.
core-wallpaper-upload-failed = Opplasting av bakgrunnsbilde mislyktes: { $error }
core-wallpaper-send-wallpaper-check-relays = Kunne ikke sende bakgrunnsbildet. Sjekk at reléene du og kontakten din deler, kan nås, og prøv igjen. ({ $error })
core-wallpaper-download-failed = Nedlasting av bakgrunnsbilde mislyktes: { $error }
core-wallpaper-remove-wallpaper-check-relays = Kunne ikke fjerne bakgrunnsbildet. Sjekk at reléene du og kontakten din deler, kan nås, og prøv igjen. ({ $error })

core-permission-read-clipboard = Lese utklippstavlen
core-permission-write-clipboard = Skrive til utklippstavlen
core-permission-autoplay-media = Spille av medier automatisk
core-permission-screen-capture = Skjermopptak
core-permission-midi-devices = MIDI-enheter
core-permission-keep-screen = Holde skjermen på
core-permission-speaker-selection = Valg av høyttaler
core-permission-light-sensor = Lyssensor
core-permission-access-microphone-voice-chat = Få tilgang til mikrofonen din for talechat eller opptak
core-permission-access-camera-video-calls = Få tilgang til kameraet ditt for videoanrop eller bilder
core-permission-access-device-location = Få tilgang til posisjonen til enheten din
core-permission-read-text-from-clipboard = Lese tekst fra utklippstavlen din
core-permission-copy-text-clipboard = Kopiere tekst til utklippstavlen din
core-permission-enter-fullscreen-mode = Gå til fullskjermmodus
core-permission-automatically-play-audio-video = Spille av lyd og video automatisk
core-permission-capture-screen-window = Ta opp skjermen eller vinduet ditt
core-permission-connect-midi-instruments-controllers = Koble til MIDI-instrumenter og -kontrollere
core-permission-play-video-floating-window = Spille av video i et flytende vindu
core-permission-prevent-screen-from-sleeping = Hindre at skjermen går i hvile
core-permission-choose-which-speaker-use = Velge hvilken høyttaler som brukes til lyd
core-permission-detect-device-acceleration-movement = Registrere akselerasjon og bevegelse på enheten
core-permission-detect-device-rotation-orientation = Registrere rotasjon og retning på enheten
core-permission-access-compass-magnetic-field = Få tilgang til kompass og data om magnetfelt
core-permission-detect-ambient-light-levels = Registrere omgivelseslys
core-permission-connect-bluetooth-devices = Koble til Bluetooth-enheter
core-permission-camera = Kamera
core-permission-location = Posisjon
core-permission-fullscreen = Fullskjerm
core-permission-accelerometer = Akselerometer
core-permission-gyroscope = Gyroskop
core-permission-magnetometer = Magnetometer
core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = En oppføring beholder App-ID-en sin
core-miniapp-only-publisher-edit-listing = Bare utgiveren kan redigere denne oppføringen
core-miniapp-realtime-unavailable = Sanntid er utilgjengelig: { $error }
core-miniapp-not-community-channel = Ikke en fellesskapskanal
core-miniapp-invalid-mini-app = Ugyldig Mini App: { $error }
core-miniapp-invalid-manifest-too-large = Ugyldig manifest: for stort
core-miniapp-invalid-manifest = Ugyldig manifest: { $error }
core-search-prepare-failed = Kunne ikke forberede søket: { $error }
core-search-query-failed = Kunne ikke kjøre søket: { $error }
