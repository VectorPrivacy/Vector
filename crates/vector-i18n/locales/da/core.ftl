core-upload-stalled-accepted-nothing-bytes = Upload gik i stå: { $server } har ikke accepteret noget i { $seconds }s ({ $sent } af { $total } bytes sendt)
core-upload-stalled-received-all-bytes = Upload gik i stå: { $server } modtog alle { $total } bytes, men svarede ikke inden for { $seconds }s
core-upload-request-failed = Upload-anmodningen mislykkedes: { $error }
core-upload-no-upload-attempts-were = Der blev ikke gjort nogen uploadforsøg
core-upload-accepted-upload-but-blob = { $server } accepterede uploaden, men bloben kan ikke hentes
core-upload-no-media-server-configured = Der er ikke konfigureret nogen medieserver.
core-upload-accept-files = { $host } accepterer ikke { $kind }-filer.
core-upload-refused-files-before = { $host } har tidligere afvist filer på { $size }.
core-upload-today-upload-allowance-used = Dagens uploadkvote på { $limit } hos { $host } er brugt op ({ $used } uploadet indtil videre). Den nulstilles ved midnat UTC.
core-upload-today-s-upload-allowance-on-is = Dagens uploadkvote hos { $host } er brugt op. Den nulstilles ved midnat UTC.
core-upload-storage-full-delete-some = Din lagerplads hos { $host } er fuld ({ $used } af { $limit }). Slet nogle filer dér, eller brug en anden server.
core-upload-storage-full = Din lagerplads hos { $host } er fuld.
core-upload-allows-files-up-account = { $host } tillader filer på op til { $limit } for din konto.
core-upload-accept-file-large = { $host } accepterer ikke en så stor fil.
core-upload-accept-kind-file = { $host } accepterer ikke denne type fil.
core-upload-only-takes-uploads-from = { $host } tager kun imod uploads fra Vector-konti, den genkender. { $detail }
core-upload-rate-limiting-try-again = { $host } begrænser din hastighed; prøv igen om { $seconds }s.
core-upload-is-rate-limiting-you-try-again = { $host } begrænser din hastighed; prøv igen om lidt.
core-upload-out-space = { $host } har ikke mere plads.
core-upload-blocked-file = { $host } har blokeret denne fil.
core-upload-vector-checking-time-relays = Vector tjekker tiden med dine relays; prøv igen om et øjeblik.
core-upload-turn-decentralised-clock-settings = Slå Decentraliseret ur til i Indstillinger, eller indstil denne enheds ur til at opdatere automatisk.
core-upload-rejected-upload-signature-timestamp = { $host } afviste tidsstemplet på uploadsignaturen – denne enheds ur kan være forkert.
core-upload-rejected-upload-authorization = { $host } afviste upload-autorisationen ({ $detail }).
core-upload-hit-internal-error = { $host } fik en intern fejl.
core-upload-refused-vector-upload-signature = { $host } afviste Vectors uploadsignatur ({ $detail }).
core-upload-having-trouble-http = { $host } har problemer (HTTP { $status }).
core-upload-request-failed-short = Upload-anmodningen mislykkedes
core-upload-cancelled = Upload annulleret
core-upload-stalled = Upload gik i stå
core-upload-stopped-accepting-file-mid = { $host } holdt op med at modtage filen midt i overførslen.
core-upload-could-not-reached = { $host } kunne ikke nås.
core-upload-altered-file-instead-storing = { $host } ændrede filen i stedet for at gemme den.
core-upload-no-media-server-is-configured-add = Der er ikke konfigureret nogen medieserver. Tilføj en under Indstillinger → Netværk.
core-upload-no-media-server-accepted = Ingen medieserver accepterede filen:
core-upload-i2p-only-media-servers = Kun I2P er slået til, så dine medieservere er slukket.
core-upload-take-uploads-from-account = { $host } tager ikke imod uploads fra denne konto.
core-upload-allows-files-up = { $host } tillader filer på op til { $bytes }.
core-upload-invalid-server-url = Ugyldig server-URL: { $error }
core-upload-clock-slow = { $host } siger, at denne enheds ur går cirka { $span } for langsomt. { $hint }
core-upload-clock-fast = { $host } siger, at denne enheds ur går cirka { $span } for hurtigt. { $hint }
core-span-seconds = { $count ->
    [one] { $count } sekund
   *[other] { $count } sekunder
}
core-span-minutes = { $count ->
    [one] { $count } minut
   *[other] { $count } minutter
}
core-span-hours = { $count ->
    [one] { $count } time
   *[other] { $count } timer
}
core-span-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dage
}
core-media-server-url-cannot-empty = URL'en må ikke være tom
core-media-server-url-must-use-https = URL'en skal bruge https:// eller http://
core-media-server-url-must-include-host = URL'en skal indeholde en vært
core-media-server-invalid-url = Ugyldig URL: { $error }
core-reaction-message-reached-reaction-limit = Denne besked har nået sin grænse for reaktioner
core-reaction-used-all-new-reactions = Du har brugt alle dine nye reaktioner på denne besked
core-call-calls-not-available = Opkald er ikke tilgængelige
core-call-voice-available-platform-yet = Tale er endnu ikke tilgængelig på denne platform
core-call-not-available-platform = Ikke tilgængelig på denne platform
core-call-not-valid-npub = Ikke en gyldig npub
core-call-leave-voice-channel-first = Forlad talekanalen først
core-call-already-call = Du er allerede i et opkald
core-call-no-incoming-call-accept = Intet indgående opkald at besvare
core-call-no-call = Intet opkald
core-call-they-cannot-receive-video = Vedkommende kan ikke modtage video
core-call-screen-recording-off-vector = Skærmoptagelse er slået fra for Vector i Systemindstillinger
core-voice-not-call = Ikke i dette opkald
core-voice-unavailable = Tale er ikke tilgængelig: { $error }
core-voice-end-call-first = Afslut dit opkald først
core-voice-channel = Det er ikke en talekanal
core-voice-channel-key-hasn-arrived = Denne kanals nøgle er endnu ikke ankommet
core-voice-connect-channel = Du kan ikke oprette forbindelse til denne kanal
core-voice-share-video-channel = Du kan ikke dele video i denne kanal
core-voice-not-in-that-call = Ikke i det opkald
core-voice-moderator-muted-call = En moderator har gjort dig lydløs i dette opkald
core-voice-moderator-deafened-call = En moderator har gjort dig døv i dette opkald
core-voice-video-ready-call-yet = Video er endnu ikke klar i dette opkald
core-voice-they-share-video-here = Vedkommende kan ikke dele video her
core-voice-no-such-channel = Ingen sådan kanal
core-preset-one-message = { $count ->
    [one] { $count } hit
   *[other] { $count } hit
} i én besked
core-preset-window = { $count ->
    [one] { $count } hit
   *[other] { $count } hit
} i tidsvinduet
core-preset-trips = Udløses ved { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } ord
   *[other] { $count } ord
} på listen, matchet som hele ord, medmindre du sætter * omkring dem.
core-preset-link-domains = Linkdomæner
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } domæne
   *[other] { $count } domæner
} blokeret, inklusive underdomæner.
core-preset-same-message-repeated = Samme besked gentaget
core-preset-one-account-posting-same = Én konto skriver det samme igen og igen inden for { $minutes ->
    [one] { $minutes } minut
   *[other] { $minutes } minutter
}. Store/små bogstaver, tegnsætning og tal ignoreres, så det hjælper ikke at ændre dem.
core-preset-one-account-posting-the-same-thing = Én konto skriver det samme igen og igen. Store/små bogstaver, tegnsætning og tal ignoreres, så det hjælper ikke at ændre dem.
core-preset-posting-too-fast = Skriver for hurtigt
core-preset-one-account-messages-counted = Én kontos beskeder, talt over et vilkårligt tidsrum på { $seconds ->
    [one] { $seconds } sekund
   *[other] { $seconds } sekunder
}, uanset hvad de siger.
core-preset-mass-tagging = Massetagging
core-preset-how-many-distinct-people = Hvor mange FORSKELLIGE personer én besked nævner. At tagge den samme person flere gange tæller kun én gang.
core-preset-many-accounts-one-line = Mange konti, én linje
core-preset-more-separate-accounts-posting = { $count } eller flere separate konti, der skriver den samme linje på samme tid. Typisk for et raid.
core-preset-join-flood = Tilmeldingsflod
core-preset-more-joins-within-minutes = { $count } eller flere tilmeldinger inden for { $minutes ->
    [one] { $minutes } minut
   *[other] { $minutes } minutter
}.
core-preset-new-account = Ny konto
core-preset-joined-less-than-hours = Tilmeldt for mindre end { $hours ->
    [one] { $hours } time
   *[other] { $hours } timer
} siden.
core-preset-barely-posted = Har knap skrevet noget
core-preset-posted-most = Har højst skrevet { $count ->
    [one] { $count } besked
   *[other] { $count } beskeder
}.
core-preset-someone-posts-word-from = Nogen skriver et ord fra din liste.
core-preset-words-catch = Ord, der skal fanges
core-preset-one-per-line-use = Ét pr. linje. Brug *ord* for at matche inde i længere ord.
core-preset-someone-posts-link-domain = Nogen skriver et link til et domæne på din liste.
core-preset-domains-block = Domæner, der skal blokeres
core-preset-one-per-line-matches = Ét pr. linje. Matcher domænet og dets underdomæner.
core-preset-one-account-posting-same-thing-over-over = Én konto skriver det samme igen og igen inden for en halv time. Store/små bogstaver, tegnsætning og tal ignoreres, så det hjælper ikke at ændre dem.
core-preset-one-message-naming-crowd = Én besked, der nævner en hel flok. Tæller forskellige personer, så tyve pings til samme person er stadig én person – irriterende, men ikke et raid.
core-preset-one-account-posting-faster = Én konto, der skriver hurtigere, end et menneske rimeligvis kan taste, uanset hvad der står. Fanger en spammer, der varierer sin tekst lige nok til at se anderledes ud hver gang.
core-preset-over-how-many-seconds = Over hvor mange sekunder
core-preset-span-counts-within-10 = Tidsrummet, der tælles inden for. 10 fanger et udbrud; 60 fanger en vedvarende flod.
core-preset-separate-accounts-posting-same = Separate konti, der skriver den samme linje på samme tid. Typisk for et raid.
core-preset-vector-defaults = Vectors standarder
core-preset-raid-detection-running-here = Raid-registrering, der allerede kører her. Åbn den for at læse hver regel, eller gem din egen version.
core-preset-swarm-fresh-accounts-posting = En sværm af nye konti, der skriver én linje
core-preset-built-anti-raid-policy = En indbygget anti-raid-politik: opdager raids proaktivt og advarer dig med en liste over mistænkte, så du hurtigt kan handle.
core-preset-what-these-rules-do = Hvad disse regler gør
core-preset-every-rule-runs-here = Alle regler, der kører her, i rækkefølge.
core-preset-how-much-takes-trip = Hvor meget der skal til for at udløse en regel, og hvor sikkert resultatet er.
core-preset-scam-links = Svindellinks
core-preset-blocks-link-shorteners-redirectors = Blokerer linkforkortere og omdirigeringer, som svindel gemmer sig bag.
core-preset-claim-airdrop-bit-ly = Hent din airdrop på bit.ly/…
core-preset-only-catches-shorteners-bundled = Fanger kun forkortere på den medfølgende liste plus de domæner, du selv tilføjer.
core-preset-also-block-these-domains = Blokér også disse domæner
core-preset-one-per-line-bundled = Ét pr. linje. Den medfølgende liste over forkortere er altid med.
core-preset-never-flag-these-domains = Markér aldrig disse domæner
core-preset-own-links-docs-anything = Dine egne links, dokumenter, alt hvad du stoler på.
core-preset-no-spam = Ingen spam
core-preset-same-message-over-over = Den samme besked igen og igen, fra én konto eller mange.
core-preset-same-pitch-twelve-times = Den samme salgstale, tolv gange
core-preset-counts-shapes-not-words = Tæller mønstre, ikke ord: at ændre store/små bogstaver, tegnsætning eller tal hjælper ikke en spammer.
core-preset-word-filter = Ordfilter
core-preset-any-list-words-choose = Enhver liste over ord, du vælger, med undtagelser pr. kanal.
core-preset-spoilers-slurs-scam-phrase = Spoilere, skældsord eller en svindelsætning
core-preset-whole-words-default-filtering = Som standard hele ord, så filtrering af "art" lader "start" være i fred.
core-preset-allowed-these-channels = Tilladt i disse kanaler
core-preset-filter-ignores-these-channels = Filteret ignorerer helt disse kanaler.
core-preset-mass-tagging-name = Massetagging
core-preset-one-message-names-crowd = Én besked, der nævner en hel flok i stedet for en person.
core-preset-post-tagging-twelve-people = Et opslag, der tagger tolv personer på én gang
core-preset-counts-distinct-people-per = Tæller forskellige personer pr. besked: at pinge én person tyve gange tæller som én, for det er det.
core-preset-announcement-channels-where-tagging = Meddelelseskanaler, hvor pointen er at tagge alle.
core-preset-rate-limit = Hastighedsgrænse
core-preset-too-many-messages-too = For mange beskeder for hurtigt fra én konto, uanset hvad de siger.
core-preset-twelve-messages-ten-seconds = Tolv beskeder på ti sekunder
core-preset-counts-messages-not-content = Tæller beskeder, ikke indhold: en hurtig skriver i en livlig kanal kan udløse den, så se en forhåndsvisning, før du slår den til.
core-preset-start-from-scratch = Start fra bunden
core-preset-empty-policy-name-add = En tom politik. Giv den et navn, tilføj de regler, du vil have, og se en forhåndsvisning, før noget kører.
core-preset-whatever-community-actually-needs = Hvad end dette fællesskab faktisk har brug for
core-preset-policy-no-rules-catches = En politik uden regler fanger ingenting, og forhåndsvisningen vil fortælle dig det.
core-preset-policy-name = Politiknavn
core-preset-what-will-see-list = Det, du vil se på listen.
core-preset-add-many-like-any = Tilføj så mange, du vil. Hver enkelt kan dømme på egen hånd.
core-preset-these-channels-ignored-entirely = Disse kanaler ignoreres helt.
core-preset-new-policy = Ny politik
core-preset-words = Ord
core-preset-patterns = Mønstre
core-preset-rules = Regler
core-preset-expressions = { $count ->
    [one] { $count } udtryk
   *[other] { $count } udtryk
} matchet mod hver besked.
core-preset-hits = { $count ->
    [one] { $count } hit
   *[other] { $count } hit
}
core-preset-then = { $first }, derefter { $next }
core-policy-posted-same-message-other = Skrev den samme besked som { $count } { $count ->
    [one] andet medlem
   *[other] andre medlemmer
} – “{ $quoted }”
core-policy-joined-burst = Tilmeldt i et udbrud på { $count }
core-policy-barely-posted = Har knap skrevet noget
core-policy-repeated-one-message-times = Gentog én besked { $count ->
    [one] én gang
   *[other] { $count } gange
}
core-policy-posted-flagged-link = Skrev { $count ->
    [one] { $count } markeret link
   *[other] { $count } markerede links
}
core-policy-posted-flagged-link-s = Skrev { $count ->
    [one] { $count } markeret link
   *[other] { $count } markerede links
}: { $domains }
core-policy-used-time = Brugte { $name } { $count ->
    [one] (én gang)
   *[other] ({ $count } gange)
}
core-policy-matched-rule = Matchede reglen { $rule }
core-policy-long-standing-member = Mangeårigt medlem
core-policy-sent-messages = Sendte { $count ->
    [one] { $count } besked
   *[other] { $count } beskeder
} på { $seconds }s
core-raid-community-owner = Fællesskabets ejer
core-raid-holds-role = Har en rolle
core-raid-posted-same-message-other = Skrev den samme besked som { $count } { $count ->
    [one] andet medlem
   *[other] andre medlemmer
}
core-raid-joined-last-24h = Tilmeldt inden for de seneste 24 t
core-raid-never-posted = Har aldrig skrevet noget
core-raid-only-message = Kun { $count ->
    [one] { $count } besked
   *[other] { $count } beskeder
}
core-raid-repeats-one-message = Gentager én besked
core-raid-long-standing-active-member = Mangeårigt, aktivt medlem
core-raid-varied-conversation-history = Varieret samtalehistorik
core-community-svg-supported-community-icons = SVG understøttes ikke til fællesskabsikoner eller bannere
core-community-relay-stopped-answering = Relayet holdt op med at svare
core-community-still-connecting-wait-moment = { $network } forbinder stadig. Vent et øjeblik, og prøv igen.
core-community-none-community-relays-reachable = Ingen af dette fællesskabs relays kan nås på { $network }.
core-community-no-relay-accepted-event = Intet relay accepterede hændelsen
core-community-no-relay-accepted-the-event-within = Intet relay accepterede hændelsen inden for { $seconds }s
core-community-only-community-staff-hold = Kun fællesskabets staff har dette fællesskabs skrivenøgle; bed en admin om at sende din forfremmelse igen
core-community-already-invite-link-labeled = Du har allerede et invitationslink med navnet “{ $label }”. Vælg et andet navn.
core-community-needs-permission = { $action } kræver tilladelsen { $permission }
core-community-category-needs-name = En kategori skal have et navn
core-community-holds-most-categories = Et fællesskab kan højst have { $max } kategorier
core-community-no-room-another-category = Der er ikke plads til endnu en kategori
core-community-no-room-between-those = Der er ikke plads mellem de kategorier
core-community-no-room-between-those-channels = Der er ikke plads mellem de kanaler
core-community-category-sets-own-permissions = Denne kategori angiver sine egne tilladelser, så en kanal i den kræver Administrér roller for at ændre dem
core-community-duplicate-private-channel-read = Du kan ikke duplikere en privat kanal, du ikke kan læse
core-community-channel-permissions-set-above = Denne kanal har tilladelser angivet over dine roller, så kun en person over dig kan duplikere den
core-community-channel-made-but-not = Kanalen blev oprettet, men ikke alt blev kopieret over på den: { $error }
core-community-no-room-order-these = Der er ikke plads til at sortere disse
core-community-making-channel-private-needs = For at gøre en kanal privat skal fællesskabet bruge de nye roller
core-community-only-edit-private-channel = Du kan kun redigere en privat kanal, du kan læse
core-community-channel-public-every-member = Kanalen er offentlig: alle medlemmer kan allerede læse den
core-community-channel-is-public-every-member-already = Kanalen er offentlig – alle medlemmer kan allerede læse den
core-community-not-authorized-manage-channel = Ingen tilladelse til at administrere denne kanals adgang
core-community-channel-no-permission-less = Kanalen har ingen adgangsrolle uden tilladelser, der kan gives
core-community-channel-public-there-no = Kanalen er offentlig – der er ingen adgang at tilbagekalde
core-community-owner-supreme-cannot-removed = Ejeren står over alle og kan ikke fjernes
core-community-channel-access-role-not = Denne kanals adgangsrolle er endnu ikke slået sammen – prøv igen, når kontrolplanet leverer den
core-community-we-hold-no-key = Vi har ingen nøgle til denne kanal, så vi kan ikke rotere den
core-community-roster-read-whole-no = Medlemslisten kunne ikke læses i sin helhed, så ingen kanal er roteret endnu
core-community-the-roster-couldn-t-be-read = Medlemslisten kunne ikke læses i sin helhed, så ingen kanal er roteret endnu; prøver igen ved næste opfølgning
core-community-too-many-invite-links = For mange invitationslinks til at synkronisere: tilbagekald nogle, eller lad dem udløbe først
core-community-private-channel-key-not = Denne private kanals nøgle er endnu ikke ankommet
core-community-copy-invite-list-read = En kopi af din invitationsliste kunne ikke læses, så den overskrives ikke: { $error }
core-community-channel-pins-sealed-under = Denne kanals fastgjorte beskeder er forseglet under en nøgle, du ikke har; at fastgøre ville slette dem
core-community-channel-already-holds-pins = Denne kanal har allerede { $max } fastgjorte beskeder; frigør en først
core-community-message-not-found-device = Beskeden blev ikke fundet i denne enheds historik
core-community-message-wrap-no-longer = Beskedens indpakning leveres ikke længere af dette fællesskabs relays
core-community-message-from-key-epoch = Den besked stammer fra en nøgleepoke, som denne enhed ikke længere har
core-community-message-seal-form-cannot = Denne beskeds forseglingsform kan ikke fastgøres
core-community-message-proof-did-not = Denne beskeds bevis kunne ikke bekræftes
core-community-message-from-root-epoch = Den besked stammer fra en rodepoke, som denne enhed ikke længere har
core-community-no-invite-list-found = Der blev ikke fundet nogen invitationsliste at tilbagekalde fra
core-community-control-plane-read-whole = Kontrolplanet kunne ikke læses i sin helhed
core-community-invite-expired = Denne invitation er udløbet
core-community-invite-link-been-revoked = Dette invitationslink er blevet tilbagekaldt
core-community-invite-bundle-not-found = Invitationspakken blev ikke fundet på relays
core-community-timed-out-here-until = Du er i timeout her indtil { $time }
core-community-not-authorized-kick-member = Ingen tilladelse til at smide dette medlem ud
core-community-only-time-out-members = Du kan kun sætte medlemmer under dig i timeout, med Sæt medlemmer i timeout
core-community-nickname-hold-line-breaks = Et kaldenavn kan ikke indeholde linjeskift eller kontroltegn
core-community-nickname-most-characters = Et kaldenavn må højst være på { $max } tegn
core-community-change-nickname-here = Du kan ikke ændre dit kaldenavn her
core-community-only-change-nicknames-members = Du kan kun ændre kaldenavne for medlemmer under dig, med Administrér kaldenavne
core-community-do-not-outrank-member = Du står ikke over dette medlem
core-community-rescuing-stranded-members-requires = Redning af strandede medlemmer kræver rotationsbeføjelse (ejer eller BAN)
core-community-rescue-requires-split-community = Redning kræver et delt fællesskab (ingen kontrolnøgle (control pk) i besiddelse)
core-community-dissolved-accepts-no-new = Dette fællesskab er opløst – det accepterer ingen nye moderationshandlinger
core-community-hide-message-channel = Du kan ikke skjule den besked i denne kanal
core-community-only-owner-dissolve-community = Kun ejeren kan opløse et fællesskab
core-community-been-dissolved-cannot-founded = Dette fællesskab er blevet opløst; det kan ikke genetableres
core-community-founding-requires-ban-permission = Genetablering kræver tilladelsen BAN og at du står over alle fjernede medlemmer
core-community-control-plane-too-deep = Fællesskabets kontrolplan er for dybt til at kunne læses fuldt ud lige nu; genetableringen blev stoppet, så intet medlem efterlades.
core-community-do-member = Du kan ikke gøre det ved dette medlem
core-community-move-them-voice-channel = Flyt vedkommende til en talekanal
core-community-banned-from-community = Du er bandlyst fra dette fællesskab
core-community-fragment-would-not-open = Et fragment kunne ikke åbnes, og det kan være den nyeste kopi – nægter at skrive
core-community-no-relay-we-write = Intet relay, vi skriver til, besvarede læsningen
core-community-hold-fragments-refusing-rewrite = Har { $count } af { $total } fragmenter – nægter at omskrive et sæt, vi ikke har læst fuldt ud
core-community-tombstone-published-but-relays = Gravstenen blev udgivet, men findes ikke på relays
core-community-admin-rights-synced-device = Dine admin-rettigheder er endnu ikke synkroniseret på denne enhed – åbn fællesskabet igen, og prøv igen
core-community-founded-mid-action-epoch = Fællesskabet blev genetableret midt i handlingen (epoke { $old } -> { $new }); prøv igen
core-community-hold-community-staff-write = Du har ikke dette fællesskabs skrivenøgle for staff, så du kan ikke forfremme til staff endnu
core-community-held-staff-write-key = Dette fællesskabs gemte skrivenøgle for staff er beskadiget; synkronisér igen, før du forfremmer
core-community-only-community-owner-grant = Kun fællesskabets ejer kan give @admin
core-community-only-community-owner-revoke = Kun fællesskabets ejer kan tilbagekalde @admin
core-community-managing-roles-needs-manage = Administration af roller kræver tilladelsen Administrér roller
core-community-role-current-state-could = Denne rolles nuværende tilstand kunne ikke hentes; prøv igen, når relays leverer kontrolplanet
core-community-holds-most-roles = Et fællesskab kan højst have { $max } roller
core-community-there-no-room-beneath = Der er ikke plads under din rolle til en ny; omarrangér rollerne først
core-community-give-role-permissions-hold = Du kan ikke give en rolle tilladelser, du ikke selv har
core-community-only-edit-roles-beneath = Du kan kun redigere roller under din egen
core-community-role-channel-changed-once = En rolles kanal kan ikke ændres, når den er oprettet
core-community-move-permissions-hold = Du kan ikke flytte "{ $role }": den har tilladelser, du ikke har
core-community-still-uses-legacy-roster = Dette fællesskab bruger stadig den gamle medlemsliste
core-community-roles-read-try-again = Fællesskabets roller kunne ikke læses; prøv igen
core-community-no-room-left-bottom = Der er ikke mere plads i bunden; omarrangér rollerne først
core-community-only-move-roles-beneath = Du kan kun flytte roller under din egen, til en placering under din egen
core-community-no-room-between-those-roles-move = Der er ikke plads mellem de roller; flyt en nabo først
core-community-moving-there-would-take = Hvis du flytter "{ $role }" dertil, ville den blive fjernet fra medlemmer, du ikke kan give den til
core-community-only-delete-roles-beneath = Du kan kun slette roller under din egen
core-community-give-everyone-permissions-hold = Du kan ikke give alle tilladelser, du ikke selv har
core-community-only-channel-permissions-set = Kun kanaltilladelser kan angives pr. kanal
core-community-no-such-channel-category = Ingen sådan kanal eller kategori
core-community-owner-holds-every-permission = Ejeren har alle tilladelser overalt
core-community-only-set-permissions-hold = Du kan kun angive tilladelser, du selv har, for roller og medlemmer under dig
core-community-syncing-swaps-permissions-set = Synkronisering ombytter tilladelser, du ikke kan angive; bed en, der kan
core-community-change-who-see-private = Du kan ikke ændre, hvem der kan se denne private kanal: du har ikke selv adgang til den.
core-community-device-hold-channel-key = Denne enhed har ikke den kanals nøgle
core-community-active-signer-account = Den aktive signer er ikke denne konto
core-community-roster-read-whole-no-key-delivered = Medlemslisten kunne ikke læses i sin helhed; ingen nøgle blev leveret
core-community-only-owner-moves-community = Kun ejeren kan flytte et fællesskab til de nye roller
core-community-already-uses-new-roles = Dette fællesskab bruger allerede de nye roller
core-community-moves-new-roles-most = Et fællesskab kan flyttes til de nye roller med højst { $max } kanaler
core-community-too-many-roles-carry = For mange roller til at føre med over
core-community-the-control-plane-couldn-t-be = Kontrolplanet kunne ikke læses i sin helhed; intet blev ændret
core-community-member-holds-permissions-their = Dette medlem har tilladelser, som du ikke har, så deres beslutninger kan ikke bevares; bed en, der har dem
core-community-member-decided-more-than = Dette medlem har truffet flere beslutninger, end én post kan rumme; intet blev ændret
core-community-member-earlier-record-being = Dette medlems tidligere post leveres ikke; intet blev ændret, prøv igen om lidt
core-community-only-owner-sets-owner = Kun ejeren kan angive ejerens roller
core-community-owner-holds-roles-only = Ejeren har kun roller på de nye roller
core-community-only-change-roles-members = Du kan kun ændre roller for medlemmer under dig
core-community-grant-beneath-own-role = Du kan ikke give "{ $role }": den er ikke under din egen rolle
core-community-remove-beneath-own-role = Du kan ikke fjerne "{ $role }": den er ikke under din egen rolle
core-community-member-holds-most-roles = Et medlem kan højst have { $max } roller
core-community-give-opens-access-someone = Du kan ikke give { $what }: det åbner adgang til { $channels }, som du ikke har adgang til. En person med adgang skal gøre det, eller du skal først få adgang.
core-community-member-current-grant-could = Dette medlems nuværende tildeling kunne ikke hentes; prøv igen, når relays leverer kontrolplanet
core-community-editing-banlist-needs-ban = Redigering af bandlysningslisten kræver tilladelsen BAN
core-community-you-do-not-outrank-a-member = Du står ikke over et medlem, som denne bandlysning gælder
core-community-private-channel-details-sealed = Denne private kanals oplysninger er forseglet under en nøgle, som denne enhed mangler
core-community-history-read-full-try = Dette fællesskabs historik kunne ikke læses fuldt ud; prøv igen om et øjeblik
core-move-relay-address = { $address } er ikke en relay-adresse
core-move-community-needs-least-one = Et fællesskab skal have mindst ét relay
core-move-community-lists-most-relays = Et fællesskab kan højst have { $max } relays
core-move-answer = { $relay } svarede ikke
core-move-account-changed-during-move = Kontoen blev ændret under flytningen
core-move-accept-which-concord-community = { $relay } accepterer ikke { $what }, som et Concord-fællesskab har brug for, så intet blev ændret. Det svarede: { $error }
core-move-rate-limiting-check-relay = Det begrænsede hastigheden på kontrollen, og et relay, der taber det, det accepterer, under belastning, ville miste dette fællesskabs opslag, når der er travlt.
core-move-said-saved-test-but = { $relay } sagde, at det gemte en test af { $what }, men leverer den ikke tilbage, så intet blev ændret.{ $load }
core-move-only-reached-over-device = { $relay } kan kun nås via { $kind }, og denne enhed bruger ikke { $kind } lige nu, så det kunne ikke kontrolleres, og intet blev ændret.
core-move-checking = Kontrollerer { $relay }
core-move-checking-relays = Kontrollerer { $count ->
    [one] { $count } relay
   *[other] { $count } relays
}
core-move-copying-message-history-far = Kopierer beskedhistorik ({ $count } indtil videre)
core-move-refused-some-message-history = { $relay } afviste noget af beskedhistorikken ({ $error })
core-move-catching-up-anything-posted = Indhenter alt, der er skrevet i mellemtiden
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } kanalhistorik
   *[other] { $count } kanalhistorikker
} kunne ikke læses i sin helhed fra de gamle relays, så nogle gamle opslag kan mangle på de nye
core-move-reading-community-from-relays = Læser fællesskabet fra dets relays
core-move-none-relays-could-read = Ingen af dets relays kunne læses
core-move-read-end = { $relay } kunne ikke læses til ende
core-move-read-whole = Det kunne ikke læses i sin helhed
core-move-community-rules-read-full = Dette fællesskabs regler kunne ikke læses fuldt ud ({ $error }), så intet blev ændret.
core-move-parts-community-history-read = { $count ->
    [one] { $count } del
   *[other] { $count } dele
} af fællesskabets historik kunne ikke læses i sin helhed fra de gamle relays
core-move-copying-community-structure = Kopierer fællesskabets struktur
core-move-accept-all-community-events = { $relay } accepterede ikke alle fællesskabets hændelser, så intet blev ændret. Det svarede: { $error }
core-move-confirming-holds = Bekræfter, at { $relay } har det
core-move-accepted-community-events-but = { $relay } accepterede fællesskabets hændelser, men leverer dem ikke alle tilbage, så intet blev ændret.
core-move-announcing-move = Annoncerer flytningen
core-move-community-no-longer-held = Dette fællesskab er ikke længere i besiddelse
core-move-community-relays-changed-while = Fællesskabets relays blev ændret, mens flytningen kørte, så intet blev annonceret; prøv igen
core-move-none-current-relays-took = Ingen af de nuværende relays tog imod annonceringen, så medlemmer kunne ikke få besked om flytningen, og intet blev ændret ({ $error })
core-move-take-announcement = { $relay } tog ikke imod annonceringen ({ $error })
core-move-updating-community-list = Opdaterer din fællesskabsliste
core-channel-join-calls-channel = Du kan ikke deltage i opkald i denne kanal
core-channel-only-channel-writers-post = Kun denne kanals skribenter kan skrive her
core-crypto-account-changed-before-write = Kontoen blev ændret før denne skrivning; dens nøgle er ikke længere låst op
core-crypto-decryption-failed-wrong-key = Dekryptering mislykkedes (forkert nøgle eller beskadigede data)
core-crypto-account-key-derivation-from = Denne kontos nøgleafledning stammer fra en nyere Vector; opdatér for at låse den op
core-crypto-account-key-derivation-record = Denne kontos nøgleafledningspost er beskadiget
core-crypto-account-encryption-changed-while = Denne kontos kryptering blev ændret under oplåsningen; indtast din PIN igen
core-crypto-incorrect-password = Forkert adgangskode
core-crypto-encryption-failed = Kryptering mislykkedes: { $error }
core-crypto-file-too-large-encrypt = Filen er for stor til at blive krypteret som én vedhæftning (over 64 GiB)
core-crypto-refusing-download-name-outside = Nægter et downloadnavn uden for download-mappen
core-crypto-file-changed-while-being = Filen blev ændret, mens den blev sendt. Vedhæft den igen for at sende den.
core-delete-account-changed-before-deletion = Kontoen blev ændret, før sletningen blev signeret
core-emoji-pack-not-found-any = Pakken blev ikke fundet på nogen relay
core-emoji-equip-most-packs-remove = Du kan højst udstyre { $max } pakker. Fjern en for at tilføje en anden.
core-emoji-pack-hold-most-emojis = En pakke kan højst indeholde { $max } emojis.
core-emoji-cannot-delete-pack-own = Du kan ikke slette en pakke, du ikke ejer
core-emoji-account-swapped-during-reorder = Kontoen blev skiftet under omarrangeringen – afbrudt
core-send-too-large-send-once = For stor til at sende: { $size } efter kryptering, relays tager højst 64 KB
core-send-read-file = Filen kunne ikke læses: { $error }
core-send-upload-failed = Upload mislykkedes:
core-send-upload-failed-error = Upload mislykkedes: { $error }
core-send-no-relay-accepted-message = Intet relay accepterede beskeden.
core-send-failed-send-dm-after = Kunne ikke sende DM efter { $max } forsøg (ingen relays accepterede gave-indpakningen)
core-send-invalid-npub = Ugyldig npub: { $error }
core-i2p-service-port-i2p-sam = Tjenesten på port { $port } er ikke en I2P SAM-bro.
core-i2p-sam-port = SAM { $version } på port { $port }
core-i2p-not-answering = Svarer ikke
core-i2p-building = Opbygger… { $seconds }s
core-i2p-off-i2p-only = Fra (kun I2P)
core-i2p-no-outproxy-answering = Ingen outproxy svarer
core-i2p-through = Via { $name }
core-i2p-not-used-yet = Ikke brugt endnu
core-i2p-reach-i2p-router-127 = Kan ikke nå din I2P-router på 127.0.0.1:{ $port }.
core-i2p-router-open-session = Din router kunne ikke åbne en session: { $error }
core-i2p-lost-i2p-session-reconnecting = Mistede I2P-sessionen. Forbinder igen.
core-i2p-refused-port = Afviste port { $port } ({ $code })
core-i2p-busy = Optaget ({ $code })
core-i2p-router-closed-session = Routeren lukkede sessionen
core-i2p-router-closed-connection = Routeren lukkede forbindelsen
core-i2p-no-router-answered-port = Ingen router svarede på port { $port }
core-i2p-found-router-sam = Fandt en router. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Ingen router svarede på denne port.
core-i2p-port-sam-bridge = Denne port er ikke en SAM-bro.
core-i2p-router-asks-sam-username = Din router beder om et SAM-brugernavn og en adgangskode.
core-i2p-router-turned-down-sam = Din router afviste SAM-brugernavnet eller adgangskoden.
core-i2p-router-sam-too-old = Din routers SAM er for gammel. Vector kræver 3.2 eller nyere.
core-i2p-router-speaks-sam-vector = Din router bruger SAM { $version }. Vector kræver 3.2 eller nyere.
core-i2p-looking = Leder…
core-i2p-tunnels = Tunneler
core-i2p-ready = Klar
core-i2p-waiting = Venter…
core-image-svg-images-supported-use = SVG-billeder understøttes ikke; brug PNG, JPEG, GIF eller WebP
core-image-not-image-vector-read = Ikke et billede, som Vector kan læse (PNG, JPEG, GIF eller WebP)
core-image-read-strip-metadata = Denne { $format } kunne ikke læses for at fjerne dens metadata
core-image-x-too-many-pixels = Dette billede er { $width }x{ $height }: for mange pixels til at kode om
core-image-brought-under-kb = Dette billede kan ikke bringes under { $size } KB
core-image-gif-declares-x-canvas = Denne GIF angiver et lærred på { $width }x{ $height }; højst 4096x4096
core-inbox-i2p-only-their-inbox = Kun I2P er slået til, så deres indbakke-relays er slukket.
core-inbox-their-inbox-relays-only = Deres indbakke-relays kan kun nås via { $network }.
core-inbox-none-their-inbox-relays = Ingen af deres indbakke-relays kan nås på dette netværk.
core-inbox-i2p-only-vector-find = Kun I2P er slået til, så Vector kan ikke finde deres indbakke-relays.
core-inbox-vector-find-their-inbox = Vector kan ikke finde deres indbakke-relays på dette netværk.
core-app-dms-no-per-message = DM'er har ingen udløbstid pr. besked
core-app-only-own-author-withdraw = Kun reaktionens egen forfatter kan trække den tilbage
core-app-empty-image-file = Tom billedfil
core-app-no-blossom-servers-configured = Ingen Blossom-servere konfigureret
core-app-not-vector-invite-link = Ikke et Vector-invitationslink
core-app-community-been-dissolved-invite = Dette fællesskab er blevet opløst – invitationen blev fjernet
core-app-npub-hex-pubkey = { $bot } er ikke en npub eller hex-pubkey
core-app-empty-file = Tom fil
core-app-community-been-dissolved = Dette fællesskab er blevet opløst
core-app-reacted-message-not-found = Beskeden, der blev reageret på, blev ikke fundet
core-app-message-not-found-already = Beskeden blev ikke fundet (måske allerede slettet?)
core-app-no-such-channel-community = Ingen sådan kanal i dette fællesskab
core-app-private-channel-no-key = Denne private kanal har endnu ingen nøgle (afventer levering af ny nøgle)
core-app-moderation-tools-require-concord = Moderationsværktøjer kræver et Concord v2-fællesskab
core-app-policies-require-concord-v2 = Politikker kræver et Concord v2-fællesskab
core-app-policy-exceeds-maximum-document = Politikken overskrider den maksimale dokumentstørrelse
core-app-none-relays-answered = Ingen af dine relays svarede
core-app-founding-requires-concord-v2 = Genetablering kræver et Concord v2-fællesskab
core-app-kicking-requires-concord-v2 = At smide ud kræver et Concord v2-fællesskab
core-app-pins-only-available-concord = Fastgjorte beskeder findes kun i Concord v2-fællesskaber
core-app-message-not-pinned = Den besked er ikke fastgjort
core-app-pin-carries-no-attachment = Denne fastgjorte besked har ingen vedhæftning
core-app-roles-need-concord-v2 = Roller kræver et Concord v2-fællesskab
core-app-new-roles-channel-access = Med de nye roller angives kanaladgang på selve kanalen
core-app-needs-concord-v2-community = Dette kræver et Concord v2-fællesskab
core-app-rescuing-requires-concord-v2 = Redning kræver et Concord v2-fællesskab
core-app-community-image-url-refused = Fællesskabets billed-URL blev afvist: { $error }
core-app-community-image-too-large = Fællesskabets billede er for stort
core-app-community-image-failed-integrity = Fællesskabets billede bestod ikke integritetskontrollen
core-app-relay-address = { $relay } er ikke en relay-adresse
core-app-voice-relay-https-address = { $relay }: et talerelay er en https://-adresse
core-app-most-voice-relays = Højst { $max } talerelays
core-app-join-leave-messages-go = Beskeder om tilmelding og afmelding sendes til en chatkanal
core-app-new-members-start-public = Nye medlemmer starter i en offentlig tekst- eller forumkanal
core-app-send-uncompressed-share = { $error }; send den ukomprimeret for at dele den, som den er
core-app-invalid-nsec = Ugyldig nsec: { $error }
core-media-file-changed-while-being = Filen blev ændret, mens den blev flyttet ind
core-media-keep-file = Filen kunne ikke beholdes: { $error }
core-net-only-http-urls-allowed = Kun HTTP(S)-URL'er er tilladt
core-net-private-internal-ip-addresses = Private/interne IP-adresser er ikke tilladt
core-net-local-hostnames-not-allowed = Lokale værtsnavne er ikke tilladt
core-net-vector-open-local-proxy = Vector kunne ikke åbne sin lokale proxy.
core-net-network-changed = Netværket blev ændret.
core-embed-not-post-article-video = Ikke en reference til et opslag, en artikel eller en video
core-embed-not-found-any-relay = Ikke fundet på nogen relay
core-embed-repost-say-what-reposted = Dette genopslag siger ikke, hvad det genpostede
core-embed-reposted-post-wasn-found = Det genpostede opslag blev ikke fundet
core-embed-unsupported-nostr-event-kind = Ikke-understøttet Nostr-hændelse (kind { $kind })
core-notify-sent-message = Sendte en besked
core-notify-sent-you-a-message = Sendte dig en besked
core-notify-new-message = Ny besked
core-notify-received-message = Du har modtaget en besked
core-pins-pin-up-chats-unpin = Du kan fastgøre op til { $max } chats – frigør en først
core-pins-chat-not-pinned = Den chat er ikke fastgjort
core-profile-relays-one-vector-read = Din profil på relays er ikke en, som Vector kan læse, så den blev ladt uændret
core-profile-find-profile-relays = Kunne ikke finde din profil på dine relays
core-profile-read-profile-from-relays = Kunne ikke læse din profil fra dine relays
core-rail-arranged-newer-version-vector = Dette sidepanel er indrettet af en nyere version af Vector
core-rail-holds-most-folders = Et sidepanel kan højst have { $max } mapper
core-rail-no-such-folder = Ingen sådan mappe
core-rail-no-such-row = Ingen sådan række
core-rail-no-such-community = Intet sådant fællesskab
core-download-file-exceeds-maximum-download = Filen overskrider den maksimale downloadstørrelse
core-download-cancelled = Download annulleret
core-download-failed-prepare-download = Kunne ikke forberede downloaden
core-download-failed-save-download = Kunne ikke gemme downloaden
core-expiry-message-already-expired = Den besked er allerede udløbet
core-signer-network-changed-try-again = Netværket blev ændret. Prøv igen.
core-signer-connected-yet = Din signer er endnu ikke forbundet.
core-signer-invalid-bunker-url = Ugyldig bunker-URL: { $error }
core-start-pinned = Det kan ikke fastgøres
core-start-pins-were-arranged-newer = Dine fastgjorte elementer er indrettet af en nyere Vector; opdatér for at ændre dem
core-start-holds-up-pins = Start kan rumme op til { $max } fastgjorte elementer
core-sync-archive-full-chats = Arkivet er fuldt ({ $max } chats)
core-sync-still-syncing-settings-try = Synkroniserer stadig dine indstillinger, prøv igen om et øjeblik
core-sync-list-full-would-no = Denne liste er fuld: den ville ikke længere være i én hændelse
core-tor-exit-timed-out-reaching = Tor-exit'en fik timeout, da den forsøgte at nå denne server.
core-tor-timed-out-building-path = Tor fik timeout under opbygning af en sti. Prøv igen.
core-tor-server-refused-connection-from = Denne server afviste forbindelsen fra Tor.
core-tor-no-tor-exit-allows = Ingen Tor-exit tillader denne port.
core-tor-exit-find-server = Tor-exit'en kunne ikke finde denne server.
core-tor-exit-reach-server = Tor-exit'en kunne ikke nå denne server.
core-tor-server-closed-connection = Denne server lukkede forbindelsen.
core-tor-relays-busy-try-again = Tor-relays er optaget. Prøv igen.
core-tor-onion-service-found = Denne onion-tjeneste kan ikke findes.
core-tor-onion-service-online-right = Denne onion-tjeneste er ikke online lige nu.
core-tor-reach-onion-service = Kunne ikke nå denne onion-tjeneste.
core-tor-onion-service-answered-incorrectly = Denne onion-tjeneste svarede forkert.
core-tor-onion-service-needs-key = Denne onion-tjeneste kræver en nøgle, som Vector ikke har.
core-tor-onion-address-valid = Den onion-adresse er ikke gyldig.
core-tor-reach-server = Tor kunne ikke nå denne server.
core-tor-needs-data-directories = Tor har brug for sine datamapper.
core-tor-timed-out-after = Tor fik timeout efter { $seconds }s.
core-tor-closed-connection = Tor lukkede forbindelsen.
core-tor-program-port-tor = Programmet på denne port er ikke Tor.
core-tor-refused-vector-connection = Tor afviste Vectors forbindelse.
core-tor-answered-incorrectly = Tor svarede forkert.
core-tor-exit-policy-refused-connection = Tors exit-politik afviste denne forbindelse.
core-tor-exit-reach-server-network = Tor-exit'en kunne ikke nå denne servers netværk.
core-tor-onion-service-descriptor-invalid = Denne onion-tjenestes beskrivelse er ugyldig.
core-tor-waiting-tor-port-open = Venter på Tor på port { $port }. Åbn Tor Browser, eller start tor.
core-tor-waiting-tor-open-tor = Venter på Tor. Åbn Tor Browser, eller start tor.
core-tor-vector-built-without-tor = Vector blev bygget uden funktionen `tor`.
core-tor-install-via-brew-install = Installér via `brew install obfs4proxy`.
core-tor-install-via-apt-install = Installér via `apt install obfs4proxy` (eller din distributions pakkehåndtering).
core-tor-download-obfs4proxy-exe-from = Download `obfs4proxy.exe` fra torproject.org, og føj den til PATH.
core-tor-obfs4-supported-android-yet = Obfs4 understøttes endnu ikke på Android.
core-tor-install-obfs4proxy-platform-add = Installér `obfs4proxy` til din platform, og føj den til PATH.
core-tor-obfs4-bridges-configured-but = Obfs4-broer er konfigureret, men `obfs4proxy` (eller `lyrebird`) blev ikke fundet. { $hint }
core-tor-not-running = Tor kører ikke
core-transfer-code-look-right-number = Den kode ser ikke rigtig ud. Den består af et tal og tre ord, som 7-orbit-lemon-stage.
core-transfer-one-code-words-check = "{ $word }" er ikke et af kodeordene. Tjek stavningen.
core-transfer-account-no-key-device = Denne konto har ingen nøgle på denne enhed at flytte
core-transfer-newer-transfer-replaced-one = En nyere overførsel erstattede denne
core-transfer-no-transfer-running = Ingen overførsel kører
core-transfer-codes-match-check-code = Koderne passede ikke sammen. Tjek koden, og prøv igen.
core-transfer-another-device-tried-use = En anden enhed forsøgte at bruge denne kode, så overførslen blev stoppet. Start forfra med en ny kode.
core-transfer-both-devices-signed-new = Begge enheder er logget ind. Vælg Log ind med en anden enhed på login-skærmen på den nye enhed.
core-transfer-neither-device-signed-signed = Ingen af enhederne er logget ind. Åbn Indstillinger på din loggede-ind enhed, og vælg Log ind på en anden enhed.
core-transfer-other-device-running-different = Den anden enhed kører en anden version af Vector. Opdatér begge, og prøv igen.
core-transfer-declined-other-device = Overførslen blev afvist på din anden enhed.
core-transfer-account-arrive-intact-nothing = Kontoen ankom ikke intakt, så intet blev gemt. Prøv igen.
core-transfer-number-entered-wrong-too = Tallet blev indtastet forkert for mange gange. Start forfra.
core-transfer-something-went-wrong-between = Noget gik galt mellem enhederne. Prøv igen.
core-transfer-both-devices-same-side = Begge enheder er på samme side af overførslen. Den ene skal være logget ind og den anden ny.
core-transfer-the-number-was-entered-wrong-too = Tallet blev indtastet forkert for mange gange på din anden enhed. Start forfra.
core-transfer-other-device-stopped-waiting = Din anden enhed holdt op med at vente. Start forfra.
core-transfer-cancelled-other-device = Overførslen blev annulleret på din anden enhed.
core-transfer-lost-connection-relays-check = Mistede forbindelsen til relays. Tjek din forbindelse, og at enhedens ur er rigtigt.
core-transfer-nothing-happened-while-transfer = Der skete ikke noget i et stykke tid, så overførslen blev stoppet. Start forfra, når du er klar.
core-transfer-code-expired-start-again = Koden er udløbet. Start forfra for at få en ny.
core-transfer-reach-relays-check-connection = Kunne ikke nå relays. Tjek din forbindelse, og prøv igen.
core-network-valid-server-address = Det er ikke en gyldig serveradresse.
core-network-enter-b32-i2p-address = Indtast en .b32.i2p-adresse.
core-network-enter-onion-address = Indtast en .onion-adresse.
core-network-addresses-supported-yet = { $kind }-adresser understøttes endnu ikke.
core-network-already-running = Et netværk kører allerede.
core-network-add-up-8-outproxies = Du kan tilføje op til 8 outproxies.
core-network-enter-name-up-32 = Indtast et navn på op til 32 tegn.
core-network-enter-b32-i2p-i2p = Indtast en .b32.i2p- eller .i2p-adresse.
core-network-outproxy-already-list = Denne outproxy er allerede på listen.
core-network-keep-one-outproxy-turn = Hold én outproxy slået til, eller slå Kun I2P til.
core-network-save-applies-until-vector = Kunne ikke gemme dette. Det gælder, indtil Vector genstarter.
core-network-i2p-address = I2P-adresse
core-network-vector-still-connecting = Vector forbinder stadig.
core-network-still-connecting = { $network } forbinder stadig.
core-network-cant-reach-tor = Kan ikke nå Tor på 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Dette I2P-navn står ikke i din routers adressebog. Brug dets .b32.i2p-adresse.
core-network-i2p-address-online-right = Denne I2P-adresse er ikke online lige nu.
core-network-outproxy-reach-server = Outproxyen { $name } kunne ikke nå denne server.
core-network-no-outproxy-here-allows = Ingen outproxy her tillader port { $port }.
core-network-timed-out = Fik timeout.
core-network-use-wss-ws-i2p = Brug wss://, eller ws:// til en .i2p- eller .onion-adresse.
core-network-relay-url-must-include = Relay-URL'en skal indeholde en vært
core-network-server-only-reachable-over = Denne server kan kun nås via { $network }.
core-network-vector-reach-addresses-yet = Vector kan endnu ikke nå { $network }-adresser.
core-network-i2p-only-server-off = Kun I2P er slået til, så denne server er slukket.
core-network-i2p-reach-bare-ip = I2P kan ikke nå en rå IP-adresse.
core-network-local-addresses-reachable-over = Lokale adresser kan ikke nås via I2P.
core-network-blocked = Blokeret: { $detail }
core-network-inside = Inde i { $network }
core-network-through = Via dens { $address }
core-network-through-tor = Via Tor
core-network-through-outproxy = Via outproxyen { $name }
core-network-through-an-outproxy = Via en outproxy
core-network-build-include = Denne build indeholder ikke { $network }.
core-network-look-up-i2p-only = Kan ikke slås op i tilstanden Kun I2P.
core-network-relay-list = Dette relay angiver ikke { $noun }.
core-network-relay-lists = Dette relay angiver { $noun }.
core-network-checked-serves = Kontrolleret. Den betjener { $host }.
core-network-address-serve-vector-use = Denne adresse betjener ikke { $host }. Vector vil ikke bruge den.
core-network-connect-check-address = Opret forbindelse til { $network } for at kontrollere denne adresse.
core-network-server-no-yet = Denne server har endnu ingen { $address }.
core-network-cancelled = Annulleret.
core-wallpaper-image-too-large-mb = Billedet er for stort ({ $size } MB). Baggrundsbilleder må højst være på { $max } MB.
core-wallpaper-wallpapers-must-image-files = Baggrundsbilleder skal være billedfiler.
core-wallpaper-svg-too-complex-use = Den SVG er for kompleks til at bruges som baggrundsbillede.
core-wallpaper-no-wallpaper-preview-publish = Intet forhåndsvist baggrundsbillede at udgive. Vælg først et billede.
core-wallpaper-upload-failed = Upload af baggrundsbillede mislykkedes: { $error }
core-wallpaper-send-wallpaper-check-relays = Baggrundsbilledet kunne ikke sendes. Tjek, at de relays, som du og din kontakt deler, kan nås, og prøv igen. ({ $error })
core-wallpaper-download-failed = Download af baggrundsbillede mislykkedes: { $error }
core-wallpaper-remove-wallpaper-check-relays = Baggrundsbilledet kunne ikke fjernes. Tjek, at de relays, som du og din kontakt deler, kan nås, og prøv igen. ({ $error })
core-permission-read-clipboard = Læs udklipsholder
core-permission-write-clipboard = Skriv til udklipsholder
core-permission-autoplay-media = Afspil medier automatisk
core-permission-screen-capture = Skærmoptagelse
core-permission-midi-devices = MIDI-enheder
core-permission-keep-screen = Hold skærmen tændt
core-permission-speaker-selection = Valg af højttaler
core-permission-light-sensor = Lyssensor
core-permission-access-microphone-voice-chat = Få adgang til din mikrofon til talechat eller optagelse
core-permission-access-camera-video-calls = Få adgang til dit kamera til videoopkald eller billeder
core-permission-access-device-location = Få adgang til din enheds placering
core-permission-read-text-from-clipboard = Læs tekst fra din udklipsholder
core-permission-copy-text-clipboard = Kopiér tekst til din udklipsholder
core-permission-enter-fullscreen-mode = Gå til fuldskærmstilstand
core-permission-automatically-play-audio-video = Afspil lyd og video automatisk
core-permission-capture-screen-window = Optag din skærm eller dit vindue
core-permission-connect-midi-instruments-controllers = Opret forbindelse til MIDI-instrumenter og -controllere
core-permission-play-video-floating-window = Afspil video i et flydende vindue
core-permission-prevent-screen-from-sleeping = Forhindr din skærm i at gå i dvale
core-permission-choose-which-speaker-use = Vælg, hvilken højttaler der skal bruges til lyd
core-permission-detect-device-acceleration-movement = Registrér enhedens acceleration og bevægelse
core-permission-detect-device-rotation-orientation = Registrér enhedens rotation og orientering
core-permission-access-compass-magnetic-field = Få adgang til data fra kompas og magnetfelt
core-permission-detect-ambient-light-levels = Registrér det omgivende lysniveau
core-permission-connect-bluetooth-devices = Opret forbindelse til Bluetooth-enheder
core-permission-camera = Kamera
core-permission-location = Placering
core-permission-fullscreen = Fuldskærm
core-permission-accelerometer = Accelerometer
core-permission-gyroscope = Gyroskop
core-permission-magnetometer = Magnetometer
core-permission-bluetooth = Bluetooth
core-miniapp-listing-keeps-app-id = En oversigt beholder sit App-ID
core-miniapp-only-publisher-edit-listing = Kun udgiveren kan redigere denne oversigt
core-miniapp-realtime-unavailable = Realtid er ikke tilgængelig: { $error }
core-miniapp-not-community-channel = Ikke en fællesskabskanal
core-miniapp-invalid-mini-app = Ugyldig Mini App: { $error }
core-miniapp-invalid-manifest-too-large = Ugyldigt manifest: for stort
core-miniapp-invalid-manifest = Ugyldigt manifest: { $error }
core-search-prepare-failed = Kunne ikke forberede søgeforespørgslen: { $error }
core-search-query-failed = Kunne ikke køre søgeforespørgslen: { $error }
