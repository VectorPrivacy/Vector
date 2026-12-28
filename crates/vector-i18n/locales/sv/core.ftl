### sv: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Uppladdningen fastnade: { $server } har inte tagit emot något på { $seconds } s ({ $sent } av { $total } byte skickade)

core-upload-stalled-received-all-bytes = Uppladdningen fastnade: { $server } fick alla { $total } byte men svarade inte inom { $seconds } s

core-upload-request-failed = Det gick inte att ladda upp: { $error }

core-upload-no-upload-attempts-were = Inga uppladdningsförsök gjordes

core-upload-accepted-upload-but-blob = { $server } tog emot filen men den går inte att hämta

core-upload-no-media-server-configured = Ingen mediaserver är inställd.

core-upload-accept-files = { $host } tar inte emot filer av typen { $kind }.

core-upload-refused-files-before = { $host } har tidigare nekat filer på { $size }.

core-upload-today-upload-allowance-used = Dagens uppladdningskvot på { $limit } hos { $host } är slut ({ $used } uppladdat). Den nollställs vid midnatt UTC.

core-upload-today-s-upload-allowance-on-is = Dagens uppladdningskvot hos { $host } är slut. Den nollställs vid midnatt UTC.

core-upload-storage-full-delete-some = Ditt lagringsutrymme hos { $host } är fullt ({ $used } av { $limit }). Radera några filer där, eller använd en annan server.

core-upload-storage-full = Ditt lagringsutrymme hos { $host } är fullt.

core-upload-allows-files-up-account = { $host } tillåter filer upp till { $limit } för ditt konto.

core-upload-accept-file-large = { $host } tar inte emot en så stor fil.

core-upload-accept-kind-file = { $host } tar inte emot den här sortens fil.

core-upload-only-takes-uploads-from = { $host } tar bara emot filer från Vector-konton som servern känner igen. { $detail }

core-upload-rate-limiting-try-again = Det blev för många försök hos { $host }. Försök igen om { $seconds } s.

core-upload-is-rate-limiting-you-try-again = Det blev för många försök hos { $host }. Försök igen om en stund.

core-upload-out-space = Lagringen hos { $host } är full.

core-upload-blocked-file = { $host } har blockerat den här filen.

core-upload-vector-checking-time-relays = Vector stämmer av klockan med dina reläer. Försök igen om en stund.

core-upload-turn-decentralised-clock-settings = Slå på Decentraliserad klocka i Inställningar, eller låt enheten ställa klockan automatiskt.

core-upload-rejected-upload-signature-timestamp = { $host } godkände inte tidsstämpeln på uppladdningen – enhetens klocka kan gå fel.

core-upload-rejected-upload-authorization = { $host } godkände inte uppladdningen ({ $detail }).

core-upload-hit-internal-error = Ett internt fel uppstod hos { $host }.

core-upload-refused-vector-upload-signature = { $host } godkände inte Vectors signatur ({ $detail }).

core-upload-having-trouble-http = { $host } har problem (HTTP { $status }).

core-upload-request-failed-short = Det gick inte att ladda upp

core-upload-cancelled = Uppladdningen avbröts

core-upload-stalled = Uppladdningen fastnade

core-upload-stopped-accepting-file-mid = { $host } slutade ta emot filen halvvägs.

core-upload-could-not-reached = Det gick inte att nå { $host }.

core-upload-altered-file-instead-storing = { $host } ändrade filen i stället för att spara den som den var.

core-upload-no-media-server-is-configured-add = Ingen mediaserver är inställd. Lägg till en i Inställningar → Nätverk.

core-upload-no-media-server-accepted = Ingen mediaserver tog emot filen:

core-upload-i2p-only-media-servers = Endast I2P är på, så dina mediaservrar är avstängda.

core-upload-take-uploads-from-account = { $host } tar inte emot uppladdningar från det här kontot.

core-upload-allows-files-up = { $host } tillåter filer upp till { $bytes }.

core-upload-invalid-server-url = Ogiltig serveradress: { $error }

core-upload-clock-slow = Enligt { $host } går enhetens klocka ungefär { $span } efter. { $hint }

core-upload-clock-fast = Enligt { $host } går enhetens klocka ungefär { $span } före. { $hint }

core-span-seconds = { $count ->
    [one] { $count } sekund
   *[other] { $count } sekunder
}

core-span-minutes = { $count ->
    [one] { $count } minut
   *[other] { $count } minuter
}

core-span-hours = { $count ->
    [one] { $count } timme
   *[other] { $count } timmar
}

core-span-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dagar
}

core-media-server-url-cannot-empty = Fyll i en adress

core-media-server-url-must-use-https = Adressen måste börja med https:// eller http://

core-media-server-url-must-include-host = Adressen saknar servernamn

core-media-server-invalid-url = Ogiltig adress: { $error }

core-reaction-message-reached-reaction-limit = Meddelandet kan inte få fler reaktioner

core-reaction-used-all-new-reactions = Du kan inte lägga till fler nya reaktioner på det här meddelandet

core-call-calls-not-available = Samtal går inte att använda

core-call-voice-available-platform-yet = Röst finns inte på den här plattformen än

core-call-not-available-platform = Finns inte på den här plattformen

core-call-not-valid-npub = Det är ingen giltig npub

core-call-leave-voice-channel-first = Lämna röstkanalen först

core-call-already-call = Du är redan i ett samtal

core-call-no-incoming-call-accept = Det finns inget samtal att svara på

core-call-no-call = Inget samtal

core-call-they-cannot-receive-video = Personen kan inte ta emot video
core-call-their-vector-cannot-play = Den andra personens Vector kan inte spela din video. Det går i en nyare version.

core-call-screen-recording-off-vector = Skärminspelning är avstängd för Vector i Systeminställningar

core-voice-not-call = Du är inte i det här samtalet

core-voice-unavailable = Rösten fungerar inte: { $error }

core-voice-end-call-first = Avsluta samtalet först

core-voice-channel = Det är ingen röstkanal

core-voice-channel-key-hasn-arrived = Kanalens nyckel har inte kommit än

core-voice-connect-channel = Du kan inte ansluta till den här kanalen

core-voice-share-video-channel = Du kan inte dela video i den här kanalen

core-voice-not-in-that-call = Du är inte i det samtalet

core-voice-moderator-muted-call = En moderator har stängt av din mikrofon i det här samtalet

core-voice-moderator-deafened-call = En moderator har stängt av ljudet för dig i det här samtalet

core-voice-video-ready-call-yet = Videon är inte redo än

core-voice-they-share-video-here = Personen kan inte dela video här

core-voice-no-such-channel = Kanalen finns inte

core-preset-one-message = { $count ->
    [one] { $count } träff
   *[other] { $count } träffar
} i ett meddelande

core-preset-window = { $count ->
    [one] { $count } träff
   *[other] { $count } träffar
} inom tidsfönstret

core-preset-trips = Slår till vid { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] { $count } ord
   *[other] { $count } ord
} på listan. Bara hela ord matchas, om du inte omger dem med *.

core-preset-link-domains = Länkdomäner

core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } blockerad domän
   *[other] { $count } blockerade domäner
}, inklusive underdomäner.

core-preset-same-message-repeated = Samma meddelande om och om igen

core-preset-one-account-posting-same = Ett konto som skriver samma sak om och om igen inom { $minutes ->
    [one] { $minutes } minut
   *[other] { $minutes } minuter
}. Stora och små bokstäver, skiljetecken och siffror räknas inte, så det hjälper inte att ändra dem.

core-preset-one-account-posting-the-same-thing = Ett konto som skriver samma sak om och om igen. Stora och små bokstäver, skiljetecken och siffror räknas inte, så det hjälper inte att ändra dem.

core-preset-posting-too-fast = Skriver för snabbt

core-preset-one-account-messages-counted = Antal meddelanden från ett konto inom { $seconds ->
    [one] { $seconds } sekund
   *[other] { $seconds } sekunder
}, oavsett innehåll.

core-preset-mass-tagging = Massomnämnanden

core-preset-how-many-distinct-people = Hur många OLIKA personer som nämns i ett meddelande. Att nämna samma person flera gånger räknas som en.

core-preset-many-accounts-one-line = Många konton, samma rad

core-preset-more-separate-accounts-posting = { $count } eller fler konton som skriver samma rad samtidigt. Så ser en raid ut.

core-preset-join-flood = Många går med samtidigt

core-preset-more-joins-within-minutes = { $count } eller fler går med inom { $minutes ->
    [one] { $minutes } minut
   *[other] { $minutes } minuter
}.

core-preset-new-account = Nytt konto

core-preset-joined-less-than-hours = Gick med för mindre än { $hours ->
    [one] { $hours } timme
   *[other] { $hours } timmar
} sedan.

core-preset-barely-posted = Har knappt skrivit

core-preset-posted-most = Har skrivit högst { $count ->
    [one] { $count } meddelande
   *[other] { $count } meddelanden
}.

core-preset-someone-posts-word-from = Någon skriver ett ord från din lista.

core-preset-words-catch = Ord att fånga upp

core-preset-one-per-line-use = Ett per rad. Använd *ord* för att matcha inuti längre ord.

core-preset-someone-posts-link-domain = Någon skickar en länk till en domän på din lista.

core-preset-domains-block = Domäner att blockera

core-preset-one-per-line-matches = En per rad. Matchar domänen och dess underdomäner.

core-preset-one-account-posting-same-thing-over-over = Ett konto som skriver samma sak om och om igen inom en halvtimme. Stora och små bokstäver, skiljetecken och siffror räknas inte, så det hjälper inte att ändra dem.

core-preset-one-message-naming-crowd = Ett meddelande som nämner en massa folk. Bara olika personer räknas, så att pinga en person tjugo gånger är en person – irriterande, men ingen raid.

core-preset-one-account-posting-faster = Ett konto som skriver snabbare än en människa rimligen hinner, oavsett innehåll. Fångar spammare som ändrar texten precis så mycket att den ser ny ut varje gång.

core-preset-over-how-many-seconds = Under hur många sekunder

core-preset-span-counts-within-10 = Tiden som räknas. 10 fångar en snabb skur, 60 en ihållande ström.

core-preset-separate-accounts-posting-same = Olika konton som skriver samma rad samtidigt. Så ser en raid ut.

core-preset-vector-defaults = Vectors standardregler

core-preset-raid-detection-running-here = Upptäcker raider och är redan igång här. Öppna den för att läsa reglerna eller spara en egen version.

core-preset-swarm-fresh-accounts-posting = En svärm av nya konton som skriver samma rad

core-preset-built-anti-raid-policy = En inbyggd policy mot raider: upptäcker dem tidigt och varnar dig med en lista över misstänkta så att du snabbt kan agera.

core-preset-what-these-rules-do = Vad de här reglerna gör

core-preset-every-rule-runs-here = Varje regel som körs här, i ordning.

core-preset-how-much-takes-trip = Hur mycket som krävs för att en regel ska slå till, och hur säkert resultatet är.

core-preset-scam-links = Blufflänkar

core-preset-blocks-link-shorteners-redirectors = Blockerar länkförkortare och omdirigeringar som bluffar gömmer sig bakom.

core-preset-claim-airdrop-bit-ly = Hämta din airdrop på bit.ly/…

core-preset-only-catches-shorteners-bundled = Fångar bara förkortarna på den inbyggda listan, plus domäner du själv lägger till.

core-preset-also-block-these-domains = Blockera även de här domänerna

core-preset-one-per-line-bundled = En per rad. Den inbyggda listan med länkförkortare är alltid med.

core-preset-never-flag-these-domains = Flagga aldrig de här domänerna

core-preset-own-links-docs-anything = Egna länkar, dokumentation, allt du litar på.

core-preset-no-spam = Ingen spam

core-preset-same-message-over-over = Samma meddelande om och om igen, från ett konto eller många.

core-preset-same-pitch-twelve-times = Samma säljsnack, tolv gånger

core-preset-counts-shapes-not-words = Räknar mönster, inte ord: det hjälper inte en spammare att ändra versaler, skiljetecken eller siffror.

core-preset-word-filter = Ordfilter

core-preset-any-list-words-choose = Vilka ord du vill, med undantag för enskilda kanaler.

core-preset-spoilers-slurs-scam-phrase = Spoilers, skällsord eller en typisk bluff

core-preset-whole-words-default-filtering = Matchar hela ord från början, så ”art” stoppar inte ”start”.

core-preset-allowed-these-channels = Tillåtet i de här kanalerna

core-preset-filter-ignores-these-channels = Filtret hoppar över de här kanalerna helt.

core-preset-mass-tagging-name = Massomnämnanden

core-preset-one-message-names-crowd = Ett meddelande som nämner en massa folk i stället för en person.

core-preset-post-tagging-twelve-people = Ett inlägg som nämner tolv personer på en gång

core-preset-counts-distinct-people-per = Räknar olika personer per meddelande: att pinga en person tjugo gånger räknas som en.

core-preset-announcement-channels-where-tagging = Anslagskanaler där själva poängen är att nämna alla.

core-preset-rate-limit = Meddelandegräns

core-preset-too-many-messages-too = För många meddelanden för snabbt från ett konto, oavsett innehåll.

core-preset-twelve-messages-ten-seconds = Tolv meddelanden på tio sekunder

core-preset-counts-messages-not-content = Räknar meddelanden, inte innehåll: någon som skriver snabbt i en livlig kanal kan fastna, så förhandsgranska innan du slår på den.

core-preset-start-from-scratch = Börja från början

core-preset-empty-policy-name-add = En tom policy. Ge den ett namn, lägg till reglerna du vill ha och förhandsgranska innan något körs.

core-preset-whatever-community-actually-needs = Precis det din community behöver

core-preset-policy-no-rules-catches = En policy utan regler fångar ingenting, och det ser du i förhandsgranskningen.

core-preset-policy-name = Policyns namn

core-preset-what-will-see-list = Det som visas i listan.

core-preset-add-many-like-any = Lägg till så många du vill. Det räcker att en av dem slår till.

core-preset-these-channels-ignored-entirely = De här kanalerna hoppas över helt.

core-preset-new-policy = Ny policy

core-preset-words = Ord

core-preset-patterns = Mönster

core-preset-rules = Regler

core-preset-expressions = { $count ->
    [one] { $count } uttryck
   *[other] { $count } uttryck
} jämförs med varje meddelande.

core-preset-hits = { $count ->
    [one] { $count } träff
   *[other] { $count } träffar
}

core-preset-then = { $first }, sedan { $next }

core-policy-posted-same-message-other = Skrev samma meddelande som { $count ->
    [one] { $count } annan medlem
   *[other] { $count } andra medlemmar
} – ”{ $quoted }”

core-policy-joined-burst = Gick med samtidigt som många andra ({ $count })

core-policy-barely-posted = Har knappt skrivit

core-policy-repeated-one-message-times = Upprepade ett meddelande { $count ->
    [one] en gång
   *[other] { $count } gånger
}

core-policy-posted-flagged-link = Skickade { $count ->
    [one] { $count } flaggad länk
   *[other] { $count } flaggade länkar
}

core-policy-posted-flagged-link-s = Skickade { $count ->
    [one] { $count } flaggad länk
   *[other] { $count } flaggade länkar
}: { $domains }

core-policy-used-time = Använde { $name } { $count ->
    [one] (en gång)
   *[other] ({ $count } gånger)
}

core-policy-matched-rule = Matchade regeln { $rule }

core-policy-long-standing-member = Medlem sedan länge

core-policy-sent-messages = Skickade { $count ->
    [one] { $count } meddelande
   *[other] { $count } meddelanden
} på { $seconds } s

core-raid-community-owner = Communityns ägare

core-raid-holds-role = Har en roll

core-raid-posted-same-message-other = Skrev samma meddelande som { $count ->
    [one] { $count } annan medlem
   *[other] { $count } andra medlemmar
}

core-raid-joined-last-24h = Gick med de senaste 24 timmarna

core-raid-never-posted = Har aldrig skrivit

core-raid-only-message = Bara { $count ->
    [one] { $count } meddelande
   *[other] { $count } meddelanden
}

core-raid-repeats-one-message = Upprepar ett meddelande

core-raid-long-standing-active-member = Aktiv medlem sedan länge

core-raid-varied-conversation-history = Varierad konversationshistorik

core-community-svg-supported-community-icons = SVG stöds inte för communityns ikon eller banner

core-community-relay-stopped-answering = Reläet slutade svara

core-community-still-connecting-wait-moment = { $network } ansluter fortfarande. Vänta en stund och försök igen.

core-community-none-community-relays-reachable = Det går inte att nå något av communityns reläer via { $network }.

core-community-no-relay-accepted-event = Inget relä tog emot händelsen

core-community-no-relay-accepted-the-event-within = Inget relä tog emot händelsen inom { $seconds } s

core-community-only-community-staff-hold = Bara communityns moderatorer och admins har skrivnyckeln. Be en admin skicka din roll igen

core-community-already-invite-link-labeled = Du har redan en inbjudningslänk som heter ”{ $label }”. Välj ett annat namn.

core-community-needs-permission = { $action } kräver behörigheten { $permission }

core-community-category-needs-name = En kategori behöver ett namn

core-community-holds-most-categories = En community kan ha högst { $max } kategorier

core-community-no-room-another-category = Det får inte plats fler kategorier

core-community-no-room-between-those = Det finns ingen plats mellan de kategorierna

core-community-no-room-between-those-channels = Det finns ingen plats mellan de kanalerna

core-community-category-sets-own-permissions = Kategorin har egna behörigheter, så du behöver Hantera roller för att lägga en kanal i den

core-community-duplicate-private-channel-read = Du kan inte kopiera en privat kanal som du inte kan läsa

core-community-channel-permissions-set-above = Kanalen har behörigheter som är satta över dina roller, så bara någon över dig kan kopiera den

core-community-channel-made-but-not = Kanalen skapades, men allt kom inte med: { $error }

core-community-no-room-order-these = Det går inte att ordna dem så

core-community-making-channel-private-needs = Communityn måste använda de nya rollerna för att kanaler ska kunna göras privata

core-community-only-edit-private-channel = Du kan bara redigera en privat kanal som du kan läsa
core-community-turn-view-channel-back = Slå på ”Visa kanalen” för alla igen innan du gör den här kanalen offentlig

core-community-channel-public-every-member = Kanalen är offentlig: alla medlemmar kan redan läsa den

core-community-channel-is-public-every-member-already = Kanalen är offentlig – alla medlemmar kan redan läsa den

core-community-not-authorized-manage-channel = Du får inte ändra vem som har åtkomst till kanalen

core-community-channel-no-permission-less = Kanalen har ingen ren åtkomstroll att ge

core-community-channel-public-there-no = Kanalen är offentlig – det finns ingen åtkomst att ta bort

core-community-owner-supreme-cannot-removed = Ägaren står över alla och kan inte tas bort

core-community-channel-access-role-not = Kanalens åtkomstroll har inte hunnit synkas – försök igen när reläerna har skickat den

core-community-we-hold-no-key = Den här enheten har ingen nyckel för kanalen, så kanalens nyckel går inte att byta

core-community-roster-read-whole-no = Det gick inte att läsa hela medlemslistan, så inga kanalnycklar har bytts än

core-community-the-roster-couldn-t-be-read = Det gick inte att läsa hela medlemslistan, så inga kanalnycklar har bytts än. Ett nytt försök görs vid nästa synkning

core-community-too-many-invite-links = För många inbjudningslänkar att synka: återkalla några först, eller låt dem gå ut

core-community-private-channel-key-not = Den privata kanalens nyckel har inte kommit än

core-community-copy-invite-list-read = En kopia av din inbjudningslista gick inte att läsa, så den skrivs inte över: { $error }

core-community-channel-pins-sealed-under = Kanalens fästa meddelanden är låsta med en nyckel du inte har. Om du fäster något nu raderas de

core-community-channel-already-holds-pins = Kanalen har redan { $max } fästa meddelanden. Lossa ett först
core-dm-already-holds-pins = Chatten har redan { $max } fästa meddelanden. Lossa ett först.

core-community-message-not-found-device = Meddelandet finns inte i den här enhetens historik

core-community-message-wrap-no-longer = Meddelandet finns inte kvar på communityns reläer

core-community-message-from-key-epoch = Meddelandet är låst med en gammal nyckel som den här enheten inte längre har

core-community-message-seal-form-cannot = Den här typen av meddelande går inte att fästa

core-community-message-proof-did-not = Meddelandets äkthet kunde inte bekräftas

core-community-message-from-root-epoch = Meddelandet är låst med en gammal communitynyckel som den här enheten inte längre har

core-community-no-invite-list-found = Det finns ingen inbjudningslista att återkalla från

core-community-control-plane-read-whole = Kontrollplanet kunde inte läsas i sin helhet

core-community-invite-expired = Inbjudan har gått ut

core-community-invite-link-been-revoked = Inbjudningslänken har återkallats

core-community-invite-bundle-not-found = Inbjudan hittades inte på reläerna

core-community-timed-out-here-until = Du har timeout här till { $time }

core-community-not-authorized-kick-member = Du får inte sparka ut den här medlemmen

core-community-only-time-out-members = Du kan bara ge timeout till medlemmar under dig, med Ge medlemmar timeout

core-community-nickname-hold-line-breaks = Ett smeknamn får inte innehålla radbrytningar eller styrtecken

core-community-nickname-most-characters = Ett smeknamn får vara högst { $max } tecken

core-community-change-nickname-here = Du kan inte byta smeknamn här

core-community-only-change-nicknames-members = Du kan bara byta smeknamn på medlemmar under dig, med Hantera smeknamn

core-community-do-not-outrank-member = Du står inte över den här medlemmen

core-community-rescuing-stranded-members-requires = Du måste vara ägare eller ha behörigheten Bannlysa medlemmar för att återansluta medlemmar som hamnat utanför

core-community-rescue-requires-split-community = Det går bara att återansluta medlemmar i en community som har delats

core-community-dissolved-accepts-no-new = Communityn är upplöst – det går inte att moderera den längre

core-community-hide-message-channel = Du kan inte dölja det meddelandet i den här kanalen
core-community-hide-system-channel = Du kan inte dölja systemmeddelanden i den här kanalen

core-community-only-owner-dissolve-community = Bara ägaren kan upplösa en community

core-community-been-dissolved-cannot-founded = Communityn är upplöst och kan inte startas om

core-community-founding-requires-ban-permission = För att starta om communityn behöver du behörigheten Bannlysa medlemmar och en högre roll än alla som tas bort

core-community-control-plane-too-deep = Communityns kontrollplan är för stort för att läsas i sin helhet just nu. Omstarten stoppades så att ingen lämnas utanför.

core-community-do-member = Du kan inte göra det mot den här medlemmen

core-community-move-them-voice-channel = Flytta personen till en röstkanal

core-community-banned-from-community = Du är bannlyst från communityn

core-community-fragment-would-not-open = En del gick inte att öppna och kan vara den nyaste kopian, så inget skrevs

core-community-no-relay-we-write = Inget av reläerna vi skriver till svarade

core-community-hold-fragments-refusing-rewrite = Har { $count } av { $total } delar, så listan skrivs inte om förrän allt är läst

core-community-tombstone-published-but-relays = Raderingen skickades men finns inte på reläerna

core-community-admin-rights-synced-device = Dina adminrättigheter har inte synkats till den här enheten än – öppna communityn igen och försök på nytt

core-community-founded-mid-action-epoch = Communityn startades om under tiden (epok { $old } -> { $new }). Försök igen

core-community-hold-community-staff-write = Du har inte communityns skrivnyckel, så du kan inte göra någon till moderator eller admin än

core-community-held-staff-write-key = Communityns skrivnyckel är skadad på den här enheten. Synka om innan du ger någon en högre roll

core-community-only-community-owner-grant = Bara communityns ägare kan ge @admin

core-community-only-community-owner-revoke = Bara communityns ägare kan ta bort @admin

core-community-managing-roles-needs-manage = Du behöver Hantera roller för att hantera roller

core-community-role-current-state-could = Rollens nuvarande läge gick inte att hämta. Försök igen när reläerna svarar

core-community-holds-most-roles = En community kan ha högst { $max } roller

core-community-there-no-room-beneath = Det finns ingen plats för en ny roll under din. Ordna om rollerna först

core-community-give-role-permissions-hold = Du kan inte ge en roll behörigheter som du inte har

core-community-only-edit-roles-beneath = Du kan bara redigera roller under din egen

core-community-role-channel-changed-once = En rolls kanal går inte att ändra när rollen har skapats

core-community-move-permissions-hold = Du kan inte flytta ”{ $role }”: den har behörigheter som du inte har

core-community-still-uses-legacy-roster = Communityn använder fortfarande det gamla rollsystemet

core-community-roles-read-try-again = Det gick inte att läsa communityns roller. Försök igen

core-community-no-room-left-bottom = Det finns ingen plats längst ner. Ordna om rollerna först

core-community-only-move-roles-beneath = Du kan bara flytta roller under din egen, till en plats under din egen

core-community-no-room-between-those-roles-move = Det finns ingen plats mellan de rollerna. Flytta en av dem först

core-community-moving-there-would-take = Om ”{ $role }” flyttas dit förlorar medlemmar den som du inte kan ge den till igen

core-community-only-delete-roles-beneath = Du kan bara radera roller under din egen

core-community-give-everyone-permissions-hold = Du kan inte ge alla behörigheter som du inte har

core-community-only-channel-permissions-set = Bara kanalbehörigheter kan ställas in per kanal

core-community-no-such-channel-category = Kanalen eller kategorin finns inte

core-community-owner-holds-every-permission = Ägaren har alla behörigheter överallt

core-community-only-set-permissions-hold = Du kan bara ställa in behörigheter som du själv har, för roller och medlemmar under dig

core-community-syncing-swaps-permissions-set = Synkningen ändrar behörigheter som du inte kan ställa in. Be någon som kan

core-community-change-who-see-private = Du kan inte ändra vem som ser den här privata kanalen, för du har inte själv åtkomst till den.

core-community-device-hold-channel-key = Den här enheten har inte kanalens nyckel

core-community-active-signer-account = Den aktiva signeraren hör inte till det här kontot

core-community-roster-read-whole-no-key-delivered = Det gick inte att läsa hela medlemslistan, så ingen nyckel skickades

core-community-only-owner-moves-community = Bara ägaren kan flytta en community till de nya rollerna

core-community-already-uses-new-roles = Communityn använder redan de nya rollerna

core-community-moves-new-roles-most = En community kan ha högst { $max } kanaler för att byta till de nya rollerna

core-community-too-many-roles-carry = Det är för många roller att flytta med

core-community-the-control-plane-couldn-t-be = Kontrollplanet kunde inte läsas i sin helhet, så inget har ändrats

core-community-member-holds-permissions-their = Medlemmen har behörigheter som du inte har, så det medlemmen har bestämt kan inte behållas. Be någon som har dem

core-community-member-decided-more-than = Medlemmen har gjort fler ändringar än som får plats, så inget har ändrats

core-community-member-earlier-record-being = Medlemmens tidigare uppgifter går inte att hämta, så inget har ändrats. Försök igen om en stund

core-community-only-owner-sets-owner = Bara ägaren kan ändra ägarens roller

core-community-owner-holds-roles-only = Ägaren kan bara ha roller i det nya rollsystemet

core-community-only-change-roles-members = Du kan bara ändra roller för medlemmar under dig

core-community-grant-beneath-own-role = Du kan inte ge någon ”{ $role }”: rollen ligger inte under din egen

core-community-remove-beneath-own-role = Du kan inte ta bort ”{ $role }”: rollen ligger inte under din egen

core-community-member-holds-most-roles = En medlem kan ha högst { $max } roller

core-community-give-opens-access-someone = Du kan inte ge { $what }, för du har inte själv åtkomst till { $channels }, som då öppnas. Be någon som har åtkomst, eller skaffa åtkomst först.

core-community-member-current-grant-could = Medlemmens nuvarande roller gick inte att hämta. Försök igen när reläerna svarar

core-community-editing-banlist-needs-ban = Du behöver behörigheten Bannlysa medlemmar för att ändra listan över bannlysta

core-community-you-do-not-outrank-a-member = Du står inte över en medlem som bannlysningen gäller

core-community-private-channel-details-sealed = Den privata kanalens uppgifter är låsta med en nyckel som den här enheten saknar

core-community-history-read-full-try = Det gick inte att läsa hela communityns historik. Försök igen om en stund

core-move-relay-address = { $address } är ingen reläadress

core-move-community-needs-least-one = En community behöver minst ett relä

core-move-community-lists-most-relays = En community kan ha högst { $max } reläer

core-move-answer = { $relay } svarade inte

core-move-account-changed-during-move = Kontot byttes under flytten

core-move-accept-which-concord-community = { $relay } tar inte emot { $what }, som en Concord-community behöver, så inget har ändrats. Svaret var: { $error }

core-move-rate-limiting-check-relay = Reläet bromsade kontrollen, och ett relä som tappar det som tagits emot skulle förlora communityns inlägg när det händer mycket.

core-move-said-saved-test-but = { $relay } sa sig ha sparat ett test ({ $what }) men skickar inte tillbaka det, så inget har ändrats.{ $load }

core-move-only-reached-over-device = { $relay } kan bara nås via { $kind }, och den här enheten använder inte { $kind } just nu. Reläet kunde inte kontrolleras, så inget har ändrats.

core-move-checking = Kontrollerar { $relay }

core-move-checking-relays = Kontrollerar { $count ->
    [one] { $count } relä
   *[other] { $count } reläer
}

core-move-copying-message-history-far = Kopierar meddelandehistoriken ({ $count } hittills)

core-move-refused-some-message-history = { $relay } tog inte emot en del av meddelandehistoriken ({ $error })

core-move-catching-up-anything-posted = Hämtar det som skrivits under tiden

core-move-channel-histories-read-whole = { $count ->
    [one] Historiken för { $count } kanal
   *[other] Historiken för { $count } kanaler
} gick inte att läsa helt från de gamla reläerna, så en del gamla inlägg kan saknas på de nya

core-move-reading-community-from-relays = Läser communityn från dess reläer

core-move-none-relays-could-read = Det gick inte att läsa från något av reläerna

core-move-read-end = Det gick inte att läsa allt på { $relay }

core-move-read-whole = Det gick inte att läsa allt

core-move-community-rules-read-full = Det gick inte att läsa alla communityns regler ({ $error }), så inget har ändrats.

core-move-parts-community-history-read = { $count ->
    [one] { $count } del
   *[other] { $count } delar
} av communityns historik gick inte att läsa helt från de gamla reläerna

core-move-copying-community-structure = Kopierar communityns struktur

core-move-accept-all-community-events = { $relay } tog inte emot allt från communityn, så inget har ändrats. Svaret var: { $error }

core-move-confirming-holds = Kontrollerar att allt finns på { $relay }

core-move-accepted-community-events-but = { $relay } tog emot allt från communityn men skickar inte tillbaka allt, så inget har ändrats.

core-move-announcing-move = Meddelar flytten

core-move-community-no-longer-held = Communityn finns inte längre på den här enheten

core-move-community-relays-changed-while = Communityns reläer ändrades under flytten, så inget meddelades. Försök igen

core-move-none-current-relays-took = Inget av de nuvarande reläerna tog emot beskedet om flytten, så medlemmarna kunde inte få veta det och inget har ändrats ({ $error })

core-move-take-announcement = { $relay } tog inte emot beskedet om flytten ({ $error })

core-move-updating-community-list = Uppdaterar din lista med communities

core-channel-join-calls-channel = Du kan inte gå med i samtal i den här kanalen

core-channel-only-channel-writers-post = Du får inte skriva i den här kanalen

core-crypto-account-changed-before-write = Kontot byttes innan det hann sparas, så nyckeln är inte längre upplåst

core-crypto-decryption-failed-wrong-key = Det gick inte att dekryptera (fel nyckel eller skadade data)

core-crypto-account-key-derivation-from = Kontot skyddas på ett sätt som kom med en nyare Vector. Uppdatera för att låsa upp det

core-crypto-account-key-derivation-record = Uppgifterna som skyddar kontots nyckel är skadade

core-crypto-account-encryption-changed-while = Kontots kryptering ändrades under upplåsningen. Ange PIN-koden igen

core-crypto-incorrect-password = Fel lösenord

core-crypto-encryption-failed = Det gick inte att kryptera: { $error }

core-crypto-file-too-large-encrypt = Filen är för stor för att krypteras som en bilaga (över 64 GiB)

core-crypto-refusing-download-name-outside = Filnamnet pekar utanför nedladdningsmappen, så filen laddades inte ner

core-crypto-file-changed-while-being = Filen ändrades medan den skickades. Bifoga den igen för att skicka den.

core-delete-account-changed-before-deletion = Kontot byttes innan raderingen signerades

core-emoji-pack-not-found-any = Paketet hittades inte på något relä

core-emoji-equip-most-packs-remove = Du kan använda högst { $max } paket. Ta bort ett för att lägga till ett annat.

core-emoji-pack-hold-most-emojis = Ett paket kan ha högst { $max } emojis.

core-emoji-cannot-delete-pack-own = Du kan bara radera paket som du själv äger

core-emoji-account-swapped-during-reorder = Kontot byttes under tiden, så ordningen sparades inte

core-send-too-large-send-once = För stort för att skickas: { $size } efter kryptering, och reläer tar emot högst 64 kB

core-send-read-file = Det gick inte att läsa filen: { $error }

core-send-upload-failed = Det gick inte att ladda upp:

core-send-upload-failed-error = Det gick inte att ladda upp: { $error }

core-send-no-relay-accepted-message = Inget relä tog emot meddelandet.

core-send-failed-send-dm-after = DM:et gick inte att skicka efter { $max } försök (inget relä tog emot det)

core-send-invalid-npub = Ogiltig npub: { $error }

core-i2p-service-port-i2p-sam = Tjänsten på port { $port } är ingen I2P SAM-brygga.

core-i2p-sam-port = SAM { $version } på port { $port }

core-i2p-not-answering = Svarar inte

core-i2p-building = Bygger… { $seconds } s

core-i2p-off-i2p-only = Av (Endast I2P)

core-i2p-no-outproxy-answering = Ingen utproxy svarar

core-i2p-through = Via { $name }

core-i2p-not-used-yet = Inte använd än

core-i2p-reach-i2p-router-127 = Det går inte att nå din I2P-router på 127.0.0.1:{ $port }.

core-i2p-router-open-session = Din router kunde inte öppna en session: { $error }

core-i2p-lost-i2p-session-reconnecting = I2P-sessionen bröts. Återansluter.

core-i2p-refused-port = Port { $port } nekades ({ $code })

core-i2p-busy = Upptaget ({ $code })

core-i2p-router-closed-session = Routern avslutade sessionen

core-i2p-router-closed-connection = Routern bröt anslutningen

core-i2p-no-router-answered-port = Ingen router svarade på port { $port }

core-i2p-found-router-sam = Hittade en router. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Ingen router svarade på den här porten.

core-i2p-port-sam-bridge = Den här porten är ingen SAM-brygga.

core-i2p-router-asks-sam-username = Din router kräver ett SAM-användarnamn och lösenord.

core-i2p-router-turned-down-sam = Din router godkände inte SAM-användarnamnet eller lösenordet.

core-i2p-router-sam-too-old = Din routers SAM är för gammal. Vector kräver 3.2 eller nyare.

core-i2p-router-speaks-sam-vector = Din router använder SAM { $version }. Vector kräver 3.2 eller nyare.

core-i2p-looking = Letar…

core-i2p-tunnels = Tunnlar

core-i2p-ready = Redo

core-i2p-waiting = Väntar…

core-image-svg-images-supported-use = SVG-bilder stöds inte. Använd PNG, JPEG, GIF eller WebP

core-image-not-image-vector-read = Vector kan inte läsa bilden (använd PNG, JPEG, GIF eller WebP)

core-image-read-strip-metadata = Det gick inte att läsa filen ({ $format }) för att ta bort metadata

core-image-x-too-many-pixels = Bilden är { $width }x{ $height }: för många pixlar för att kodas om

core-image-brought-under-kb = Bilden går inte att krympa till under { $size } kB

core-image-gif-declares-x-canvas = GIF:en är { $width }x{ $height }. Högst 4096x4096 går att använda

core-inbox-i2p-only-their-inbox = Endast I2P är på, så mottagarens inkorgsreläer är avstängda.

core-inbox-their-inbox-relays-only = Mottagarens inkorgsreläer kan bara nås via { $network }.

core-inbox-none-their-inbox-relays = Inget av mottagarens inkorgsreläer går att nå på det här nätverket.

core-inbox-i2p-only-vector-find = Endast I2P är på, så Vector kan inte hitta mottagarens inkorgsreläer.

core-inbox-vector-find-their-inbox = Vector kan inte hitta mottagarens inkorgsreläer på det här nätverket.

core-app-dms-no-per-message = Enskilda DM kan inte ha en egen utgångstid

core-app-only-own-author-withdraw = Bara den som reagerade kan ta bort reaktionen

core-app-empty-image-file = Bildfilen är tom

core-app-no-blossom-servers-configured = Inga Blossom-servrar är inställda

core-app-not-vector-invite-link = Det är ingen inbjudningslänk till Vector

core-app-community-been-dissolved-invite = Communityn är upplöst – inbjudan togs bort

core-app-npub-hex-pubkey = { $bot } är varken en npub eller en publik nyckel i hexformat

core-app-empty-file = Filen är tom

core-app-community-been-dissolved = Communityn är upplöst

core-app-reacted-message-not-found = Meddelandet du reagerade på hittades inte

core-app-message-not-found-already = Meddelandet hittades inte (redan raderat?)

core-app-no-such-channel-community = Kanalen finns inte i communityn

core-app-private-channel-no-key = Den privata kanalen har ingen nyckel än (väntar på en ny)

core-app-moderation-tools-require-concord = Modereringsverktyg kräver en Concord v2-community

core-app-policies-require-concord-v2 = Policyer kräver en Concord v2-community

core-app-policy-exceeds-maximum-document = Policyn är för stor

core-app-none-relays-answered = Inget av dina reläer svarade

core-app-founding-requires-concord-v2 = Omstart kräver en Concord v2-community

core-app-kicking-requires-concord-v2 = Att sparka ut kräver en Concord v2-community

core-app-pins-only-available-concord = Fästa meddelanden finns bara i Concord v2-communities

core-app-message-not-pinned = Meddelandet är inte fäst

core-app-pin-carries-no-attachment = Det fästa meddelandet har ingen bilaga

core-app-roles-need-concord-v2 = Roller kräver en Concord v2-community

core-app-new-roles-channel-access = Med de nya rollerna ställs åtkomsten in på själva kanalen

core-app-needs-concord-v2-community = Det här kräver en Concord v2-community

core-app-rescuing-requires-concord-v2 = Återanslutning av medlemmar kräver en Concord v2-community

core-app-community-image-url-refused = Adressen till communitybilden går inte att använda: { $error }

core-app-community-image-too-large = Communitybilden är för stor

core-app-community-image-failed-integrity = Communitybilden är skadad eller ändrad

core-app-relay-address = { $relay } är ingen reläadress

core-app-voice-relay-https-address = { $relay }: ett röstrelä är en https://-adress

core-app-most-voice-relays = Högst { $max } röstreläer

core-app-join-leave-messages-go = Meddelanden när någon går med eller lämnar måste gå till en chattkanal

core-app-new-members-start-public = Nya medlemmar måste börja i en offentlig text- eller forumkanal

core-app-send-uncompressed-share = { $error }. Skicka den okomprimerad för att dela den som den är

core-app-invalid-nsec = Ogiltig nsec: { $error }

core-media-file-changed-while-being = Filen ändrades medan den kopierades

core-media-keep-file = Det gick inte att spara filen: { $error }

core-net-only-http-urls-allowed = Bara webbadresser med HTTP(S) går att använda

core-net-private-internal-ip-addresses = Privata och interna IP-adresser går inte att använda

core-net-local-hostnames-not-allowed = Lokala värdnamn går inte att använda

core-net-vector-open-local-proxy = Vector kunde inte öppna sin lokala proxy.

core-net-network-changed = Nätverket ändrades.

core-embed-not-post-article-video = Det är ingen länk till ett inlägg, en artikel eller en video

core-embed-not-found-any-relay = Hittades inte på något relä

core-embed-repost-say-what-reposted = Det framgår inte vad som har delats vidare

core-embed-reposted-post-wasn-found = Inlägget som delats vidare hittades inte

core-embed-unsupported-nostr-event-kind = Den här typen av Nostr-händelse stöds inte (kind { $kind })

core-notify-sent-message = Skickade ett meddelande

core-notify-sent-you-a-message = Skickade ett meddelande till dig

core-notify-new-message = Nytt meddelande

core-notify-received-message = Du fick ett meddelande

core-pins-pin-up-chats-unpin = Du kan fästa högst { $max } chattar – lossa en först

core-pins-chat-not-pinned = Chatten är inte fäst

core-profile-relays-one-vector-read = Vector kan inte läsa din profil på reläerna, så den har inte ändrats

core-profile-find-profile-relays = Din profil finns inte på dina reläer

core-profile-read-profile-from-relays = Det gick inte att läsa din profil från dina reläer

core-rail-arranged-newer-version-vector = Sidofältet har ordnats i en nyare version av Vector

core-rail-holds-most-folders = Sidofältet kan ha högst { $max } mappar

core-rail-no-such-folder = Mappen finns inte

core-rail-no-such-row = Raden finns inte

core-rail-no-such-community = Communityn finns inte

core-download-file-exceeds-maximum-download = Filen är för stor för att laddas ner

core-download-cancelled = Nedladdningen avbröts

core-download-failed-prepare-download = Det gick inte att förbereda nedladdningen

core-download-failed-save-download = Det gick inte att spara nedladdningen

core-expiry-message-already-expired = Meddelandet har redan gått ut

core-signer-network-changed-try-again = Nätverket ändrades. Försök igen.

core-signer-connected-yet = Din signerare är inte ansluten än.

core-signer-invalid-bunker-url = Ogiltig bunker-adress: { $error }

core-start-pinned = Det går inte att fästa det

core-start-pins-were-arranged-newer = Det du har fäst ordnades i en nyare Vector. Uppdatera för att ändra det

core-start-holds-up-pins = Huvudmenyn rymmer högst { $max } fästa objekt

core-sync-archive-full-chats = Arkivet är fullt ({ $max } chattar)

core-sync-still-syncing-settings-try = Synkar fortfarande dina inställningar, försök igen om en stund

core-sync-list-full-would-no = Listan är full och kan inte bli större

core-tor-exit-timed-out-reaching = Tor-utgången hann inte nå servern i tid.

core-tor-timed-out-building-path = Tor hann inte bygga en väg i tid. Försök igen.

core-tor-server-refused-connection-from = Servern nekade anslutningen från Tor.

core-tor-no-tor-exit-allows = Ingen Tor-utgång tillåter den här porten.

core-tor-exit-find-server = Tor-utgången kunde inte hitta servern.

core-tor-exit-reach-server = Tor-utgången kunde inte nå servern.

core-tor-server-closed-connection = Servern bröt anslutningen.

core-tor-relays-busy-try-again = Tor-reläerna är hårt belastade. Försök igen.

core-tor-onion-service-found = Onion-tjänsten går inte att hitta.

core-tor-onion-service-online-right = Onion-tjänsten är inte online just nu.

core-tor-reach-onion-service = Det gick inte att nå onion-tjänsten.

core-tor-onion-service-answered-incorrectly = Onion-tjänsten svarade fel.

core-tor-onion-service-needs-key = Onion-tjänsten kräver en nyckel som Vector inte har.

core-tor-onion-address-valid = Onion-adressen är inte giltig.

core-tor-reach-server = Tor kunde inte nå servern.

core-tor-needs-data-directories = Tor behöver sina datamappar.

core-tor-timed-out-after = Tor svarade inte inom { $seconds } s.

core-tor-closed-connection = Tor bröt anslutningen.

core-tor-program-port-tor = Programmet på den här porten är inte Tor.

core-tor-refused-vector-connection = Tor nekade Vectors anslutning.

core-tor-answered-incorrectly = Tor svarade fel.

core-tor-exit-policy-refused-connection = Tor-utgångens regler tillåter inte anslutningen.

core-tor-exit-reach-server-network = Tor-utgången kunde inte nå serverns nätverk.

core-tor-onion-service-descriptor-invalid = Onion-tjänstens beskrivning är ogiltig.

core-tor-waiting-tor-port-open = Väntar på Tor på port { $port }. Öppna Tor Browser eller starta tor.

core-tor-waiting-tor-open-tor = Väntar på Tor. Öppna Tor Browser eller starta tor.

core-tor-vector-built-without-tor = Den här versionen av Vector har inte funktionen `tor`.

core-tor-install-via-brew-install = Installera med `brew install obfs4proxy`.

core-tor-install-via-apt-install = Installera med `apt install obfs4proxy` (eller din distributions pakethanterare).

core-tor-download-obfs4proxy-exe-from = Ladda ner `obfs4proxy.exe` från torproject.org och lägg till den i PATH.

core-tor-obfs4-supported-android-yet = Obfs4 stöds inte på Android än.

core-tor-install-obfs4proxy-platform-add = Installera `obfs4proxy` för din plattform och lägg till det i PATH.

core-tor-obfs4-bridges-configured-but = Obfs4-bryggor är inställda men `obfs4proxy` (eller `lyrebird`) hittades inte. { $hint }

core-tor-not-running = Tor är inte igång

core-transfer-code-look-right-number = Koden ser inte rätt ut. Den består av ett nummer och tre ord, som 7-orbit-lemon-stage.

core-transfer-one-code-words-check = ”{ $word }” är inte ett av kodorden. Kontrollera stavningen.

core-transfer-account-no-key-device = Kontot har ingen nyckel på den här enheten att flytta

core-transfer-newer-transfer-replaced-one = En nyare överföring har ersatt den här

core-transfer-no-transfer-running = Ingen överföring pågår

core-transfer-codes-match-check-code = Koderna stämde inte. Kontrollera koden och försök igen.

core-transfer-another-device-tried-use = En annan enhet försökte använda koden, så överföringen stoppades. Börja om med en ny kod.

core-transfer-both-devices-signed-new = Båda enheterna är inloggade. Välj Logga in med en annan enhet på inloggningsskärmen på den nya enheten.

core-transfer-neither-device-signed-signed = Ingen av enheterna är inloggad. Öppna Inställningar på din inloggade enhet och välj Logga in på en annan enhet.

core-transfer-other-device-running-different = Den andra enheten kör en annan version av Vector. Uppdatera båda och försök igen.

core-transfer-declined-other-device = Överföringen avvisades på din andra enhet.

core-transfer-account-arrive-intact-nothing = Kontot kom inte fram helt, så inget sparades. Försök igen.

core-transfer-number-entered-wrong-too = Fel siffror angavs för många gånger. Börja om.

core-transfer-something-went-wrong-between = Något gick fel mellan enheterna. Försök igen.

core-transfer-both-devices-same-side = Båda enheterna är på samma sida av överföringen. Den ena måste vara inloggad och den andra ny.

core-transfer-the-number-was-entered-wrong-too = Fel siffror angavs för många gånger på din andra enhet. Börja om.

core-transfer-other-device-stopped-waiting = Din andra enhet slutade vänta. Börja om.

core-transfer-cancelled-other-device = Överföringen avbröts på din andra enhet.

core-transfer-lost-connection-relays-check = Anslutningen till reläerna bröts. Kontrollera din anslutning och att enhetens klocka går rätt.

core-transfer-nothing-happened-while-transfer = Inget hände på ett tag, så överföringen stoppades. Börja om när du är redo.

core-transfer-code-expired-start-again = Koden har gått ut. Börja om för att få en ny.

core-transfer-reach-relays-check-connection = Det gick inte att nå reläerna. Kontrollera din anslutning och försök igen.

core-network-valid-server-address = Serveradressen är inte giltig.

core-network-enter-b32-i2p-address = Ange en .b32.i2p-adress.

core-network-enter-onion-address = Ange en .onion-adress.

core-network-addresses-supported-yet = { $kind }-adresser stöds inte än.

core-network-already-running = Ett nätverk körs redan.

core-network-add-up-8-outproxies = Du kan lägga till högst 8 utproxyer.

core-network-enter-name-up-32 = Ange ett namn på upp till 32 tecken.

core-network-enter-b32-i2p-i2p = Ange en .b32.i2p- eller .i2p-adress.

core-network-outproxy-already-list = Utproxyn finns redan i listan.

core-network-keep-one-outproxy-turn = Låt minst en utproxy vara på, eller slå på Endast I2P.

core-network-save-applies-until-vector = Det gick inte att spara. Ändringen gäller tills Vector startas om.


core-network-vector-still-connecting = Vector ansluter fortfarande.

core-network-still-connecting = { $network } ansluter fortfarande.

core-network-cant-reach-tor = Det går inte att nå Tor på 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = I2P-namnet finns inte i din routers adressbok. Använd .b32.i2p-adressen i stället.

core-network-i2p-address-online-right = I2P-adressen är inte online just nu.

core-network-outproxy-reach-server = Utproxyn { $name } kunde inte nå servern.

core-network-no-outproxy-here-allows = Ingen utproxy här tillåter port { $port }.

core-network-timed-out = Det tog för lång tid.

core-network-use-wss-ws-i2p = Använd wss://, eller ws:// för en .i2p- eller .onion-adress.

core-network-relay-url-must-include = Reläets adress saknar servernamn

core-network-server-only-reachable-over = Servern kan bara nås via { $network }.

core-network-vector-reach-addresses-yet = Vector kan inte nå { $network }-adresser än.

core-network-i2p-only-server-off = Endast I2P är på, så servern är avstängd.

core-network-i2p-reach-bare-ip = I2P kan inte nå en vanlig IP-adress.

core-network-local-addresses-reachable-over = Lokala adresser går inte att nå via I2P.

core-network-blocked = Blockerad: { $detail }

core-network-inside = Inom { $network }

core-network-through-onion-address = Via serverns onion-adress
core-network-through-i2p-address = Via serverns I2P-adress

core-network-through-tor = Via Tor

core-network-through-outproxy = Via utproxyn { $name }

core-network-through-an-outproxy = Via en utproxy

core-network-build-include = Den här versionen har inte stöd för { $network }.

core-network-look-up-i2p-only = Det går inte att slå upp när Endast I2P är på.

core-network-relay-no-onion-address = Reläet anger ingen onion-adress.
core-network-relay-no-i2p-address = Reläet anger ingen I2P-adress.

core-network-relay-onion-address = Reläet anger en onion-adress.
core-network-relay-i2p-address = Reläet anger en I2P-adress.

core-network-checked-serves = Kontrollerad. Den leder till { $host }.

core-network-address-serve-vector-use = Adressen leder inte till { $host }. Vector använder den inte.

core-network-connect-check-address = Anslut till { $network } för att kontrollera adressen.

core-network-server-no-onion-address = Servern har ingen onion-adress än.
core-network-server-no-i2p-address = Servern har ingen I2P-adress än.

core-network-cancelled = Avbrutet.

core-wallpaper-image-too-large-mb = Bilden är för stor ({ $size } MB). Bakgrundsbilder får vara högst { $max } MB.

core-wallpaper-wallpapers-must-image-files = Bakgrundsbilder måste vara bildfiler.

core-wallpaper-svg-too-complex-use = SVG-bilden är för komplex för att vara bakgrundsbild.

core-wallpaper-no-wallpaper-preview-publish = Det finns ingen bakgrundsbild att skicka. Välj en bild först.

core-wallpaper-upload-failed = Det gick inte att ladda upp bakgrundsbilden: { $error }

core-wallpaper-send-wallpaper-check-relays = Det gick inte att skicka bakgrundsbilden. Kontrollera att reläerna som du och din kontakt delar går att nå och försök igen. ({ $error })

core-wallpaper-download-failed = Det gick inte att ladda ner bakgrundsbilden: { $error }

core-wallpaper-remove-wallpaper-check-relays = Det gick inte att ta bort bakgrundsbilden. Kontrollera att reläerna som du och din kontakt delar går att nå och försök igen. ({ $error })

core-permission-read-clipboard = Läsa urklipp

core-permission-write-clipboard = Skriva till urklipp

core-permission-autoplay-media = Spela upp media automatiskt

core-permission-screen-capture = Skärminspelning

core-permission-midi-devices = MIDI-enheter

core-permission-keep-screen = Hålla skärmen på

core-permission-speaker-selection = Val av högtalare

core-permission-light-sensor = Ljussensor

core-permission-access-microphone-voice-chat = Använda mikrofonen för röstchatt eller inspelning

core-permission-access-camera-video-calls = Använda kameran för videosamtal eller foton

core-permission-access-device-location = Se var enheten är

core-permission-read-text-from-clipboard = Läsa text från urklipp

core-permission-copy-text-clipboard = Kopiera text till urklipp

core-permission-enter-fullscreen-mode = Gå till helskärm

core-permission-automatically-play-audio-video = Spela upp ljud och video automatiskt

core-permission-capture-screen-window = Spela in skärmen eller ett fönster

core-permission-connect-midi-instruments-controllers = Ansluta till MIDI-instrument och kontroller

core-permission-play-video-floating-window = Spela upp video i ett flytande fönster

core-permission-prevent-screen-from-sleeping = Hindra skärmen från att gå i vila

core-permission-choose-which-speaker-use = Välja vilken högtalare som används för ljud

core-permission-detect-device-acceleration-movement = Känna av enhetens acceleration och rörelse

core-permission-detect-device-rotation-orientation = Känna av enhetens rotation och riktning

core-permission-access-compass-magnetic-field = Läsa av kompass och magnetfält

core-permission-detect-ambient-light-levels = Känna av ljuset i omgivningen

core-permission-connect-bluetooth-devices = Ansluta till Bluetooth-enheter

core-permission-camera = Kamera

core-permission-location = Plats

core-permission-fullscreen = Helskärm

core-permission-accelerometer = Accelerometer

core-permission-gyroscope = Gyroskop

core-permission-magnetometer = Magnetometer

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = En app i butiken behåller sitt app-ID

core-miniapp-only-publisher-edit-listing = Bara utgivaren kan redigera appen i butiken

core-miniapp-realtime-unavailable = Realtid fungerar inte: { $error }

core-miniapp-not-community-channel = Det är ingen communitykanal

core-miniapp-invalid-mini-app = Ogiltig miniapp: { $error }

core-miniapp-invalid-manifest-too-large = Ogiltigt manifest: för stort

core-miniapp-invalid-manifest = Ogiltigt manifest: { $error }

core-search-prepare-failed = Det gick inte att förbereda sökningen: { $error }

core-search-query-failed = Det gick inte att söka: { $error }
core-signer-not-answering = Signeraren svarar inte. Kontrollera att den är öppen och online.
core-signer-undecided = Signeraren fick inget svar i tid. Godkänn förfrågan där och försök igen.
core-signer-relays-unreachable = Det gick inte att nå något av signerarens reläer. Kontrollera anslutningen.
core-signer-declined = Signeraren nekade detta.
core-signer-dismissed = Signeraren stängdes innan den hann svara.
core-signer-needs-foreground = Signeraren behöver ditt godkännande. Öppna Vector och försök igen.
core-signer-missing = Din signeringsapp är inte längre installerad. Installera den igen och försök på nytt.
