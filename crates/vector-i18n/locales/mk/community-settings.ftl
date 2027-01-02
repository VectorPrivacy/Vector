### mk: machine-drafted, awaiting review by native speakers.

community-settings-page-overview = Преглед

community-settings-page-relays = Релеи

community-settings-page-roles = Улоги

community-settings-page-bans = Банови

community-settings-page-audit = Дневник на промени

community-settings-section-identity = Икона и име
    .keys = икона аватар лого слика име наслов преименувај icon name

community-settings-section-banner = Банер
    .keys = банер насловна слика позадина banner

community-settings-section-description = Опис
    .keys = опис за заедницата био description

community-settings-section-system-messages = Системски пораки
    .keys = системски пораки влегување напуштање приклучување добредојде канал system

community-settings-section-landing-channel = Почетен канал
    .keys = почетен канал прв старт нови членови правила добредојде проверка landing

community-settings-section-relay-list = Релеи на заедницата
    .keys = релеи сервери хостирање мрежа nostr relays

community-settings-section-voice-relays = Гласовни релеи
    .keys = гласовни релеи iroh повици звук voice relays

community-settings-section-ban-list = Банирани членови
    .keys = бан банови банирани тргни бан блокирани отстранети ban unban

community-settings-section-audit-list = Дневник на промени
    .keys = дневник промени историја дејства кој кога запис audit log

community-settings-relay-invalid = Тоа не е адреса на релеј.

community-settings-relay-scheme = Користи wss://, или ws:// за адреса .onion или .i2p.

community-settings-relay-listed = Релејот е веќе во листата.

community-settings-voice-relay-scheme = Гласовниот релеј мора да има адреса https://.

community-settings-voice-relays-max = { $count ->
    [one] Најмногу { $count } гласовен релеј.
   *[other] Најмногу { $count } гласовни релеи.
}

community-settings-new = Ново

community-settings-add-banner = Додај банер

community-settings-no-banner = Без банер

community-settings-change-icon = Смени икона

community-settings-change-banner = Смени банер

community-settings-remove = Отстрани

community-settings-remove-banner = Отстрани банер

community-settings-name = Име на заедницата

community-settings-icon-hint = Иконата се гледа во страничната лента и на секоја покана. Најдобро се сечат квадратни слики.

community-settings-description-hint = За што е заедницава

community-settings-system-messages = Пораки за влегување и напуштање

community-settings-system-messages-hint = Во приватен канал ги гледаат само членовите што можат да го читаат.

community-settings-landing = Каде почнуваат новите членови

community-settings-landing-hint = Се отвора прв по приклучувањето, додека членот не избере друг канал.

community-settings-landing-first = Првиот канал што може да го читаат

community-settings-system-messages-off = Исклучено

community-settings-auth-tip = Што значи AUTH

community-settings-add = Додај

community-settings-no-relays = Нема запишани релеи за оваа заедница.

community-settings-iroh-relays = Се користат јавните релеи на iroh, што ги води n0.

community-settings-learn-more = Дознај повеќе

community-settings-relays-lede = Сите пораки, канали и листи на членови од заедницата се чуваат на овие релеи, шифрирани од крај до крај.

community-settings-relays-hint = Новиот релеј прво се проверува и ја добива целата историја на заедницата, па дури потоа се преминува на него. Старите релеи им кажуваат на членовите каде отишле сите.

community-settings-relay-auth = Auth

community-settings-voice-relays-lede = Гласовните канали се поврзуваат преку овие релеи, шифрирани од крај до крај. Секој релеј гледа од каде се поврзуваат учесниците.

community-settings-no-matches = Нема резултати.

community-settings-no-bans = Никој не е баниран во оваа заедница.

community-settings-select-all = Избери ги сите ({ $count })

community-settings-deselect-all = Поништи го изборот на сите ({ $count })

community-settings-select-matches = Избери ги резултатите ({ $count })

community-settings-deselect-matches = Поништи го изборот на резултатите ({ $count })

community-settings-bans-lede = Баниран член не може да пишува никаде во заедницата ниту да се врати додека не му се тргне банот.

community-settings-bans-count = { $count } од { $max }

community-settings-unban-all = Тргни ги сите банови

community-settings-unban = Тргни бан ({ $count })

community-settings-unbanning = Се тргаат банови ({ $count })...

community-settings-selected = { $count ->
    [one] Избран е { $count } член
   *[other] Избрани се { $count } членови
}

community-settings-clear = Исчисти

community-settings-audit-reading = Се чита историјата на заедницата…

community-settings-audit-empty = Овде сè уште ништо не се случило.

community-settings-show-more = Прикажи повеќе

community-settings-audit-compacted = Дел од историјата пред некоја промена на клучевите не може да се прочита, бидејќи уредов тогаш не беше во заедницата.

community-settings-sync-report = Извештај за синхронизација

community-settings-refresh = Освежи

community-settings-audit-lede = Секоја промена во заедницата, потпишана од тој што ја направил.

community-settings-saving-progress = Се зачувува { $percent }%

community-settings-saving = Се зачувува...

community-settings-save-before-closing = Зачувај ги или ресетирај ги промените пред да затвориш

community-settings-unsaved = Имаш незачувани промени

community-settings-reset = Ресетирај

community-settings-save = Зачувај промени

community-settings-unnamed = Заедница

community-settings-report-reading = Се читаат управувачките податоци…

community-settings-report-flagged = Вреди да се погледне

community-settings-report-full = Целосен извештај

community-settings-report-lede = Како уредов ја чита заедницата. Содржи само верзии и кратки ID, па слободно може да се сподели.

community-settings-report-close = Затвори

community-settings-report-copy = Копирај го извештајот

community-settings-not-deleted = Не е избришано

community-settings-not-deleted-text = Името не се совпаѓа, па ништо не е сменето.

community-settings-delete-failed = Бришењето не успеа

community-settings-leave-failed = Напуштањето не успеа

community-settings-auth-title = Овој релеј користи AUTH

community-settings-auth-text = Релеите со AUTH бараат секоја апликација да се најави со својот клуч за Nostr. Vector се најавува во твое име, па при секое поврзување релејот може да го поврзе твојот npub со заедницава. Без AUTH, релејот ја гледа заедницата само преку анонимните клучеви на Concord. За побрза врска и повеќе приватност, користи релеи без AUTH.

community-settings-relays-max = Најмногу { $max } релеи.

community-settings-relays-checking = Се проверуваат новите релеи

community-settings-relay-refused = Релејот не може да ја хостира заедницата

community-settings-relay-cant-hold = { $relay } не може да ја хостира заедницата.

community-settings-move-title = Пред да се премести заедницата

community-settings-move-text = { $cautions }<br><br>Сепак да се премести?

community-settings-move-anyway = Сепак премести

community-settings-moving = Се преместува на нови релеи

community-settings-moved = Сите ќе преминат со заедницата на новите релеи

community-settings-moved-gaps = Преместено, со неколку празнини

community-settings-unban-failed = Банот не е тргнат

community-settings-report-copied = Извештајот за синхронизација е копиран

community-settings-report-unread = Извештајот не може да се прочита.

community-settings-audit-unread = Дневникот на промени не може да се прочита.

community-settings-caution-throttled = { $relays }: се забави по кратка серија пробни настани. Заедница на релеј со ограничен проток може да губи објави и да излезе од синхронизација кога има многу активност.

community-settings-caution-tor = { $count ->
    [one] До { $relays } се стигнува само преку Tor. Членовите што го користат Vector преку „Стандардно“ или I2P нема да можат да се поврзат.
   *[other] До { $relays } се стигнува само преку Tor. Членовите што го користат Vector преку „Стандардно“ или I2P нема да можат да се поврзат.
}

community-settings-caution-tor-last = { $count ->
    [one] До { $relays } се стигнува само преку Tor. Членовите што го користат Vector преку „Стандардно“ или I2P нема да можат да се поврзат, а бидејќи нема друг релеј, ќе ја изгубат заедницата.
   *[other] До { $relays } се стигнува само преку Tor. Членовите што го користат Vector преку „Стандардно“ или I2P нема да можат да се поврзат, а бидејќи нема други релеи, ќе ја изгубат заедницата.
}

community-settings-caution-i2p = { $count ->
    [one] До { $relays } се стигнува само преку I2P. Членовите што го користат Vector преку „Стандардно“ или Tor нема да можат да се поврзат.
   *[other] До { $relays } се стигнува само преку I2P. Членовите што го користат Vector преку „Стандардно“ или Tor нема да можат да се поврзат.
}

community-settings-caution-i2p-last = { $count ->
    [one] До { $relays } се стигнува само преку I2P. Членовите што го користат Vector преку „Стандардно“ или Tor нема да можат да се поврзат, а бидејќи нема друг релеј, ќе ја изгубат заедницата.
   *[other] До { $relays } се стигнува само преку I2P. Членовите што го користат Vector преку „Стандардно“ или Tor нема да можат да се поврзат, а бидејќи нема други релеи, ќе ја изгубат заедницата.
}

community-art-upload-stopped = Прикачувањето запре

community-art-icon-failed = Иконата не се смени

community-art-pick-icon = Избери икона за заедницата

community-art-pick-image = Избери слика

community-art-unreadable = Сликата не може да се прочита
