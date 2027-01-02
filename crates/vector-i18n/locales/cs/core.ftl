### cs: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Nahrávání se zaseklo: { $server } nepřijal nic po dobu { $seconds } s (odesláno { $sent } z { $total } bajtů)

core-upload-stalled-received-all-bytes = Nahrávání se zaseklo: { $server } přijal všech { $total } bajtů, ale do { $seconds } s neodpověděl

core-upload-request-failed = Požadavek na nahrání selhal: { $error }

core-upload-no-upload-attempts-were = Nebyl proveden žádný pokus o nahrání

core-upload-accepted-upload-but-blob = { $server } přijal nahrání, ale data nelze načíst zpět

core-upload-no-media-server-configured = Není nastaven žádný mediální server.

core-upload-accept-files = { $host } nepřijímá soubory typu { $kind }.

core-upload-refused-files-before = { $host } už dříve odmítl soubory o velikosti { $size }.

core-upload-today-upload-allowance-used = Dnešní limit nahrávání { $limit } na { $host } je vyčerpán (dosud nahráno { $used }). Obnoví se o půlnoci UTC.

core-upload-today-s-upload-allowance-on-is = Dnešní limit nahrávání na { $host } je vyčerpán. Obnoví se o půlnoci UTC.

core-upload-storage-full-delete-some = Tvé úložiště na { $host } je plné ({ $used } z { $limit }). Smaž tam nějaké soubory nebo použij jiný server.

core-upload-storage-full = Tvé úložiště na { $host } je plné.

core-upload-allows-files-up-account = { $host } povoluje pro tvůj účet soubory do { $limit }.

core-upload-accept-file-large = { $host } nepřijme tak velký soubor.

core-upload-accept-kind-file = { $host } nepřijímá tento druh souboru.

core-upload-only-takes-uploads-from = { $host } přijímá nahrávání jen od účtů Vectoru, které zná. { $detail }

core-upload-rate-limiting-try-again = { $host } tě omezuje; zkus to znovu za { $seconds } s.

core-upload-is-rate-limiting-you-try-again = { $host } tě omezuje; zkus to znovu za chvíli.

core-upload-out-space = { $host } nemá místo.

core-upload-blocked-file = { $host } tento soubor zablokoval.

core-upload-vector-checking-time-relays = Vector ověřuje čas u tvých relayů; zkus to za chvíli.

core-upload-turn-decentralised-clock-settings = Zapni v Nastavení Decentralizované hodiny nebo nastav hodiny tohoto zařízení na automatickou aktualizaci.

core-upload-rejected-upload-signature-timestamp = { $host } odmítl časové razítko podpisu nahrání — hodiny tohoto zařízení mohou jít špatně.

core-upload-rejected-upload-authorization = { $host } odmítl autorizaci nahrání ({ $detail }).

core-upload-hit-internal-error = { $host } narazil na vnitřní chybu.

core-upload-refused-vector-upload-signature = { $host } odmítl podpis nahrání od Vectoru ({ $detail }).

core-upload-having-trouble-http = { $host } má potíže (HTTP { $status }).

core-upload-request-failed-short = Požadavek na nahrání selhal

core-upload-cancelled = Nahrávání zrušeno

core-upload-stalled = Nahrávání se zaseklo

core-upload-stopped-accepting-file-mid = { $host } přestal přijímat soubor uprostřed nahrávání.

core-upload-could-not-reached = { $host } je nedostupný.

core-upload-altered-file-instead-storing = { $host } soubor upravil místo toho, aby ho uložil.

core-upload-no-media-server-is-configured-add = Není nastaven žádný mediální server. Přidej ho v Nastavení → Síť.

core-upload-no-media-server-accepted = Žádný mediální server soubor nepřijal:

core-upload-i2p-only-media-servers = Je zapnuto Jen I2P, takže tvé mediální servery jsou vypnuté.

core-upload-take-uploads-from-account = { $host } nepřijímá nahrávání z tohoto účtu.

core-upload-allows-files-up = { $host } povoluje soubory do { $bytes }.

core-upload-invalid-server-url = Neplatná URL serveru: { $error }

core-upload-clock-slow = { $host } hlásí, že hodiny tohoto zařízení se zpožďují asi o { $span }. { $hint }

core-upload-clock-fast = { $host } hlásí, že hodiny tohoto zařízení předbíhají asi o { $span }. { $hint }

core-span-seconds = { $count ->
    [one] { $count } sekundu
    [few] { $count } sekundy
    [many] { $count } sekundy
   *[other] { $count } sekund
}

core-span-minutes = { $count ->
    [one] { $count } minutu
    [few] { $count } minuty
    [many] { $count } minuty
   *[other] { $count } minut
}

core-span-hours = { $count ->
    [one] { $count } hodinu
    [few] { $count } hodiny
    [many] { $count } hodiny
   *[other] { $count } hodin
}

core-span-days = { $count ->
    [one] { $count } den
    [few] { $count } dny
    [many] { $count } dne
   *[other] { $count } dnů
}

core-media-server-url-cannot-empty = URL nesmí být prázdná

core-media-server-url-must-use-https = URL musí používat https:// nebo http://

core-media-server-url-must-include-host = URL musí obsahovat hostitele

core-media-server-invalid-url = Neplatná URL: { $error }

core-reaction-message-reached-reaction-limit = Tato zpráva dosáhla limitu reakcí

core-reaction-used-all-new-reactions = Na této zprávě jsi využil(a) všechny nové reakce

core-call-calls-not-available = Hovory nejsou dostupné

core-call-voice-available-platform-yet = Hlas zatím není na této platformě dostupný

core-call-not-available-platform = Na této platformě není dostupné

core-call-not-valid-npub = Neplatný npub

core-call-leave-voice-channel-first = Nejdřív opusť hlasový kanál

core-call-already-call = Už jsi v hovoru

core-call-no-incoming-call-accept = Žádný příchozí hovor k přijetí

core-call-no-call = Žádný hovor

core-call-they-cannot-receive-video = Nemohou přijímat video
core-call-their-vector-cannot-play = Vector na druhé straně neumí tvoje video přehrát. Novější verze to umí.

core-call-screen-recording-off-vector = Nahrávání obrazovky je pro Vector vypnuto v systémovém nastavení

core-voice-not-call = Nejsi v tomto hovoru

core-voice-unavailable = Hlas není dostupný: { $error }

core-voice-end-call-first = Nejdřív ukonči svůj hovor

core-voice-channel = To není hlasový kanál

core-voice-channel-key-hasn-arrived = Klíč tohoto kanálu ještě nedorazil

core-voice-connect-channel = K tomuto kanálu se nemůžeš připojit

core-voice-share-video-channel = V tomto kanálu nemůžeš sdílet video

core-voice-not-in-that-call = Nejsi v tom hovoru

core-voice-moderator-muted-call = Moderátor tě v tomto hovoru ztlumil

core-voice-moderator-deafened-call = Moderátor ti v tomto hovoru vypnul poslech

core-voice-video-ready-call-yet = Video v tomto hovoru ještě není připraveno

core-voice-they-share-video-here = Tady nemohou sdílet video

core-voice-no-such-channel = Takový kanál neexistuje

core-preset-one-message = { $count ->
    [one] { $count } zásah
    [few] { $count } zásahy
    [many] { $count } zásahu
   *[other] { $count } zásahů
} v jedné zprávě

core-preset-window = { $count ->
    [one] { $count } zásah
    [few] { $count } zásahy
    [many] { $count } zásahu
   *[other] { $count } zásahů
} v daném okně

core-preset-trips = Spustí se při { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] { $count } slovo
    [few] { $count } slova
    [many] { $count } slova
   *[other] { $count } slov
} v seznamu, hledaných jako celá slova, pokud je neobalíš znakem *.

core-preset-link-domains = Domény odkazů

core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } doména
    [few] { $count } domény
    [many] { $count } domény
   *[other] { $count } domén
} zablokováno, včetně subdomén.

core-preset-same-message-repeated = Opakovaná stejná zpráva

core-preset-one-account-posting-same = Jeden účet posílá pořád dokola totéž během { $minutes ->
    [one] { $minutes } minuty
    [few] { $minutes } minut
    [many] { $minutes } minuty
   *[other] { $minutes } minut
}. Velikost písmen, interpunkce a číslice se ignorují, takže jejich změna nepomůže.

core-preset-one-account-posting-the-same-thing = Jeden účet posílá pořád dokola totéž. Velikost písmen, interpunkce a číslice se ignorují, takže jejich změna nepomůže.

core-preset-posting-too-fast = Příliš rychlé posílání

core-preset-one-account-messages-counted = Zprávy jednoho účtu počítané za libovolných { $seconds ->
    [one] { $seconds } sekundu
    [few] { $seconds } sekundy
    [many] { $seconds } sekundy
   *[other] { $seconds } sekund
}, ať říkají cokoli.

core-preset-mass-tagging = Hromadné označování

core-preset-how-many-distinct-people = Kolik RŮZNÝCH lidí jedna zpráva jmenuje. Opakované označení téže osoby se počítá jednou.

core-preset-many-accounts-one-line = Mnoho účtů, jedna věta

core-preset-more-separate-accounts-posting = { $count } nebo více samostatných účtů posílá stejnou větu ve stejnou dobu. Typický tvar nájezdu.

core-preset-join-flood = Záplava připojení

core-preset-more-joins-within-minutes = { $count } nebo více připojení během { $minutes ->
    [one] { $minutes } minuty
    [few] { $minutes } minut
    [many] { $minutes } minuty
   *[other] { $minutes } minut
}.

core-preset-new-account = Nový účet

core-preset-joined-less-than-hours = Připojil(a) se před méně než { $hours ->
    [one] { $hours } hodinou
    [few] { $hours } hodinami
    [many] { $hours } hodiny
   *[other] { $hours } hodinami
}.

core-preset-barely-posted = Skoro nic nenapsal(a)

core-preset-posted-most = Napsal(a) nejvýše { $count ->
    [one] { $count } zprávu
    [few] { $count } zprávy
    [many] { $count } zprávy
   *[other] { $count } zpráv
}.

core-preset-someone-posts-word-from = Někdo pošle slovo z tvého seznamu.

core-preset-words-catch = Slova k zachycení

core-preset-one-per-line-use = Jedno na řádek. Pro shodu uvnitř delších slov použij *slovo*.

core-preset-someone-posts-link-domain = Někdo pošle odkaz na doménu z tvého seznamu.

core-preset-domains-block = Domény k zablokování

core-preset-one-per-line-matches = Jedna na řádek. Odpovídá doméně i jejím subdoménám.

core-preset-one-account-posting-same-thing-over-over = Jeden účet posílá pořád dokola totéž během půl hodiny. Velikost písmen, interpunkce a číslice se ignorují, takže jejich změna nepomůže.

core-preset-one-message-naming-crowd = Jedna zpráva jmenující celý dav. Počítají se různí lidé, takže dvacet označení jedné osoby je jedna osoba — otravné, ale ne nájezd.

core-preset-one-account-posting-faster = Jeden účet posílá rychleji, než člověk rozumně píše, ať říká cokoli. Zachytí spamera, který mění text jen natolik, aby pokaždé vypadal jinak.

core-preset-over-how-many-seconds = Za kolik sekund

core-preset-span-counts-within-10 = Časové rozpětí, v němž se počítá. 10 zachytí nárazovou dávku; 60 trvalou záplavu.

core-preset-separate-accounts-posting-same = Samostatné účty posílají stejnou větu ve stejnou dobu. Typický tvar nájezdu.

core-preset-vector-defaults = Výchozí nastavení Vectoru

core-preset-raid-detection-running-here = Detekce nájezdů, která tu už běží. Otevři ji a přečti si všechna pravidla, nebo ulož vlastní verzi.

core-preset-swarm-fresh-accounts-posting = Roj nových účtů posílá jednu větu

core-preset-built-anti-raid-policy = Vestavěná zásada proti nájezdům: odhalí nájezdy předem a upozorní tě seznamem podezřelých k rychlému vyřízení.

core-preset-what-these-rules-do = Co tato pravidla dělají

core-preset-every-rule-runs-here = Každé pravidlo, které tu běží, v daném pořadí.

core-preset-how-much-takes-trip = Kolik je potřeba ke spuštění pravidla a jak jistý je výsledek.

core-preset-scam-links = Podvodné odkazy

core-preset-blocks-link-shorteners-redirectors = Blokuje zkracovače odkazů a přesměrování, za kterými se podvody skrývají.

core-preset-claim-airdrop-bit-ly = Vyzvedni si airdrop na bit.ly/…

core-preset-only-catches-shorteners-bundled = Zachytí jen zkracovače ze svázaného seznamu a domény, které přidáš.

core-preset-also-block-these-domains = Blokovat také tyto domény

core-preset-one-per-line-bundled = Jedna na řádek. Svázaný seznam zkracovačů je vždy zahrnut.

core-preset-never-flag-these-domains = Nikdy neoznačovat tyto domény

core-preset-own-links-docs-anything = Tvé vlastní odkazy, dokumenty, cokoli, čemu věříš.

core-preset-no-spam = Bez spamu

core-preset-same-message-over-over = Stále dokola stejná zpráva, z jednoho nebo mnoha účtů.

core-preset-same-pitch-twelve-times = Stejná nabídka, dvanáctkrát

core-preset-counts-shapes-not-words = Počítá tvary, ne slova: změna velikosti písmen, interpunkce nebo číslic spamerovi nepomůže.

core-preset-word-filter = Filtr slov

core-preset-any-list-words-choose = Libovolný seznam slov, který zvolíš, s výjimkami pro jednotlivé kanály.

core-preset-spoilers-slurs-scam-phrase = Spoilery, nadávky nebo podvodná fráze

core-preset-whole-words-default-filtering = Ve výchozím stavu celá slova, takže filtrování „art“ nechá „start“ na pokoji.

core-preset-allowed-these-channels = Povoleno v těchto kanálech

core-preset-filter-ignores-these-channels = Filtr tyto kanály úplně ignoruje.

core-preset-mass-tagging-name = Hromadné označování

core-preset-one-message-names-crowd = Jedna zpráva, která jmenuje dav, ne osobu.

core-preset-post-tagging-twelve-people = Příspěvek označující dvanáct lidí najednou

core-preset-counts-distinct-people-per = Počítá různé lidi na zprávu: označit jednu osobu dvacetkrát se počítá jako jedna, protože to tak je.

core-preset-announcement-channels-where-tagging = Kanály oznámení, kde je označení všech smyslem.

core-preset-rate-limit = Omezení rychlosti

core-preset-too-many-messages-too = Příliš mnoho zpráv příliš rychle z jednoho účtu, ať říká cokoli.

core-preset-twelve-messages-ten-seconds = Dvanáct zpráv za deset sekund

core-preset-counts-messages-not-content = Počítá zprávy, ne obsah: rychlý pisatel ve rušném kanálu ho může spustit, proto si před zapnutím zobraz náhled.

core-preset-start-from-scratch = Začít od nuly

core-preset-empty-policy-name-add = Prázdná zásada. Pojmenuj ji, přidej pravidla, která chceš, a před spuštěním si zobraz náhled.

core-preset-whatever-community-actually-needs = Cokoli tato komunita skutečně potřebuje

core-preset-policy-no-rules-catches = Zásada bez pravidel nezachytí nic a náhled ti to řekne.

core-preset-policy-name = Název zásady

core-preset-what-will-see-list = Co uvidíš v seznamu.

core-preset-add-many-like-any = Přidej, kolik chceš. Každé z nich může samo odsoudit.

core-preset-these-channels-ignored-entirely = Tyto kanály se úplně ignorují.

core-preset-new-policy = Nová zásada

core-preset-words = Slova

core-preset-patterns = Vzory

core-preset-rules = Pravidla

core-preset-expressions = { $count ->
    [one] { $count } výraz
    [few] { $count } výrazy
    [many] { $count } výrazu
   *[other] { $count } výrazů
} porovnávaných s každou zprávou.

core-preset-hits = { $count ->
    [one] { $count } zásah
    [few] { $count } zásahy
    [many] { $count } zásahu
   *[other] { $count } zásahů
}

core-preset-then = { $first }, potom { $next }

core-policy-posted-same-message-other = Poslal(a) stejnou zprávu jako { $count ->
    [one] { $count } další člen
    [few] { $count } další členové
    [many] { $count } dalšího člena
   *[other] { $count } dalších členů
} — „{ $quoted }“

core-policy-joined-burst = Připojil(a) se v dávce { $count }

core-policy-barely-posted = Skoro nic nenapsal(a)

core-policy-repeated-one-message-times = Opakoval(a) jednu zprávu { $count ->
    [one] jednou
    [few] { $count }krát
    [many] { $count }krát
   *[other] { $count }krát
}

core-policy-posted-flagged-link = Poslal(a) { $count ->
    [one] { $count } označený odkaz
    [few] { $count } označené odkazy
    [many] { $count } označeného odkazu
   *[other] { $count } označených odkazů
}

core-policy-posted-flagged-link-s = Poslal(a) { $count ->
    [one] { $count } označený odkaz
    [few] { $count } označené odkazy
    [many] { $count } označeného odkazu
   *[other] { $count } označených odkazů
}: { $domains }

core-policy-used-time = Použil(a) { $name } { $count ->
    [one] (jednou)
    [few] ({ $count }krát)
    [many] ({ $count }krát)
   *[other] ({ $count }krát)
}

core-policy-matched-rule = Odpovídá pravidlu { $rule }

core-policy-long-standing-member = Dlouholetý člen

core-policy-sent-messages = Poslal(a) { $count ->
    [one] { $count } zprávu
    [few] { $count } zprávy
    [many] { $count } zprávy
   *[other] { $count } zpráv
} za { $seconds } s

core-raid-community-owner = Vlastník komunity

core-raid-holds-role = Má roli

core-raid-posted-same-message-other = Poslal(a) stejnou zprávu jako { $count ->
    [one] { $count } další člen
    [few] { $count } další členové
    [many] { $count } dalšího člena
   *[other] { $count } dalších členů
}

core-raid-joined-last-24h = Připojil(a) se za posledních 24 h

core-raid-never-posted = Nikdy nic nenapsal(a)

core-raid-only-message = Pouze { $count ->
    [one] { $count } zpráva
    [few] { $count } zprávy
    [many] { $count } zprávy
   *[other] { $count } zpráv
}

core-raid-repeats-one-message = Opakuje jednu zprávu

core-raid-long-standing-active-member = Dlouholetý, aktivní člen

core-raid-varied-conversation-history = Pestrá historie konverzací

core-community-svg-supported-community-icons = SVG se pro ikony ani bannery komunit nepodporuje

core-community-relay-stopped-answering = Relay přestal odpovídat

core-community-still-connecting-wait-moment = { $network } se stále připojuje. Chvíli počkej a zkus to znovu.

core-community-none-community-relays-reachable = Žádný z relayů této komunity není dostupný přes { $network }.

core-community-no-relay-accepted-event = Žádný relay událost nepřijal

core-community-no-relay-accepted-the-event-within = Žádný relay nepřijal událost do { $seconds } s

core-community-only-community-staff-hold = Zápisový klíč této komunity drží jen tým komunity; požádej správce, aby ti povýšení poslal znovu

core-community-already-invite-link-labeled = Odkaz s pozvánkou označený „{ $label }“ už máš. Vyber jiný popisek.

core-community-needs-permission = { $action } vyžaduje oprávnění { $permission }

core-community-category-needs-name = Kategorie potřebuje název

core-community-holds-most-categories = Komunita může mít nejvýše { $max } kategorií

core-community-no-room-another-category = Není místo pro další kategorii

core-community-no-room-between-those = Mezi těmito kategoriemi není místo

core-community-no-room-between-those-channels = Mezi těmito kanály není místo

core-community-category-sets-own-permissions = Tato kategorie má vlastní oprávnění, takže kanál v ní nad nimi vyžaduje oprávnění „Spravovat role“

core-community-duplicate-private-channel-read = Nemůžeš duplikovat soukromý kanál, který nemůžeš číst

core-community-channel-permissions-set-above = Tento kanál má oprávnění nastavená nad tvými rolemi, takže ho může duplikovat jen někdo nad tebou

core-community-channel-made-but-not = Kanál byl vytvořen, ale ne všechno se do něj zkopírovalo: { $error }

core-community-no-room-order-these = Není místo na jejich seřazení

core-community-making-channel-private-needs = Aby šlo kanál nastavit jako soukromý, musí komunita používat nové role

core-community-only-edit-private-channel = Upravovat můžeš jen soukromý kanál, který můžeš číst
core-community-turn-view-channel-back = Než tento kanál zveřejníš, zapni všem znovu „Zobrazit kanál“

core-community-channel-public-every-member = Kanál je veřejný: každý člen ho už čte

core-community-channel-is-public-every-member-already = Kanál je veřejný — každý člen ho už čte

core-community-not-authorized-manage-channel = Nemáš oprávnění spravovat přístup k tomuto kanálu

core-community-channel-no-permission-less = Kanál nemá žádnou přístupovou roli bez oprávnění, kterou by šlo udělit

core-community-channel-public-there-no = Kanál je veřejný — není žádný přístup k odebrání

core-community-owner-supreme-cannot-removed = Vlastník je nejvyšší a nelze ho odebrat

core-community-channel-access-role-not = Přístupová role tohoto kanálu se ještě nezapsala — zkus to znovu, až ji poskytne řídicí rovina

core-community-we-hold-no-key = Pro tento kanál nemáme klíč, takže ho nemůžeme rotovat

core-community-roster-read-whole-no = Seznam členů se nepodařilo přečíst celý, takže zatím nebyl rotován žádný kanál

core-community-the-roster-couldn-t-be-read = Seznam členů se nepodařilo přečíst celý, takže zatím nebyl rotován žádný kanál; zkusí se to při dalším sledování

core-community-too-many-invite-links = Příliš mnoho odkazů s pozvánkou k synchronizaci: nejdřív některé zruš nebo je nech vypršet

core-community-private-channel-key-not = Klíč tohoto soukromého kanálu ještě nedorazil

core-community-copy-invite-list-read = Kopii tvého seznamu pozvánek se nepodařilo přečíst, proto se nepřepisuje: { $error }

core-community-channel-pins-sealed-under = Připnutí tohoto kanálu jsou zapečetěna klíčem, který nemáš; připnutím bys je smazal(a)

core-community-channel-already-holds-pins = Tento kanál už má { $max } připnutí; nejdřív jedno odepni
core-dm-already-holds-pins = V tomto chatu už je maximum připnutých zpráv ({ $max }). Nejdřív některou odepni.

core-community-message-not-found-device = Zpráva nebyla nalezena v historii tohoto zařízení

core-community-message-wrap-no-longer = Obal zprávy už relaye této komunity neposkytují

core-community-message-from-key-epoch = Ta zpráva je z epochy klíče, kterou toto zařízení už nemá

core-community-message-seal-form-cannot = Tuto formu pečeti zprávy nelze připnout

core-community-message-proof-did-not = Důkaz této zprávy se nepodařilo ověřit

core-community-message-from-root-epoch = Ta zpráva je z kořenové epochy, kterou toto zařízení už nemá

core-community-no-invite-list-found = Nenalezen žádný seznam pozvánek, ze kterého by šlo zrušit

core-community-control-plane-read-whole = Řídicí rovinu se nepodařilo přečíst celou

core-community-invite-expired = Platnost této pozvánky vypršela

core-community-invite-link-been-revoked = Tento odkaz s pozvánkou byl zrušen

core-community-invite-bundle-not-found = Balíček pozvánky nebyl na relayích nalezen

core-community-timed-out-here-until = Máš tady timeout do { $time }

core-community-not-authorized-kick-member = Nemáš oprávnění vyhodit tohoto člena

core-community-only-time-out-members = Timeout můžeš dát jen členům pod sebou, s oprávněním „Dávat členům timeout“

core-community-nickname-hold-line-breaks = Přezdívka nesmí obsahovat zalomení řádků ani řídicí znaky

core-community-nickname-most-characters = Přezdívka může mít nejvýše { $max } znaků

core-community-change-nickname-here = Tady si nemůžeš změnit přezdívku

core-community-only-change-nicknames-members = Přezdívky můžeš měnit jen členům pod sebou, s oprávněním Spravovat přezdívky

core-community-do-not-outrank-member = Nejsi nad tímto členem

core-community-rescuing-stranded-members-requires = Záchrana uvízlých členů vyžaduje oprávnění k rotaci (vlastník nebo BAN)

core-community-rescue-requires-split-community = Záchrana vyžaduje rozdělenou komunitu (není držen řídicí klíč)

core-community-dissolved-accepts-no-new = Tato komunita je rozpuštěna — nepřijímá žádné nové moderátorské akce

core-community-hide-message-channel = Tuto zprávu v tomto kanálu skrýt nemůžeš
core-community-hide-system-channel = V tomto kanálu nemůžeš skrývat systémové zprávy

core-community-only-owner-dissolve-community = Komunitu může rozpustit jen vlastník

core-community-been-dissolved-cannot-founded = Tato komunita byla rozpuštěna; nelze ji znovu založit

core-community-founding-requires-ban-permission = Opětovné založení vyžaduje oprávnění BAN a být nad každým odebraným členem

core-community-control-plane-too-deep = Řídicí rovina komunity je teď příliš hluboká na úplné přečtení; opětovné založení bylo zastaveno, aby žádný člen nezůstal pozadu.

core-community-do-member = Tohle s tímto členem udělat nemůžeš

core-community-move-them-voice-channel = Přesuň ho do hlasového kanálu

core-community-banned-from-community = V této komunitě máš ban

core-community-fragment-would-not-open = Fragment se nepodařilo otevřít a může být nejnovější kopií — zápis se odmítá

core-community-no-relay-we-write = Žádný relay, na který zapisujeme, na čtení neodpověděl

core-community-hold-fragments-refusing-rewrite = Držíme { $count } z { $total } fragmentů — odmítáme přepsat sadu, kterou jsme nepřečetli celou

core-community-tombstone-published-but-relays = Náhrobek byl zveřejněn, ale na relayích není

core-community-admin-rights-synced-device = Tvá práva správce se na tomto zařízení ještě nesynchronizovala — znovu otevři komunitu a zkus to znovu

core-community-founded-mid-action-epoch = Komunita byla uprostřed akce znovu založena (epocha { $old } -> { $new }); zkus to znovu

core-community-hold-community-staff-write = Nemáš zápisový klíč týmu této komunity, takže zatím nemůžeš povyšovat do týmu

core-community-held-staff-write-key = Držený zápisový klíč týmu této komunity je poškozený; před povýšením se znovu synchronizuj

core-community-only-community-owner-grant = @admin může udělit jen vlastník komunity

core-community-only-community-owner-revoke = @admin může odebrat jen vlastník komunity

core-community-managing-roles-needs-manage = Správa rolí vyžaduje oprávnění Spravovat role

core-community-role-current-state-could = Aktuální stav této role se nepodařilo načíst; zkus to znovu, až řídicí rovinu poskytnou relaye

core-community-holds-most-roles = Komunita může mít nejvýše { $max } rolí

core-community-there-no-room-beneath = Pod tvou rolí není místo pro novou; nejdřív přeuspořádej role

core-community-give-role-permissions-hold = Nemůžeš dát roli oprávnění, která nemáš

core-community-only-edit-roles-beneath = Upravovat můžeš jen role pod svou vlastní

core-community-role-channel-changed-once = Kanál role nelze po vytvoření změnit

core-community-move-permissions-hold = Nemůžeš přesunout „{ $role }“: má oprávnění, která nemáš

core-community-still-uses-legacy-roster = Tato komunita stále používá starý seznam členů

core-community-roles-read-try-again = Role komunity se nepodařilo přečíst; zkus to znovu

core-community-no-room-left-bottom = Dole už není místo; nejdřív přeuspořádej role

core-community-only-move-roles-beneath = Přesouvat můžeš jen role pod svou vlastní, na místo pod svou vlastní

core-community-no-room-between-those-roles-move = Mezi těmito rolemi není místo; nejdřív přesuň souseda

core-community-moving-there-would-take = Přesunutím „{ $role }“ tam by se role odebrala členům, kterým ji dát nemůžeš

core-community-only-delete-roles-beneath = Mazat můžeš jen role pod svou vlastní

core-community-give-everyone-permissions-hold = Nemůžeš dát všem oprávnění, která nemáš

core-community-only-channel-permissions-set = Pro jednotlivé kanály lze nastavit jen oprávnění kanálů

core-community-no-such-channel-category = Takový kanál ani kategorie neexistuje

core-community-owner-holds-every-permission = Vlastník má všechna oprávnění všude

core-community-only-set-permissions-hold = Nastavit můžeš jen oprávnění, která máš, pro role a členy pod sebou

core-community-syncing-swaps-permissions-set = Synchronizace vymění oprávnění, která nastavit nemůžeš; požádej někoho, kdo může

core-community-change-who-see-private = Nemůžeš měnit, kdo vidí tento soukromý kanál: sám k němu nemáš přístup.

core-community-device-hold-channel-key = Toto zařízení nemá klíč tohoto kanálu

core-community-active-signer-account = Aktivní podepisovatel není tento účet

core-community-roster-read-whole-no-key-delivered = Seznam členů se nepodařilo přečíst celý; nebyl doručen žádný klíč

core-community-only-owner-moves-community = Komunitu na nové role může přesunout jen vlastník

core-community-already-uses-new-roles = Tato komunita už používá nové role

core-community-moves-new-roles-most = Komunita se na nové role přesune s nejvýše { $max } kanály

core-community-too-many-roles-carry = Příliš mnoho rolí k přenesení

core-community-the-control-plane-couldn-t-be = Řídicí rovinu se nepodařilo přečíst celou; nic se nezměnilo

core-community-member-holds-permissions-their = Tento člen má oprávnění, která ty nemáš, takže jeho rozhodnutí nelze zachovat; požádej někoho, kdo je má

core-community-member-decided-more-than = Tento člen rozhodl víc, než unese jeden záznam; nic se nezměnilo

core-community-member-earlier-record-being = Dřívější záznam tohoto člena se neposkytuje; nic se nezměnilo, zkus to za chvíli

core-community-only-owner-sets-owner = Role vlastníka nastavuje jen vlastník

core-community-owner-holds-roles-only = Vlastník má role jen v nových rolích

core-community-only-change-roles-members = Role můžeš měnit jen členům pod sebou

core-community-grant-beneath-own-role = Nemůžeš udělit „{ $role }“: není pod tvou vlastní rolí

core-community-remove-beneath-own-role = Nemůžeš odebrat „{ $role }“: není pod tvou vlastní rolí

core-community-member-holds-most-roles = Člen může mít nejvýše { $max } rolí

core-community-give-opens-access-someone = Nemůžeš dát { $what }: otevírá { $channels }, ke kterým nemáš přístup. Musí to udělat někdo s přístupem, nebo si nejdřív získej přístup.

core-community-member-current-grant-could = Aktuální udělení tohoto člena se nepodařilo načíst; zkus to znovu, až řídicí rovinu poskytnou relaye

core-community-editing-banlist-needs-ban = Úprava seznamu banů vyžaduje oprávnění BAN

core-community-you-do-not-outrank-a-member = Nejsi nad členem, na kterého tento ban míří

core-community-private-channel-details-sealed = Podrobnosti tohoto soukromého kanálu jsou zapečetěny klíčem, který toto zařízení nemá

core-community-history-read-full-try = Historii této komunity se nepodařilo přečíst celou; zkus to za chvíli

core-move-relay-address = { $address } není adresa relaye

core-move-community-needs-least-one = Komunita potřebuje alespoň jeden relay

core-move-community-lists-most-relays = Komunita může uvádět nejvýše { $max } relayů

core-move-answer = { $relay } neodpověděl

core-move-account-changed-during-move = Účet se během přesunu změnil

core-move-accept-which-concord-community = { $relay } nepřijímá { $what }, což komunita Concord potřebuje, takže se nic nezměnilo. Odpověděl: { $error }

core-move-rate-limiting-check-relay = Omezoval kontrolu a relay, který při zátěži zahazuje přijaté, by při vytížení ztrácel příspěvky této komunity.

core-move-said-saved-test-but = { $relay } uvedl, že uložil testovací { $what }, ale nevrací ho zpět, takže se nic nezměnilo.{ $load }

core-move-only-reached-over-device = { $relay } je dostupný jen přes { $kind } a toto zařízení teď { $kind } nepoužívá, takže ho nešlo ověřit a nic se nezměnilo.

core-move-checking = Ověřuji { $relay }

core-move-checking-relays = Ověřuji { $count ->
    [one] { $count } relay
    [few] { $count } relaye
    [many] { $count } relaye
   *[other] { $count } relayů
}

core-move-copying-message-history-far = Kopíruji historii zpráv (zatím { $count })

core-move-refused-some-message-history = { $relay } odmítl část historie zpráv ({ $error })

core-move-catching-up-anything-posted = Dohnávám vše, co mezitím přibylo

core-move-channel-histories-read-whole = { $count ->
    [one] { $count } historii kanálu
    [few] { $count } historie kanálů
    [many] { $count } historie kanálu
   *[other] { $count } historií kanálů
} se ze starých relayů nepodařilo přečíst celé, takže na nových mohou chybět některé staré příspěvky

core-move-reading-community-from-relays = Čtu komunitu z jejích relayů

core-move-none-relays-could-read = Žádný z jejích relayů se nepodařilo přečíst

core-move-read-end = { $relay } se nepodařilo přečíst až do konce

core-move-read-whole = Nepodařilo se to přečíst celé

core-move-community-rules-read-full = Pravidla této komunity se nepodařilo přečíst celá ({ $error }), takže se nic nezměnilo.

core-move-parts-community-history-read = { $count ->
    [one] { $count } část
    [few] { $count } části
    [many] { $count } části
   *[other] { $count } částí
} historie komunity se ze starých relayů nepodařilo přečíst celé

core-move-copying-community-structure = Kopíruji strukturu komunity

core-move-accept-all-community-events = { $relay } nepřijal všechny události komunity, takže se nic nezměnilo. Odpověděl: { $error }

core-move-confirming-holds = Ověřuji, že to { $relay } drží

core-move-accepted-community-events-but = { $relay } přijal události komunity, ale nevrací je všechny zpět, takže se nic nezměnilo.

core-move-announcing-move = Oznamuji přesun

core-move-community-no-longer-held = Tato komunita už není držena

core-move-community-relays-changed-while = Relaye komunity se během přesunu změnily, takže se nic neoznámilo; zkus to znovu

core-move-none-current-relays-took = Žádný z aktuálních relayů oznámení nepřijal, takže se členové o přesunu nemohli dozvědět a nic se nezměnilo ({ $error })

core-move-take-announcement = { $relay } oznámení nepřijal ({ $error })

core-move-updating-community-list = Aktualizuji tvůj seznam komunit

core-channel-join-calls-channel = V tomto kanálu se nemůžeš připojovat k hovorům

core-channel-only-channel-writers-post = Sem mohou psát jen pisatelé tohoto kanálu

core-crypto-account-changed-before-write = Účet se před tímto zápisem změnil; jeho klíč už není odemčený

core-crypto-decryption-failed-wrong-key = Dešifrování selhalo (špatný klíč nebo poškozená data)

core-crypto-account-key-derivation-from = Odvození klíče tohoto účtu pochází z novější verze Vectoru; pro odemknutí aktualizuj

core-crypto-account-key-derivation-record = Záznam odvození klíče tohoto účtu je poškozený

core-crypto-account-encryption-changed-while = Šifrování tohoto účtu se během odemykání změnilo; zadej PIN znovu

core-crypto-incorrect-password = Nesprávné heslo

core-crypto-encryption-failed = Šifrování selhalo: { $error }

core-crypto-file-too-large-encrypt = Soubor je příliš velký na zašifrování jako jedna příloha (přes 64 GiB)

core-crypto-refusing-download-name-outside = Odmítám název stahování mimo složku stahování

core-crypto-file-changed-while-being = Soubor se při odesílání změnil. Přilož ho znovu a odešli.

core-delete-account-changed-before-deletion = Účet se změnil dřív, než bylo smazání podepsáno

core-emoji-pack-not-found-any = Balíček nebyl nalezen na žádném relayi

core-emoji-equip-most-packs-remove = Můžeš mít nasazeno nejvýše { $max } balíčků. Jeden odeber, abys mohl(a) přidat další.

core-emoji-pack-hold-most-emojis = Balíček může obsahovat nejvýše { $max } emoji.

core-emoji-cannot-delete-pack-own = Nelze smazat balíček, který nevlastníš

core-emoji-account-swapped-during-reorder = Účet se během přeuspořádání přepnul — zrušeno

core-send-too-large-send-once = Příliš velké k odeslání: { $size } po zašifrování, relaye berou nejvýše 64 KB

core-send-read-file = Soubor se nepodařilo přečíst: { $error }

core-send-upload-failed = Nahrávání selhalo:

core-send-upload-failed-error = Nahrávání selhalo: { $error }

core-send-no-relay-accepted-message = Žádný relay zprávu nepřijal.

core-send-failed-send-dm-after = Odeslání DM selhalo po { $max } pokusech (žádný relay nepřijal gift-wrap)

core-send-invalid-npub = Neplatný npub: { $error }

core-i2p-service-port-i2p-sam = Služba na portu { $port } není most I2P SAM.

core-i2p-sam-port = SAM { $version } na portu { $port }

core-i2p-not-answering = Neodpovídá

core-i2p-building = Sestavuji… { $seconds } s

core-i2p-off-i2p-only = Vypnuto (Pouze I2P)

core-i2p-no-outproxy-answering = Žádný outproxy neodpovídá

core-i2p-through = Přes { $name }

core-i2p-not-used-yet = Zatím nepoužito

core-i2p-reach-i2p-router-127 = Nelze se spojit s tvým I2P routerem na 127.0.0.1:{ $port }.

core-i2p-router-open-session = Tvůj router nemohl otevřít relaci: { $error }

core-i2p-lost-i2p-session-reconnecting = Relace I2P se ztratila. Připojuji znovu.

core-i2p-refused-port = Port { $port } odmítnut ({ $code })

core-i2p-busy = Zaneprázdněno ({ $code })

core-i2p-router-closed-session = Router ukončil relaci

core-i2p-router-closed-connection = Router ukončil spojení

core-i2p-no-router-answered-port = Na portu { $port } neodpověděl žádný router

core-i2p-found-router-sam = Router nalezen. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Na tomto portu neodpověděl žádný router.

core-i2p-port-sam-bridge = Tento port není most SAM.

core-i2p-router-asks-sam-username = Tvůj router chce uživatelské jméno a heslo SAM.

core-i2p-router-turned-down-sam = Tvůj router odmítl uživatelské jméno nebo heslo SAM.

core-i2p-router-sam-too-old = SAM tvého routeru je příliš starý. Vector potřebuje 3.2 nebo novější.

core-i2p-router-speaks-sam-vector = Tvůj router mluví SAM { $version }. Vector potřebuje 3.2 nebo novější.

core-i2p-looking = Hledám…

core-i2p-tunnels = Tunely

core-i2p-ready = Připraveno

core-i2p-waiting = Čekám…

core-image-svg-images-supported-use = Obrázky SVG se nepodporují; použij PNG, JPEG, GIF nebo WebP

core-image-not-image-vector-read = Není to obrázek, který Vector umí číst (PNG, JPEG, GIF nebo WebP)

core-image-read-strip-metadata = Tento { $format } se nepodařilo přečíst kvůli odstranění metadat

core-image-x-too-many-pixels = Tento obrázek má { $width }x{ $height }: příliš mnoho pixelů na překódování

core-image-brought-under-kb = Tento obrázek nelze zmenšit pod { $size } KB

core-image-gif-declares-x-canvas = Tento GIF uvádí plátno { $width }x{ $height }; nejvýše 4096x4096

core-inbox-i2p-only-their-inbox = Je zapnuto Pouze I2P, takže jejich inbox relaye jsou vypnuté.

core-inbox-their-inbox-relays-only = Jejich inbox relaye jsou dostupné jen přes { $network }.

core-inbox-none-their-inbox-relays = Žádný z jejich inbox relayů není na této síti dostupný.

core-inbox-i2p-only-vector-find = Je zapnuto Pouze I2P, takže Vector nemůže najít jejich inbox relaye.

core-inbox-vector-find-their-inbox = Vector nemůže na této síti najít jejich inbox relaye.

core-app-dms-no-per-message = DM nemají expiraci jednotlivých zpráv

core-app-only-own-author-withdraw = Reakci může stáhnout jen její autor

core-app-empty-image-file = Prázdný soubor obrázku

core-app-no-blossom-servers-configured = Nejsou nastaveny žádné servery Blossom

core-app-not-vector-invite-link = Není to odkaz s pozvánkou do Vectoru

core-app-community-been-dissolved-invite = Tato komunita byla rozpuštěna — pozvánka byla odstraněna

core-app-npub-hex-pubkey = { $bot } není npub ani hex pubkey

core-app-empty-file = Prázdný soubor

core-app-community-been-dissolved = Tato komunita byla rozpuštěna

core-app-reacted-message-not-found = Zpráva, na kterou se reagovalo, nebyla nalezena

core-app-message-not-found-already = Zpráva nenalezena (už smazána?)

core-app-no-such-channel-community = V této komunitě takový kanál neexistuje

core-app-private-channel-no-key = Tento soukromý kanál zatím nemá klíč (čeká na doručení nového klíče)

core-app-moderation-tools-require-concord = Nástroje moderace vyžadují komunitu Concord v2

core-app-policies-require-concord-v2 = Zásady vyžadují komunitu Concord v2

core-app-policy-exceeds-maximum-document = Zásada překračuje maximální velikost dokumentu

core-app-none-relays-answered = Žádný z tvých relayů neodpověděl

core-app-founding-requires-concord-v2 = Opětovné založení vyžaduje komunitu Concord v2

core-app-kicking-requires-concord-v2 = Vyhazování vyžaduje komunitu Concord v2

core-app-pins-only-available-concord = Připnutí jsou dostupná jen v komunitách Concord v2

core-app-message-not-pinned = Tato zpráva není připnutá

core-app-pin-carries-no-attachment = Toto připnutí nemá přílohu

core-app-roles-need-concord-v2 = Role vyžadují komunitu Concord v2

core-app-new-roles-channel-access = U nových rolí se přístup ke kanálu nastavuje na kanálu

core-app-needs-concord-v2-community = Tohle vyžaduje komunitu Concord v2

core-app-rescuing-requires-concord-v2 = Záchrana vyžaduje komunitu Concord v2

core-app-community-image-url-refused = URL obrázku komunity odmítnuta: { $error }

core-app-community-image-too-large = Obrázek komunity je příliš velký

core-app-community-image-failed-integrity = Obrázek komunity neprošel kontrolou integrity

core-app-relay-address = { $relay } není adresa relaye

core-app-voice-relay-https-address = { $relay }: hlasový relay je adresa https://

core-app-most-voice-relays = Nejvýše { $max } hlasových relayů

core-app-join-leave-messages-go = Zprávy o připojení a odchodu jdou do chatového kanálu

core-app-new-members-start-public = Noví členové začínají ve veřejném textovém kanálu nebo kanálu fóra

core-app-send-uncompressed-share = { $error }; odešli to nekomprimované, aby se sdílelo tak, jak je

core-app-invalid-nsec = Neplatný nsec: { $error }

core-media-file-changed-while-being = Soubor se při přesouvání změnil

core-media-keep-file = Soubor se nepodařilo uchovat: { $error }

core-net-only-http-urls-allowed = Povoleny jsou jen URL HTTP(S)

core-net-private-internal-ip-addresses = Soukromé/interní IP adresy nejsou povoleny

core-net-local-hostnames-not-allowed = Lokální názvy hostitelů nejsou povoleny

core-net-vector-open-local-proxy = Vector nemohl otevřít svou lokální proxy.

core-net-network-changed = Síť se změnila.

core-embed-not-post-article-video = Není to odkaz na příspěvek, článek ani video

core-embed-not-found-any-relay = Nenalezeno na žádném relayi

core-embed-repost-say-what-reposted = Tento repost neuvádí, co sdílel

core-embed-reposted-post-wasn-found = Sdílený příspěvek nebyl nalezen

core-embed-unsupported-nostr-event-kind = Nepodporovaná událost Nostr (druh { $kind })

core-notify-sent-message = Poslal(a) zprávu

core-notify-sent-you-a-message = Poslal(a) ti zprávu

core-notify-new-message = Nová zpráva

core-notify-received-message = Dostal(a) jsi zprávu

core-pins-pin-up-chats-unpin = Můžeš připnout nejvýše { $max } chatů — nejdřív jeden odepni

core-pins-chat-not-pinned = Tento chat není připnutý

core-profile-relays-one-vector-read = Tvůj profil na relayích není takový, který Vector umí číst, proto zůstal beze změny

core-profile-find-profile-relays = Tvůj profil se na tvých relayích nepodařilo najít

core-profile-read-profile-from-relays = Tvůj profil se z tvých relayů nepodařilo přečíst

core-rail-arranged-newer-version-vector = Tento panel uspořádala novější verze Vectoru

core-rail-holds-most-folders = Panel může mít nejvýše { $max } složek

core-rail-no-such-folder = Taková složka neexistuje

core-rail-no-such-row = Takový řádek neexistuje

core-rail-no-such-community = Taková komunita neexistuje

core-download-file-exceeds-maximum-download = Soubor překračuje maximální velikost stahování

core-download-cancelled = Stahování zrušeno

core-download-failed-prepare-download = Stahování se nepodařilo připravit

core-download-failed-save-download = Stažený soubor se nepodařilo uložit

core-expiry-message-already-expired = Platnost té zprávy už vypršela

core-signer-network-changed-try-again = Síť se změnila. Zkus to znovu.

core-signer-connected-yet = Tvůj podepisovatel ještě není připojen.

core-signer-invalid-bunker-url = Neplatná URL bunkeru: { $error }

core-start-pinned = Tohle nelze připnout

core-start-pins-were-arranged-newer = Tvá připnutí uspořádal novější Vector; pro změnu aktualizuj

core-start-holds-up-pins = Start pojme až { $max } připnutí

core-sync-archive-full-chats = Archiv je plný ({ $max } chatů)

core-sync-still-syncing-settings-try = Nastavení se stále synchronizuje, zkus to za chvíli znovu

core-sync-list-full-would-no = Tento seznam je plný: už by se nevešel do jedné události

core-tor-exit-timed-out-reaching = Výstupní uzel Toru nestihl tento server oslovit.

core-tor-timed-out-building-path = Tor nestihl sestavit cestu. Zkus to znovu.

core-tor-server-refused-connection-from = Tento server odmítl spojení z Toru.

core-tor-no-tor-exit-allows = Žádný výstupní uzel Toru tento port nepovoluje.

core-tor-exit-find-server = Výstupní uzel Toru tento server nenašel.

core-tor-exit-reach-server = Výstupní uzel Toru se k tomuto serveru nedostal.

core-tor-server-closed-connection = Tento server ukončil spojení.

core-tor-relays-busy-try-again = Relaye Toru jsou vytížené. Zkus to znovu.

core-tor-onion-service-found = Tato onion služba nebyla nalezena.

core-tor-onion-service-online-right = Tato onion služba teď není online.

core-tor-reach-onion-service = K této onion službě se nepodařilo dostat.

core-tor-onion-service-answered-incorrectly = Tato onion služba odpověděla nesprávně.

core-tor-onion-service-needs-key = Tato onion služba potřebuje klíč, který Vector nemá.

core-tor-onion-address-valid = Ta onion adresa není platná.

core-tor-reach-server = Tor se k tomuto serveru nedostal.

core-tor-needs-data-directories = Tor potřebuje své datové složky.

core-tor-timed-out-after = Tor vypršel po { $seconds } s.

core-tor-closed-connection = Tor ukončil spojení.

core-tor-program-port-tor = Program na tomto portu není Tor.

core-tor-refused-vector-connection = Tor odmítl spojení Vectoru.

core-tor-answered-incorrectly = Tor odpověděl nesprávně.

core-tor-exit-policy-refused-connection = Výstupní zásada Toru toto spojení odmítla.

core-tor-exit-reach-server-network = Výstupní uzel Toru se nedostal do sítě tohoto serveru.

core-tor-onion-service-descriptor-invalid = Deskriptor této onion služby je neplatný.

core-tor-waiting-tor-port-open = Čekám na Tor na portu { $port }. Otevři Tor Browser nebo spusť tor.

core-tor-waiting-tor-open-tor = Čekám na Tor. Otevři Tor Browser nebo spusť tor.

core-tor-vector-built-without-tor = Vector byl sestaven bez funkce `tor`.

core-tor-install-via-brew-install = Nainstaluj přes `brew install obfs4proxy`.

core-tor-install-via-apt-install = Nainstaluj přes `apt install obfs4proxy` (nebo správce balíčků své distribuce).

core-tor-download-obfs4proxy-exe-from = Stáhni `obfs4proxy.exe` z torproject.org a přidej ho do PATH.

core-tor-obfs4-supported-android-yet = Obfs4 zatím není na Androidu podporováno.

core-tor-install-obfs4proxy-platform-add = Nainstaluj `obfs4proxy` pro svou platformu a přidej ho do PATH.

core-tor-obfs4-bridges-configured-but = Bridge obfs4 jsou nastavené, ale `obfs4proxy` (nebo `lyrebird`) nebyl nalezen. { $hint }

core-tor-not-running = Tor neběží

core-transfer-code-look-right-number = Ten kód nevypadá správně. Je to číslo a tři slova, například 7-orbit-lemon-stage.

core-transfer-one-code-words-check = „{ $word }“ není jedno z kódových slov. Zkontroluj pravopis.

core-transfer-account-no-key-device = Tento účet na tomto zařízení nemá klíč k přenesení

core-transfer-newer-transfer-replaced-one = Tento přenos nahradil novější přenos

core-transfer-no-transfer-running = Neprobíhá žádný přenos

core-transfer-codes-match-check-code = Kódy se neshodovaly. Zkontroluj kód a zkus to znovu.

core-transfer-another-device-tried-use = Jiné zařízení se pokusilo použít tento kód, proto se přenos zastavil. Začni znovu s novým kódem.

core-transfer-both-devices-signed-new = Obě zařízení jsou přihlášená. Na novém zařízení na přihlašovací obrazovce zvol Přihlásit se přes jiné zařízení.

core-transfer-neither-device-signed-signed = Ani jedno zařízení není přihlášené. Na přihlášeném zařízení otevři Nastavení a zvol Přihlásit se na jiném zařízení.

core-transfer-other-device-running-different = Druhé zařízení používá jinou verzi Vectoru. Aktualizuj obě a zkus to znovu.

core-transfer-declined-other-device = Přenos byl odmítnut na tvém druhém zařízení.

core-transfer-account-arrive-intact-nothing = Účet nedorazil neporušený, takže se nic neuložilo. Zkus to znovu.

core-transfer-number-entered-wrong-too = Číslo bylo zadáno špatně příliš mnohokrát. Začni znovu.

core-transfer-something-went-wrong-between = Mezi zařízeními se něco pokazilo. Zkus to znovu.

core-transfer-both-devices-same-side = Obě zařízení jsou na stejné straně přenosu. Jedno musí být přihlášené a druhé nové.

core-transfer-the-number-was-entered-wrong-too = Číslo bylo na tvém druhém zařízení zadáno špatně příliš mnohokrát. Začni znovu.

core-transfer-other-device-stopped-waiting = Tvé druhé zařízení přestalo čekat. Začni znovu.

core-transfer-cancelled-other-device = Přenos byl zrušen na tvém druhém zařízení.

core-transfer-lost-connection-relays-check = Spojení s relayi se ztratilo. Zkontroluj připojení a správné hodiny zařízení.

core-transfer-nothing-happened-while-transfer = Chvíli se nic nedělo, takže se přenos zastavil. Začni znovu, až budeš připraven(a).

core-transfer-code-expired-start-again = Platnost kódu vypršela. Začni znovu pro nový.

core-transfer-reach-relays-check-connection = K relayům se nepodařilo dostat. Zkontroluj připojení a zkus to znovu.

core-network-valid-server-address = To není platná adresa serveru.

core-network-enter-b32-i2p-address = Zadej adresu .b32.i2p.

core-network-enter-onion-address = Zadej adresu .onion.

core-network-addresses-supported-yet = Adresy { $kind } zatím nejsou podporovány.

core-network-already-running = Síť už běží.

core-network-add-up-8-outproxies = Můžeš přidat až 8 outproxy.

core-network-enter-name-up-32 = Zadej název dlouhý nejvýše 32 znaků.

core-network-enter-b32-i2p-i2p = Zadej adresu .b32.i2p nebo .i2p.

core-network-outproxy-already-list = Tento outproxy už v seznamu je.

core-network-keep-one-outproxy-turn = Nech zapnutý jeden outproxy, nebo zapni Pouze I2P.

core-network-save-applies-until-vector = Nepodařilo se to uložit. Platí to do restartu Vectoru.


core-network-vector-still-connecting = Vector se stále připojuje.

core-network-still-connecting = { $network } se stále připojuje.

core-network-cant-reach-tor = Nelze se spojit s Torem na 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Tento název I2P není v adresáři tvého routeru. Použij jeho adresu .b32.i2p.

core-network-i2p-address-online-right = Tato adresa I2P teď není online.

core-network-outproxy-reach-server = Outproxy { $name } se k tomuto serveru nedostal.

core-network-no-outproxy-here-allows = Žádný zdejší outproxy nepovoluje port { $port }.

core-network-timed-out = Vypršel čas.

core-network-use-wss-ws-i2p = Použij wss://, nebo ws:// pro adresu .i2p či .onion.

core-network-relay-url-must-include = URL relaye musí obsahovat hostitele

core-network-server-only-reachable-over = Tento server je dostupný jen přes { $network }.

core-network-vector-reach-addresses-yet = Vector zatím nedosáhne na adresy { $network }.

core-network-i2p-only-server-off = Je zapnuto Pouze I2P, takže tento server je vypnutý.

core-network-i2p-reach-bare-ip = I2P nedosáhne na holou IP adresu.

core-network-local-addresses-reachable-over = Lokální adresy přes I2P dostupné nejsou.

core-network-blocked = Zablokováno: { $detail }

core-network-inside = Uvnitř { $network }

core-network-through-onion-address = Přes jeho onion adresu
core-network-through-i2p-address = Přes jeho adresu I2P

core-network-through-tor = Přes Tor

core-network-through-outproxy = Přes outproxy { $name }

core-network-through-an-outproxy = Přes outproxy

core-network-build-include = Toto sestavení neobsahuje { $network }.

core-network-look-up-i2p-only = V režimu Pouze I2P to nelze vyhledat.

core-network-relay-no-onion-address = Tento relay neuvádí onion adresu.
core-network-relay-no-i2p-address = Tento relay neuvádí adresu I2P.

core-network-relay-onion-address = Tento relay uvádí onion adresu.
core-network-relay-i2p-address = Tento relay uvádí adresu I2P.

core-network-checked-serves = Ověřeno. Poskytuje { $host }.

core-network-address-serve-vector-use = Tato adresa neposkytuje { $host }. Vector ji nepoužije.

core-network-connect-check-address = Připoj se k { $network } a ověř tuto adresu.

core-network-server-no-onion-address = Tento server zatím nemá onion adresu.
core-network-server-no-i2p-address = Tento server zatím nemá adresu I2P.

core-network-cancelled = Zrušeno.

core-wallpaper-image-too-large-mb = Obrázek je příliš velký ({ $size } MB). Tapety mohou mít nejvýše { $max } MB.

core-wallpaper-wallpapers-must-image-files = Tapety musí být soubory obrázků.

core-wallpaper-svg-too-complex-use = To SVG je příliš složité na použití jako tapeta.

core-wallpaper-no-wallpaper-preview-publish = Není co zveřejnit jako náhled tapety. Nejdřív vyber obrázek.

core-wallpaper-upload-failed = Nahrání tapety selhalo: { $error }

core-wallpaper-send-wallpaper-check-relays = Tapetu se nepodařilo odeslat. Zkontroluj, že relaye, které sdílíš se svým kontaktem, jsou dostupné, a zkus to znovu. ({ $error })

core-wallpaper-download-failed = Stažení tapety selhalo: { $error }

core-wallpaper-remove-wallpaper-check-relays = Tapetu se nepodařilo odebrat. Zkontroluj, že relaye, které sdílíš se svým kontaktem, jsou dostupné, a zkus to znovu. ({ $error })

core-permission-read-clipboard = Čtení schránky

core-permission-write-clipboard = Zápis do schránky

core-permission-autoplay-media = Automatické přehrávání médií

core-permission-screen-capture = Záznam obrazovky

core-permission-midi-devices = Zařízení MIDI

core-permission-keep-screen = Nechat displej zapnutý

core-permission-speaker-selection = Výběr reproduktoru

core-permission-light-sensor = Světelný senzor

core-permission-access-microphone-voice-chat = Přístup k mikrofonu pro hlasový chat nebo nahrávání

core-permission-access-camera-video-calls = Přístup ke kameře pro videohovory nebo fotky

core-permission-access-device-location = Přístup k poloze zařízení

core-permission-read-text-from-clipboard = Čtení textu z tvé schránky

core-permission-copy-text-clipboard = Kopírování textu do tvé schránky

core-permission-enter-fullscreen-mode = Přepnutí do režimu celé obrazovky

core-permission-automatically-play-audio-video = Automatické přehrávání zvuku a videa

core-permission-capture-screen-window = Záznam tvé obrazovky nebo okna

core-permission-connect-midi-instruments-controllers = Připojení k nástrojům a ovladačům MIDI

core-permission-play-video-floating-window = Přehrávání videa v plovoucím okně

core-permission-prevent-screen-from-sleeping = Zabránění uspání obrazovky

core-permission-choose-which-speaker-use = Výběr reproduktoru pro zvuk

core-permission-detect-device-acceleration-movement = Zjišťování zrychlení a pohybu zařízení

core-permission-detect-device-rotation-orientation = Zjišťování otočení a orientace zařízení

core-permission-access-compass-magnetic-field = Přístup k datům kompasu a magnetického pole

core-permission-detect-ambient-light-levels = Zjišťování úrovně okolního světla

core-permission-connect-bluetooth-devices = Připojení k zařízením Bluetooth

core-permission-camera = Kamera

core-permission-location = Poloha

core-permission-fullscreen = Celá obrazovka

core-permission-accelerometer = Akcelerometr

core-permission-gyroscope = Gyroskop

core-permission-magnetometer = Magnetometr

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Záznam si ponechává své App ID

core-miniapp-only-publisher-edit-listing = Tento záznam může upravit jen jeho vydavatel

core-miniapp-realtime-unavailable = Realtime není dostupný: { $error }

core-miniapp-not-community-channel = Není to kanál komunity

core-miniapp-invalid-mini-app = Neplatná Mini App: { $error }

core-miniapp-invalid-manifest-too-large = Neplatný manifest: příliš velký

core-miniapp-invalid-manifest = Neplatný manifest: { $error }

core-search-prepare-failed = Přípravu vyhledávacího dotazu se nepodařilo provést: { $error }

core-search-query-failed = Vyhledávací dotaz se nepodařilo spustit: { $error }
core-signer-not-answering = Podepisovatel neodpovídá. Zkontroluj, že je otevřený a online.
core-signer-undecided = Podepisovatel nedostal odpověď včas. Schval tam žádost a zkus to znovu.
core-signer-relays-unreachable = Nepodařilo se spojit s žádným relayem podepisovatele. Zkontroluj připojení.
core-signer-declined = Podepisovatel to odmítl.
core-signer-dismissed = Podepisovatel se zavřel dřív, než odpověděl.
core-signer-needs-foreground = Podepisovatel potřebuje tvoje schválení. Otevři Vector a zkus to znovu.
core-signer-missing = Aplikace podepisovatele už není nainstalovaná. Nainstaluj ji znovu a zkus to.
