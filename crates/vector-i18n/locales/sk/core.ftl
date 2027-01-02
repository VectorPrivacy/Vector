core-upload-stalled-accepted-nothing-bytes = Nahrávanie sa zasekli: { $server } neprijal nič { $seconds } s (odoslaných { $sent } z { $total } bajtov)
core-upload-stalled-received-all-bytes = Nahrávanie sa zasekli: { $server } prijal všetkých { $total } bajtov, ale do { $seconds } s neodpovedal
core-upload-request-failed = Žiadosť o nahratie zlyhala: { $error }
core-upload-no-upload-attempts-were = Nebol vykonaný žiadny pokus o nahratie
core-upload-accepted-upload-but-blob = { $server } prijal nahrávku, ale blob sa nedá získať späť
core-upload-no-media-server-configured = Nie je nastavený žiadny mediálny server.
core-upload-accept-files = { $host } neprijíma súbory typu { $kind }.
core-upload-refused-files-before = { $host } už predtým odmietol súbory s veľkosťou { $size }.
core-upload-today-upload-allowance-used = Dnešný limit nahrávania { $limit } na { $host } je vyčerpaný (zatiaľ nahrané { $used }). Obnoví sa o polnoci UTC.
core-upload-today-s-upload-allowance-on-is = Dnešný limit nahrávania na { $host } je vyčerpaný. Obnoví sa o polnoci UTC.
core-upload-storage-full-delete-some = Tvoje úložisko na { $host } je plné ({ $used } z { $limit }). Odstráň tam nejaké súbory alebo použi iný server.
core-upload-storage-full = Tvoje úložisko na { $host } je plné.
core-upload-allows-files-up-account = { $host } povoľuje pre tvoj účet súbory do { $limit }.
core-upload-accept-file-large = { $host } neprijme takto veľký súbor.
core-upload-accept-kind-file = { $host } neprijíma tento druh súboru.
core-upload-only-takes-uploads-from = { $host } prijíma nahrávky iba od účtov Vector, ktoré pozná. { $detail }
core-upload-rate-limiting-try-again = { $host } ťa obmedzuje; skús to znova o { $seconds } s.
core-upload-is-rate-limiting-you-try-again = { $host } ťa obmedzuje; skús to znova o chvíľu.
core-upload-out-space = { $host } nemá miesto.
core-upload-blocked-file = { $host } zablokoval tento súbor.
core-upload-vector-checking-time-relays = Vector overuje čas na tvojich relé; skús to o chvíľu.
core-upload-turn-decentralised-clock-settings = Zapni Decentralizované hodiny v Nastaveniach alebo nastav hodiny tohto zariadenia na automatickú aktualizáciu.
core-upload-rejected-upload-signature-timestamp = { $host } odmietol časovú pečiatku podpisu nahrávania — hodiny tohto zariadenia môžu byť nesprávne.
core-upload-rejected-upload-authorization = { $host } odmietol autorizáciu nahrávania ({ $detail }).
core-upload-hit-internal-error = { $host } narazil na internú chybu.
core-upload-refused-vector-upload-signature = { $host } odmietol podpis nahrávania z Vectora ({ $detail }).
core-upload-having-trouble-http = { $host } má problémy (HTTP { $status }).
core-upload-request-failed-short = Žiadosť o nahratie zlyhala
core-upload-cancelled = Nahrávanie zrušené
core-upload-stalled = Nahrávanie sa zasekli
core-upload-stopped-accepting-file-mid = { $host } prestal prijímať súbor v polovici.
core-upload-could-not-reached = { $host } sa nepodarilo kontaktovať.
core-upload-altered-file-instead-storing = { $host } súbor pozmenil namiesto toho, aby ho uložil.
core-upload-no-media-server-is-configured-add = Nie je nastavený žiadny mediálny server. Pridaj ho v Nastavenia → Sieť.
core-upload-no-media-server-accepted = Žiadny mediálny server súbor neprijal:
core-upload-i2p-only-media-servers = Je zapnuté Len I2P, takže tvoje mediálne servery sú vypnuté.
core-upload-take-uploads-from-account = { $host } neprijíma nahrávky z tohto účtu.
core-upload-allows-files-up = { $host } povoľuje súbory do { $bytes }.
core-upload-invalid-server-url = Neplatná adresa servera: { $error }
core-upload-clock-slow = { $host } hlási, že hodiny tohto zariadenia idú približne o { $span } pozadu. { $hint }
core-upload-clock-fast = { $host } hlási, že hodiny tohto zariadenia idú približne o { $span } dopredu. { $hint }
core-span-seconds = { $count ->
    [one] { $count } sekundu
    [few] { $count } sekundy
    [many] { $count } sekundy
   *[other] { $count } sekúnd
}
core-span-minutes = { $count ->
    [one] { $count } minútu
    [few] { $count } minúty
    [many] { $count } minúty
   *[other] { $count } minút
}
core-span-hours = { $count ->
    [one] { $count } hodinu
    [few] { $count } hodiny
    [many] { $count } hodiny
   *[other] { $count } hodín
}
core-span-days = { $count ->
    [one] { $count } deň
    [few] { $count } dni
    [many] { $count } dňa
   *[other] { $count } dní
}

core-media-server-url-cannot-empty = Adresa nemôže byť prázdna
core-media-server-url-must-use-https = Adresa musí používať https:// alebo http://
core-media-server-url-must-include-host = Adresa musí obsahovať hostiteľa
core-media-server-invalid-url = Neplatná adresa: { $error }

core-reaction-message-reached-reaction-limit = Táto správa dosiahla limit reakcií
core-reaction-used-all-new-reactions = Využil si všetky nové reakcie na tejto správe

core-call-calls-not-available = Hovory nie sú dostupné
core-call-voice-available-platform-yet = Hlas zatiaľ nie je na tejto platforme dostupný
core-call-not-available-platform = Na tejto platforme nie je dostupné
core-call-not-valid-npub = Neplatný npub
core-call-leave-voice-channel-first = Najprv opusti hlasový kanál
core-call-already-call = Už si v hovore
core-call-no-incoming-call-accept = Žiadny prichádzajúci hovor na prijatie
core-call-no-call = Žiadny hovor
core-call-they-cannot-receive-video = Nemôžu prijímať video
core-call-their-vector-cannot-play = Vector druhej strany nevie prehrať tvoje video. Novšia verzia to dokáže.
core-call-screen-recording-off-vector = Nahrávanie obrazovky je pre Vector vypnuté v Nastaveniach systému

core-voice-not-call = Nie si v tomto hovore
core-voice-unavailable = Hlas nie je dostupný: { $error }
core-voice-end-call-first = Najprv ukonči svoj hovor
core-voice-channel = Toto nie je hlasový kanál
core-voice-channel-key-hasn-arrived = Kľúč tohto kanála ešte neprišiel
core-voice-connect-channel = K tomuto kanálu sa nemôžeš pripojiť
core-voice-share-video-channel = V tomto kanáli nemôžeš zdieľať video
core-voice-not-in-that-call = Nie si v tom hovore
core-voice-moderator-muted-call = Moderátor ťa v tomto hovore stlmil
core-voice-moderator-deafened-call = Moderátor ťa v tomto hovore ohlušil
core-voice-video-ready-call-yet = Video v tomto hovore ešte nie je pripravené
core-voice-they-share-video-here = Tu nemôžu zdieľať video
core-voice-no-such-channel = Taký kanál neexistuje

core-preset-one-message = { $count ->
    [one] { $count } zásah
    [few] { $count } zásahy
    [many] { $count } zásahu
   *[other] { $count } zásahov
} v jednej správe
core-preset-window = { $count ->
    [one] { $count } zásah
    [few] { $count } zásahy
    [many] { $count } zásahu
   *[other] { $count } zásahov
} v okne
core-preset-trips = Spustí sa pri { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } slovo
    [few] { $count } slová
    [many] { $count } slova
   *[other] { $count } slov
} v zozname, zhoduje sa celé slovo, pokiaľ ho neobalíš znakmi *.
core-preset-link-domains = Domény odkazov
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } doména
    [few] { $count } domény
    [many] { $count } domény
   *[other] { $count } domén
} zablokovaných, vrátane subdomén.
core-preset-same-message-repeated = Opakovaná rovnaká správa
core-preset-one-account-posting-same = Jeden účet posiela stále to isté v priebehu { $minutes ->
    [one] { $minutes } minúty
    [few] { $minutes } minút
    [many] { $minutes } minúty
   *[other] { $minutes } minút
}. Veľkosť písmen, interpunkcia a číslice sa ignorujú, takže ich zmena nepomôže.
core-preset-one-account-posting-the-same-thing = Jeden účet posiela stále to isté. Veľkosť písmen, interpunkcia a číslice sa ignorujú, takže ich zmena nepomôže.
core-preset-posting-too-fast = Príliš rýchle písanie
core-preset-one-account-messages-counted = Správy jedného účtu sa počítajú v ľubovoľnom úseku { $seconds ->
    [one] { $seconds } sekundy
    [few] { $seconds } sekúnd
    [many] { $seconds } sekundy
   *[other] { $seconds } sekúnd
}, nech hovoria čokoľvek.
core-preset-mass-tagging = Hromadné označovanie
core-preset-how-many-distinct-people = Koľko RÔZNYCH ľudí správa spomína. Opakované označenie tej istej osoby sa počíta raz.
core-preset-many-accounts-one-line = Veľa účtov, jeden riadok
core-preset-more-separate-accounts-posting = { $count } alebo viac samostatných účtov posiela rovnaký riadok v rovnakom čase. Tvar nájazdu.
core-preset-join-flood = Záplava pripojení
core-preset-more-joins-within-minutes = { $count } alebo viac pripojení v priebehu { $minutes ->
    [one] { $minutes } minúty
    [few] { $minutes } minút
    [many] { $minutes } minúty
   *[other] { $minutes } minút
}.
core-preset-new-account = Nový účet
core-preset-joined-less-than-hours = Pripojený pred menej ako { $hours ->
    [one] { $hours } hodinou
    [few] { $hours } hodinami
    [many] { $hours } hodinami
   *[other] { $hours } hodinami
}.
core-preset-barely-posted = Takmer nepísal
core-preset-posted-most = Odoslané najviac { $count ->
    [one] { $count } správa
    [few] { $count } správy
    [many] { $count } správy
   *[other] { $count } správ
}.
core-preset-someone-posts-word-from = Niekto napíše slovo z tvojho zoznamu.
core-preset-words-catch = Slová na zachytenie
core-preset-one-per-line-use = Jedno na riadok. Použi *slovo*, aby sa našlo aj vnútri dlhších slov.
core-preset-someone-posts-link-domain = Niekto pošle odkaz na doménu z tvojho zoznamu.
core-preset-domains-block = Domény na zablokovanie
core-preset-one-per-line-matches = Jedna na riadok. Zhoduje sa doména aj jej subdomény.
core-preset-one-account-posting-same-thing-over-over = Jeden účet posiela stále to isté v priebehu pol hodiny. Veľkosť písmen, interpunkcia a číslice sa ignorujú, takže ich zmena nepomôže.
core-preset-one-message-naming-crowd = Jedna správa označuje celý dav. Počíta sa rôznych ľudí, takže dvadsať označení jednej osoby je jedna osoba — otravné, ale nie nájazd.
core-preset-one-account-posting-faster = Jeden účet píše rýchlejšie, než človek rozumne vie písať, nech hovorí čokoľvek. Zachytí spamera, ktorý mení text práve toľko, aby vyzeral zakaždým inak.
core-preset-over-how-many-seconds = Počas koľkých sekúnd
core-preset-span-counts-within-10 = Úsek, v ktorom sa počíta. 10 zachytí nárazový výpadok; 60 trvalú záplavu.
core-preset-separate-accounts-posting-same = Samostatné účty posielajú rovnaký riadok v rovnakom čase. Tvar nájazdu.
core-preset-vector-defaults = Predvolené z Vectora
core-preset-raid-detection-running-here = Detekcia nájazdov, ktorá tu už beží. Otvor ju a prečítaj si každé pravidlo alebo si ulož vlastnú verziu.
core-preset-swarm-fresh-accounts-posting = Húf čerstvých účtov posiela jeden riadok
core-preset-built-anti-raid-policy = Vstavaná politika proti nájazdom: odhaľuje nájazdy proaktívne a upozorní ťa zoznamom podozrivých na rýchle vybavenie.
core-preset-what-these-rules-do = Čo tieto pravidlá robia
core-preset-every-rule-runs-here = Každé pravidlo, ktoré tu beží, v poradí.
core-preset-how-much-takes-trip = Koľko treba na spustenie pravidla a ako istý je výsledok.
core-preset-scam-links = Podvodné odkazy
core-preset-blocks-link-shorteners-redirectors = Blokuje skracovače odkazov a presmerovania, za ktorými sa podvody skrývajú.
core-preset-claim-airdrop-bit-ly = Získaj svoj airdrop na bit.ly/…
core-preset-only-catches-shorteners-bundled = Zachytí iba skracovače zo zabudovaného zoznamu a každú doménu, ktorú pridáš.
core-preset-also-block-these-domains = Blokovať aj tieto domény
core-preset-one-per-line-bundled = Jedna na riadok. Zabudovaný zoznam skracovačov je vždy zahrnutý.
core-preset-never-flag-these-domains = Nikdy neoznačovať tieto domény
core-preset-own-links-docs-anything = Tvoje vlastné odkazy, dokumenty, čokoľvek, čomu veríš.
core-preset-no-spam = Žiadny spam
core-preset-same-message-over-over = Stále tá istá správa, z jedného účtu alebo z mnohých.
core-preset-same-pitch-twelve-times = Rovnaká ponuka, dvanásťkrát
core-preset-counts-shapes-not-words = Počíta tvary, nie slová: zmena veľkosti písmen, interpunkcie alebo číslic spamerovi nepomôže.
core-preset-word-filter = Filter slov
core-preset-any-list-words-choose = Ľubovoľný zoznam slov, ktoré si vyberieš, s výnimkami pre jednotlivé kanály.
core-preset-spoilers-slurs-scam-phrase = Spoilery, nadávky alebo podvodná fráza
core-preset-whole-words-default-filtering = Predvolene celé slová, takže filtrovanie „art“ nechá „start“ na pokoji.
core-preset-allowed-these-channels = Povolené v týchto kanáloch
core-preset-filter-ignores-these-channels = Filter tieto kanály úplne ignoruje.
core-preset-mass-tagging-name = Hromadné označovanie
core-preset-one-message-names-crowd = Jedna správa, ktorá označuje dav, nie osobu.
core-preset-post-tagging-twelve-people = Príspevok označujúci dvanásť ľudí naraz
core-preset-counts-distinct-people-per = Počíta rôznych ľudí na správu: dvadsať označení jednej osoby sa počíta ako jedna, lebo ňou aj je.
core-preset-announcement-channels-where-tagging = Oznamovacie kanály, kde je označovanie všetkých zmyslom.
core-preset-rate-limit = Limit rýchlosti
core-preset-too-many-messages-too = Príliš veľa správ príliš rýchlo z jedného účtu, nech hovoria čokoľvek.
core-preset-twelve-messages-ten-seconds = Dvanásť správ za desať sekúnd
core-preset-counts-messages-not-content = Počíta správy, nie obsah: rýchly pisateľ v rušnom kanáli ho môže spustiť, preto si pred zapnutím pozri náhľad.
core-preset-start-from-scratch = Začať od nuly
core-preset-empty-policy-name-add = Prázdna politika. Pomenuj ju, pridaj pravidlá, ktoré chceš, a pred spustením si pozri náhľad.
core-preset-whatever-community-actually-needs = Čokoľvek, čo táto komunita naozaj potrebuje
core-preset-policy-no-rules-catches = Politika bez pravidiel nezachytí nič a náhľad ti to povie.
core-preset-policy-name = Názov politiky
core-preset-what-will-see-list = Čo uvidíš v zozname.
core-preset-add-many-like-any = Pridaj, koľko chceš. Ktorékoľvek z nich môže odsúdiť samo.
core-preset-these-channels-ignored-entirely = Tieto kanály sa úplne ignorujú.
core-preset-new-policy = Nová politika
core-preset-words = Slová
core-preset-patterns = Vzory
core-preset-rules = Pravidlá
core-preset-expressions = { $count ->
    [one] { $count } výraz
    [few] { $count } výrazy
    [many] { $count } výrazu
   *[other] { $count } výrazov
} sa porovnáva s každou správou.
core-preset-hits = { $count ->
    [one] { $count } zásah
    [few] { $count } zásahy
    [many] { $count } zásahu
   *[other] { $count } zásahov
}
core-preset-then = { $first }, potom { $next }

core-policy-posted-same-message-other = Poslal rovnakú správu ako { $count ->
    [one] { $count } ďalší člen
    [few] { $count } ďalší členovia
    [many] { $count } ďalšieho člena
   *[other] { $count } ďalších členov
} — „{ $quoted }“
core-policy-joined-burst = Pripojil sa v dávke { $count }
core-policy-barely-posted = Takmer nepísal
core-policy-repeated-one-message-times = Zopakoval jednu správu { $count ->
    [one] raz
    [few] { $count }-krát
    [many] { $count }-krát
   *[other] { $count }-krát
}
core-policy-posted-flagged-link = Poslal { $count ->
    [one] { $count } označený odkaz
    [few] { $count } označené odkazy
    [many] { $count } označeného odkazu
   *[other] { $count } označených odkazov
}
core-policy-posted-flagged-link-s = Poslal { $count ->
    [one] { $count } označený odkaz
    [few] { $count } označené odkazy
    [many] { $count } označeného odkazu
   *[other] { $count } označených odkazov
}: { $domains }
core-policy-used-time = Použil { $name } { $count ->
    [one] (raz)
    [few] ({ $count }-krát)
    [many] ({ $count }-krát)
   *[other] ({ $count }-krát)
}
core-policy-matched-rule = Zhodlo sa s pravidlom { $rule }
core-policy-long-standing-member = Dlhoročný člen
core-policy-sent-messages = Poslal { $count ->
    [one] { $count } správu
    [few] { $count } správy
    [many] { $count } správy
   *[other] { $count } správ
} za { $seconds } s

core-raid-community-owner = Vlastník komunity
core-raid-holds-role = Má rolu
core-raid-posted-same-message-other = Poslal rovnakú správu ako { $count ->
    [one] { $count } ďalší člen
    [few] { $count } ďalší členovia
    [many] { $count } ďalšieho člena
   *[other] { $count } ďalších členov
}
core-raid-joined-last-24h = Pripojil sa za posledných 24 h
core-raid-never-posted = Nikdy nepísal
core-raid-only-message = Iba { $count ->
    [one] { $count } správa
    [few] { $count } správy
    [many] { $count } správy
   *[other] { $count } správ
}
core-raid-repeats-one-message = Opakuje jednu správu
core-raid-long-standing-active-member = Dlhoročný, aktívny člen
core-raid-varied-conversation-history = Pestrá história konverzácií

core-community-svg-supported-community-icons = SVG nie je podporované pre ikony ani bannery komunít
core-community-relay-stopped-answering = Relé prestalo odpovedať
core-community-still-connecting-wait-moment = { $network } sa stále pripája. Chvíľu počkaj a skús to znova.
core-community-none-community-relays-reachable = Žiadne relé tejto komunity nie je dostupné cez { $network }.
core-community-no-relay-accepted-event = Žiadne relé udalosť neprijalo
core-community-no-relay-accepted-the-event-within = Žiadne relé neprijalo udalosť do { $seconds } s
core-community-only-community-staff-hold = Zapisovací kľúč tejto komunity majú iba členovia tímu komunity; požiadaj správcu, aby ti povýšenie poslal znova
core-community-already-invite-link-labeled = Už máš pozývací odkaz s označením „{ $label }“. Vyber iné označenie.
core-community-needs-permission = { $action } vyžaduje oprávnenie { $permission }
core-community-category-needs-name = Kategória potrebuje názov
core-community-holds-most-categories = Komunita môže mať najviac { $max } kategórií
core-community-no-room-another-category = Nie je miesto pre ďalšiu kategóriu
core-community-no-room-between-those = Medzi týmito kategóriami nie je miesto
core-community-no-room-between-those-channels = Medzi týmito kanálmi nie je miesto
core-community-category-sets-own-permissions = Táto kategória má vlastné oprávnenia, takže kanál v nej nad nimi preberá Spravovať roly
core-community-duplicate-private-channel-read = Nemôžeš duplikovať súkromný kanál, ktorý nemôžeš čítať
core-community-channel-permissions-set-above = Tento kanál má oprávnenia nastavené nad tvojimi rolami, takže ho môže duplikovať iba niekto nad tebou
core-community-channel-made-but-not = Kanál bol vytvorený, ale nie všetko sa naň skopírovalo: { $error }
core-community-no-room-order-these = Nie je miesto na usporiadanie týchto
core-community-making-channel-private-needs = Na to, aby bol kanál súkromný, musí komunita používať nové roly
core-community-only-edit-private-channel = Upraviť môžeš iba súkromný kanál, ktorý môžeš čítať
core-community-turn-view-channel-back = Pred zverejnením tohto kanála znova zapni všetkým „Zobraziť kanál“
core-community-channel-public-every-member = Kanál je verejný: každý člen ho už číta
core-community-channel-is-public-every-member-already = Kanál je verejný — každý člen ho už číta
core-community-not-authorized-manage-channel = Nemáš oprávnenie spravovať prístup k tomuto kanálu
core-community-channel-no-permission-less = Kanál nemá prístupovú rolu bez oprávnení, ktorú by bolo možné udeliť
core-community-channel-public-there-no = Kanál je verejný — nie je čo odobrať
core-community-owner-supreme-cannot-removed = Vlastník je najvyšší a nedá sa odstrániť
core-community-channel-access-role-not = Prístupová rola tohto kanála sa ešte nezložila — skús to znova, keď ju poskytne riadiaca rovina
core-community-we-hold-no-key = Pre tento kanál nemáme kľúč, takže ho nemôžeme vymeniť
core-community-roster-read-whole-no = Zoznam sa nepodarilo prečítať celý, takže zatiaľ nebol vymenený žiadny kanál
core-community-the-roster-couldn-t-be-read = Zoznam sa nepodarilo prečítať celý, takže zatiaľ nebol vymenený žiadny kanál; skúsi sa to pri ďalšom sledovaní
core-community-too-many-invite-links = Príliš veľa pozývacích odkazov na synchronizáciu: najprv niektoré zruš alebo ich nechaj vypršať
core-community-private-channel-key-not = Kľúč tohto súkromného kanála ešte neprišiel
core-community-copy-invite-list-read = Kópiu tvojho zoznamu pozvánok sa nepodarilo prečítať, preto sa neprepisuje: { $error }
core-community-channel-pins-sealed-under = Pripnuté správy tohto kanála sú zapečatené kľúčom, ktorý nemáš; pripnutím by sa vymazali
core-community-channel-already-holds-pins = Tento kanál už obsahuje { $max } pripnutých správ; najprv jednu odopni
core-dm-already-holds-pins = V tomto chate je už maximálny počet pripnutých správ ({ $max }). Najprv niektorú odopni.
core-community-message-not-found-device = Správa sa v histórii tohto zariadenia nenašla
core-community-message-wrap-no-longer = Obal správy už relé tejto komunity neposkytujú
core-community-message-from-key-epoch = Táto správa je z epochy kľúča, ktorú toto zariadenie už nemá
core-community-message-seal-form-cannot = Pečaťovú formu tejto správy nemožno pripnúť
core-community-message-proof-did-not = Dôkaz tejto správy sa nepodarilo overiť
core-community-message-from-root-epoch = Táto správa je z koreňovej epochy, ktorú toto zariadenie už nemá
core-community-no-invite-list-found = Nenašiel sa zoznam pozvánok, z ktorého by sa dalo zrušiť
core-community-control-plane-read-whole = Riadiacu rovinu sa nepodarilo prečítať celú
core-community-invite-expired = Táto pozvánka vypršala
core-community-invite-link-been-revoked = Tento pozývací odkaz bol zrušený
core-community-invite-bundle-not-found = Balík pozvánky sa na relé nenašiel
core-community-timed-out-here-until = Máš tu dočasné umlčanie do { $time }
core-community-not-authorized-kick-member = Nemáš oprávnenie vyhodiť tohto člena
core-community-only-time-out-members = Dočasne umlčať môžeš iba členov pod sebou, s oprávnením Dočasne umlčať členov
core-community-nickname-hold-line-breaks = Prezývka nemôže obsahovať zalomenia riadkov ani riadiace znaky
core-community-nickname-most-characters = Prezývka môže mať najviac { $max } znakov
core-community-change-nickname-here = Tu si nemôžeš zmeniť prezývku
core-community-only-change-nicknames-members = Prezývky môžeš meniť iba členom pod sebou, s oprávnením Spravovať prezývky
core-community-do-not-outrank-member = Nemáš vyššie postavenie ako tento člen
core-community-rescuing-stranded-members-requires = Záchrana uviaznutých členov vyžaduje oprávnenie na výmenu kľúčov (vlastník alebo BAN)
core-community-rescue-requires-split-community = Záchrana vyžaduje rozdelenú komunitu (bez držaného kontrolného kľúča)
core-community-dissolved-accepts-no-new = Táto komunita je zrušená — neprijíma nové moderátorské akcie
core-community-hide-message-channel = Túto správu v tomto kanáli nemôžeš skryť
core-community-hide-system-channel = V tomto kanáli nemôžeš skrývať systémové správy
core-community-only-owner-dissolve-community = Komunitu môže zrušiť iba vlastník
core-community-been-dissolved-cannot-founded = Táto komunita bola zrušená; nedá sa založiť znova
core-community-founding-requires-ban-permission = Opätovné založenie vyžaduje oprávnenie BAN a vyššie postavenie ako každý odstránený člen
core-community-control-plane-too-deep = Riadiaca rovina komunity je teraz príliš hlboká na úplné prečítanie; opätovné založenie sa zastavilo, aby nikto z členov nezostal pozadu.
core-community-do-member = Toto s týmto členom nemôžeš urobiť
core-community-move-them-voice-channel = Presuň ho do hlasového kanála
core-community-banned-from-community = Máš ban v tejto komunite
core-community-fragment-would-not-open = Fragment sa nepodarilo otvoriť a môže to byť najnovšia kópia — zápis sa odmieta
core-community-no-relay-we-write = Žiadne relé, na ktoré zapisujeme, neodpovedalo na čítanie
core-community-hold-fragments-refusing-rewrite = Máme { $count } z { $total } fragmentov — odmietame prepísať sadu, ktorú sme úplne neprečítali
core-community-tombstone-published-but-relays = Náhrobný záznam bol zverejnený, ale nie je na relé
core-community-admin-rights-synced-device = Tvoje správcovské práva zatiaľ nie sú v tomto zariadení synchronizované — znova otvor komunitu a skús to znova
core-community-founded-mid-action-epoch = Komunita sa počas akcie založila znova (epocha { $old } -> { $new }); skús to znova
core-community-hold-community-staff-write = Nemáš zapisovací kľúč tímu tejto komunity, takže zatiaľ nemôžeš povyšovať do tímu
core-community-held-staff-write-key = Držaný zapisovací kľúč tímu tejto komunity je poškodený; pred povýšením synchronizuj znova
core-community-only-community-owner-grant = @admin môže udeliť iba vlastník komunity
core-community-only-community-owner-revoke = @admin môže odobrať iba vlastník komunity
core-community-managing-roles-needs-manage = Správa rolí vyžaduje oprávnenie Spravovať roly
core-community-role-current-state-could = Aktuálny stav tejto roly sa nepodarilo načítať; skús to znova, keď relé poskytnú riadiacu rovinu
core-community-holds-most-roles = Komunita môže mať najviac { $max } rolí
core-community-there-no-room-beneath = Pod tvojou rolou nie je miesto pre novú; najprv zmeň poradie rolí
core-community-give-role-permissions-hold = Nemôžeš dať roli oprávnenia, ktoré nemáš
core-community-only-edit-roles-beneath = Upravovať môžeš iba roly pod svojou
core-community-role-channel-changed-once = Kanál roly sa po jej vytvorení nedá zmeniť
core-community-move-permissions-hold = Nemôžeš presunúť „{ $role }“: má oprávnenia, ktoré nemáš
core-community-still-uses-legacy-roster = Táto komunita stále používa starý zoznam
core-community-roles-read-try-again = Roly komunity sa nepodarilo prečítať; skús to znova
core-community-no-room-left-bottom = Dole nezostalo miesto; najprv zmeň poradie rolí
core-community-only-move-roles-beneath = Presúvať môžeš iba roly pod svojou, na miesto pod svojou
core-community-no-room-between-those-roles-move = Medzi týmito rolami nie je miesto; najprv presuň suseda
core-community-moving-there-would-take = Presunutím „{ $role }“ tam by sa rola odobrala členom, ktorým ju nemôžeš dať
core-community-only-delete-roles-beneath = Odstraňovať môžeš iba roly pod svojou
core-community-give-everyone-permissions-hold = Nemôžeš dať všetkým oprávnenia, ktoré nemáš
core-community-only-channel-permissions-set = Pre jednotlivé kanály sa dajú nastaviť iba oprávnenia kanálov
core-community-no-such-channel-category = Taký kanál ani kategória neexistuje
core-community-owner-holds-every-permission = Vlastník má všade všetky oprávnenia
core-community-only-set-permissions-hold = Nastaviť môžeš iba oprávnenia, ktoré máš, pre roly a členov pod sebou
core-community-syncing-swaps-permissions-set = Synchronizácia vymení oprávnenia, ktoré nemôžeš nastaviť; požiadaj niekoho, kto môže
core-community-change-who-see-private = Nemôžeš zmeniť, kto vidí tento súkromný kanál: sám k nemu nemáš prístup.
core-community-device-hold-channel-key = Toto zariadenie nemá kľúč tohto kanála
core-community-active-signer-account = Aktívny podpisovateľ nie je tento účet
core-community-roster-read-whole-no-key-delivered = Zoznam sa nepodarilo prečítať celý; nebol doručený žiadny kľúč
core-community-only-owner-moves-community = Komunitu na nové roly môže presunúť iba vlastník
core-community-already-uses-new-roles = Táto komunita už používa nové roly
core-community-moves-new-roles-most = Komunita sa dá presunúť na nové roly najviac s { $max } kanálmi
core-community-too-many-roles-carry = Príliš veľa rolí na prenesenie
core-community-the-control-plane-couldn-t-be = Riadiacu rovinu sa nepodarilo prečítať celú; nič sa nezmenilo
core-community-member-holds-permissions-their = Tento člen má oprávnenia, ktoré nemáš, takže jeho rozhodnutia sa nedajú zachovať; požiadaj niekoho, kto ich má
core-community-member-decided-more-than = Tento člen rozhodol o viac, než sa zmestí do jedného záznamu; nič sa nezmenilo
core-community-member-earlier-record-being = Skorší záznam tohto člena sa neposkytuje; nič sa nezmenilo, skús to o chvíľu
core-community-only-owner-sets-owner = Roly vlastníka nastavuje iba vlastník
core-community-owner-holds-roles-only = Vlastník má roly iba v nových rolách
core-community-only-change-roles-members = Roly môžeš meniť iba členom pod sebou
core-community-grant-beneath-own-role = Nemôžeš udeliť „{ $role }“: nie je pod tvojou rolou
core-community-remove-beneath-own-role = Nemôžeš odobrať „{ $role }“: nie je pod tvojou rolou
core-community-member-holds-most-roles = Člen môže mať najviac { $max } rolí
core-community-give-opens-access-someone = Nemôžeš dať { $what }: otvára { $channels }, ku ktorým nemáš prístup. Musí to urobiť niekto s prístupom, alebo si najprv získaj prístup.
core-community-member-current-grant-could = Aktuálne pridelenie tohto člena sa nepodarilo načítať; skús to znova, keď relé poskytnú riadiacu rovinu
core-community-editing-banlist-needs-ban = Úprava zoznamu banov vyžaduje oprávnenie BAN
core-community-you-do-not-outrank-a-member = Nemáš vyššie postavenie ako člen, na ktorého sa tento ban vzťahuje
core-community-private-channel-details-sealed = Podrobnosti tohto súkromného kanála sú zapečatené kľúčom, ktorý toto zariadenie nemá
core-community-history-read-full-try = Históriu tejto komunity sa nepodarilo prečítať celú; skús to o chvíľu

core-move-relay-address = { $address } nie je adresa relé
core-move-community-needs-least-one = Komunita potrebuje aspoň jedno relé
core-move-community-lists-most-relays = Komunita môže mať v zozname najviac { $max } relé
core-move-answer = { $relay } neodpovedalo
core-move-account-changed-during-move = Účet sa počas presunu zmenil
core-move-accept-which-concord-community = { $relay } neprijíma { $what }, čo komunita Concord potrebuje, takže sa nič nezmenilo. Odpovedalo: { $error }
core-move-rate-limiting-check-relay = Kontrolu obmedzovalo a relé, ktoré pri zaťažení zahadzuje to, čo prijalo, by pri vyťažení strácalo príspevky tejto komunity.
core-move-said-saved-test-but = { $relay } hlási, že uložilo testovaný { $what }, ale nevracia ho, takže sa nič nezmenilo.{ $load }
core-move-only-reached-over-device = { $relay } je dostupné iba cez { $kind } a toto zariadenie teraz { $kind } nepoužíva, takže sa nedalo skontrolovať a nič sa nezmenilo.
core-move-checking = Kontrolujem { $relay }
core-move-checking-relays = { $count ->
    [one] Kontrolujem { $count } relé
    [few] Kontrolujem { $count } relé
    [many] Kontrolujem { $count } relé
   *[other] Kontrolujem { $count } relé
}
core-move-copying-message-history-far = Kopírujem históriu správ (zatiaľ { $count })
core-move-refused-some-message-history = { $relay } odmietlo časť histórie správ ({ $error })
core-move-catching-up-anything-posted = Dobiehame všetko, čo sa medzitým napísalo
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } históriu kanála
    [few] { $count } histórie kanálov
    [many] { $count } histórie kanálov
   *[other] { $count } histórií kanálov
} sa zo starých relé nepodarilo prečítať celé, takže na nových môžu chýbať niektoré staré príspevky
core-move-reading-community-from-relays = Čítam komunitu z jej relé
core-move-none-relays-could-read = Žiadne z jej relé sa nepodarilo prečítať
core-move-read-end = { $relay } sa nepodarilo prečítať až do konca
core-move-read-whole = Nepodarilo sa to prečítať celé
core-move-community-rules-read-full = Pravidlá tejto komunity sa nepodarilo prečítať celé ({ $error }), takže sa nič nezmenilo.
core-move-parts-community-history-read = { $count ->
    [one] { $count } časť
    [few] { $count } časti
    [many] { $count } časti
   *[other] { $count } častí
} histórie komunity sa zo starých relé nepodarilo prečítať celé
core-move-copying-community-structure = Kopírujem štruktúru komunity
core-move-accept-all-community-events = { $relay } neprijalo všetky udalosti komunity, takže sa nič nezmenilo. Odpovedalo: { $error }
core-move-confirming-holds = Overujem, či ju { $relay } uchováva
core-move-accepted-community-events-but = { $relay } prijalo udalosti komunity, ale nevracia ich všetky, takže sa nič nezmenilo.
core-move-announcing-move = Oznamujem presun
core-move-community-no-longer-held = Táto komunita už nie je uchovávaná
core-move-community-relays-changed-while = Relé komunity sa počas tohto presunu zmenili, takže sa nič neoznámilo; skús to znova
core-move-none-current-relays-took = Žiadne zo súčasných relé oznámenie neprijalo, takže členovia sa o presune nemohli dozvedieť a nič sa nezmenilo ({ $error })
core-move-take-announcement = { $relay } oznámenie neprijalo ({ $error })
core-move-updating-community-list = Aktualizujem tvoj zoznam komunít

core-channel-join-calls-channel = V tomto kanáli sa nemôžeš pripájať k hovorom
core-channel-only-channel-writers-post = Sem môžu písať iba autori tohto kanála

core-crypto-account-changed-before-write = Účet sa pred týmto zápisom zmenil; jeho kľúč už nie je odomknutý
core-crypto-decryption-failed-wrong-key = Dešifrovanie zlyhalo (nesprávny kľúč alebo poškodené dáta)
core-crypto-account-key-derivation-from = Odvodenie kľúča tohto účtu pochádza z novšej verzie Vectora; na odomknutie ho aktualizuj
core-crypto-account-key-derivation-record = Záznam odvodenia kľúča tohto účtu je poškodený
core-crypto-account-encryption-changed-while = Šifrovanie tohto účtu sa počas odomykania zmenilo; zadaj PIN znova
core-crypto-incorrect-password = Nesprávne heslo
core-crypto-encryption-failed = Šifrovanie zlyhalo: { $error }
core-crypto-file-too-large-encrypt = Súbor je príliš veľký na zašifrovanie ako jedna príloha (nad 64 GiB)
core-crypto-refusing-download-name-outside = Odmieta sa názov sťahovaného súboru mimo priečinka sťahovania
core-crypto-file-changed-while-being = Súbor sa počas odosielania zmenil. Ak ho chceš odoslať, pripoj ho znova.

core-delete-account-changed-before-deletion = Účet sa zmenil skôr, než sa odstránenie podpísalo

core-emoji-pack-not-found-any = Balík sa na žiadnom relé nenašiel
core-emoji-equip-most-packs-remove = Môžeš mať aktívnych najviac { $max } balíkov. Na pridanie ďalšieho jeden odstráň.
core-emoji-pack-hold-most-emojis = Balík môže obsahovať najviac { $max } emoji.
core-emoji-cannot-delete-pack-own = Nemôžeš odstrániť balík, ktorý nevlastníš
core-emoji-account-swapped-during-reorder = Účet sa počas zmeny poradia prepol — prerušené

core-send-too-large-send-once = Príliš veľké na odoslanie: { $size } po zašifrovaní, relé prijímajú najviac 64 KB
core-send-read-file = Súbor sa nepodarilo prečítať: { $error }
core-send-upload-failed = Nahrávanie zlyhalo:
core-send-upload-failed-error = Nahrávanie zlyhalo: { $error }
core-send-no-relay-accepted-message = Žiadne relé správu neprijalo.
core-send-failed-send-dm-after = Priamu správu sa nepodarilo odoslať ani po { $max } pokusoch (žiadne relé neprijalo gift-wrap)
core-send-invalid-npub = Neplatný npub: { $error }

core-i2p-service-port-i2p-sam = Služba na porte { $port } nie je most I2P SAM.
core-i2p-sam-port = SAM { $version } na porte { $port }
core-i2p-not-answering = Neodpovedá
core-i2p-building = Buduje sa… { $seconds } s
core-i2p-off-i2p-only = Vypnuté (Len I2P)
core-i2p-no-outproxy-answering = Žiadna outproxy neodpovedá
core-i2p-through = Cez { $name }
core-i2p-not-used-yet = Zatiaľ nepoužité
core-i2p-reach-i2p-router-127 = Tvoj router I2P na 127.0.0.1:{ $port } sa nedá kontaktovať.
core-i2p-router-open-session = Tvoj router nedokázal otvoriť reláciu: { $error }
core-i2p-lost-i2p-session-reconnecting = Relácia I2P sa stratila. Pripájam sa znova.
core-i2p-refused-port = Odmietnutý port { $port } ({ $code })
core-i2p-busy = Zaneprázdnený ({ $code })
core-i2p-router-closed-session = Router zatvoril reláciu
core-i2p-router-closed-connection = Router zatvoril spojenie
core-i2p-no-router-answered-port = Na porte { $port } neodpovedal žiadny router
core-i2p-found-router-sam = Router nájdený. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Na tomto porte neodpovedal žiadny router.
core-i2p-port-sam-bridge = Tento port nie je most SAM.
core-i2p-router-asks-sam-username = Tvoj router žiada meno a heslo pre SAM.
core-i2p-router-turned-down-sam = Tvoj router odmietol meno alebo heslo pre SAM.
core-i2p-router-sam-too-old = SAM tvojho routera je príliš starý. Vector potrebuje 3.2 alebo novší.
core-i2p-router-speaks-sam-vector = Tvoj router hovorí SAM { $version }. Vector potrebuje 3.2 alebo novší.
core-i2p-looking = Hľadám…
core-i2p-tunnels = Tunely
core-i2p-ready = Pripravené
core-i2p-waiting = Čakám…

core-image-svg-images-supported-use = Obrázky SVG nie sú podporované; použi PNG, JPEG, GIF alebo WebP
core-image-not-image-vector-read = Nie je to obrázok, ktorý Vector vie prečítať (PNG, JPEG, GIF alebo WebP)
core-image-read-strip-metadata = Tento { $format } sa nepodarilo prečítať, aby sa odstránili metadáta
core-image-x-too-many-pixels = Tento obrázok má { $width }x{ $height }: príliš veľa pixelov na opätovné zakódovanie
core-image-brought-under-kb = Tento obrázok sa nedá zmenšiť pod { $size } KB
core-image-gif-declares-x-canvas = Tento GIF deklaruje plátno { $width }x{ $height }; najviac 4096x4096

core-inbox-i2p-only-their-inbox = Je zapnuté Len I2P, takže ich doručovacie relé sú vypnuté.
core-inbox-their-inbox-relays-only = Ich doručovacie relé sú dostupné iba cez { $network }.
core-inbox-none-their-inbox-relays = Žiadne z ich doručovacích relé nie je v tejto sieti dostupné.
core-inbox-i2p-only-vector-find = Je zapnuté Len I2P, takže Vector nenájde ich doručovacie relé.
core-inbox-vector-find-their-inbox = Vector v tejto sieti nenájde ich doručovacie relé.

core-app-dms-no-per-message = Priame správy nemajú expiráciu jednotlivých správ
core-app-only-own-author-withdraw = Reakciu môže stiahnuť iba jej autor
core-app-empty-image-file = Prázdny obrázkový súbor
core-app-no-blossom-servers-configured = Nie sú nastavené žiadne servery Blossom
core-app-not-vector-invite-link = Nie je to pozývací odkaz Vector
core-app-community-been-dissolved-invite = Táto komunita bola zrušená — pozvánka bola odstránená
core-app-npub-hex-pubkey = { $bot } nie je npub ani hex verejný kľúč
core-app-empty-file = Prázdny súbor
core-app-community-been-dissolved = Táto komunita bola zrušená
core-app-reacted-message-not-found = Správa, na ktorú sa reagovalo, sa nenašla
core-app-message-not-found-already = Správa sa nenašla (už odstránená?)
core-app-no-such-channel-community = V tejto komunite taký kanál neexistuje
core-app-private-channel-no-key = Tento súkromný kanál zatiaľ nemá kľúč (čaká sa na doručenie nového kľúča)
core-app-moderation-tools-require-concord = Nástroje moderovania vyžadujú komunitu Concord v2
core-app-policies-require-concord-v2 = Politiky vyžadujú komunitu Concord v2
core-app-policy-exceeds-maximum-document = Politika presahuje maximálnu veľkosť dokumentu
core-app-none-relays-answered = Žiadne z tvojich relé neodpovedalo
core-app-founding-requires-concord-v2 = Opätovné založenie vyžaduje komunitu Concord v2
core-app-kicking-requires-concord-v2 = Vyhodenie vyžaduje komunitu Concord v2
core-app-pins-only-available-concord = Pripnuté správy sú dostupné iba v komunitách Concord v2
core-app-message-not-pinned = Táto správa nie je pripnutá
core-app-pin-carries-no-attachment = Toto pripnutie neobsahuje prílohu
core-app-roles-need-concord-v2 = Roly vyžadujú komunitu Concord v2
core-app-new-roles-channel-access = V nových rolách sa prístup ku kanálu nastavuje na kanáli
core-app-needs-concord-v2-community = Toto vyžaduje komunitu Concord v2
core-app-rescuing-requires-concord-v2 = Záchrana vyžaduje komunitu Concord v2
core-app-community-image-url-refused = Adresa obrázka komunity bola odmietnutá: { $error }
core-app-community-image-too-large = Obrázok komunity je príliš veľký
core-app-community-image-failed-integrity = Obrázok komunity neprešiel kontrolou integrity
core-app-relay-address = { $relay } nie je adresa relé
core-app-voice-relay-https-address = { $relay }: hlasové relé je adresa https://
core-app-most-voice-relays = Najviac { $max } hlasových relé
core-app-join-leave-messages-go = Správy o pripojení a odchode idú do chatového kanála
core-app-new-members-start-public = Noví členovia začínajú vo verejnom textovom alebo fórovom kanáli
core-app-send-uncompressed-share = { $error }; odošli to nekomprimované, aby sa zdieľalo tak, ako to je
core-app-invalid-nsec = Neplatný nsec: { $error }

core-media-file-changed-while-being = Súbor sa počas presúvania zmenil
core-media-keep-file = Súbor sa nepodarilo ponechať: { $error }

core-net-only-http-urls-allowed = Povolené sú iba adresy HTTP(S)
core-net-private-internal-ip-addresses = Súkromné/interné adresy IP nie sú povolené
core-net-local-hostnames-not-allowed = Lokálne názvy hostiteľov nie sú povolené
core-net-vector-open-local-proxy = Vector nedokázal otvoriť svoj lokálny proxy.
core-net-network-changed = Sieť sa zmenila.

core-embed-not-post-article-video = Nie je to odkaz na príspevok, článok ani video
core-embed-not-found-any-relay = Na žiadnom relé sa nenašlo
core-embed-repost-say-what-reposted = Tento repost neuvádza, čo zdieľa
core-embed-reposted-post-wasn-found = Zdieľaný príspevok sa nenašiel
core-embed-unsupported-nostr-event-kind = Nepodporovaná udalosť Nostr (typ { $kind })

core-notify-sent-message = Poslal správu
core-notify-sent-you-a-message = Poslal ti správu
core-notify-new-message = Nová správa
core-notify-received-message = Dostal si správu

core-pins-pin-up-chats-unpin = Môžeš pripnúť najviac { $max } chatov — najprv jeden odopni
core-pins-chat-not-pinned = Tento chat nie je pripnutý

core-profile-relays-one-vector-read = Tvoj profil na relé nie je v podobe, ktorú Vector vie prečítať, takže zostal tak, ako je
core-profile-find-profile-relays = Tvoj profil sa na tvojich relé nepodarilo nájsť
core-profile-read-profile-from-relays = Tvoj profil sa z tvojich relé nepodarilo prečítať

core-rail-arranged-newer-version-vector = Tento panel usporiadala novšia verzia Vectora
core-rail-holds-most-folders = Panel môže obsahovať najviac { $max } priečinkov
core-rail-no-such-folder = Taký priečinok neexistuje
core-rail-no-such-row = Taký riadok neexistuje
core-rail-no-such-community = Taká komunita neexistuje

core-download-file-exceeds-maximum-download = Súbor presahuje maximálnu veľkosť sťahovania
core-download-cancelled = Sťahovanie zrušené
core-download-failed-prepare-download = Sťahovanie sa nepodarilo pripraviť
core-download-failed-save-download = Stiahnutý súbor sa nepodarilo uložiť

core-expiry-message-already-expired = Platnosť tejto správy už vypršala

core-signer-network-changed-try-again = Sieť sa zmenila. Skús to znova.
core-signer-connected-yet = Tvoj podpisovateľ ešte nie je pripojený.
core-signer-invalid-bunker-url = Neplatná adresa bunkra: { $error }

core-start-pinned = Toto sa nedá pripnúť
core-start-pins-were-arranged-newer = Tvoje pripnuté položky usporiadala novšia verzia Vectora; na ich zmenu aktualizuj
core-start-holds-up-pins = Úvodné menu pojme najviac { $max } pripnutých položiek

core-sync-archive-full-chats = Archív je plný ({ $max } chatov)
core-sync-still-syncing-settings-try = Tvoje nastavenia sa ešte synchronizujú, skús to o chvíľu
core-sync-list-full-would-no = Tento zoznam je plný: už by sa nezmestil do jednej udalosti

core-tor-exit-timed-out-reaching = Výstupný uzol Tor vypršal pri pripájaní k tomuto serveru.
core-tor-timed-out-building-path = Tor vypršal pri budovaní cesty. Skús to znova.
core-tor-server-refused-connection-from = Tento server odmietol spojenie z Toru.
core-tor-no-tor-exit-allows = Žiadny výstupný uzol Tor nepovoľuje tento port.
core-tor-exit-find-server = Výstupný uzol Tor nenašiel tento server.
core-tor-exit-reach-server = Výstupný uzol Tor sa nedokázal pripojiť k tomuto serveru.
core-tor-server-closed-connection = Tento server zatvoril spojenie.
core-tor-relays-busy-try-again = Relé Tor sú zaneprázdnené. Skús to znova.
core-tor-onion-service-found = Táto služba onion sa nenašla.
core-tor-onion-service-online-right = Táto služba onion teraz nie je online.
core-tor-reach-onion-service = K tejto službe onion sa nepodarilo pripojiť.
core-tor-onion-service-answered-incorrectly = Táto služba onion odpovedala nesprávne.
core-tor-onion-service-needs-key = Táto služba onion potrebuje kľúč, ktorý Vector nemá.
core-tor-onion-address-valid = Táto adresa onion nie je platná.
core-tor-reach-server = Tor sa k tomuto serveru nedokázal pripojiť.
core-tor-needs-data-directories = Tor potrebuje svoje dátové adresáre.
core-tor-timed-out-after = Tor vypršal po { $seconds } s.
core-tor-closed-connection = Tor zatvoril spojenie.
core-tor-program-port-tor = Program na tomto porte nie je Tor.
core-tor-refused-vector-connection = Tor odmietol spojenie od Vectora.
core-tor-answered-incorrectly = Tor odpovedal nesprávne.
core-tor-exit-policy-refused-connection = Politika výstupu Toru odmietla toto spojenie.
core-tor-exit-reach-server-network = Výstupný uzol Tor sa nedokázal pripojiť k sieti tohto servera.
core-tor-onion-service-descriptor-invalid = Deskriptor tejto služby onion je neplatný.
core-tor-waiting-tor-port-open = Čakám na Tor na porte { $port }. Otvor Tor Browser alebo spusti tor.
core-tor-waiting-tor-open-tor = Čakám na Tor. Otvor Tor Browser alebo spusti tor.
core-tor-vector-built-without-tor = Vector bol zostavený bez funkcie `tor`.
core-tor-install-via-brew-install = Nainštaluj cez `brew install obfs4proxy`.
core-tor-install-via-apt-install = Nainštaluj cez `apt install obfs4proxy` (alebo správcu balíkov svojej distribúcie).
core-tor-download-obfs4proxy-exe-from = Stiahni `obfs4proxy.exe` z torproject.org a pridaj ho do PATH.
core-tor-obfs4-supported-android-yet = Obfs4 zatiaľ nie je na Androide podporované.
core-tor-install-obfs4proxy-platform-add = Nainštaluj `obfs4proxy` pre svoju platformu a pridaj ho do PATH.
core-tor-obfs4-bridges-configured-but = Mosty obfs4 sú nastavené, ale `obfs4proxy` (alebo `lyrebird`) sa nenašiel. { $hint }
core-tor-not-running = Tor nebeží

core-transfer-code-look-right-number = Ten kód nevyzerá správne. Je to číslo a tri slová, napríklad 7-orbit-lemon-stage.
core-transfer-one-code-words-check = „{ $word }“ nie je jedno zo slov kódu. Skontroluj pravopis.
core-transfer-account-no-key-device = Tento účet nemá v tomto zariadení kľúč na presun
core-transfer-newer-transfer-replaced-one = Tento prenos nahradil novší prenos
core-transfer-no-transfer-running = Nebeží žiadny prenos
core-transfer-codes-match-check-code = Kódy sa nezhodovali. Skontroluj kód a skús to znova.
core-transfer-another-device-tried-use = Iné zariadenie sa pokúsilo použiť tento kód, preto sa prenos zastavil. Začni znova s novým kódom.
core-transfer-both-devices-signed-new = Obe zariadenia sú prihlásené. Na novom zariadení vyber na prihlasovacej obrazovke Prihlásiť sa cez iné zariadenie.
core-transfer-neither-device-signed-signed = Žiadne zariadenie nie je prihlásené. Na prihlásenom zariadení otvor Nastavenia a vyber Prihlásiť sa na inom zariadení.
core-transfer-other-device-running-different = Druhé zariadenie používa inú verziu Vectora. Aktualizuj obe a skús to znova.
core-transfer-declined-other-device = Prenos bol odmietnutý na tvojom druhom zariadení.
core-transfer-account-arrive-intact-nothing = Účet nedorazil neporušený, takže sa nič neuložilo. Skús to znova.
core-transfer-number-entered-wrong-too = Číslo bolo zadané nesprávne príliš veľakrát. Začni znova.
core-transfer-something-went-wrong-between = Medzi zariadeniami sa niečo pokazilo. Skús to znova.
core-transfer-both-devices-same-side = Obe zariadenia sú na rovnakej strane prenosu. Jedno musí byť prihlásené a druhé nové.
core-transfer-the-number-was-entered-wrong-too = Číslo bolo na tvojom druhom zariadení zadané nesprávne príliš veľakrát. Začni znova.
core-transfer-other-device-stopped-waiting = Tvoje druhé zariadenie prestalo čakať. Začni znova.
core-transfer-cancelled-other-device = Prenos bol zrušený na tvojom druhom zariadení.
core-transfer-lost-connection-relays-check = Spojenie s relé sa stratilo. Skontroluj pripojenie a či má zariadenie správne hodiny.
core-transfer-nothing-happened-while-transfer = Chvíľu sa nič nedialo, preto sa prenos zastavil. Začni znova, keď budeš pripravený.
core-transfer-code-expired-start-again = Kód vypršal. Začni znova a získaš nový.
core-transfer-reach-relays-check-connection = K relé sa nepodarilo pripojiť. Skontroluj pripojenie a skús to znova.

core-network-valid-server-address = Toto nie je platná adresa servera.
core-network-enter-b32-i2p-address = Zadaj adresu .b32.i2p.
core-network-enter-onion-address = Zadaj adresu .onion.
core-network-addresses-supported-yet = Adresy { $kind } zatiaľ nie sú podporované.
core-network-already-running = Sieť už beží.
core-network-add-up-8-outproxies = Môžeš pridať najviac 8 outproxy.
core-network-enter-name-up-32 = Zadaj názov dlhý najviac 32 znakov.
core-network-enter-b32-i2p-i2p = Zadaj adresu .b32.i2p alebo .i2p.
core-network-outproxy-already-list = Táto outproxy už je v zozname.
core-network-keep-one-outproxy-turn = Nechaj zapnutú jednu outproxy alebo zapni Len I2P.
core-network-save-applies-until-vector = Toto sa nepodarilo uložiť. Platí do reštartu Vectora.
core-network-vector-still-connecting = Vector sa stále pripája.
core-network-still-connecting = { $network } sa stále pripája.
core-network-cant-reach-tor = Tor na 127.0.0.1:{ $port } sa nedá kontaktovať.
core-network-i2p-name-router-address = Tento názov I2P nie je v adresári adries tvojho routera. Použi jeho adresu .b32.i2p.
core-network-i2p-address-online-right = Táto adresa I2P teraz nie je online.
core-network-outproxy-reach-server = Outproxy { $name } sa nedokázala pripojiť k tomuto serveru.
core-network-no-outproxy-here-allows = Žiadna outproxy tu nepovoľuje port { $port }.
core-network-timed-out = Vypršal čas.
core-network-use-wss-ws-i2p = Použi wss://, alebo ws:// pre adresu .i2p či .onion.
core-network-relay-url-must-include = Adresa relé musí obsahovať hostiteľa
core-network-server-only-reachable-over = Tento server je dostupný iba cez { $network }.
core-network-vector-reach-addresses-yet = Vector zatiaľ nevie kontaktovať adresy { $network }.
core-network-i2p-only-server-off = Je zapnuté Len I2P, takže tento server je vypnutý.
core-network-i2p-reach-bare-ip = I2P sa nevie pripojiť na holú adresu IP.
core-network-local-addresses-reachable-over = Lokálne adresy cez I2P nie sú dostupné.
core-network-blocked = Zablokované: { $detail }
core-network-inside = V sieti { $network }
core-network-through-onion-address = Cez jeho adresu onion
core-network-through-i2p-address = Cez jeho adresu I2P
core-network-through-tor = Cez Tor
core-network-through-outproxy = Cez outproxy { $name }
core-network-through-an-outproxy = Cez outproxy
core-network-build-include = Táto zostava nezahŕňa { $network }.
core-network-look-up-i2p-only = V režime Len I2P sa to nedá vyhľadať.
core-network-relay-no-onion-address = Toto relé neuvádza adresu onion.
core-network-relay-no-i2p-address = Toto relé neuvádza adresu I2P.
core-network-relay-onion-address = Toto relé uvádza adresu onion.
core-network-relay-i2p-address = Toto relé uvádza adresu I2P.
core-network-checked-serves = Skontrolované. Slúži pre { $host }.
core-network-address-serve-vector-use = Táto adresa neslúži pre { $host }. Vector ju nepoužije.
core-network-connect-check-address = Pripoj sa k { $network } a skontroluj túto adresu.
core-network-server-no-onion-address = Tento server zatiaľ nemá adresu onion.
core-network-server-no-i2p-address = Tento server zatiaľ nemá adresu I2P.
core-network-cancelled = Zrušené.

core-wallpaper-image-too-large-mb = Obrázok je príliš veľký ({ $size } MB). Tapety môžu mať najviac { $max } MB.
core-wallpaper-wallpapers-must-image-files = Tapety musia byť obrázkové súbory.
core-wallpaper-svg-too-complex-use = Toto SVG je príliš zložité na použitie ako tapeta.
core-wallpaper-no-wallpaper-preview-publish = Nie je náhľad tapety na zverejnenie. Najprv vyber obrázok.
core-wallpaper-upload-failed = Nahrávanie tapety zlyhalo: { $error }
core-wallpaper-send-wallpaper-check-relays = Tapetu sa nepodarilo odoslať. Skontroluj, či sú dostupné relé, ktoré zdieľaš s kontaktom, a skús to znova. ({ $error })
core-wallpaper-download-failed = Stiahnutie tapety zlyhalo: { $error }
core-wallpaper-remove-wallpaper-check-relays = Tapetu sa nepodarilo odstrániť. Skontroluj, či sú dostupné relé, ktoré zdieľaš s kontaktom, a skús to znova. ({ $error })

core-permission-read-clipboard = Čítať schránku
core-permission-write-clipboard = Zapisovať do schránky
core-permission-autoplay-media = Automaticky prehrávať médiá
core-permission-screen-capture = Snímanie obrazovky
core-permission-midi-devices = Zariadenia MIDI
core-permission-keep-screen = Nechať obrazovku zapnutú
core-permission-speaker-selection = Výber reproduktora
core-permission-light-sensor = Svetelný senzor
core-permission-access-microphone-voice-chat = Prístup k mikrofónu pre hlasový chat alebo nahrávanie
core-permission-access-camera-video-calls = Prístup ku kamere pre videohovory alebo fotky
core-permission-access-device-location = Prístup k polohe tvojho zariadenia
core-permission-read-text-from-clipboard = Čítať text z tvojej schránky
core-permission-copy-text-clipboard = Kopírovať text do tvojej schránky
core-permission-enter-fullscreen-mode = Prejsť do režimu celej obrazovky
core-permission-automatically-play-audio-video = Automaticky prehrávať zvuk a video
core-permission-capture-screen-window = Snímať tvoju obrazovku alebo okno
core-permission-connect-midi-instruments-controllers = Pripájať sa k nástrojom a ovládačom MIDI
core-permission-play-video-floating-window = Prehrávať video v plávajúcom okne
core-permission-prevent-screen-from-sleeping = Zabrániť uspaniu obrazovky
core-permission-choose-which-speaker-use = Vybrať, ktorý reproduktor sa použije na zvuk
core-permission-detect-device-acceleration-movement = Zisťovať zrýchlenie a pohyb zariadenia
core-permission-detect-device-rotation-orientation = Zisťovať otáčanie a orientáciu zariadenia
core-permission-access-compass-magnetic-field = Prístup k údajom kompasu a magnetického poľa
core-permission-detect-ambient-light-levels = Zisťovať úroveň okolitého svetla
core-permission-connect-bluetooth-devices = Pripájať sa k zariadeniam Bluetooth
core-permission-camera = Kamera
core-permission-location = Poloha
core-permission-fullscreen = Celá obrazovka
core-permission-accelerometer = Akcelerometer
core-permission-gyroscope = Gyroskop
core-permission-magnetometer = Magnetometer
core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Záznam si ponecháva svoje App ID
core-miniapp-only-publisher-edit-listing = Tento záznam môže upraviť iba jeho vydavateľ
core-miniapp-realtime-unavailable = Reálny čas nie je dostupný: { $error }
core-miniapp-not-community-channel = Nie je to kanál komunity
core-miniapp-invalid-mini-app = Neplatná Mini App: { $error }
core-miniapp-invalid-manifest-too-large = Neplatný manifest: príliš veľký
core-miniapp-invalid-manifest = Neplatný manifest: { $error }
core-search-prepare-failed = Dopyt na vyhľadávanie sa nepodarilo pripraviť: { $error }
core-search-query-failed = Dopyt na vyhľadávanie sa nepodarilo spustiť: { $error }
core-signer-not-answering = Podpisovateľ neodpovedá. Skontroluj, či je otvorený a online.
core-signer-undecided = Podpisovateľ nedostal odpoveď včas. Schváľ v ňom žiadosť a skús to znova.
core-signer-relays-unreachable = Nepodarilo sa spojiť so žiadnym relé podpisovateľa. Skontroluj pripojenie.
core-signer-declined = Podpisovateľ to odmietol.
core-signer-dismissed = Podpisovateľ sa zavrel skôr, než odpovedal.
core-signer-needs-foreground = Podpisovateľ potrebuje tvoje schválenie. Otvor Vector a skús to znova.
core-signer-missing = Aplikácia podpisovateľa už nie je nainštalovaná. Nainštaluj ju znova a skús to ešte raz.
