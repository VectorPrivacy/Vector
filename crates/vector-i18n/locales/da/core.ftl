### da: machine-drafted, awaiting review by native speakers.
core-upload-stalled-accepted-nothing-bytes = Uploaden gik i stå: { $server } har ikke modtaget noget i { $seconds } s ({ $sent } af { $total } bytes sendt)
core-upload-stalled-received-all-bytes = Uploaden gik i stå: { $server } modtog alle { $total } bytes, men svarede ikke inden for { $seconds } s
core-upload-request-failed = Uploaden kunne ikke startes: { $error }
core-upload-no-upload-attempts-were = Der blev ikke forsøgt at uploade noget
core-upload-accepted-upload-but-blob = { $server } tog imod uploaden, men filen kan ikke hentes igen
core-upload-no-media-server-configured = Der er ikke sat nogen medieserver op.
core-upload-accept-files = { $host } accepterer ikke { $kind }-filer.
core-upload-refused-files-before = { $host } har tidligere afvist filer på { $size }.
core-upload-today-upload-allowance-used = Dagens uploadkvote på { $limit } hos { $host } er brugt op ({ $used } uploadet indtil videre). Den nulstilles ved midnat (UTC).
core-upload-today-s-upload-allowance-on-is = Dagens uploadkvote hos { $host } er brugt op. Den nulstilles ved midnat (UTC).
core-upload-storage-full-delete-some = Din lagerplads hos { $host } er fuld ({ $used } af { $limit }). Slet nogle filer dér, eller brug en anden server.
core-upload-storage-full = Din lagerplads hos { $host } er fuld.
core-upload-allows-files-up-account = { $host } tillader filer på op til { $limit } for din konto.
core-upload-accept-file-large = { $host } accepterer ikke en så stor fil.
core-upload-accept-kind-file = { $host } accepterer ikke denne type fil.
core-upload-only-takes-uploads-from = { $host } tager kun imod uploads fra Vector-konti, som serveren genkender. { $detail }
core-upload-rate-limiting-try-again = { $host } begrænser, hvor ofte du kan uploade. Prøv igen om { $seconds } s.
core-upload-is-rate-limiting-you-try-again = { $host } begrænser, hvor ofte du kan uploade. Prøv igen om lidt.
core-upload-out-space = { $host } har ikke mere plads.
core-upload-blocked-file = { $host } har blokeret denne fil.
core-upload-vector-checking-time-relays = Vector tjekker tiden med dine relays. Prøv igen om lidt.
core-upload-turn-decentralised-clock-settings = Slå Decentraliseret ur til i Indstillinger, eller lad enheden stille uret automatisk.
core-upload-rejected-upload-signature-timestamp = { $host } afviste tidsstemplet på uploaden – enhedens ur går måske forkert.
core-upload-rejected-upload-authorization = { $host } afviste godkendelsen af uploaden ({ $detail }).
core-upload-hit-internal-error = { $host } fik en intern fejl.
core-upload-refused-vector-upload-signature = { $host } afviste Vectors uploadsignatur ({ $detail }).
core-upload-having-trouble-http = { $host } har problemer (HTTP { $status }).
core-upload-request-failed-short = Uploaden kunne ikke startes
core-upload-cancelled = Upload annulleret
core-upload-stalled = Uploaden gik i stå
core-upload-stopped-accepting-file-mid = { $host } holdt op med at modtage filen midt i overførslen.
core-upload-could-not-reached = { $host } kunne ikke nås.
core-upload-altered-file-instead-storing = { $host } ændrede filen i stedet for at gemme den.
core-upload-no-media-server-is-configured-add = Der er ikke sat nogen medieserver op. Tilføj en under Indstillinger → Netværk.
core-upload-no-media-server-accepted = Ingen medieserver accepterede filen:
core-upload-i2p-only-media-servers = Kun I2P er slået til, så dine medieservere kan ikke bruges.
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
core-media-server-url-must-include-host = URL'en skal indeholde et værtsnavn
core-media-server-invalid-url = Ugyldig URL: { $error }
core-reaction-message-reached-reaction-limit = Beskeden kan ikke få flere reaktioner
core-reaction-used-all-new-reactions = Du har brugt alle dine nye reaktioner på denne besked
core-call-calls-not-available = Opkald er ikke tilgængelige
core-call-voice-available-platform-yet = Tale er ikke tilgængelig på denne platform endnu
core-call-not-available-platform = Ikke tilgængelig på denne platform
core-call-not-valid-npub = Ikke en gyldig npub
core-call-leave-voice-channel-first = Forlad talekanalen først
core-call-already-call = Du er allerede i et opkald
core-call-no-incoming-call-accept = Der er intet indgående opkald at besvare
core-call-no-call = Intet opkald
core-call-they-cannot-receive-video = Modparten kan ikke modtage video
core-call-their-vector-cannot-play = Modpartens Vector kan ikke afspille din video. En nyere version kan godt.
core-call-screen-recording-off-vector = Skærmoptagelse er slået fra for Vector i Systemindstillinger
core-voice-not-call = Ikke i dette opkald
core-voice-unavailable = Tale er ikke tilgængelig: { $error }
core-voice-end-call-first = Afslut dit opkald først
core-voice-channel = Det er ikke en talekanal
core-voice-channel-key-hasn-arrived = Kanalens nøgle er ikke kommet endnu
core-voice-connect-channel = Du kan ikke oprette forbindelse til denne kanal
core-voice-share-video-channel = Du kan ikke dele video i denne kanal
core-voice-not-in-that-call = Ikke i det opkald
core-voice-moderator-muted-call = En moderator har slået din mikrofon fra i dette opkald
core-voice-moderator-deafened-call = En moderator har slået din lyd fra i dette opkald
core-voice-video-ready-call-yet = Video er ikke klar i dette opkald endnu
core-voice-they-share-video-here = Modparten kan ikke dele video her
core-voice-no-such-channel = Kanalen findes ikke
core-preset-one-message = { $count ->
    [one] { $count } træffer
   *[other] { $count } træffere
} i én besked
core-preset-window = { $count ->
    [one] { $count } træffer
   *[other] { $count } træffere
} i tidsrummet
core-preset-trips = Udløses ved { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } ord
   *[other] { $count } ord
} på listen. De skal stå som hele ord, medmindre du sætter * omkring dem.
core-preset-link-domains = Linkdomæner
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } domæne
   *[other] { $count } domæner
} blokeret, inklusive underdomæner.
core-preset-same-message-repeated = Samme besked gentaget
core-preset-one-account-posting-same = Én konto skriver det samme igen og igen inden for { $minutes ->
    [one] { $minutes } minut
   *[other] { $minutes } minutter
}. Store og små bogstaver, tegnsætning og tal tæller ikke, så det hjælper ikke at ændre dem.
core-preset-one-account-posting-the-same-thing = Én konto skriver det samme igen og igen. Store og små bogstaver, tegnsætning og tal tæller ikke, så det hjælper ikke at ændre dem.
core-preset-posting-too-fast = Skriver for hurtigt
core-preset-one-account-messages-counted = Antal beskeder fra én konto inden for { $seconds ->
    [one] { $seconds } sekund
   *[other] { $seconds } sekunder
}, uanset hvad der står i dem.
core-preset-mass-tagging = Massetagging
core-preset-how-many-distinct-people = Hvor mange FORSKELLIGE personer én besked nævner. Den samme person tæller kun én gang, uanset hvor mange gange vedkommende tagges.
core-preset-many-accounts-one-line = Mange konti, samme linje
core-preset-more-separate-accounts-posting = { $count } eller flere forskellige konti, der skriver den samme linje på samme tid. Sådan ser et raid ud.
core-preset-join-flood = Bølge af nye medlemmer
core-preset-more-joins-within-minutes = { $count } eller flere nye medlemmer inden for { $minutes ->
    [one] { $minutes } minut
   *[other] { $minutes } minutter
}.
core-preset-new-account = Ny konto
core-preset-joined-less-than-hours = Kom med for mindre end { $hours ->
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
core-preset-one-per-line-use = Ét pr. linje. Brug *ord* for også at finde det inde i længere ord.
core-preset-someone-posts-link-domain = Nogen skriver et link til et domæne på din liste.
core-preset-domains-block = Domæner, der skal blokeres
core-preset-one-per-line-matches = Ét pr. linje. Gælder domænet og dets underdomæner.
core-preset-one-account-posting-same-thing-over-over = Én konto skriver det samme igen og igen inden for en halv time. Store og små bogstaver, tegnsætning og tal tæller ikke, så det hjælper ikke at ændre dem.
core-preset-one-message-naming-crowd = Én besked, der nævner en hel flok. Den tæller forskellige personer, så tyve pings til den samme tæller som én person – irriterende, men ikke et raid.
core-preset-one-account-posting-faster = Én konto, der skriver hurtigere, end et menneske kan taste, uanset hvad der står. Fanger spammere, der varierer teksten lige nok til, at den ser ny ud hver gang.
core-preset-over-how-many-seconds = Tidsrum i sekunder
core-preset-span-counts-within-10 = Det tidsrum, der tælles i. 10 fanger en kort byge, 60 fanger en vedvarende strøm.
core-preset-separate-accounts-posting-same = Forskellige konti, der skriver den samme linje på samme tid. Sådan ser et raid ud.
core-preset-vector-defaults = Vectors standardregler
core-preset-raid-detection-running-here = Opdager raids og kører allerede her. Åbn det for at læse alle regler, eller gem din egen version.
core-preset-swarm-fresh-accounts-posting = En sværm af nye konti, der skriver én linje
core-preset-built-anti-raid-policy = Indbygget beskyttelse mod raids: Opdager dem med det samme og giver dig en liste over mistænkte, så du hurtigt kan gribe ind.
core-preset-what-these-rules-do = Hvad disse regler gør
core-preset-every-rule-runs-here = Alle regler, der kører her, i rækkefølge.
core-preset-how-much-takes-trip = Hvor meget der skal til, før en regel udløses, og hvor sikkert resultatet er.
core-preset-scam-links = Svindellinks
core-preset-blocks-link-shorteners-redirectors = Blokerer linkforkortere og viderestillinger, som svindlere gemmer sig bag.
core-preset-claim-airdrop-bit-ly = Hent din airdrop på bit.ly/…
core-preset-only-catches-shorteners-bundled = Fanger kun forkortere på den medfølgende liste plus de domæner, du selv tilføjer.
core-preset-also-block-these-domains = Blokér også disse domæner
core-preset-one-per-line-bundled = Ét pr. linje. Den medfølgende liste over forkortere er altid med.
core-preset-never-flag-these-domains = Markér aldrig disse domæner
core-preset-own-links-docs-anything = Dine egne links, dokumenter, alt hvad du stoler på.
core-preset-no-spam = Ingen spam
core-preset-same-message-over-over = Den samme besked igen og igen, fra én konto eller mange.
core-preset-same-pitch-twelve-times = Samme salgstale tolv gange
core-preset-counts-shapes-not-words = Tæller mønstre, ikke ord: Det hjælper ikke en spammer at ændre store og små bogstaver, tegnsætning eller tal.
core-preset-word-filter = Ordfilter
core-preset-any-list-words-choose = Din egen liste over ord, med undtagelser for enkelte kanaler.
core-preset-spoilers-slurs-scam-phrase = Spoilere, skældsord eller en typisk svindelsætning
core-preset-whole-words-default-filtering = Som standard kun hele ord, så et filter på ”art” ikke rammer ”start”.
core-preset-allowed-these-channels = Tilladt i disse kanaler
core-preset-filter-ignores-these-channels = Filteret springer disse kanaler helt over.
core-preset-mass-tagging-name = Massetagging
core-preset-one-message-names-crowd = Én besked, der nævner en hel flok i stedet for en person.
core-preset-post-tagging-twelve-people = En besked, der tagger tolv personer på én gang
core-preset-counts-distinct-people-per = Tæller forskellige personer pr. besked: At pinge den samme tyve gange tæller som én, for det er det jo.
core-preset-announcement-channels-where-tagging = Meddelelseskanaler, hvor det netop er meningen at tagge alle.
core-preset-rate-limit = Hastighedsgrænse
core-preset-too-many-messages-too = For mange beskeder for hurtigt fra én konto, uanset hvad der står.
core-preset-twelve-messages-ten-seconds = Tolv beskeder på ti sekunder
core-preset-counts-messages-not-content = Tæller beskeder, ikke indhold: En hurtig skribent i en livlig kanal kan udløse det, så se en forhåndsvisning, før du slår det til.
core-preset-start-from-scratch = Start fra bunden
core-preset-empty-policy-name-add = Et tomt regelsæt. Giv det et navn, tilføj de regler, du vil have, og se en forhåndsvisning, før noget kører.
core-preset-whatever-community-actually-needs = Lige det, fællesskabet har brug for
core-preset-policy-no-rules-catches = Et regelsæt uden regler fanger ingenting, og det viser forhåndsvisningen også.
core-preset-policy-name = Navn på regelsæt
core-preset-what-will-see-list = Det, du vil se på listen.
core-preset-add-many-like-any = Tilføj så mange, du vil. Hver af dem er nok i sig selv til at markere nogen.
core-preset-these-channels-ignored-entirely = Disse kanaler springes helt over.
core-preset-new-policy = Nyt regelsæt
core-preset-words = Ord
core-preset-patterns = Mønstre
core-preset-rules = Regler
core-preset-expressions = { $count ->
    [one] { $count } udtryk
   *[other] { $count } udtryk
}, der sammenlignes med hver besked.
core-preset-hits = { $count ->
    [one] { $count } træffer
   *[other] { $count } træffere
}
core-preset-then = { $first }, derefter { $next }
core-policy-posted-same-message-other = Skrev den samme besked som { $count } { $count ->
    [one] andet medlem
   *[other] andre medlemmer
} – ”{ $quoted }”
core-policy-joined-burst = Kom med i en bølge på { $count }
core-policy-barely-posted = Har knap skrevet noget
core-policy-repeated-one-message-times = Gentog den samme besked { $count ->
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
core-policy-matched-rule = Udløste reglen { $rule }
core-policy-long-standing-member = Medlem gennem længere tid
core-policy-sent-messages = Sendte { $count ->
    [one] { $count } besked
   *[other] { $count } beskeder
} på { $seconds } s
core-raid-community-owner = Fællesskabets ejer
core-raid-holds-role = Har en rolle
core-raid-posted-same-message-other = Skrev den samme besked som { $count } { $count ->
    [one] andet medlem
   *[other] andre medlemmer
}
core-raid-joined-last-24h = Kom med inden for det seneste døgn
core-raid-never-posted = Har aldrig skrevet noget
core-raid-only-message = Kun { $count ->
    [one] { $count } besked
   *[other] { $count } beskeder
}
core-raid-repeats-one-message = Gentager den samme besked
core-raid-long-standing-active-member = Aktivt medlem gennem længere tid
core-raid-varied-conversation-history = Varieret samtalehistorik
core-community-svg-supported-community-icons = SVG kan ikke bruges til fællesskabets ikon eller banner
core-community-relay-stopped-answering = Relayet holdt op med at svare
core-community-still-connecting-wait-moment = { $network } er ved at oprette forbindelse. Vent lidt, og prøv igen.
core-community-none-community-relays-reachable = Ingen af fællesskabets relays kan nås på { $network }.
core-community-no-relay-accepted-event = Intet relay accepterede hændelsen
core-community-no-relay-accepted-the-event-within = Intet relay accepterede hændelsen inden for { $seconds } s
core-community-only-community-staff-hold = Kun fællesskabets staff har dets skrivenøgle. Bed en administrator om at sende din forfremmelse igen
core-community-already-invite-link-labeled = Du har allerede et invitationslink med navnet ”{ $label }”. Vælg et andet navn.
core-community-needs-permission = { $action } kræver tilladelsen { $permission }
core-community-category-needs-name = En kategori skal have et navn
core-community-holds-most-categories = Et fællesskab kan højst have { $max } kategorier
core-community-no-room-another-category = Der er ikke plads til endnu en kategori
core-community-no-room-between-those = Der er ikke plads mellem de kategorier
core-community-no-room-between-those-channels = Der er ikke plads mellem de kanaler
core-community-category-sets-own-permissions = Kategorien har sine egne tilladelser, så du skal have Administrér roller for at lægge en kanal i den
core-community-duplicate-private-channel-read = Du kan ikke duplikere en privat kanal, du ikke kan læse
core-community-channel-permissions-set-above = Denne kanal har tilladelser angivet over dine roller, så kun en person over dig kan duplikere den
core-community-channel-made-but-not = Kanalen blev oprettet, men ikke alt kom med: { $error }
core-community-no-room-order-these = Der er ikke plads til at sætte dem i rækkefølge
core-community-making-channel-private-needs = Fællesskabet skal bruge de nye roller, før en kanal kan gøres privat
core-community-only-edit-private-channel = Du kan kun redigere en privat kanal, du kan læse
core-community-turn-view-channel-back = Slå “Se kanal” til for alle igen, før du gør denne kanal offentlig
core-community-channel-public-every-member = Kanalen er offentlig: alle medlemmer kan allerede læse den
core-community-channel-is-public-every-member-already = Kanalen er offentlig – alle medlemmer kan allerede læse den
core-community-not-authorized-manage-channel = Du har ikke lov til at styre, hvem der har adgang til kanalen
core-community-channel-no-permission-less = Kanalen har ingen ren adgangsrolle at give
core-community-channel-public-there-no = Kanalen er offentlig – der er ingen adgang at fjerne
core-community-owner-supreme-cannot-removed = Ejeren står over alle og kan ikke fjernes
core-community-channel-access-role-not = Kanalens adgangsrolle er ikke klar endnu – prøv igen, når relays har leveret den
core-community-we-hold-no-key = Vi har ingen nøgle til kanalen, så den kan ikke fornyes
core-community-roster-read-whole-no = Hele medlemslisten kunne ikke læses, så ingen kanalnøgler er fornyet endnu
core-community-the-roster-couldn-t-be-read = Hele medlemslisten kunne ikke læses, så ingen kanalnøgler er fornyet endnu. Der prøves igen ved næste synkronisering
core-community-too-many-invite-links = Der er for mange invitationslinks til at synkronisere. Tilbagekald nogle, eller lad dem udløbe først
core-community-private-channel-key-not = Den private kanals nøgle er ikke kommet endnu
core-community-copy-invite-list-read = En kopi af din invitationsliste kunne ikke læses, så den bliver ikke overskrevet: { $error }
core-community-channel-pins-sealed-under = Kanalens fastgjorte beskeder er låst med en nøgle, du ikke har. Hvis du fastgør en besked, slettes de
core-community-channel-already-holds-pins = Denne kanal har allerede { $max } fastgjorte beskeder. Frigør en først
core-dm-already-holds-pins = Denne chat har allerede { $max } fastgjorte beskeder. Frigør en først.
core-community-message-not-found-device = Beskeden blev ikke fundet i denne enheds historik
core-community-message-wrap-no-longer = Beskeden findes ikke længere på fællesskabets relays
core-community-message-from-key-epoch = Beskeden er fra en ældre nøgleperiode, som denne enhed ikke længere har nøglen til
core-community-message-seal-form-cannot = Beskeder i dette format kan ikke fastgøres
core-community-message-proof-did-not = Beskedens ægthed kunne ikke bekræftes
core-community-message-from-root-epoch = Beskeden er fra en ældre hovednøgle, som denne enhed ikke længere har
core-community-no-invite-list-found = Der blev ikke fundet nogen invitationsliste at tilbagekalde fra
core-community-control-plane-read-whole = Fællesskabets styringsdata kunne ikke læses helt
core-community-invite-expired = Denne invitation er udløbet
core-community-invite-link-been-revoked = Dette invitationslink er blevet tilbagekaldt
core-community-invite-bundle-not-found = Invitationen blev ikke fundet på relays
core-community-timed-out-here-until = Du er i timeout her indtil { $time }
core-community-not-authorized-kick-member = Du har ikke lov til at smide dette medlem ud
core-community-only-time-out-members = Du kan kun sætte medlemmer under dig i timeout, og det kræver Sæt medlemmer i timeout
core-community-nickname-hold-line-breaks = Et kaldenavn kan ikke indeholde linjeskift eller kontroltegn
core-community-nickname-most-characters = Et kaldenavn må højst være på { $max } tegn
core-community-change-nickname-here = Du kan ikke ændre dit kaldenavn her
core-community-only-change-nicknames-members = Du kan kun ændre kaldenavne for medlemmer under dig, og det kræver Administrér kaldenavne
core-community-do-not-outrank-member = Du står ikke over dette medlem
core-community-rescuing-stranded-members-requires = Kun ejeren eller en med Bandlys medlemmer kan redde medlemmer, der er blevet efterladt
core-community-rescue-requires-split-community = Der er kun nogen at redde i et delt fællesskab (ingen control pk)
core-community-dissolved-accepts-no-new = Fællesskabet er nedlagt – det kan ikke længere modereres
core-community-hide-message-channel = Du kan ikke skjule den besked i denne kanal
core-community-hide-system-channel = Du kan ikke skjule systembeskeder i denne kanal
core-community-only-owner-dissolve-community = Kun ejeren kan nedlægge et fællesskab
core-community-been-dissolved-cannot-founded = Fællesskabet er nedlagt og kan ikke genetableres
core-community-founding-requires-ban-permission = Genetablering kræver tilladelsen Bandlys medlemmer, og at du står over alle, der fjernes
core-community-control-plane-too-deep = Fællesskabet har for meget styringsdata til at læse det hele lige nu. Genetableringen blev stoppet, så ingen medlemmer bliver efterladt.
core-community-do-member = Du kan ikke gøre det ved dette medlem
core-community-move-them-voice-channel = Flyt vedkommende til en talekanal
core-community-banned-from-community = Du er bandlyst fra dette fællesskab
core-community-fragment-would-not-open = Et stykke af listen kunne ikke åbnes, og det kan være den nyeste kopi, så intet blev gemt
core-community-no-relay-we-write = Ingen af de relays, vi skriver til, svarede
core-community-hold-fragments-refusing-rewrite = Har kun { $count } af { $total } stykker, så listen bliver ikke skrevet om
core-community-tombstone-published-but-relays = Sletningen blev sendt, men findes ikke på relays
core-community-admin-rights-synced-device = Dine administratorrettigheder er ikke synkroniseret til denne enhed endnu – åbn fællesskabet igen, og prøv igen
core-community-founded-mid-action-epoch = Fællesskabet blev genetableret undervejs (nøgleperiode { $old } → { $new }). Prøv igen
core-community-hold-community-staff-write = Du har ikke fællesskabets staff-nøgle, så du kan ikke forfremme nogen til staff endnu
core-community-held-staff-write-key = Den gemte staff-nøgle til fællesskabet er beskadiget. Synkronisér igen, før du forfremmer nogen
core-community-only-community-owner-grant = Kun fællesskabets ejer kan give @admin
core-community-only-community-owner-revoke = Kun fællesskabets ejer kan tilbagekalde @admin
core-community-managing-roles-needs-manage = Du skal have tilladelsen Administrér roller for at ændre roller
core-community-role-current-state-could = Rollens aktuelle tilstand kunne ikke hentes. Prøv igen, når fællesskabets relays svarer
core-community-holds-most-roles = Et fællesskab kan højst have { $max } roller
core-community-there-no-room-beneath = Der er ikke plads til en ny rolle under din. Flyt om på rollerne først
core-community-give-role-permissions-hold = Du kan ikke give en rolle tilladelser, du ikke selv har
core-community-only-edit-roles-beneath = Du kan kun redigere roller under din egen
core-community-role-channel-changed-once = En rolles kanal kan ikke ændres, når den er oprettet
core-community-move-permissions-hold = Du kan ikke flytte ”{ $role }”: den har tilladelser, du ikke har
core-community-still-uses-legacy-roster = Fællesskabet bruger stadig det gamle rollesystem
core-community-roles-read-try-again = Fællesskabets roller kunne ikke læses. Prøv igen
core-community-no-room-left-bottom = Der er ikke mere plads i bunden. Flyt om på rollerne først
core-community-only-move-roles-beneath = Du kan kun flytte roller under din egen, til en placering under din egen
core-community-no-room-between-those-roles-move = Der er ikke plads mellem de roller. Flyt en af naboerne først
core-community-moving-there-would-take = Hvis du flytter ”{ $role }” dertil, bliver den taget fra medlemmer, du ikke kan give den til
core-community-only-delete-roles-beneath = Du kan kun slette roller under din egen
core-community-give-everyone-permissions-hold = Du kan ikke give alle tilladelser, du ikke selv har
core-community-only-channel-permissions-set = Kun kanaltilladelser kan angives pr. kanal
core-community-no-such-channel-category = Kanalen eller kategorien findes ikke
core-community-owner-holds-every-permission = Ejeren har alle tilladelser overalt
core-community-only-set-permissions-hold = Du kan kun angive tilladelser, du selv har, for roller og medlemmer under dig
core-community-syncing-swaps-permissions-set = Synkronisering ændrer tilladelser, du ikke kan sætte. Bed en, der kan
core-community-change-who-see-private = Du kan ikke ændre, hvem der kan se denne private kanal: Du har ikke selv adgang til den.
core-community-device-hold-channel-key = Denne enhed har ikke nøglen til den kanal
core-community-active-signer-account = Den aktive signer hører ikke til denne konto
core-community-roster-read-whole-no-key-delivered = Hele medlemslisten kunne ikke læses, så ingen nøgle blev sendt
core-community-only-owner-moves-community = Kun ejeren kan flytte et fællesskab til de nye roller
core-community-already-uses-new-roles = Dette fællesskab bruger allerede de nye roller
core-community-moves-new-roles-most = Et fællesskab kan højst have { $max } kanaler for at skifte til de nye roller
core-community-too-many-roles-carry = Der er for mange roller til at tage med over
core-community-the-control-plane-couldn-t-be = Fællesskabets styringsdata kunne ikke læses helt, så intet blev ændret
core-community-member-holds-permissions-their = Medlemmet har tilladelser, som du ikke har, så medlemmets beslutninger kan ikke bevares. Bed en, der har dem
core-community-member-decided-more-than = Medlemmet har truffet flere beslutninger, end én post kan rumme, så intet blev ændret
core-community-member-earlier-record-being = Medlemmets tidligere post kunne ikke hentes, så intet blev ændret. Prøv igen om lidt
core-community-only-owner-sets-owner = Kun ejeren kan angive ejerens roller
core-community-owner-holds-roles-only = Ejeren kan kun have roller i det nye rollesystem
core-community-only-change-roles-members = Du kan kun ændre rollerne for medlemmer under dig
core-community-grant-beneath-own-role = Du kan ikke give ”{ $role }”: den er ikke under din egen rolle
core-community-remove-beneath-own-role = Du kan ikke fjerne ”{ $role }”: den er ikke under din egen rolle
core-community-member-holds-most-roles = Et medlem kan højst have { $max } roller
core-community-give-opens-access-someone = Du kan ikke give { $what }: det åbner adgang til { $channels }, som du ikke har adgang til. En person med adgang skal gøre det, eller du skal først få adgang.
core-community-member-current-grant-could = Medlemmets nuværende roller kunne ikke hentes. Prøv igen, når fællesskabets relays svarer
core-community-editing-banlist-needs-ban = Du skal have tilladelsen Bandlys medlemmer for at ændre listen over bandlyste
core-community-you-do-not-outrank-a-member = Du står ikke over et af de medlemmer, du vil bandlyse
core-community-private-channel-details-sealed = Den private kanals oplysninger er låst med en nøgle, som denne enhed ikke har
core-community-history-read-full-try = Hele fællesskabets historik kunne ikke læses. Prøv igen om lidt
core-move-relay-address = { $address } er ikke en relay-adresse
core-move-community-needs-least-one = Et fællesskab skal have mindst ét relay
core-move-community-lists-most-relays = Et fællesskab kan højst have { $max } relays
core-move-answer = { $relay } svarede ikke
core-move-account-changed-during-move = Kontoen blev skiftet under flytningen
core-move-accept-which-concord-community = { $relay } accepterer ikke { $what }, som et Concord-fællesskab har brug for, så intet blev ændret. Det svarede: { $error }
core-move-rate-limiting-check-relay = Relayet begrænsede hastigheden under tjekket. Et relay, der mister beskeder under pres, ville miste indhold fra fællesskabet, når der er travlt.
core-move-said-saved-test-but = { $relay } sagde, at det gemte en test ({ $what }), men leverer den ikke tilbage, så intet blev ændret.{ $load }
core-move-only-reached-over-device = { $relay } kan kun nås via { $kind }, og denne enhed bruger ikke { $kind } lige nu, så det kunne ikke tjekkes, og intet blev ændret.
core-move-checking = Tjekker { $relay }
core-move-checking-relays = Tjekker { $count ->
    [one] { $count } relay
   *[other] { $count } relays
}
core-move-copying-message-history-far = Kopierer beskedhistorik ({ $count } indtil videre)
core-move-refused-some-message-history = { $relay } afviste noget af beskedhistorikken ({ $error })
core-move-catching-up-anything-posted = Henter det, der er skrevet i mellemtiden
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } kanalhistorik
   *[other] { $count } kanalhistorikker
} kunne ikke læses helt fra de gamle relays, så nogle gamle beskeder mangler måske på de nye
core-move-reading-community-from-relays = Læser fællesskabet fra dets relays
core-move-none-relays-could-read = Ingen af dets relays kunne læses
core-move-read-end = { $relay } kunne ikke læses til ende
core-move-read-whole = Det kunne ikke læses helt
core-move-community-rules-read-full = Alle fællesskabets regler kunne ikke læses ({ $error }), så intet blev ændret.
core-move-parts-community-history-read = { $count ->
    [one] { $count } del
   *[other] { $count } dele
} af fællesskabets historik kunne ikke læses helt fra de gamle relays
core-move-copying-community-structure = Kopierer fællesskabets struktur
core-move-accept-all-community-events = { $relay } accepterede ikke alle fællesskabets hændelser, så intet blev ændret. Det svarede: { $error }
core-move-confirming-holds = Bekræfter, at { $relay } har det hele
core-move-accepted-community-events-but = { $relay } accepterede fællesskabets hændelser, men leverer dem ikke alle tilbage, så intet blev ændret.
core-move-announcing-move = Annoncerer flytningen
core-move-community-no-longer-held = Fællesskabet findes ikke længere på denne enhed
core-move-community-relays-changed-while = Fællesskabets relays blev ændret, mens flytningen kørte, så intet blev annonceret. Prøv igen
core-move-none-current-relays-took = Ingen af de nuværende relays tog imod annonceringen, så medlemmerne kunne ikke få besked om flytningen, og intet blev ændret ({ $error })
core-move-take-announcement = { $relay } tog ikke imod annonceringen ({ $error })
core-move-updating-community-list = Opdaterer din fællesskabsliste
core-channel-join-calls-channel = Du kan ikke deltage i opkald i denne kanal
core-channel-only-channel-writers-post = Kun dem, der må skrive i kanalen, kan skrive her
core-crypto-account-changed-before-write = Kontoen blev skiftet, før det blev gemt, og dens nøgle er ikke længere låst op
core-crypto-decryption-failed-wrong-key = Kunne ikke dekryptere (forkert nøgle eller beskadigede data)
core-crypto-account-key-derivation-from = Kontoen er sikret med en nyere version af Vector. Opdatér for at låse den op
core-crypto-account-key-derivation-record = De data, der låser kontoen op, er beskadiget
core-crypto-account-encryption-changed-while = Denne kontos kryptering blev ændret under oplåsningen. Indtast din PIN igen
core-crypto-incorrect-password = Forkert adgangskode
core-crypto-encryption-failed = Kunne ikke kryptere: { $error }
core-crypto-file-too-large-encrypt = Filen er for stor til at blive krypteret som én vedhæftning (over 64 GiB)
core-crypto-refusing-download-name-outside = Filnavnet peger uden for downloadmappen og blev afvist
core-crypto-file-changed-while-being = Filen blev ændret, mens den blev sendt. Vedhæft den igen for at sende den.
core-delete-account-changed-before-deletion = Kontoen blev skiftet, før sletningen blev signeret
core-emoji-pack-not-found-any = Pakken blev ikke fundet på noget relay
core-emoji-equip-most-packs-remove = Du kan højst have { $max } aktive pakker. Fjern en for at tilføje en ny.
core-emoji-pack-hold-most-emojis = En pakke kan højst indeholde { $max } emojis.
core-emoji-cannot-delete-pack-own = Du kan ikke slette en pakke, du ikke ejer
core-emoji-account-swapped-during-reorder = Kontoen blev skiftet, mens rækkefølgen blev ændret – afbrudt
core-send-too-large-send-once = For stor til at sende: { $size } efter kryptering, og relays tager højst 64 KB
core-send-read-file = Kunne ikke læse filen: { $error }
core-send-upload-failed = Kunne ikke uploade:
core-send-upload-failed-error = Kunne ikke uploade: { $error }
core-send-no-relay-accepted-message = Intet relay accepterede beskeden.
core-send-failed-send-dm-after = Kunne ikke sende den private besked efter { $max } forsøg (ingen relays tog imod den)
core-send-invalid-npub = Ugyldig npub: { $error }
core-i2p-service-port-i2p-sam = Tjenesten på port { $port } er ikke en I2P SAM-bro.
core-i2p-sam-port = SAM { $version } på port { $port }
core-i2p-not-answering = Svarer ikke
core-i2p-building = Opretter… { $seconds } s
core-i2p-off-i2p-only = Fra (Kun I2P)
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
core-image-svg-images-supported-use = SVG-billeder understøttes ikke. Brug PNG, JPEG, GIF eller WebP
core-image-not-image-vector-read = Ikke et billede, som Vector kan læse (PNG, JPEG, GIF eller WebP)
core-image-read-strip-metadata = Denne { $format } kunne ikke læses for at fjerne dens metadata
core-image-x-too-many-pixels = Billedet er { $width }x{ $height }: for mange pixels til at omkode
core-image-brought-under-kb = Billedet kan ikke komme ned under { $size } KB
core-image-gif-declares-x-canvas = GIF'en er { $width }x{ $height }, men må højst være 4096x4096
core-inbox-i2p-only-their-inbox = Kun I2P er slået til, så modtagerens indbakke-relays kan ikke bruges.
core-inbox-their-inbox-relays-only = Modtagerens indbakke-relays kan kun nås via { $network }.
core-inbox-none-their-inbox-relays = Ingen af modtagerens indbakke-relays kan nås på dette netværk.
core-inbox-i2p-only-vector-find = Kun I2P er slået til, så Vector kan ikke finde modtagerens indbakke-relays.
core-inbox-vector-find-their-inbox = Vector kan ikke finde modtagerens indbakke-relays på dette netværk.
core-app-dms-no-per-message = Der kan ikke sættes udløbstid på enkelte DM'er
core-app-only-own-author-withdraw = Kun den, der reagerede, kan fjerne reaktionen
core-app-empty-image-file = Tom billedfil
core-app-no-blossom-servers-configured = Ingen Blossom-servere er sat op
core-app-not-vector-invite-link = Ikke et Vector-invitationslink
core-app-community-been-dissolved-invite = Fællesskabet er nedlagt – invitationen blev fjernet
core-app-npub-hex-pubkey = { $bot } er ikke en npub eller en offentlig nøgle i hex
core-app-empty-file = Tom fil
core-app-community-been-dissolved = Fællesskabet er nedlagt
core-app-reacted-message-not-found = Beskeden, der blev reageret på, blev ikke fundet
core-app-message-not-found-already = Beskeden blev ikke fundet (måske allerede slettet?)
core-app-no-such-channel-community = Kanalen findes ikke i dette fællesskab
core-app-private-channel-no-key = Den private kanal har ingen nøgle endnu (venter på en ny)
core-app-moderation-tools-require-concord = Moderationsværktøjer kræver et Concord v2-fællesskab
core-app-policies-require-concord-v2 = Regelsæt kræver et Concord v2-fællesskab
core-app-policy-exceeds-maximum-document = Regelsættet er for stort
core-app-none-relays-answered = Ingen af dine relays svarede
core-app-founding-requires-concord-v2 = Genetablering kræver et Concord v2-fællesskab
core-app-kicking-requires-concord-v2 = Det kræver et Concord v2-fællesskab at smide nogen ud
core-app-pins-only-available-concord = Fastgjorte beskeder findes kun i Concord v2-fællesskaber
core-app-message-not-pinned = Den besked er ikke fastgjort
core-app-pin-carries-no-attachment = Den fastgjorte besked har ingen vedhæftning
core-app-roles-need-concord-v2 = Roller kræver et Concord v2-fællesskab
core-app-new-roles-channel-access = Med de nye roller angives kanaladgang på selve kanalen
core-app-needs-concord-v2-community = Dette kræver et Concord v2-fællesskab
core-app-rescuing-requires-concord-v2 = Redning kræver et Concord v2-fællesskab
core-app-community-image-url-refused = Fællesskabets billed-URL blev afvist: { $error }
core-app-community-image-too-large = Fællesskabets billede er for stort
core-app-community-image-failed-integrity = Fællesskabets billede bestod ikke ægthedstjekket
core-app-relay-address = { $relay } er ikke en relay-adresse
core-app-voice-relay-https-address = { $relay }: et talerelay er en https://-adresse
core-app-most-voice-relays = Højst { $max } talerelays
core-app-join-leave-messages-go = Velkomst- og farvelbeskeder skal sendes til en chatkanal
core-app-new-members-start-public = Nye medlemmer skal starte i en offentlig tekst- eller forumkanal
core-app-send-uncompressed-share = { $error }; send den ukomprimeret for at dele den, som den er
core-app-invalid-nsec = Ugyldig nsec: { $error }
core-media-file-changed-while-being = Filen blev ændret, mens den blev flyttet
core-media-keep-file = Kunne ikke gemme filen: { $error }
core-net-only-http-urls-allowed = Kun HTTP(S)-URL'er er tilladt
core-net-private-internal-ip-addresses = Private/interne IP-adresser er ikke tilladt
core-net-local-hostnames-not-allowed = Lokale værtsnavne er ikke tilladt
core-net-vector-open-local-proxy = Vector kunne ikke åbne sin lokale proxy.
core-net-network-changed = Netværket blev skiftet.
core-embed-not-post-article-video = Ikke et link til et opslag, en artikel eller en video
core-embed-not-found-any-relay = Ikke fundet på noget relay
core-embed-repost-say-what-reposted = Delingen siger ikke, hvad der blev delt
core-embed-reposted-post-wasn-found = Det delte opslag blev ikke fundet
core-embed-unsupported-nostr-event-kind = Ikke-understøttet Nostr-hændelse (kind { $kind })
core-notify-sent-message = Sendte en besked
core-notify-sent-you-a-message = Sendte dig en besked
core-notify-new-message = Ny besked
core-notify-received-message = Du har modtaget en besked
core-pins-pin-up-chats-unpin = Du kan fastgøre op til { $max } chats – frigør en først
core-pins-chat-not-pinned = Den chat er ikke fastgjort
core-profile-relays-one-vector-read = Din profil på relays er i et format, Vector ikke kan læse, så den blev ikke ændret
core-profile-find-profile-relays = Kunne ikke finde din profil på dine relays
core-profile-read-profile-from-relays = Kunne ikke læse din profil fra dine relays
core-rail-arranged-newer-version-vector = Fællesskabslinjen er indrettet af en nyere version af Vector
core-rail-holds-most-folders = Fællesskabslinjen kan højst have { $max } mapper
core-rail-no-such-folder = Mappen findes ikke
core-rail-no-such-row = Rækken findes ikke
core-rail-no-such-community = Fællesskabet findes ikke
core-download-file-exceeds-maximum-download = Filen overskrider den maksimale downloadstørrelse
core-download-cancelled = Download annulleret
core-download-failed-prepare-download = Kunne ikke forberede downloaden
core-download-failed-save-download = Kunne ikke gemme downloaden
core-expiry-message-already-expired = Den besked er allerede udløbet
core-signer-network-changed-try-again = Netværket blev skiftet. Prøv igen.
core-signer-connected-yet = Din signer er ikke forbundet endnu.
core-signer-invalid-bunker-url = Ugyldig bunker-URL: { $error }
core-start-pinned = Det kan ikke fastgøres
core-start-pins-were-arranged-newer = Dine fastgjorte elementer er indrettet af en nyere Vector. Opdatér for at ændre dem
core-start-holds-up-pins = Start kan højst have { $max } fastgjorte elementer
core-sync-archive-full-chats = Arkivet er fuldt ({ $max } chats)
core-sync-still-syncing-settings-try = Synkroniserer stadig dine indstillinger, prøv igen om et øjeblik
core-sync-list-full-would-no = Listen er fuld og kan ikke rumme mere
core-tor-exit-timed-out-reaching = Tor-exit'en nåede ikke frem til serveren i tide.
core-tor-timed-out-building-path = Tor var for længe om at finde en rute. Prøv igen.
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
core-tor-timed-out-after = Tor svarede ikke inden for { $seconds } s.
core-tor-closed-connection = Tor lukkede forbindelsen.
core-tor-program-port-tor = Programmet på denne port er ikke Tor.
core-tor-refused-vector-connection = Tor afviste Vectors forbindelse.
core-tor-answered-incorrectly = Tor svarede forkert.
core-tor-exit-policy-refused-connection = Tors exit-politik afviste denne forbindelse.
core-tor-exit-reach-server-network = Tor-exit'en kunne ikke nå denne servers netværk.
core-tor-onion-service-descriptor-invalid = Onion-tjenestens oplysninger er ugyldige.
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
core-transfer-one-code-words-check = ”{ $word }” er ikke et af kodeordene. Tjek stavningen.
core-transfer-account-no-key-device = Denne konto har ingen nøgle på denne enhed at flytte
core-transfer-newer-transfer-replaced-one = En nyere overførsel erstattede denne
core-transfer-no-transfer-running = Ingen overførsel kører
core-transfer-codes-match-check-code = Koderne passede ikke sammen. Tjek koden, og prøv igen.
core-transfer-another-device-tried-use = En anden enhed forsøgte at bruge denne kode, så overførslen blev stoppet. Start forfra med en ny kode.
core-transfer-both-devices-signed-new = Begge enheder er logget ind. Vælg Log ind med en anden enhed på loginskærmen på den nye enhed.
core-transfer-neither-device-signed-signed = Ingen af enhederne er logget ind. Åbn Indstillinger på den enhed, hvor du er logget ind, og vælg Log ind på en anden enhed.
core-transfer-other-device-running-different = Den anden enhed kører en anden version af Vector. Opdatér begge, og prøv igen.
core-transfer-declined-other-device = Overførslen blev afvist på din anden enhed.
core-transfer-account-arrive-intact-nothing = Kontoen kom ikke helt frem, så intet blev gemt. Prøv igen.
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
core-network-keep-one-outproxy-turn = Lad mindst én outproxy være slået til, eller slå Kun I2P til.
core-network-save-applies-until-vector = Kunne ikke gemme dette. Det gælder, indtil Vector genstarter.
core-network-vector-still-connecting = Vector forbinder stadig.
core-network-still-connecting = { $network } forbinder stadig.
core-network-cant-reach-tor = Kan ikke nå Tor på 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Dette I2P-navn står ikke i din routers adressebog. Brug dets .b32.i2p-adresse.
core-network-i2p-address-online-right = Denne I2P-adresse er ikke online lige nu.
core-network-outproxy-reach-server = Outproxyen { $name } kunne ikke nå denne server.
core-network-no-outproxy-here-allows = Ingen outproxy her tillader port { $port }.
core-network-timed-out = Det tog for lang tid.
core-network-use-wss-ws-i2p = Brug wss://, eller ws:// til en .i2p- eller .onion-adresse.
core-network-relay-url-must-include = Relay-URL'en skal indeholde et værtsnavn
core-network-server-only-reachable-over = Denne server kan kun nås via { $network }.
core-network-vector-reach-addresses-yet = Vector kan endnu ikke nå { $network }-adresser.
core-network-i2p-only-server-off = Kun I2P er slået til, så denne server kan ikke bruges.
core-network-i2p-reach-bare-ip = I2P kan ikke nå en ren IP-adresse.
core-network-local-addresses-reachable-over = Lokale adresser kan ikke nås via I2P.
core-network-blocked = Blokeret: { $detail }
core-network-inside = Inde i { $network }
core-network-through-onion-address = Via serverens onion-adresse
core-network-through-i2p-address = Via serverens I2P-adresse
core-network-through-tor = Via Tor
core-network-through-outproxy = Via outproxyen { $name }
core-network-through-an-outproxy = Via en outproxy
core-network-build-include = Denne version indeholder ikke { $network }.
core-network-look-up-i2p-only = Kan ikke slås op, når Kun I2P er slået til.
core-network-relay-no-onion-address = Relayet angiver ingen onion-adresse.
core-network-relay-no-i2p-address = Relayet angiver ingen I2P-adresse.
core-network-relay-onion-address = Relayet angiver en onion-adresse.
core-network-relay-i2p-address = Relayet angiver en I2P-adresse.
core-network-checked-serves = Tjekket. Den fører til { $host }.
core-network-address-serve-vector-use = Adressen fører ikke til { $host }. Vector bruger den ikke.
core-network-connect-check-address = Opret forbindelse til { $network } for at tjekke denne adresse.
core-network-server-no-onion-address = Serveren har ingen onion-adresse endnu.
core-network-server-no-i2p-address = Serveren har ingen I2P-adresse endnu.
core-network-cancelled = Annulleret.
core-wallpaper-image-too-large-mb = Billedet er for stort ({ $size } MB). Baggrundsbilleder må højst være på { $max } MB.
core-wallpaper-wallpapers-must-image-files = Baggrundsbilleder skal være billedfiler.
core-wallpaper-svg-too-complex-use = SVG-billedet er for komplekst til at bruge som baggrundsbillede.
core-wallpaper-no-wallpaper-preview-publish = Der er ikke valgt noget baggrundsbillede at sende. Vælg et billede først.
core-wallpaper-upload-failed = Kunne ikke uploade baggrundsbilledet: { $error }
core-wallpaper-send-wallpaper-check-relays = Kunne ikke sende baggrundsbilledet. Tjek, at de relays, du og din kontakt deler, kan nås, og prøv igen. ({ $error })
core-wallpaper-download-failed = Kunne ikke downloade baggrundsbilledet: { $error }
core-wallpaper-remove-wallpaper-check-relays = Kunne ikke fjerne baggrundsbilledet. Tjek, at de relays, du og din kontakt deler, kan nås, og prøv igen. ({ $error })
core-permission-read-clipboard = Læs udklipsholder
core-permission-write-clipboard = Skriv til udklipsholder
core-permission-autoplay-media = Afspil medier automatisk
core-permission-screen-capture = Skærmoptagelse
core-permission-midi-devices = MIDI-enheder
core-permission-keep-screen = Hold skærmen tændt
core-permission-speaker-selection = Valg af højttaler
core-permission-light-sensor = Lyssensor
core-permission-access-microphone-voice-chat = Bruge din mikrofon til talechat eller optagelse
core-permission-access-camera-video-calls = Bruge dit kamera til videoopkald eller billeder
core-permission-access-device-location = Se, hvor din enhed befinder sig
core-permission-read-text-from-clipboard = Læse tekst fra din udklipsholder
core-permission-copy-text-clipboard = Kopiere tekst til din udklipsholder
core-permission-enter-fullscreen-mode = Vise i fuld skærm
core-permission-automatically-play-audio-video = Afspille lyd og video automatisk
core-permission-capture-screen-window = Optage din skærm eller et vindue
core-permission-connect-midi-instruments-controllers = Bruge MIDI-instrumenter og -controllere
core-permission-play-video-floating-window = Vise video i et flydende vindue
core-permission-prevent-screen-from-sleeping = Holde skærmen tændt
core-permission-choose-which-speaker-use = Vælge, hvilken højttaler lyden kommer fra
core-permission-detect-device-acceleration-movement = Registrere enhedens acceleration og bevægelse
core-permission-detect-device-rotation-orientation = Registrere, hvordan enheden drejes og vender
core-permission-access-compass-magnetic-field = Bruge data fra kompas og magnetfelt
core-permission-detect-ambient-light-levels = Registrere, hvor lyst der er omkring dig
core-permission-connect-bluetooth-devices = Oprette forbindelse til Bluetooth-enheder
core-permission-camera = Kamera
core-permission-location = Placering
core-permission-fullscreen = Fuld skærm
core-permission-accelerometer = Accelerometer
core-permission-gyroscope = Gyroskop
core-permission-magnetometer = Magnetometer
core-permission-bluetooth = Bluetooth
core-miniapp-listing-keeps-app-id = En app beholder sit App-ID
core-miniapp-only-publisher-edit-listing = Kun udgiveren kan redigere denne appside
core-miniapp-realtime-unavailable = Realtid er ikke tilgængelig: { $error }
core-miniapp-not-community-channel = Ikke en fællesskabskanal
core-miniapp-invalid-mini-app = Ugyldig Mini App: { $error }
core-miniapp-invalid-manifest-too-large = Ugyldigt manifest: for stort
core-miniapp-invalid-manifest = Ugyldigt manifest: { $error }
core-search-prepare-failed = Kunne ikke forberede søgeforespørgslen: { $error }
core-search-query-failed = Kunne ikke køre søgeforespørgslen: { $error }
core-signer-not-answering = Din signer svarer ikke. Tjek, at den er åben og online.
core-signer-undecided = Din signer fik ikke svar i tide. Godkend anmodningen der, og prøv igen.
core-signer-relays-unreachable = Kunne ikke få forbindelse til nogen af din signers relays. Tjek din forbindelse.
core-signer-declined = Din signer afviste dette.
core-signer-dismissed = Din signer blev lukket, før den nåede at svare.
core-signer-needs-foreground = Din signer skal bruge din godkendelse. Åbn Vector, og prøv igen.
core-signer-missing = Din signer-app er ikke længere installeret. Installér den igen, og prøv så igen.
