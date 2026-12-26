### sr: machine-drafted, awaiting review by native speakers.

community-settings-page-overview = Преглед

community-settings-page-relays = Релеји

community-settings-page-roles = Улоге

community-settings-page-bans = Банови

community-settings-page-audit = Дневник активности

community-settings-section-identity = Иконица и назив
    .keys = иконица икона аватар лого слика назив име преименуј

community-settings-section-banner = Банер
    .keys = банер насловна слика заглавље позадина

community-settings-section-description = Опис
    .keys = опис о заједници био сажетак

community-settings-section-system-messages = Системске поруке
    .keys = системске поруке долазак одлазак придруживање напуштање добродошлица канал

community-settings-section-landing-channel = Почетни канал
    .keys = почетни канал први нови чланови правила добродошлица верификација captcha

community-settings-section-relay-list = Релеји заједнице
    .keys = релеји сервери хостинг мрежа nostr relay

community-settings-section-voice-relays = Гласовни релеји
    .keys = гласовни релеји iroh позиви звук

community-settings-section-ban-list = Бановани чланови
    .keys = бан банови бановани одбануј блокирани уклоњени

community-settings-section-audit-list = Дневник активности
    .keys = дневник активности историја измене радње ко када записник audit log

community-settings-relay-invalid = То није адреса релеја.

community-settings-relay-scheme = Користи wss://, а за .onion или .i2p адресе ws://.

community-settings-relay-listed = Тај релеј је већ на листи.

community-settings-voice-relay-scheme = Адреса гласовног релеја почиње са https://.

community-settings-voice-relays-max = { $count ->
    [one] Највише { $count } гласовни релеј.
    [few] Највише { $count } гласовна релеја.
   *[other] Највише { $count } гласовних релеја.
}

community-settings-new = Ново

community-settings-add-banner = Додај банер

community-settings-no-banner = Нема банера

community-settings-change-icon = Промени иконицу

community-settings-change-banner = Промени банер

community-settings-remove = Уклони

community-settings-remove-banner = Уклони банер

community-settings-name = Назив заједнице

community-settings-icon-hint = Иконица се види на траци заједница и уз сваку позивницу. Најбоље изгледају квадратне слике.

community-settings-description-hint = О чему је ова заједница

community-settings-system-messages = Поруке о доласку и одласку

community-settings-system-messages-hint = У приватном каналу виде их само чланови који могу да га читају.

community-settings-landing = Где нови чланови почињу

community-settings-landing-hint = Овај канал се први отвара после придруживања, док члан не изабере други.

community-settings-landing-first = Први канал који могу да читају

community-settings-system-messages-off = Искључено

community-settings-auth-tip = Шта значи AUTH

community-settings-add = Додај

community-settings-no-relays = За ову заједницу није забележен ниједан релеј.

community-settings-iroh-relays = Користе се јавни iroh релеји које одржава n0.

community-settings-learn-more = Сазнај више

community-settings-relays-lede = Све поруке, канали и листе чланова ове заједнице налазе се на овим релејима, шифровани од краја до краја.

community-settings-relays-hint = Нови релеј се прво провери и добије целу историју заједнице, а тек онда се прелази на њега. Стари релеји јављају члановима куда су сви отишли.

community-settings-relay-auth = AUTH

community-settings-voice-relays-lede = Гласовни канали се повезују преко ових релеја, шифровано од краја до краја. Сваки релеј види одакле се учесници јављају.

community-settings-no-matches = Нема резултата.

community-settings-no-bans = У овој заједници нико није банован.

community-settings-select-all = Изабери све ({ $count })

community-settings-deselect-all = Поништи избор свих ({ $count })

community-settings-select-matches = Изабери резултате ({ $count })

community-settings-deselect-matches = Поништи избор резултата ({ $count })

community-settings-bans-lede = Бановани члан не може да пише нигде у овој заједници, нити да јој се поново придружи док му се бан не скине.

community-settings-bans-count = { $count } од { $max }

community-settings-unban-all = Одбануј све

community-settings-unban = Одбануј ({ $count })

community-settings-unbanning = Скидање банова ({ $count })...

community-settings-selected = { $count ->
    [one] Изабран { $count } члан
    [few] Изабрана { $count } члана
   *[other] Изабрано { $count } чланова
}

community-settings-clear = Поништи избор

community-settings-audit-reading = Читање историје заједнице…

community-settings-audit-empty = Овде се још ништа није десило.

community-settings-show-more = Прикажи још

community-settings-audit-compacted = Овај уређај није испратио једну од замена кључева, па део старије историје не може да се прочита.

community-settings-sync-report = Извештај о синхронизацији

community-settings-refresh = Освежи

community-settings-audit-lede = Свака измена ове заједнице, са потписом онога ко ју је направио.

community-settings-saving-progress = Чување { $percent }%

community-settings-saving = Чување...

community-settings-save-before-closing = Сачувај или поништи измене пре затварања

community-settings-unsaved = Имаш несачуване измене

community-settings-reset = Поништи

community-settings-save = Сачувај измене

community-settings-unnamed = Заједница

community-settings-report-reading = Читање контролних података…

community-settings-report-flagged = Вреди погледати

community-settings-report-full = Цео извештај

community-settings-report-lede = Како овај уређај види заједницу. Садржи само верзије и кратке ID-ове, па слободно можеш да га поделиш.

community-settings-report-close = Затвори

community-settings-report-copy = Копирај извештај

community-settings-not-deleted = Није обрисано

community-settings-not-deleted-text = Назив се не поклапа, па ништа није промењено.

community-settings-delete-failed = Брисање није успело

community-settings-leave-failed = Напуштање није успело

community-settings-auth-title = Овај релеј користи AUTH

community-settings-auth-text = AUTH релеји траже да се свака апликација пријави својим Nostr кључем. Vector се пријављује у твоје име, па релеј при сваком повезивању може да повеже твој npub са овом заједницом. Без AUTH пријаве релеј ову заједницу види само преко анонимних кључева протокола Concord. За брже повезивање и више приватности користи релеје без AUTH пријаве.

community-settings-relays-max = Највише релеја: { $max }.

community-settings-relays-checking = Провера нових релеја

community-settings-relay-refused = Овај релеј не може да прими заједницу

community-settings-relay-cant-hold = { $relay } не може да прими ову заједницу.

community-settings-move-title = Пре премештања заједнице

community-settings-move-text = { $cautions }<br><br>Свеједно преместити?

community-settings-move-anyway = Свеједно премести

community-settings-moving = Прелазак на нове релеје

community-settings-moved = Сви прелазе на нове релеје заједно са заједницом

community-settings-moved-gaps = Премештено, али понешто недостаје

community-settings-unban-failed = Скидање бана није успело

community-settings-report-copied = Извештај о синхронизацији је копиран

community-settings-report-unread = Извештај не може да се прочита.

community-settings-audit-unread = Дневник активности не може да се прочита.

community-settings-caution-throttled = Успоравање већ при кратком низу пробних порука: { $relays }. Кад релеј ограничава број захтева, у гужви објаве могу да се изгубе, а заједница да испадне из синхронизације.

community-settings-caution-tor = { $count ->
    [1] Релеј { $relays } је доступан само преко Tor мреже. Чланови који користе Стандардну везу или I2P неће моћи да му приступе.
    [one] Релеји { $relays } су доступни само преко Tor мреже. Чланови који користе Стандардну везу или I2P неће моћи да им приступе.
    [few] Релеји { $relays } су доступни само преко Tor мреже. Чланови који користе Стандардну везу или I2P неће моћи да им приступе.
   *[other] Релеји { $relays } су доступни само преко Tor мреже. Чланови који користе Стандардну везу или I2P неће моћи да им приступе.
}

community-settings-caution-tor-last = { $count ->
    [1] Релеј { $relays } је доступан само преко Tor мреже. Чланови који користе Стандардну везу или I2P неће моћи да му приступе, а пошто других релеја нема, изгубиће ову заједницу.
    [one] Релеји { $relays } су доступни само преко Tor мреже. Чланови који користе Стандардну везу или I2P неће моћи да им приступе, а пошто других релеја нема, изгубиће ову заједницу.
    [few] Релеји { $relays } су доступни само преко Tor мреже. Чланови који користе Стандардну везу или I2P неће моћи да им приступе, а пошто других релеја нема, изгубиће ову заједницу.
   *[other] Релеји { $relays } су доступни само преко Tor мреже. Чланови који користе Стандардну везу или I2P неће моћи да им приступе, а пошто других релеја нема, изгубиће ову заједницу.
}

community-settings-caution-i2p = { $count ->
    [1] Релеј { $relays } је доступан само преко I2P мреже. Чланови који користе Стандардну везу или Tor неће моћи да му приступе.
    [one] Релеји { $relays } су доступни само преко I2P мреже. Чланови који користе Стандардну везу или Tor неће моћи да им приступе.
    [few] Релеји { $relays } су доступни само преко I2P мреже. Чланови који користе Стандардну везу или Tor неће моћи да им приступе.
   *[other] Релеји { $relays } су доступни само преко I2P мреже. Чланови који користе Стандардну везу или Tor неће моћи да им приступе.
}

community-settings-caution-i2p-last = { $count ->
    [1] Релеј { $relays } је доступан само преко I2P мреже. Чланови који користе Стандардну везу или Tor неће моћи да му приступе, а пошто других релеја нема, изгубиће ову заједницу.
    [one] Релеји { $relays } су доступни само преко I2P мреже. Чланови који користе Стандардну везу или Tor неће моћи да им приступе, а пошто других релеја нема, изгубиће ову заједницу.
    [few] Релеји { $relays } су доступни само преко I2P мреже. Чланови који користе Стандардну везу или Tor неће моћи да им приступе, а пошто других релеја нема, изгубиће ову заједницу.
   *[other] Релеји { $relays } су доступни само преко I2P мреже. Чланови који користе Стандардну везу или Tor неће моћи да им приступе, а пошто других релеја нема, изгубиће ову заједницу.
}

community-art-upload-stopped = Отпремање је прекинуто

community-art-icon-failed = Иконица није промењена

community-art-pick-icon = Изабери иконицу заједнице

community-art-pick-image = Изабери слику

community-art-unreadable = Та слика не може да се прочита
