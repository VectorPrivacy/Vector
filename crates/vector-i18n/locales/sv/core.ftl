### sv: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Uppladdningen fastnade: { $server } tog emot ingenting på { $seconds } s ({ $sent } av { $total } byte skickade)

core-upload-stalled-received-all-bytes = Uppladdningen fastnade: { $server } tog emot alla { $total } byte men svarade inte inom { $seconds } s

core-upload-request-failed = Uppladdningsbegäran misslyckades: { $error }

core-upload-no-upload-attempts-were = Inga uppladdningsförsök gjordes

core-upload-accepted-upload-but-blob = { $server } godtog uppladdningen men blobben går inte att hämta

core-upload-no-media-server-configured = Ingen mediaserver är konfigurerad.

core-upload-accept-files = { $host } tar inte emot { $kind }-filer.

core-upload-refused-files-before = { $host } har tidigare avvisat filer på { $size }.

core-upload-today-upload-allowance-used = Dagens uppladdningskvot på { $limit } hos { $host } är slut ({ $used } uppladdat hittills). Den nollställs vid midnatt UTC.

core-upload-today-s-upload-allowance-on-is = Dagens uppladdningskvot hos { $host } är slut. Den nollställs vid midnatt UTC.

core-upload-storage-full-delete-some = Ditt lagringsutrymme hos { $host } är fullt ({ $used } av { $limit }). Ta bort några filer där, eller använd en annan server.

core-upload-storage-full = Ditt lagringsutrymme hos { $host } är fullt.

core-upload-allows-files-up-account = { $host } tillåter filer upp till { $limit } för ditt konto.

core-upload-accept-file-large = { $host } tar inte emot en så stor fil.

core-upload-accept-kind-file = { $host } tar inte emot den här sortens fil.

core-upload-only-takes-uploads-from = { $host } tar bara emot uppladdningar från Vector-konton som den känner igen. { $detail }

core-upload-rate-limiting-try-again = { $host } begränsar dig; försök igen om { $seconds } s.

core-upload-is-rate-limiting-you-try-again = { $host } begränsar dig; försök igen om en stund.

core-upload-out-space = { $host } har slut på utrymme.

core-upload-blocked-file = { $host } har blockerat den här filen.

core-upload-vector-checking-time-relays = Vector kontrollerar tiden med dina reläer; försök igen om en stund.

core-upload-turn-decentralised-clock-settings = Slå på Decentraliserad klocka i Inställningar, eller ställ in den här enhetens klocka så att den uppdateras automatiskt.

core-upload-rejected-upload-signature-timestamp = { $host } avvisade tidsstämpeln i uppladdningssignaturen — den här enhetens klocka kan vara fel.

core-upload-rejected-upload-authorization = { $host } avvisade uppladdningsauktoriseringen ({ $detail }).

core-upload-hit-internal-error = { $host } råkade ut för ett internt fel.

core-upload-refused-vector-upload-signature = { $host } avvisade Vectors uppladdningssignatur ({ $detail }).

core-upload-having-trouble-http = { $host } har problem (HTTP { $status }).

core-upload-request-failed-short = Uppladdningsbegäran misslyckades

core-upload-cancelled = Uppladdningen avbröts

core-upload-stalled = Uppladdningen fastnade

core-upload-stopped-accepting-file-mid = { $host } slutade ta emot filen halvvägs.

core-upload-could-not-reached = { $host } gick inte att nå.

core-upload-altered-file-instead-storing = { $host } ändrade filen i stället för att lagra den.

core-upload-no-media-server-is-configured-add = Ingen mediaserver är konfigurerad. Lägg till en i Inställningar → Nätverk.

core-upload-no-media-server-accepted = Ingen mediaserver tog emot filen:

core-upload-i2p-only-media-servers = Endast I2P är på, så dina mediaservrar är avstängda.

core-upload-take-uploads-from-account = { $host } tar inte emot uppladdningar från det här kontot.

core-upload-allows-files-up = { $host } tillåter filer upp till { $bytes }.

core-upload-invalid-server-url = Ogiltig server-URL: { $error }

core-upload-clock-slow = { $host } säger att den här enhetens klocka går ungefär { $span } för långsamt. { $hint }

core-upload-clock-fast = { $host } säger att den här enhetens klocka går ungefär { $span } för fort. { $hint }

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

core-media-server-url-cannot-empty = URL:en får inte vara tom

core-media-server-url-must-use-https = URL:en måste använda https:// eller http://

core-media-server-url-must-include-host = URL:en måste innehålla en värd

core-media-server-invalid-url = Ogiltig URL: { $error }

core-reaction-message-reached-reaction-limit = Det här meddelandet har nått sin reaktionsgräns

core-reaction-used-all-new-reactions = Du har använt alla dina nya reaktioner på det här meddelandet

core-call-calls-not-available = Samtal är inte tillgängliga

core-call-voice-available-platform-yet = Röst är inte tillgängligt på den här plattformen än

core-call-not-available-platform = Inte tillgängligt på den här plattformen

core-call-not-valid-npub = Inte en giltig npub

core-call-leave-voice-channel-first = Lämna röstkanalen först

core-call-already-call = Redan i ett samtal

core-call-no-incoming-call-accept = Inget inkommande samtal att svara på

core-call-no-call = Inget samtal

core-call-they-cannot-receive-video = Personen kan inte ta emot video

core-call-screen-recording-off-vector = Skärminspelning är avstängd för Vector i Systeminställningar

core-voice-not-call = Inte i det här samtalet

core-voice-unavailable = Röst är inte tillgänglig: { $error }

core-voice-end-call-first = Avsluta ditt samtal först

core-voice-channel = Det där är ingen röstkanal

core-voice-channel-key-hasn-arrived = Den här kanalens nyckel har inte kommit än

core-voice-connect-channel = Du kan inte ansluta till den här kanalen

core-voice-share-video-channel = Du kan inte dela video i den här kanalen

core-voice-not-in-that-call = Inte i det samtalet

core-voice-moderator-muted-call = En moderator tystade dig i det här samtalet

core-voice-moderator-deafened-call = En moderator stängde av ljudet för dig i det här samtalet

core-voice-video-ready-call-yet = Video är inte redo i det här samtalet än

core-voice-they-share-video-here = Personen kan inte dela video här

core-voice-no-such-channel = Ingen sådan kanal

core-preset-one-message = { $count ->
    [one] { $count } träff
   *[other] { $count } träffar
} i ett meddelande

core-preset-window = { $count ->
    [one] { $count } träff
   *[other] { $count } träffar
} i fönstret

core-preset-trips = Utlöses vid { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] { $count } ord
   *[other] { $count } ord
} på listan, matchas som hela ord om du inte omger dem med *.

core-preset-link-domains = Länkdomäner

core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } domän
   *[other] { $count } domäner
} blockerade, inklusive underdomäner.

core-preset-same-message-repeated = Samma meddelande upprepas

core-preset-one-account-posting-same = Ett konto som postar samma sak om och om igen inom { $minutes ->
    [one] { $minutes } minut
   *[other] { $minutes } minuter
}. Skiftläge, skiljetecken och siffror ignoreras, så det hjälper inte att ändra dem.

core-preset-one-account-posting-the-same-thing = Ett konto som postar samma sak om och om igen. Skiftläge, skiljetecken och siffror ignoreras, så det hjälper inte att ändra dem.

core-preset-posting-too-fast = Postar för snabbt

core-preset-one-account-messages-counted = Ett kontos meddelanden räknade över valfria { $seconds ->
    [one] { $seconds } sekund
   *[other] { $seconds } sekunder
}, oavsett vad de säger.

core-preset-mass-tagging = Massnämnande

core-preset-how-many-distinct-people = Hur många OLIKA personer ett meddelande nämner. Att nämna samma person flera gånger räknas en gång.

core-preset-many-accounts-one-line = Många konton, en rad

core-preset-more-separate-accounts-posting = { $count } eller fler separata konton som postar samma rad samtidigt. Så ser en raid ut.

core-preset-join-flood = Anslutningsflod

core-preset-more-joins-within-minutes = { $count } eller fler som går med inom { $minutes ->
    [one] { $minutes } minut
   *[other] { $minutes } minuter
}.

core-preset-new-account = Nytt konto

core-preset-joined-less-than-hours = Gick med för mindre än { $hours ->
    [one] { $hours } timme
   *[other] { $hours } timmar
} sedan.

core-preset-barely-posted = Har knappt postat

core-preset-posted-most = Har postat högst { $count ->
    [one] { $count } meddelande
   *[other] { $count } meddelanden
}.

core-preset-someone-posts-word-from = Någon postar ett ord från din lista.

core-preset-words-catch = Ord att fånga

core-preset-one-per-line-use = Ett per rad. Använd *ord* för att matcha inuti längre ord.

core-preset-someone-posts-link-domain = Någon postar en länk till en domän på din lista.

core-preset-domains-block = Domäner att blockera

core-preset-one-per-line-matches = Ett per rad. Matchar domänen och dess underdomäner.

core-preset-one-account-posting-same-thing-over-over = Ett konto som postar samma sak om och om igen inom en halvtimme. Skiftläge, skiljetecken och siffror ignoreras, så det hjälper inte att ändra dem.

core-preset-one-message-naming-crowd = Ett meddelande som nämner en folkmassa. Räknar olika personer, så tjugo pingar till en person är en person — irriterande, men ingen raid.

core-preset-one-account-posting-faster = Ett konto som postar snabbare än en person rimligen skriver, oavsett vad de säger. Fångar en spammare som varierar sin text precis nog för att se olika ut varje gång.

core-preset-over-how-many-seconds = Över hur många sekunder

core-preset-span-counts-within-10 = Tidsspannet som räknas inom. 10 fångar en skur; 60 fångar en ihållande flod.

core-preset-separate-accounts-posting-same = Separata konton som postar samma rad samtidigt. Så ser en raid ut.

core-preset-vector-defaults = Vectors standardinställningar

core-preset-raid-detection-running-here = Raidupptäckt, som redan körs här. Öppna den för att läsa varje regel, eller spara din egen version.

core-preset-swarm-fresh-accounts-posting = En svärm av nya konton som postar en rad

core-preset-built-anti-raid-policy = En inbyggd anti-raid-policy: upptäcker raider proaktivt och varnar dig med en lista över misstänkta för snabb hantering.

core-preset-what-these-rules-do = Vad de här reglerna gör

core-preset-every-rule-runs-here = Varje regel som körs här, i ordning.

core-preset-how-much-takes-trip = Hur mycket som krävs för att utlösa en regel, och hur säkert resultatet är.

core-preset-scam-links = Bedrägerilänkar

core-preset-blocks-link-shorteners-redirectors = Blockerar länkförkortare och omdirigerare som bedrägerier gömmer sig bakom.

core-preset-claim-airdrop-bit-ly = Hämta din airdrop på bit.ly/…

core-preset-only-catches-shorteners-bundled = Fångar bara förkortarna på den medföljande listan, plus alla domäner du lägger till.

core-preset-also-block-these-domains = Blockera även de här domänerna

core-preset-one-per-line-bundled = Ett per rad. Den medföljande listan med förkortare ingår alltid.

core-preset-never-flag-these-domains = Flagga aldrig de här domänerna

core-preset-own-links-docs-anything = Dina egna länkar, dokument, allt du litar på.

core-preset-no-spam = Ingen spam

core-preset-same-message-over-over = Samma meddelande om och om igen, från ett konto eller många.

core-preset-same-pitch-twelve-times = Samma säljpitch, tolv gånger

core-preset-counts-shapes-not-words = Räknar mönster, inte ord: att ändra skiftläge, skiljetecken eller siffror hjälper inte en spammare.

core-preset-word-filter = Ordfilter

core-preset-any-list-words-choose = Valfri lista med ord, med undantag per kanal.

core-preset-spoilers-slurs-scam-phrase = Spoilers, förolämpningar eller en bedrägerifras

core-preset-whole-words-default-filtering = Hela ord som standard, så att filtrering av ”art” lämnar ”start” ifred.

core-preset-allowed-these-channels = Tillåtet i de här kanalerna

core-preset-filter-ignores-these-channels = Filtret ignorerar de här kanalerna helt.

core-preset-mass-tagging-name = Massnämnande

core-preset-one-message-names-crowd = Ett meddelande som nämner en folkmassa i stället för en person.

core-preset-post-tagging-twelve-people = Ett inlägg som nämner tolv personer på en gång

core-preset-counts-distinct-people-per = Räknar olika personer per meddelande: att pinga en person tjugo gånger räknas som en, eftersom det är det.

core-preset-announcement-channels-where-tagging = Anslagskanaler där poängen är att nämna alla.

core-preset-rate-limit = Hastighetsgräns

core-preset-too-many-messages-too = För många meddelanden för snabbt från ett konto, oavsett vad de säger.

core-preset-twelve-messages-ten-seconds = Tolv meddelanden på tio sekunder

core-preset-counts-messages-not-content = Räknar meddelanden, inte innehåll: en snabb skribent i en livlig kanal kan utlösa den, så förhandsgranska innan du aktiverar.

core-preset-start-from-scratch = Börja från början

core-preset-empty-policy-name-add = En tom policy. Namnge den, lägg till reglerna du vill ha och förhandsgranska innan något körs.

core-preset-whatever-community-actually-needs = Vad den här communityn faktiskt behöver

core-preset-policy-no-rules-catches = En policy utan regler fångar ingenting, och förhandsgranskningen berättar det.

core-preset-policy-name = Policynamn

core-preset-what-will-see-list = Vad du ser i listan.

core-preset-add-many-like-any = Lägg till så många du vill. Vilken som helst av dem kan fälla på egen hand.

core-preset-these-channels-ignored-entirely = De här kanalerna ignoreras helt.

core-preset-new-policy = Ny policy

core-preset-words = Ord

core-preset-patterns = Mönster

core-preset-rules = Regler

core-preset-expressions = { $count ->
    [one] { $count } uttryck
   *[other] { $count } uttryck
} matchas mot varje meddelande.

core-preset-hits = { $count ->
    [one] { $count } träff
   *[other] { $count } träffar
}

core-preset-then = { $first }, sedan { $next }

core-policy-posted-same-message-other = Postade samma meddelande som { $count } { $count ->
    [one] annan medlem
   *[other] andra medlemmar
} — ”{ $quoted }”

core-policy-joined-burst = Gick med i en skur av { $count }

core-policy-barely-posted = Har knappt postat

core-policy-repeated-one-message-times = Upprepade ett meddelande { $count ->
    [one] en gång
   *[other] { $count } gånger
}

core-policy-posted-flagged-link = Postade { $count ->
    [one] { $count } flaggad länk
   *[other] { $count } flaggade länkar
}

core-policy-posted-flagged-link-s = Postade { $count ->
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

core-raid-community-owner = Communityägare

core-raid-holds-role = Har en roll

core-raid-posted-same-message-other = Postade samma meddelande som { $count } { $count ->
    [one] annan medlem
   *[other] andra medlemmar
}

core-raid-joined-last-24h = Gick med de senaste 24 timmarna

core-raid-never-posted = Har aldrig postat

core-raid-only-message = Bara { $count ->
    [one] { $count } meddelande
   *[other] { $count } meddelanden
}

core-raid-repeats-one-message = Upprepar ett meddelande

core-raid-long-standing-active-member = Aktiv medlem sedan länge

core-raid-varied-conversation-history = Varierad konversationshistorik

core-community-svg-supported-community-icons = SVG stöds inte för communityikoner eller banners

core-community-relay-stopped-answering = Reläet slutade svara

core-community-still-connecting-wait-moment = { $network } ansluter fortfarande. Vänta en stund och försök igen.

core-community-none-community-relays-reachable = Inget av den här communityns reläer går att nå på { $network }.

core-community-no-relay-accepted-event = Inget relä tog emot händelsen

core-community-no-relay-accepted-the-event-within = Inget relä tog emot händelsen inom { $seconds } s

core-community-only-community-staff-hold = Bara communityns personal har skrivnyckeln för den här communityn; be en admin skicka din befordran igen

core-community-already-invite-link-labeled = Du har redan en inbjudningslänk med etiketten ”{ $label }”. Välj en annan etikett.

core-community-needs-permission = { $action } kräver behörigheten { $permission }

core-community-category-needs-name = En kategori behöver ett namn

core-community-holds-most-categories = En community rymmer högst { $max } kategorier

core-community-no-room-another-category = Det finns inte plats för en kategori till

core-community-no-room-between-those = Det finns ingen plats mellan de kategorierna

core-community-no-room-between-those-channels = Det finns ingen plats mellan de kanalerna

core-community-category-sets-own-permissions = Den här kategorin har egna behörigheter, så en kanal i den kräver Hantera roller för dem

core-community-duplicate-private-channel-read = Du kan inte duplicera en privat kanal som du inte kan läsa

core-community-channel-permissions-set-above = Den här kanalen har behörigheter som är satta över dina roller, så bara någon över dig kan duplicera den

core-community-channel-made-but-not = Kanalen skapades, men allt kopierades inte till den: { $error }

core-community-no-room-order-these = Det finns inte plats att ordna dessa

core-community-making-channel-private-needs = Att göra en kanal privat kräver att communityn använder de nya rollerna

core-community-only-edit-private-channel = Du kan bara redigera en privat kanal som du kan läsa

core-community-channel-public-every-member = Kanalen är publik: alla medlemmar läser den redan

core-community-channel-is-public-every-member-already = Kanalen är publik — alla medlemmar läser den redan

core-community-not-authorized-manage-channel = Inte behörig att hantera den här kanalens åtkomst

core-community-channel-no-permission-less = Kanalen har ingen åtkomstroll utan behörigheter att ge

core-community-channel-public-there-no = Kanalen är publik — det finns ingen åtkomst att återkalla

core-community-owner-supreme-cannot-removed = Ägaren står över alla och kan inte tas bort

core-community-channel-access-role-not = Den här kanalens åtkomstroll har inte slagits ihop än — försök igen när kontrollplanet levererar den

core-community-we-hold-no-key = Vi har ingen nyckel för den här kanalen, så vi kan inte rotera den

core-community-roster-read-whole-no = Medlemsförteckningen kunde inte läsas i sin helhet, så ingen kanal roterades än

core-community-the-roster-couldn-t-be-read = Medlemsförteckningen kunde inte läsas i sin helhet, så ingen kanal roterades än; försöker igen vid nästa uppföljning

core-community-too-many-invite-links = För många inbjudningslänkar att synka: återkalla några, eller låt dem gå ut, först

core-community-private-channel-key-not = Den här privata kanalens nyckel har inte kommit än

core-community-copy-invite-list-read = En kopia av din inbjudningslista kunde inte läsas, så den skrivs inte över: { $error }

core-community-channel-pins-sealed-under = Den här kanalens fästa meddelanden är förseglade under en nyckel du inte har; att fästa skulle radera dem

core-community-channel-already-holds-pins = Den här kanalen har redan { $max } fästa meddelanden; lossa ett först

core-community-message-not-found-device = Meddelandet hittades inte i den här enhetens historik

core-community-message-wrap-no-longer = Meddelandets omslag levereras inte längre av den här communityns reläer

core-community-message-from-key-epoch = Det meddelandet kommer från en nyckelepok som den här enheten inte längre har

core-community-message-seal-form-cannot = Det går inte att fästa den här meddelandets förseglingsform

core-community-message-proof-did-not = Det här meddelandets bevis kunde inte verifieras

core-community-message-from-root-epoch = Det meddelandet kommer från en rotepok som den här enheten inte längre har

core-community-no-invite-list-found = Ingen inbjudningslista hittades att återkalla från

core-community-control-plane-read-whole = Kontrollplanet kunde inte läsas i sin helhet

core-community-invite-expired = Den här inbjudan har gått ut

core-community-invite-link-been-revoked = Den här inbjudningslänken har återkallats

core-community-invite-bundle-not-found = Inbjudningspaketet hittades inte på reläerna

core-community-timed-out-here-until = Du har timeout här till { $time }

core-community-not-authorized-kick-member = Inte behörig att sparka ut den här medlemmen

core-community-only-time-out-members = Du kan bara ge timeout till medlemmar under dig, med Ge medlemmar timeout

core-community-nickname-hold-line-breaks = Ett smeknamn får inte innehålla radbrytningar eller styrtecken

core-community-nickname-most-characters = Ett smeknamn är högst { $max } tecken

core-community-change-nickname-here = Du kan inte ändra ditt smeknamn här

core-community-only-change-nicknames-members = Du kan bara ändra smeknamn för medlemmar under dig, med Hantera smeknamn

core-community-do-not-outrank-member = Du står inte över den här medlemmen

core-community-rescuing-stranded-members-requires = Att rädda strandade medlemmar kräver rotationsbehörighet (ägare eller BAN)

core-community-rescue-requires-split-community = Räddning kräver en delad community (ingen kontrollnyckel finns)

core-community-dissolved-accepts-no-new = Den här communityn är upplöst — den tar inte emot nya modereringsåtgärder

core-community-hide-message-channel = Du kan inte dölja det meddelandet i den här kanalen

core-community-only-owner-dissolve-community = Bara ägaren kan upplösa en community

core-community-been-dissolved-cannot-founded = Den här communityn har upplösts; den kan inte grundas om

core-community-founding-requires-ban-permission = Att grunda om kräver behörigheten BAN och att stå över varje borttagen medlem

core-community-control-plane-too-deep = Communityns kontrollplan är för djupt för att läsas i sin helhet just nu; omgrundandet stoppades så att ingen medlem lämnas kvar.

core-community-do-member = Du kan inte göra det mot den här medlemmen

core-community-move-them-voice-channel = Flytta personen till en röstkanal

core-community-banned-from-community = Du är bannlyst från den här communityn

core-community-fragment-would-not-open = Ett fragment gick inte att öppna och kan vara den nyaste kopian — vägrar skriva

core-community-no-relay-we-write = Inget relä vi skriver till svarade på läsningen

core-community-hold-fragments-refusing-rewrite = Har { $count } av { $total } fragment — vägrar skriva om en uppsättning vi inte läst helt

core-community-tombstone-published-but-relays = Gravstenen publicerades men finns inte på reläerna

core-community-admin-rights-synced-device = Dina adminrättigheter är inte synkade på den här enheten än — öppna communityn igen och försök på nytt

core-community-founded-mid-action-epoch = Communityn grundades om mitt i åtgärden (epok { $old } -> { $new }); försök igen

core-community-hold-community-staff-write = Du har inte den här communityns skrivnyckel för personal, så du kan inte befordra till personal än

core-community-held-staff-write-key = Den här communityns sparade skrivnyckel för personal är skadad; synka om innan du befordrar

core-community-only-community-owner-grant = Bara communityns ägare kan ge @admin

core-community-only-community-owner-revoke = Bara communityns ägare kan återkalla @admin

core-community-managing-roles-needs-manage = Att hantera roller kräver behörigheten Hantera roller

core-community-role-current-state-could = Den här rollens nuvarande tillstånd kunde inte hämtas; försök igen när reläerna levererar kontrollplanet

core-community-holds-most-roles = En community rymmer högst { $max } roller

core-community-there-no-room-beneath = Det finns ingen plats under din roll för en ny; ordna om rollerna först

core-community-give-role-permissions-hold = Du kan inte ge en roll behörigheter som du inte har

core-community-only-edit-roles-beneath = Du kan bara redigera roller under din egen

core-community-role-channel-changed-once = En rolls kanal kan inte ändras när den väl skapats

core-community-move-permissions-hold = Du kan inte flytta ”{ $role }”: den har behörigheter som du inte har

core-community-still-uses-legacy-roster = Den här communityn använder fortfarande den gamla medlemsförteckningen

core-community-roles-read-try-again = Communityns roller kunde inte läsas; försök igen

core-community-no-room-left-bottom = Det finns ingen plats kvar längst ner; ordna om rollerna först

core-community-only-move-roles-beneath = Du kan bara flytta roller under din egen, till en plats under din egen

core-community-no-room-between-those-roles-move = Det finns ingen plats mellan de rollerna; flytta en granne först

core-community-moving-there-would-take = Att flytta ”{ $role }” dit skulle ta den från medlemmar som du inte kan ge den till

core-community-only-delete-roles-beneath = Du kan bara ta bort roller under din egen

core-community-give-everyone-permissions-hold = Du kan inte ge alla behörigheter som du inte har

core-community-only-channel-permissions-set = Bara kanalbehörigheter kan sättas per kanal

core-community-no-such-channel-category = Ingen sådan kanal eller kategori

core-community-owner-holds-every-permission = Ägaren har alla behörigheter överallt

core-community-only-set-permissions-hold = Du kan bara sätta behörigheter som du har, för roller och medlemmar under dig

core-community-syncing-swaps-permissions-set = Synkningen byter ut behörigheter som du inte kan sätta; be någon som kan

core-community-change-who-see-private = Du kan inte ändra vem som kan se den här privata kanalen: du har inte själv åtkomst till den.

core-community-device-hold-channel-key = Den här enheten har inte den kanalens nyckel

core-community-active-signer-account = Den aktiva signeraren är inte det här kontot

core-community-roster-read-whole-no-key-delivered = Medlemsförteckningen kunde inte läsas i sin helhet; ingen nyckel levererades

core-community-only-owner-moves-community = Bara ägaren flyttar en community till de nya rollerna

core-community-already-uses-new-roles = Den här communityn använder redan de nya rollerna

core-community-moves-new-roles-most = En community flyttas till de nya rollerna med högst { $max } kanaler

core-community-too-many-roles-carry = För många roller att föra över

core-community-the-control-plane-couldn-t-be = Kontrollplanet kunde inte läsas i sin helhet; inget ändrades

core-community-member-holds-permissions-their = Den här medlemmen har behörigheter som du inte har, så deras beslut kan inte behållas; be någon som har dem

core-community-member-decided-more-than = Den här medlemmen har beslutat mer än en post kan rymma; inget ändrades

core-community-member-earlier-record-being = Den här medlemmens tidigare post levereras inte; inget ändrades, försök igen om en stund

core-community-only-owner-sets-owner = Bara ägaren sätter ägarens roller

core-community-owner-holds-roles-only = Ägaren har roller bara i de nya rollerna

core-community-only-change-roles-members = Du kan bara ändra roller för medlemmar under dig

core-community-grant-beneath-own-role = Du kan inte ge ”{ $role }”: den ligger inte under din egen roll

core-community-remove-beneath-own-role = Du kan inte ta bort ”{ $role }”: den ligger inte under din egen roll

core-community-member-holds-most-roles = En medlem har högst { $max } roller

core-community-give-opens-access-someone = Du kan inte ge { $what }: det öppnar { $channels } som du inte har åtkomst till. Någon med åtkomst måste göra det, eller skaffa åtkomst först.

core-community-member-current-grant-could = Den här medlemmens nuvarande beviljande kunde inte hämtas; försök igen när reläerna levererar kontrollplanet

core-community-editing-banlist-needs-ban = Att redigera bannlistan kräver behörigheten BAN

core-community-you-do-not-outrank-a-member = Du står inte över en medlem som den här bannlysningen gäller

core-community-private-channel-details-sealed = Den här privata kanalens uppgifter är förseglade under en nyckel som den här enheten saknar

core-community-history-read-full-try = Den här communityns historik kunde inte läsas i sin helhet; försök igen om en stund

core-move-relay-address = { $address } är ingen reläadress

core-move-community-needs-least-one = En community behöver minst ett relä

core-move-community-lists-most-relays = En community listar högst { $max } reläer

core-move-answer = { $relay } svarade inte

core-move-account-changed-during-move = Kontot ändrades under flytten

core-move-accept-which-concord-community = { $relay } tar inte emot { $what }, vilket en Concord-community behöver, så inget ändrades. Det svarade: { $error }

core-move-rate-limiting-check-relay = Det begränsade kontrollen, och ett relä som tappar det det tagit emot under belastning skulle förlora den här communityns inlägg när det är mycket aktivitet.

core-move-said-saved-test-but = { $relay } sa att det sparade en test-{ $what } men levererar den inte tillbaka, så inget ändrades.{ $load }

core-move-only-reached-over-device = { $relay } kan bara nås via { $kind }, och den här enheten använder inte { $kind } just nu, så det gick inte att kontrollera och inget ändrades.

core-move-checking = Kontrollerar { $relay }

core-move-checking-relays = Kontrollerar { $count ->
    [one] { $count } relä
   *[other] { $count } reläer
}

core-move-copying-message-history-far = Kopierar meddelandehistorik ({ $count } hittills)

core-move-refused-some-message-history = { $relay } avvisade en del meddelandehistorik ({ $error })

core-move-catching-up-anything-posted = Hämtar ikapp allt som postats under tiden

core-move-channel-histories-read-whole = { $count ->
    [one] { $count } kanalhistorik
   *[other] { $count } kanalhistoriker
} kunde inte läsas i sin helhet från de gamla reläerna, så en del gamla inlägg kan saknas på de nya

core-move-reading-community-from-relays = Läser communityn från dess reläer

core-move-none-relays-could-read = Inget av dess reläer gick att läsa

core-move-read-end = { $relay } kunde inte läsas till slutet

core-move-read-whole = Det kunde inte läsas i sin helhet

core-move-community-rules-read-full = Den här communityns regler kunde inte läsas i sin helhet ({ $error }), så inget ändrades.

core-move-parts-community-history-read = { $count ->
    [one] { $count } del
   *[other] { $count } delar
} av communityns historik kunde inte läsas i sin helhet från dess gamla reläer

core-move-copying-community-structure = Kopierar communityns struktur

core-move-accept-all-community-events = { $relay } tog inte emot alla communityns händelser, så inget ändrades. Det svarade: { $error }

core-move-confirming-holds = Bekräftar att { $relay } har den

core-move-accepted-community-events-but = { $relay } tog emot communityns händelser men levererar inte alla tillbaka, så inget ändrades.

core-move-announcing-move = Meddelar flytten

core-move-community-no-longer-held = Den här communityn finns inte längre kvar

core-move-community-relays-changed-while = Communityns reläer ändrades medan flytten pågick, så inget meddelades; försök igen

core-move-none-current-relays-took = Inget av de nuvarande reläerna tog emot meddelandet, så medlemmarna kunde inte få veta om flytten och inget ändrades ({ $error })

core-move-take-announcement = { $relay } tog inte emot meddelandet ({ $error })

core-move-updating-community-list = Uppdaterar din communitylista

core-channel-join-calls-channel = Du kan inte gå med i samtal i den här kanalen

core-channel-only-channel-writers-post = Bara den här kanalens skribenter kan posta här

core-crypto-account-changed-before-write = Kontot ändrades före den här skrivningen; dess nyckel är inte längre upplåst

core-crypto-decryption-failed-wrong-key = Dekrypteringen misslyckades (fel nyckel eller skadad data)

core-crypto-account-key-derivation-from = Det här kontots nyckelhärledning kommer från en nyare Vector; uppdatera för att låsa upp det

core-crypto-account-key-derivation-record = Det här kontots nyckelhärledningspost är skadad

core-crypto-account-encryption-changed-while = Det här kontots kryptering ändrades under upplåsningen; ange din PIN-kod igen

core-crypto-incorrect-password = Fel lösenord

core-crypto-encryption-failed = Krypteringen misslyckades: { $error }

core-crypto-file-too-large-encrypt = Filen är för stor för att krypteras som en bilaga (över 64 GiB)

core-crypto-refusing-download-name-outside = Vägrar ett nedladdningsnamn utanför nedladdningsmappen

core-crypto-file-changed-while-being = Filen ändrades medan den skickades. Bifoga den igen för att skicka den.

core-delete-account-changed-before-deletion = Kontot ändrades innan borttagningen signerades

core-emoji-pack-not-found-any = Paketet hittades inte på något relä

core-emoji-equip-most-packs-remove = Du kan ha högst { $max } paket aktiva. Ta bort ett för att lägga till ett annat.

core-emoji-pack-hold-most-emojis = Ett paket rymmer högst { $max } emojis.

core-emoji-cannot-delete-pack-own = Det går inte att ta bort ett paket du inte äger

core-emoji-account-swapped-during-reorder = Kontot byttes under omordningen — avbrutet

core-send-too-large-send-once = För stor för att skickas: { $size } när den är krypterad, reläer tar emot högst 64 KB

core-send-read-file = Det gick inte att läsa filen: { $error }

core-send-upload-failed = Uppladdningen misslyckades:

core-send-upload-failed-error = Uppladdningen misslyckades: { $error }

core-send-no-relay-accepted-message = Inget relä tog emot meddelandet.

core-send-failed-send-dm-after = Det gick inte att skicka DM efter { $max } försök (inget relä tog emot presentomslaget)

core-send-invalid-npub = Ogiltig npub: { $error }

core-i2p-service-port-i2p-sam = Tjänsten på port { $port } är ingen I2P SAM-brygga.

core-i2p-sam-port = SAM { $version } på port { $port }

core-i2p-not-answering = Svarar inte

core-i2p-building = Bygger… { $seconds } s

core-i2p-off-i2p-only = Av (endast I2P)

core-i2p-no-outproxy-answering = Ingen utproxy svarar

core-i2p-through = Via { $name }

core-i2p-not-used-yet = Inte använd än

core-i2p-reach-i2p-router-127 = Det går inte att nå din I2P-router på 127.0.0.1:{ $port }.

core-i2p-router-open-session = Din router kunde inte öppna en session: { $error }

core-i2p-lost-i2p-session-reconnecting = I2P-sessionen förlorades. Återansluter.

core-i2p-refused-port = Avvisade port { $port } ({ $code })

core-i2p-busy = Upptagen ({ $code })

core-i2p-router-closed-session = Routern stängde sessionen

core-i2p-router-closed-connection = Routern stängde anslutningen

core-i2p-no-router-answered-port = Ingen router svarade på port { $port }

core-i2p-found-router-sam = Hittade en router. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Ingen router svarade på den här porten.

core-i2p-port-sam-bridge = Den här porten är ingen SAM-brygga.

core-i2p-router-asks-sam-username = Din router ber om ett SAM-användarnamn och lösenord.

core-i2p-router-turned-down-sam = Din router avvisade SAM-användarnamnet eller lösenordet.

core-i2p-router-sam-too-old = Din routers SAM är för gammal. Vector kräver 3.2 eller nyare.

core-i2p-router-speaks-sam-vector = Din router talar SAM { $version }. Vector kräver 3.2 eller nyare.

core-i2p-looking = Letar…

core-i2p-tunnels = Tunnlar

core-i2p-ready = Redo

core-i2p-waiting = Väntar…

core-image-svg-images-supported-use = SVG-bilder stöds inte; använd PNG, JPEG, GIF eller WebP

core-image-not-image-vector-read = Inte en bild som Vector kan läsa (PNG, JPEG, GIF eller WebP)

core-image-read-strip-metadata = Den här { $format } kunde inte läsas för att ta bort metadata

core-image-x-too-many-pixels = Den här bilden är { $width }x{ $height }: för många pixlar för att kodas om

core-image-brought-under-kb = Den här bilden kan inte krympas under { $size } KB

core-image-gif-declares-x-canvas = Den här GIF:en anger en duk på { $width }x{ $height }; högst 4096x4096

core-inbox-i2p-only-their-inbox = Endast I2P är på, så deras inkorgsreläer är avstängda.

core-inbox-their-inbox-relays-only = Deras inkorgsreläer kan bara nås via { $network }.

core-inbox-none-their-inbox-relays = Inget av deras inkorgsreläer går att nå på det här nätverket.

core-inbox-i2p-only-vector-find = Endast I2P är på, så Vector kan inte hitta deras inkorgsreläer.

core-inbox-vector-find-their-inbox = Vector kan inte hitta deras inkorgsreläer på det här nätverket.

core-app-dms-no-per-message = DM har ingen utgång per meddelande

core-app-only-own-author-withdraw = Bara dess egen författare kan dra tillbaka en reaktion

core-app-empty-image-file = Tom bildfil

core-app-no-blossom-servers-configured = Inga Blossom-servrar är konfigurerade

core-app-not-vector-invite-link = Inte en Vector-inbjudningslänk

core-app-community-been-dissolved-invite = Den här communityn har upplösts — inbjudan togs bort

core-app-npub-hex-pubkey = { $bot } är varken en npub eller en hex-pubkey

core-app-empty-file = Tom fil

core-app-community-been-dissolved = Den här communityn har upplösts

core-app-reacted-message-not-found = Meddelandet som reagerades på hittades inte

core-app-message-not-found-already = Meddelandet hittades inte (redan borttaget?)

core-app-no-such-channel-community = Ingen sådan kanal i den här communityn

core-app-private-channel-no-key = Den här privata kanalen har ingen nyckel än (väntar på leverans av ny nyckel)

core-app-moderation-tools-require-concord = Modereringsverktyg kräver en Concord v2-community

core-app-policies-require-concord-v2 = Policyer kräver en Concord v2-community

core-app-policy-exceeds-maximum-document = Policyn överskrider den maximala dokumentstorleken

core-app-none-relays-answered = Inget av dina reläer svarade

core-app-founding-requires-concord-v2 = Att grunda om kräver en Concord v2-community

core-app-kicking-requires-concord-v2 = Att sparka ut kräver en Concord v2-community

core-app-pins-only-available-concord = Fästa meddelanden finns bara i Concord v2-communityn

core-app-message-not-pinned = Det meddelandet är inte fäst

core-app-pin-carries-no-attachment = Det här fästa meddelandet har ingen bilaga

core-app-roles-need-concord-v2 = Roller kräver en Concord v2-community

core-app-new-roles-channel-access = Med de nya rollerna sätts kanalåtkomst på kanalen

core-app-needs-concord-v2-community = Detta kräver en Concord v2-community

core-app-rescuing-requires-concord-v2 = Räddning kräver en Concord v2-community

core-app-community-image-url-refused = Communitybildens URL avvisades: { $error }

core-app-community-image-too-large = Communitybilden är för stor

core-app-community-image-failed-integrity = Communitybilden klarade inte integritetskontrollen

core-app-relay-address = { $relay } är ingen reläadress

core-app-voice-relay-https-address = { $relay }: ett röstrelä är en https://-adress

core-app-most-voice-relays = Högst { $max } röstreläer

core-app-join-leave-messages-go = Meddelanden om att gå med och lämna går till en chattkanal

core-app-new-members-start-public = Nya medlemmar börjar i en publik text- eller forumkanal

core-app-send-uncompressed-share = { $error }; skicka den okomprimerad för att dela den som den är

core-app-invalid-nsec = Ogiltig nsec: { $error }

core-media-file-changed-while-being = Filen ändrades medan den flyttades in

core-media-keep-file = Det gick inte att behålla filen: { $error }

core-net-only-http-urls-allowed = Bara HTTP(S)-URL:er tillåts

core-net-private-internal-ip-addresses = Privata/interna IP-adresser tillåts inte

core-net-local-hostnames-not-allowed = Lokala värdnamn tillåts inte

core-net-vector-open-local-proxy = Vector kunde inte öppna sin lokala proxy.

core-net-network-changed = Nätverket ändrades.

core-embed-not-post-article-video = Inte en referens till ett inlägg, en artikel eller en video

core-embed-not-found-any-relay = Hittades inte på något relä

core-embed-repost-say-what-reposted = Den här återpubliceringen säger inte vad den återpublicerade

core-embed-reposted-post-wasn-found = Det återpublicerade inlägget hittades inte

core-embed-unsupported-nostr-event-kind = Nostr-händelse som inte stöds (typ { $kind })

core-notify-sent-message = Skickade ett meddelande

core-notify-sent-you-a-message = Skickade ett meddelande till dig

core-notify-new-message = Nytt meddelande

core-notify-received-message = Du fick ett meddelande

core-pins-pin-up-chats-unpin = Du kan fästa upp till { $max } chattar — lossa en först

core-pins-chat-not-pinned = Den chatten är inte fäst

core-profile-relays-one-vector-read = Din profil på reläerna är inte en som Vector kan läsa, så den lämnades som den är

core-profile-find-profile-relays = Det gick inte att hitta din profil på dina reläer

core-profile-read-profile-from-relays = Det gick inte att läsa din profil från dina reläer

core-rail-arranged-newer-version-vector = Det här fältet ordnades av en nyare version av Vector

core-rail-holds-most-folders = Ett fält rymmer högst { $max } mappar

core-rail-no-such-folder = Ingen sådan mapp

core-rail-no-such-row = Ingen sådan rad

core-rail-no-such-community = Ingen sådan community

core-download-file-exceeds-maximum-download = Filen överskrider den maximala nedladdningsstorleken

core-download-cancelled = Nedladdningen avbröts

core-download-failed-prepare-download = Det gick inte att förbereda nedladdningen

core-download-failed-save-download = Det gick inte att spara nedladdningen

core-expiry-message-already-expired = Det meddelandet har redan gått ut

core-signer-network-changed-try-again = Nätverket ändrades. Försök igen.

core-signer-connected-yet = Din signerare är inte ansluten än.

core-signer-invalid-bunker-url = Ogiltig bunker-URL: { $error }

core-start-pinned = Det går inte att fästa

core-start-pins-were-arranged-newer = Dina fästa objekt ordnades av en nyare Vector; uppdatera för att ändra dem

core-start-holds-up-pins = Start rymmer upp till { $max } fästa objekt

core-sync-archive-full-chats = Arkivet är fullt ({ $max } chattar)

core-sync-still-syncing-settings-try = Synkar fortfarande dina inställningar, försök igen om en stund

core-sync-list-full-would-no = Den här listan är full: den skulle inte längre rymmas i en händelse

core-tor-exit-timed-out-reaching = Tor-utgången fick timeout när den försökte nå den här servern.

core-tor-timed-out-building-path = Tor fick timeout när en väg byggdes. Försök igen.

core-tor-server-refused-connection-from = Den här servern avvisade anslutningen från Tor.

core-tor-no-tor-exit-allows = Ingen Tor-utgång tillåter den här porten.

core-tor-exit-find-server = Tor-utgången kunde inte hitta den här servern.

core-tor-exit-reach-server = Tor-utgången kunde inte nå den här servern.

core-tor-server-closed-connection = Den här servern stängde anslutningen.

core-tor-relays-busy-try-again = Tor-reläerna är upptagna. Försök igen.

core-tor-onion-service-found = Den här onion-tjänsten hittas inte.

core-tor-onion-service-online-right = Den här onion-tjänsten är inte online just nu.

core-tor-reach-onion-service = Det gick inte att nå den här onion-tjänsten.

core-tor-onion-service-answered-incorrectly = Den här onion-tjänsten svarade fel.

core-tor-onion-service-needs-key = Den här onion-tjänsten behöver en nyckel som Vector inte har.

core-tor-onion-address-valid = Den onion-adressen är inte giltig.

core-tor-reach-server = Tor kunde inte nå den här servern.

core-tor-needs-data-directories = Tor behöver sina datakataloger.

core-tor-timed-out-after = Tor fick timeout efter { $seconds } s.

core-tor-closed-connection = Tor stängde anslutningen.

core-tor-program-port-tor = Programmet på den här porten är inte Tor.

core-tor-refused-vector-connection = Tor avvisade Vectors anslutning.

core-tor-answered-incorrectly = Tor svarade fel.

core-tor-exit-policy-refused-connection = Tors utgångspolicy avvisade den här anslutningen.

core-tor-exit-reach-server-network = Tor-utgången kunde inte nå den här serverns nätverk.

core-tor-onion-service-descriptor-invalid = Den här onion-tjänstens deskriptor är ogiltig.

core-tor-waiting-tor-port-open = Väntar på Tor på port { $port }. Öppna Tor Browser eller starta tor.

core-tor-waiting-tor-open-tor = Väntar på Tor. Öppna Tor Browser eller starta tor.

core-tor-vector-built-without-tor = Vector byggdes utan funktionen `tor`.

core-tor-install-via-brew-install = Installera med `brew install obfs4proxy`.

core-tor-install-via-apt-install = Installera med `apt install obfs4proxy` (eller din distributions pakethanterare).

core-tor-download-obfs4proxy-exe-from = Ladda ner `obfs4proxy.exe` från torproject.org och lägg till den i PATH.

core-tor-obfs4-supported-android-yet = Obfs4 stöds inte på Android än.

core-tor-install-obfs4proxy-platform-add = Installera `obfs4proxy` för din plattform och lägg till det i PATH.

core-tor-obfs4-bridges-configured-but = Obfs4-bryggor är konfigurerade men `obfs4proxy` (eller `lyrebird`) hittades inte. { $hint }

core-tor-not-running = Tor körs inte

core-transfer-code-look-right-number = Koden ser inte rätt ut. Den är ett nummer och tre ord, som 7-orbit-lemon-stage.

core-transfer-one-code-words-check = ”{ $word }” är inte ett av kodorden. Kontrollera stavningen.

core-transfer-account-no-key-device = Det här kontot har ingen nyckel på den här enheten att flytta

core-transfer-newer-transfer-replaced-one = En nyare överföring ersatte den här

core-transfer-no-transfer-running = Ingen överföring pågår

core-transfer-codes-match-check-code = Koderna matchade inte. Kontrollera koden och försök igen.

core-transfer-another-device-tried-use = En annan enhet försökte använda den här koden, så överföringen stoppades. Börja om med en ny kod.

core-transfer-both-devices-signed-new = Båda enheterna är inloggade. Välj Logga in med en annan enhet på inloggningsskärmen på den nya enheten.

core-transfer-neither-device-signed-signed = Ingen av enheterna är inloggad. Öppna Inställningar på din inloggade enhet och välj Logga in på en annan enhet.

core-transfer-other-device-running-different = Den andra enheten kör en annan version av Vector. Uppdatera båda och försök igen.

core-transfer-declined-other-device = Överföringen avvisades på din andra enhet.

core-transfer-account-arrive-intact-nothing = Kontot kom inte fram intakt, så inget sparades. Försök igen.

core-transfer-number-entered-wrong-too = Numret angavs fel för många gånger. Börja om.

core-transfer-something-went-wrong-between = Något gick fel mellan enheterna. Försök igen.

core-transfer-both-devices-same-side = Båda enheterna är på samma sida av överföringen. En måste vara inloggad och den andra ny.

core-transfer-the-number-was-entered-wrong-too = Numret angavs fel för många gånger på din andra enhet. Börja om.

core-transfer-other-device-stopped-waiting = Din andra enhet slutade vänta. Börja om.

core-transfer-cancelled-other-device = Överföringen avbröts på din andra enhet.

core-transfer-lost-connection-relays-check = Anslutningen till reläerna bröts. Kontrollera din anslutning och att enhetens klocka går rätt.

core-transfer-nothing-happened-while-transfer = Ingenting hände på ett tag, så överföringen stoppades. Börja om när du är redo.

core-transfer-code-expired-start-again = Koden har gått ut. Börja om för att få en ny.

core-transfer-reach-relays-check-connection = Det gick inte att nå reläerna. Kontrollera din anslutning och försök igen.

core-network-valid-server-address = Det är ingen giltig serveradress.

core-network-enter-b32-i2p-address = Ange en .b32.i2p-adress.

core-network-enter-onion-address = Ange en .onion-adress.

core-network-addresses-supported-yet = { $kind }-adresser stöds inte än.

core-network-already-running = Ett nätverk körs redan.

core-network-add-up-8-outproxies = Du kan lägga till upp till 8 utproxyn.

core-network-enter-name-up-32 = Ange ett namn på upp till 32 tecken.

core-network-enter-b32-i2p-i2p = Ange en .b32.i2p- eller .i2p-adress.

core-network-outproxy-already-list = Den här utproxyn finns redan i listan.

core-network-keep-one-outproxy-turn = Låt en utproxy vara på, eller slå på Endast I2P.

core-network-save-applies-until-vector = Det gick inte att spara detta. Det gäller tills Vector startas om.

core-network-i2p-address = I2P-adress

core-network-vector-still-connecting = Vector ansluter fortfarande.

core-network-still-connecting = { $network } ansluter fortfarande.

core-network-cant-reach-tor = Det går inte att nå Tor på 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Det här I2P-namnet finns inte i din routers adressbok. Använd dess .b32.i2p-adress.

core-network-i2p-address-online-right = Den här I2P-adressen är inte online just nu.

core-network-outproxy-reach-server = Utproxyn { $name } kunde inte nå den här servern.

core-network-no-outproxy-here-allows = Ingen utproxy här tillåter port { $port }.

core-network-timed-out = Fick timeout.

core-network-use-wss-ws-i2p = Använd wss://, eller ws:// för en .i2p- eller .onion-adress.

core-network-relay-url-must-include = Relä-URL:en måste innehålla en värd

core-network-server-only-reachable-over = Den här servern kan bara nås via { $network }.

core-network-vector-reach-addresses-yet = Vector kan inte nå { $network }-adresser än.

core-network-i2p-only-server-off = Endast I2P är på, så den här servern är avstängd.

core-network-i2p-reach-bare-ip = I2P kan inte nå en ren IP-adress.

core-network-local-addresses-reachable-over = Lokala adresser går inte att nå via I2P.

core-network-blocked = Blockerad: { $detail }

core-network-inside = Inom { $network }

core-network-through = Via dess { $address }

core-network-through-tor = Via Tor

core-network-through-outproxy = Via utproxyn { $name }

core-network-through-an-outproxy = Via en utproxy

core-network-build-include = Den här versionen innehåller inte { $network }.

core-network-look-up-i2p-only = Det går inte att slå upp i läget Endast I2P.

core-network-relay-list = Det här reläet listar ingen { $noun }.

core-network-relay-lists = Det här reläet listar en { $noun }.

core-network-checked-serves = Kontrollerad. Den betjänar { $host }.

core-network-address-serve-vector-use = Den här adressen betjänar inte { $host }. Vector använder den inte.

core-network-connect-check-address = Anslut till { $network } för att kontrollera den här adressen.

core-network-server-no-yet = Den här servern har ingen { $address } än.

core-network-cancelled = Avbruten.

core-wallpaper-image-too-large-mb = Bilden är för stor ({ $size } MB). Bakgrundsbilder får vara högst { $max } MB.

core-wallpaper-wallpapers-must-image-files = Bakgrundsbilder måste vara bildfiler.

core-wallpaper-svg-too-complex-use = Den SVG:n är för komplex för att användas som bakgrundsbild.

core-wallpaper-no-wallpaper-preview-publish = Ingen förhandsvisning av bakgrundsbild att publicera. Välj en bild först.

core-wallpaper-upload-failed = Uppladdningen av bakgrundsbilden misslyckades: { $error }

core-wallpaper-send-wallpaper-check-relays = Det gick inte att skicka bakgrundsbilden. Kontrollera att reläerna som du och din kontakt delar går att nå och försök sedan igen. ({ $error })

core-wallpaper-download-failed = Nedladdningen av bakgrundsbilden misslyckades: { $error }

core-wallpaper-remove-wallpaper-check-relays = Det gick inte att ta bort bakgrundsbilden. Kontrollera att reläerna som du och din kontakt delar går att nå och försök sedan igen. ({ $error })

core-permission-read-clipboard = Läsa urklipp

core-permission-write-clipboard = Skriva till urklipp

core-permission-autoplay-media = Spela upp media automatiskt

core-permission-screen-capture = Skärminspelning

core-permission-midi-devices = MIDI-enheter

core-permission-keep-screen = Hålla skärmen på

core-permission-speaker-selection = Val av högtalare

core-permission-light-sensor = Ljussensor

core-permission-access-microphone-voice-chat = Använda din mikrofon för röstchatt eller inspelning

core-permission-access-camera-video-calls = Använda din kamera för videosamtal eller foton

core-permission-access-device-location = Komma åt din enhets plats

core-permission-read-text-from-clipboard = Läsa text från ditt urklipp

core-permission-copy-text-clipboard = Kopiera text till ditt urklipp

core-permission-enter-fullscreen-mode = Gå till helskärmsläge

core-permission-automatically-play-audio-video = Spela upp ljud och video automatiskt

core-permission-capture-screen-window = Spela in din skärm eller ditt fönster

core-permission-connect-midi-instruments-controllers = Ansluta till MIDI-instrument och kontroller

core-permission-play-video-floating-window = Spela upp video i ett flytande fönster

core-permission-prevent-screen-from-sleeping = Hindra skärmen från att gå i vila

core-permission-choose-which-speaker-use = Välja vilken högtalare som används för ljud

core-permission-detect-device-acceleration-movement = Registrera enhetens acceleration och rörelse

core-permission-detect-device-rotation-orientation = Registrera enhetens rotation och orientering

core-permission-access-compass-magnetic-field = Komma åt kompass- och magnetfältsdata

core-permission-detect-ambient-light-levels = Registrera omgivande ljusnivåer

core-permission-connect-bluetooth-devices = Ansluta till Bluetooth-enheter

core-permission-camera = Kamera

core-permission-location = Plats

core-permission-fullscreen = Helskärm

core-permission-accelerometer = Accelerometer

core-permission-gyroscope = Gyroskop

core-permission-magnetometer = Magnetometer

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = En post behåller sitt app-ID

core-miniapp-only-publisher-edit-listing = Bara utgivaren kan redigera den här posten

core-miniapp-realtime-unavailable = Realtid är inte tillgängligt: { $error }

core-miniapp-not-community-channel = Inte en communitykanal

core-miniapp-invalid-mini-app = Ogiltig Mini-app: { $error }

core-miniapp-invalid-manifest-too-large = Ogiltigt manifest: för stort

core-miniapp-invalid-manifest = Ogiltigt manifest: { $error }

core-search-prepare-failed = Det gick inte att förbereda sökfrågan: { $error }

core-search-query-failed = Det gick inte att köra sökfrågan: { $error }
