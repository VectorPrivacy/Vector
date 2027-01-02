community-settings-page-overview = Общ преглед
community-settings-page-relays = Релеи
community-settings-page-roles = Роли
community-settings-page-bans = Банове
community-settings-page-audit = Журнал

community-settings-section-identity = Икона и име
    .keys = икона аватар лого снимка изображение име заглавие преименуване icon avatar logo picture image name title rename
community-settings-section-banner = Банер
    .keys = банер корица хедър изображение фон снимка banner cover header art background picture image
community-settings-section-description = Описание
    .keys = описание за биография резюме description about bio summary
community-settings-section-system-messages = Системни съобщения
    .keys = системни съобщения присъединяване напускане добре дошли канал system messages join leave joined left welcome channel
community-settings-section-landing-channel = Начален канал
    .keys = начален канал първи старт нови членове правила добре дошли проверка captcha landing channel first start new members rules welcome verify onboarding
community-settings-section-relay-list = Релеи за хостване
    .keys = релеи сървъри хостване мрежа nostr relays servers hosting network
community-settings-section-voice-relays = Гласови релеи
    .keys = гласови релеи iroh обаждания аудио voice relays calls audio
community-settings-section-ban-list = Банвани членове
    .keys = банове банван отбаняване блокиран премахнат bans banned unban blocked removed
community-settings-section-audit-list = Журнал
    .keys = журнал история промени действия кой кога запис audit log history changes actions who when record

community-settings-relay-invalid = Това не е адрес на релей.
community-settings-relay-scheme = Използвай wss:// или ws:// за адрес с .onion или .i2p.
community-settings-relay-listed = Този релей вече е в списъка.
community-settings-voice-relay-scheme = Гласовият релей е адрес с https://.
community-settings-voice-relays-max = { $count ->
    [one] Най-много { $count } гласов релей.
   *[other] Най-много { $count } гласови релея.
}

community-settings-new = Ново
community-settings-add-banner = Добави банер
community-settings-no-banner = Няма банер
community-settings-change-icon = Смени иконата
community-settings-change-banner = Смени банера
community-settings-remove = Премахни
community-settings-remove-banner = Премахни банера
community-settings-name = Име на общността
community-settings-icon-hint = Иконата се показва в страничната лента и до всяка покана. Квадратните изображения се изрязват най-добре.
community-settings-description-hint = За какво е тази общност
community-settings-system-messages = Съобщения за присъединяване и напускане
community-settings-system-messages-hint = В личен канал ги виждат само членовете, които могат да го четат.
community-settings-landing = Откъде започват новите членове
community-settings-landing-hint = Отваря се първи след присъединяване, докато не изберат друг канал.
community-settings-landing-first = Първият канал, който могат да четат
community-settings-system-messages-off = Изключени

community-settings-auth-tip = Какво означава AUTH
community-settings-add = Добави
community-settings-no-relays = Няма записани релеи за тази общност.
community-settings-iroh-relays = Използват се публичните релеи на iroh, управлявани от n0.
community-settings-learn-more = Научи повече
community-settings-relays-lede = Всяко съобщение, канал и списък с членове в тази общност живее на тези релеи, криптирано от край до край.
community-settings-relays-hint = Новият релей се проверява и получава цялата история на общността, преди някой да премине към него, а старите релеи казват на членовете къде са отишли всички.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Гласовите канали се свързват през тези релеи, криптирано от край до край. Всеки релей вижда откъде се свързват участниците.

community-settings-no-matches = Няма съвпадения.
community-settings-no-bans = Никой не е с бан в тази общност.
community-settings-select-all = Избери всички ({ $count })
community-settings-deselect-all = Отмени избора на всички ({ $count })
community-settings-select-matches = Избери съвпаденията ({ $count })
community-settings-deselect-matches = Отмени избора на съвпаденията ({ $count })
community-settings-bans-lede = Член с бан е заглушен навсякъде в тази общност и не може да се върне, докато не му бъде свален банът.
community-settings-bans-count = { $count } от { $max }
community-settings-unban-all = Свали бана на всички
community-settings-unban = Свали бана на { $count }
community-settings-unbanning = Сваляне на бана на { $count }...
community-settings-selected = { $count ->
    [one] избран { $count } член
   *[other] избрани { $count } члена
}
community-settings-clear = Изчисти

community-settings-audit-reading = Четене на историята на общността…
community-settings-audit-empty = Тук още нищо не се е случило.
community-settings-show-more = Покажи още
community-settings-audit-compacted = Част от историята отпреди смяна на ключ, която това устройство не е преживяло, не може да се прочете.
community-settings-sync-report = Отчет за синхронизиране
community-settings-refresh = Опресни
community-settings-audit-lede = Всяка промяна в тази общност, подписана от този, който я е направил.

community-settings-saving-progress = Запазване { $percent }%
community-settings-saving = Запазване...
community-settings-save-before-closing = Запази или нулирай промените си, преди да затвориш
community-settings-unsaved = Имаш незапазени промени
community-settings-reset = Нулирай
community-settings-save = Запази промените

community-settings-unnamed = Общност

community-settings-report-reading = Четене на контролния слой…
community-settings-report-flagged = Заслужава внимание
community-settings-report-full = Пълен отчет
community-settings-report-lede = Как това устройство чете общността. Само версии и кратки ID-та, безопасно за споделяне.
community-settings-report-close = Затвори
community-settings-report-copy = Копирай отчета

community-settings-not-deleted = Не е изтрита
community-settings-not-deleted-text = Името не съвпадна, затова нищо не беше променено.
community-settings-delete-failed = Изтриването не успя
community-settings-leave-failed = Напускането не успя

community-settings-auth-title = Този релей използва AUTH
community-settings-auth-text = Релеите с AUTH карат всяко приложение да влиза с Nostr ключа си. Vector влиза като теб, така че релеят може да свърже твоя npub с тази общност при всяко свързване. Без AUTH релеят вижда тази общност само през анонимните ключове на Concord.

    За по-бързи връзки и повече поверителност използвай релеи без AUTH.
community-settings-relays-max = Най-много { $max } релея.
community-settings-relays-checking = Проверка на новите релеи
community-settings-relay-refused = Този релей не може да хоства общността
community-settings-relay-cant-hold = { $relay } не може да поеме тази общност.
community-settings-move-title = Преди общността да се премести
community-settings-move-text = { $cautions }<br><br>Да я преместя ли въпреки това?
community-settings-move-anyway = Премести въпреки това
community-settings-moving = Преместване към нови релеи
community-settings-moved = Всички ще последват общността към новите ѝ релеи
community-settings-moved-gaps = Преместена, с няколко пропуска
community-settings-unban-failed = Свалянето на бана не успя
community-settings-report-copied = Отчетът за синхронизиране е копиран
community-settings-report-unread = Отчетът не можа да се прочете.
community-settings-audit-unread = Журналът не можа да се прочете.

community-settings-caution-throttled = { $relays } забавиха кратък взрив от тестови събития. Общност на релей с ограничена скорост може да губи публикации и да излиза от синхрон, когато е натоварена.
community-settings-caution-tor = { $count ->
    [one] { $relays } е достъпен само през Tor. Членове, които ползват Vector през Стандартна мрежа или I2P, няма да го достигнат.
   *[other] { $relays } са достъпни само през Tor. Членове, които ползват Vector през Стандартна мрежа или I2P, няма да ги достигнат.
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } е достъпен само през Tor. Членове, които ползват Vector през Стандартна мрежа или I2P, няма да го достигнат и без друг релей ще загубят тази общност.
   *[other] { $relays } са достъпни само през Tor. Членове, които ползват Vector през Стандартна мрежа или I2P, няма да ги достигнат и без друг релей ще загубят тази общност.
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } е достъпен само през I2P. Членове, които ползват Vector през Стандартна мрежа или Tor, няма да го достигнат.
   *[other] { $relays } са достъпни само през I2P. Членове, които ползват Vector през Стандартна мрежа или Tor, няма да ги достигнат.
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } е достъпен само през I2P. Членове, които ползват Vector през Стандартна мрежа или Tor, няма да го достигнат и без друг релей ще загубят тази общност.
   *[other] { $relays } са достъпни само през I2P. Членове, които ползват Vector през Стандартна мрежа или Tor, няма да ги достигнат и без друг релей ще загубят тази общност.
}

community-art-upload-stopped = Качването спря
community-art-icon-failed = Иконата не можа да се обнови
community-art-pick-icon = Избор на икона на общността
community-art-pick-image = Избор на изображение
community-art-unreadable = Това изображение не можа да се прочете
