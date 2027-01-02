### be: machine-drafted, awaiting review by native speakers.

community-settings-page-overview = Агляд

community-settings-page-relays = Рэлеі

community-settings-page-roles = Ролі

community-settings-page-bans = Баны

community-settings-page-audit = Журнал аўдыту

community-settings-section-identity = Значок і назва
    .keys = значок аватар лагатып выява малюнак назва імя перайменаваць

community-settings-section-banner = Банер
    .keys = банер вокладка шапка фон малюнак выява

community-settings-section-description = Апісанне
    .keys = апісанне пра супольнасць звесткі біяграфія

community-settings-section-system-messages = Сістэмныя паведамленні
    .keys = сістэмныя паведамленні далучэнне выхад вітанне прывітанне канал

community-settings-section-landing-channel = Канал для новых удзельнікаў
    .keys = канал для новых удзельнікаў першы пачатак правілы вітанне праверка капча знаёмства

community-settings-section-relay-list = Рэлеі супольнасці
    .keys = рэлеі рэлей серверы хостынг сетка nostr

community-settings-section-voice-relays = Галасавыя рэлеі
    .keys = галасавыя рэлеі iroh званкі гук аўдыя

community-settings-section-ban-list = Забаненыя ўдзельнікі
    .keys = баны забаненыя разбаніць заблакіраваныя выгнаныя

community-settings-section-audit-list = Журнал аўдыту
    .keys = журнал аўдыту гісторыя змены дзеянні хто калі запіс

community-settings-relay-invalid = Гэта не адрас рэлея.

community-settings-relay-scheme = Выкарыстоўвайце wss://, а для адрасоў .onion і .i2p — ws://.

community-settings-relay-listed = Гэты рэлей ужо ёсць у спісе.

community-settings-voice-relay-scheme = Адрас галасавога рэлея павінен пачынацца з https://.

community-settings-voice-relays-max = { $count ->
    [one] Не больш за { $count } галасавы рэлей.
    [few] Не больш за { $count } галасавыя рэлеі.
    [many] Не больш за { $count } галасавых рэлеяў.
   *[other] Не больш за { $count } галасавога рэлея.
}

community-settings-new = Новы

community-settings-add-banner = Дадаць банер

community-settings-no-banner = Без банера

community-settings-change-icon = Змяніць значок

community-settings-change-banner = Змяніць банер

community-settings-remove = Прыбраць

community-settings-remove-banner = Прыбраць банер

community-settings-name = Назва супольнасці

community-settings-icon-hint = Значок відаць на бакавой панэлі і ў кожным запрашэнні. Лепш за ўсё падыходзяць квадратныя выявы.

community-settings-description-hint = Пра што гэта супольнасць

community-settings-system-messages = Паведамленні пра далучэнне і выхад

community-settings-system-messages-hint = У прыватным канале іх бачаць толькі ўдзельнікі, якія маюць да яго доступ.

community-settings-landing = Куды трапляюць новыя ўдзельнікі

community-settings-landing-hint = Адкрываецца першым пасля далучэння, пакуль удзельнік не выбера іншы канал.

community-settings-landing-first = Першы даступны канал

community-settings-system-messages-off = Выключаны

community-settings-auth-tip = Што такое AUTH

community-settings-add = Дадаць

community-settings-no-relays = Звестак пра рэлеі гэтай супольнасці няма.

community-settings-iroh-relays = Выкарыстоўваюцца публічныя рэлеі iroh, якія падтрымлівае n0.

community-settings-learn-more = Падрабязней

community-settings-relays-lede = На гэтых рэлеях захоўваюцца ўсе паведамленні, каналы і спісы ўдзельнікаў супольнасці. Усё абаронена скразным шыфраваннем.

community-settings-relays-hint = Перш чым на новы рэлей хтосьці пяройдзе, Vector праверыць яго і перадасць яму ўсю гісторыю супольнасці. А старыя рэлеі падкажуць удзельнікам, куды ўсе перайшлі.

community-settings-relay-auth = AUTH

community-settings-voice-relays-lede = Праз гэтыя рэлеі працуюць галасавыя каналы, са скразным шыфраваннем. Кожны рэлей бачыць, адкуль падключаюцца ўдзельнікі званка.

community-settings-no-matches = Нічога не знойдзена.

community-settings-no-bans = У гэтай супольнасці ніхто не забанены.

community-settings-select-all = Выбраць усіх ({ $count })

community-settings-deselect-all = Зняць выбар з усіх ({ $count })

community-settings-select-matches = Выбраць знойдзеных ({ $count })

community-settings-deselect-matches = Зняць выбар са знойдзеных ({ $count })

community-settings-bans-lede = Забанены ўдзельнік не можа пісаць нідзе ў гэтай супольнасці і не можа вярнуцца, пакуль яго не разбаняць.

community-settings-bans-count = { $count } з { $max }

community-settings-unban-all = Разбаніць усіх

community-settings-unban = Разбаніць ({ $count })

community-settings-unbanning = Разбаньванне ({ $count })...

community-settings-selected = { $count ->
    [one] Выбраны { $count } удзельнік
    [few] Выбрана { $count } удзельнікі
    [many] Выбрана { $count } удзельнікаў
   *[other] Выбрана { $count } удзельніка
}

community-settings-clear = Ачысціць

community-settings-audit-reading = Чытаем гісторыю супольнасці…

community-settings-audit-empty = Тут яшчэ нічога не адбывалася.

community-settings-show-more = Паказаць больш

community-settings-audit-compacted = Частку гісторыі нельга прачытаць: ключы супольнасці абнавіліся да таго, як у ёй з’явілася гэта прылада.

community-settings-sync-report = Справаздача пра сінхранізацыю

community-settings-refresh = Абнавіць

community-settings-audit-lede = Усе змены ў супольнасці з подпісам таго, хто іх зрабіў.

community-settings-saving-progress = Захаванне { $percent }%

community-settings-saving = Захаванне...

community-settings-save-before-closing = Перш чым закрыць, захавайце або скіньце змены

community-settings-unsaved = Ёсць незахаваныя змены

community-settings-reset = Скінуць

community-settings-save = Захаваць змены

community-settings-unnamed = Супольнасць

community-settings-report-reading = Чытаем службовыя даныя супольнасці…

community-settings-report-flagged = Варта ўвагі

community-settings-report-full = Поўная справаздача

community-settings-report-lede = Як гэта прылада бачыць супольнасць. Тут толькі версіі і кароткія ID, таму справаздачай можна бяспечна дзяліцца.

community-settings-report-close = Закрыць

community-settings-report-copy = Скапіяваць справаздачу

community-settings-not-deleted = Не выдалена

community-settings-not-deleted-text = Назва не супала, таму нічога не змянілася.

community-settings-delete-failed = Не ўдалося выдаліць

community-settings-leave-failed = Не ўдалося выйсці

community-settings-auth-title = Гэты рэлей выкарыстоўвае AUTH

community-settings-auth-text = Рэлеі з AUTH патрабуюць, каб кожная праграма ўваходзіла з ключом Nostr. Vector уваходзіць ад вашага імя, таму пры кожным падключэнні рэлей можа звязаць ваш npub з гэтай супольнасцю. Без AUTH рэлей бачыць супольнасць толькі праз ананімныя ключы Concord. Каб злучэнне было хутчэйшым, а прыватнасць вышэйшай, выбірайце рэлеі без AUTH.

community-settings-relays-max = Не больш за { $max } рэлеяў.

community-settings-relays-checking = Праверка новых рэлеяў

community-settings-relay-refused = Гэты рэлей не можа размясціць супольнасць

community-settings-relay-cant-hold = { $relay }: тут нельга размясціць гэту супольнасць.

community-settings-move-title = Перад пераездам супольнасці

community-settings-move-text = { $cautions }<br><br>Усё роўна перанесці?

community-settings-move-anyway = Усё роўна перанесці

community-settings-moving = Пераход на новыя рэлеі

community-settings-moved = Усе ўдзельнікі пяройдуць за супольнасцю на новыя рэлеі

community-settings-moved-gaps = Перанесена, але з прагаламі

community-settings-unban-failed = Не ўдалося разбаніць

community-settings-report-copied = Справаздача пра сінхранізацыю скапіявана

community-settings-report-unread = Не ўдалося прачытаць справаздачу.

community-settings-audit-unread = Не ўдалося прачытаць журнал аўдыту.

community-settings-caution-throttled = { $relays }: запаволенне пасля кароткай серыі тэставых падзей. Калі рэлей абмяжоўвае частату запытаў, пры вялікай актыўнасці паведамленні могуць губляцца, а сінхранізацыя — збівацца.

community-settings-caution-tor = { $count ->
    [1] Рэлей { $relays } даступны толькі праз Tor. Удзельнікі, якія карыстаюцца Vector праз звычайнае злучэнне або I2P, не змогуць да яго падключыцца.
    [one] Гэтыя рэлеі даступныя толькі праз Tor: { $relays }. Удзельнікі, якія карыстаюцца Vector праз звычайнае злучэнне або I2P, не змогуць да іх падключыцца.
    [few] Гэтыя рэлеі даступныя толькі праз Tor: { $relays }. Удзельнікі, якія карыстаюцца Vector праз звычайнае злучэнне або I2P, не змогуць да іх падключыцца.
    [many] Гэтыя рэлеі даступныя толькі праз Tor: { $relays }. Удзельнікі, якія карыстаюцца Vector праз звычайнае злучэнне або I2P, не змогуць да іх падключыцца.
   *[other] Гэтыя рэлеі даступныя толькі праз Tor: { $relays }. Удзельнікі, якія карыстаюцца Vector праз звычайнае злучэнне або I2P, не змогуць да іх падключыцца.
}

community-settings-caution-tor-last = { $count ->
    [1] Рэлей { $relays } даступны толькі праз Tor. Удзельнікі, якія карыстаюцца Vector праз звычайнае злучэнне або I2P, не змогуць да яго падключыцца, а іншых рэлеяў няма, таму яны страцяць гэту супольнасць.
    [one] Гэтыя рэлеі даступныя толькі праз Tor: { $relays }. Удзельнікі, якія карыстаюцца Vector праз звычайнае злучэнне або I2P, не змогуць да іх падключыцца, а іншых рэлеяў няма, таму яны страцяць гэту супольнасць.
    [few] Гэтыя рэлеі даступныя толькі праз Tor: { $relays }. Удзельнікі, якія карыстаюцца Vector праз звычайнае злучэнне або I2P, не змогуць да іх падключыцца, а іншых рэлеяў няма, таму яны страцяць гэту супольнасць.
    [many] Гэтыя рэлеі даступныя толькі праз Tor: { $relays }. Удзельнікі, якія карыстаюцца Vector праз звычайнае злучэнне або I2P, не змогуць да іх падключыцца, а іншых рэлеяў няма, таму яны страцяць гэту супольнасць.
   *[other] Гэтыя рэлеі даступныя толькі праз Tor: { $relays }. Удзельнікі, якія карыстаюцца Vector праз звычайнае злучэнне або I2P, не змогуць да іх падключыцца, а іншых рэлеяў няма, таму яны страцяць гэту супольнасць.
}

community-settings-caution-i2p = { $count ->
    [1] Рэлей { $relays } даступны толькі праз I2P. Удзельнікі, якія карыстаюцца Vector праз звычайнае злучэнне або Tor, не змогуць да яго падключыцца.
    [one] Гэтыя рэлеі даступныя толькі праз I2P: { $relays }. Удзельнікі, якія карыстаюцца Vector праз звычайнае злучэнне або Tor, не змогуць да іх падключыцца.
    [few] Гэтыя рэлеі даступныя толькі праз I2P: { $relays }. Удзельнікі, якія карыстаюцца Vector праз звычайнае злучэнне або Tor, не змогуць да іх падключыцца.
    [many] Гэтыя рэлеі даступныя толькі праз I2P: { $relays }. Удзельнікі, якія карыстаюцца Vector праз звычайнае злучэнне або Tor, не змогуць да іх падключыцца.
   *[other] Гэтыя рэлеі даступныя толькі праз I2P: { $relays }. Удзельнікі, якія карыстаюцца Vector праз звычайнае злучэнне або Tor, не змогуць да іх падключыцца.
}

community-settings-caution-i2p-last = { $count ->
    [1] Рэлей { $relays } даступны толькі праз I2P. Удзельнікі, якія карыстаюцца Vector праз звычайнае злучэнне або Tor, не змогуць да яго падключыцца, а іншых рэлеяў няма, таму яны страцяць гэту супольнасць.
    [one] Гэтыя рэлеі даступныя толькі праз I2P: { $relays }. Удзельнікі, якія карыстаюцца Vector праз звычайнае злучэнне або Tor, не змогуць да іх падключыцца, а іншых рэлеяў няма, таму яны страцяць гэту супольнасць.
    [few] Гэтыя рэлеі даступныя толькі праз I2P: { $relays }. Удзельнікі, якія карыстаюцца Vector праз звычайнае злучэнне або Tor, не змогуць да іх падключыцца, а іншых рэлеяў няма, таму яны страцяць гэту супольнасць.
    [many] Гэтыя рэлеі даступныя толькі праз I2P: { $relays }. Удзельнікі, якія карыстаюцца Vector праз звычайнае злучэнне або Tor, не змогуць да іх падключыцца, а іншых рэлеяў няма, таму яны страцяць гэту супольнасць.
   *[other] Гэтыя рэлеі даступныя толькі праз I2P: { $relays }. Удзельнікі, якія карыстаюцца Vector праз звычайнае злучэнне або Tor, не змогуць да іх падключыцца, а іншых рэлеяў няма, таму яны страцяць гэту супольнасць.
}

community-art-upload-stopped = Запампоўванне спынілася

community-art-icon-failed = Не ўдалося абнавіць значок

community-art-pick-icon = Выберыце значок супольнасці

community-art-pick-image = Выбраць выяву

community-art-unreadable = Не ўдалося прачытаць гэту выяву
