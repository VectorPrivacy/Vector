community-settings-page-overview = Преглед
community-settings-page-relays = Релеји
community-settings-page-roles = Улоге
community-settings-page-bans = Забране
community-settings-page-audit = Евиденција ревизије

community-settings-section-identity = Икона и назив
    .keys = икона аватар лого слика назив наслов преименуј icon avatar logo picture image name title rename
community-settings-section-banner = Банер
    .keys = банер насловна заглавље позадина слика banner cover header art background picture image
community-settings-section-description = Опис
    .keys = опис о нама биографија сажетак description about bio summary
community-settings-section-system-messages = Системске поруке
    .keys = системске поруке придруживање одлазак добродошлица канал system messages join leave joined left welcome channel
community-settings-section-landing-channel = Почетни канал
    .keys = почетни канал први нови чланови правила добродошлица верификација онбординг landing channel first start new members rules welcome verify captcha onboarding
community-settings-section-relay-list = Релеји за хостовање
    .keys = релеји сервери хостовање мрежа nostr relays servers hosting network
community-settings-section-voice-relays = Гласовни релеји
    .keys = гласовни релеји iroh позиви звук voice relays calls audio
community-settings-section-ban-list = Забрањени чланови
    .keys = забране забрањени скини забрану блокирани уклоњени bans banned unban blocked removed
community-settings-section-audit-list = Евиденција ревизије
    .keys = ревизија евиденција историја промене радње ко када запис audit log history changes actions who when record

community-settings-relay-invalid = То није адреса релеја.
community-settings-relay-scheme = Користи wss://, или ws:// за .onion или .i2p адресу.
community-settings-relay-listed = Тај релеј је већ на листи.
community-settings-voice-relay-scheme = Гласовни релеј је https:// адреса.
community-settings-voice-relays-max = { $count ->
    [one] Највише { $count } гласовни релеј.
    [few] Највише { $count } гласовна релеја.
   *[other] Највише { $count } гласовних релеја.
}

community-settings-new = Ново
community-settings-add-banner = Додај банер
community-settings-no-banner = Нема банера
community-settings-change-icon = Промени икону
community-settings-change-banner = Промени банер
community-settings-remove = Уклони
community-settings-remove-banner = Уклони банер
community-settings-name = Назив заједнице
community-settings-icon-hint = Икона се приказује на траци и поред сваке позивнице. Квадратне слике се најбоље исецају.
community-settings-description-hint = О чему је ова заједница
community-settings-system-messages = Поруке о придруживању и одласку
community-settings-system-messages-hint = У приватном каналу виде их само чланови који могу да га читају.
community-settings-landing = Где нови чланови почињу
community-settings-landing-hint = Отвара се први после придруживања, док не изаберу други канал.
community-settings-landing-first = Први канал који могу да читају
community-settings-system-messages-off = Искључено

community-settings-auth-tip = Шта значи AUTH
community-settings-add = Додај
community-settings-no-relays = Нема записаних релеја за ову заједницу.
community-settings-iroh-relays = Користе се iroh-ови јавни релеји, које води n0.
community-settings-learn-more = Сазнај више
community-settings-relays-lede = Свака порука, канал и листа чланова у овој заједници живи на овим релејима, са шифровањем од краја до краја.
community-settings-relays-hint = Нови релеј се проверава и добија целу историју ове заједнице пре него што било ко пређе на њега, а стари релеји кажу члановима где су сви отишли.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Гласовни канали се повезују преко ових релеја, са шифровањем од краја до краја. Сваки релеј види одакле се позивачи повезују.

community-settings-no-matches = Нема поклапања.
community-settings-no-bans = Нико није забрањен у овој заједници.
community-settings-select-all = Изабери све ({ $count })
community-settings-deselect-all = Поништи избор свих ({ $count })
community-settings-select-matches = Изабери поклапања ({ $count })
community-settings-deselect-matches = Поништи избор поклапања ({ $count })
community-settings-bans-lede = Забрањени члан је утишан свуда у овој заједници и не може поново да се придружи док му се забрана не скине.
community-settings-bans-count = { $count } од { $max }
community-settings-unban-all = Скини све забране
community-settings-unban = Скини забрану: { $count }
community-settings-unbanning = Скидам забрану: { $count }...
community-settings-selected = { $count ->
    [one] Изабран { $count } члан
    [few] Изабрано { $count } члана
   *[other] Изабрано { $count } чланова
}
community-settings-clear = Очисти

community-settings-audit-reading = Читам историју ове заједнице…
community-settings-audit-empty = Овде се још ништа није догодило.
community-settings-show-more = Прикажи више
community-settings-audit-compacted = Део историје пре замене кључева коју овај уређај није доживео не може да се прочита.
community-settings-sync-report = Извештај о синхронизацији
community-settings-refresh = Освежи
community-settings-audit-lede = Свака промена ове заједнице, потписана од стране онога ко ју је направио.

community-settings-saving-progress = Чување { $percent }%
community-settings-saving = Чување...
community-settings-save-before-closing = Сачувај или ресетуј измене пре затварања
community-settings-unsaved = Имаш несачуване измене
community-settings-reset = Ресетуј
community-settings-save = Сачувај измене

community-settings-unnamed = Заједница

community-settings-report-reading = Читам контролну раван…
community-settings-report-flagged = Вреди погледати
community-settings-report-full = Цео извештај
community-settings-report-lede = Како овај уређај чита заједницу. Само верзије и кратки ID-ови, безбедно за дељење.
community-settings-report-close = Затвори
community-settings-report-copy = Копирај извештај

community-settings-not-deleted = Није обрисано
community-settings-not-deleted-text = Назив се није поклопио, па ништа није промењено.
community-settings-delete-failed = Брисање није успело
community-settings-leave-failed = Напуштање није успело

community-settings-auth-title = Овај релеј користи AUTH
community-settings-auth-text = AUTH релеји траже од сваке апликације да се пријави својим Nostr кључем. Vector се пријављује као ти, па релеј може да повеже твој npub са овом заједницом сваки пут када се повежеш. Без AUTH-а, релеј види ову заједницу само преко Concord-ових анонимних кључева.

    За брже везе и више приватности користи релеје без AUTH-а.
community-settings-relays-max = Највише { $max } релеја.
community-settings-relays-checking = Проверавам нове релеје
community-settings-relay-refused = Овај релеј не може да хостује заједницу
community-settings-relay-cant-hold = { $relay } не може да држи ову заједницу.
community-settings-move-title = Пре него што се заједница премести
community-settings-move-text = { $cautions }<br><br>Ипак преместити?
community-settings-move-anyway = Ипак премести
community-settings-moving = Селим на нове релеје
community-settings-moved = Сви ће пратити заједницу на њене нове релеје
community-settings-moved-gaps = Премештено, са неколико празнина
community-settings-unban-failed = Скидање забране није успело
community-settings-report-copied = Извештај о синхронизацији је копиран
community-settings-report-unread = Извештај није могао да се прочита.
community-settings-audit-unread = Евиденција ревизије није могла да се прочита.

community-settings-caution-throttled = { $relays } је успорио кратак низ тест догађаја. Заједница на релеју са ограничењем брзине може да изгуби објаве и изађе из синхронизације када је заузета.
community-settings-caution-tor = { $count ->
    [one] { $relays } је доступан само преко Tor-а. Чланови који користе Vector преко Стандардне мреже или I2P-а неће допрети до њега.
    [few] { $relays } су доступни само преко Tor-а. Чланови који користе Vector преко Стандардне мреже или I2P-а неће допрети до њих.
   *[other] { $relays } су доступни само преко Tor-а. Чланови који користе Vector преко Стандардне мреже или I2P-а неће допрети до њих.
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } је доступан само преко Tor-а. Чланови који користе Vector преко Стандардне мреже или I2P-а неће допрети до њега, а без другог релеја изгубили би ову заједницу.
    [few] { $relays } су доступни само преко Tor-а. Чланови који користе Vector преко Стандардне мреже или I2P-а неће допрети до њих, а без другог релеја изгубили би ову заједницу.
   *[other] { $relays } су доступни само преко Tor-а. Чланови који користе Vector преко Стандардне мреже или I2P-а неће допрети до њих, а без другог релеја изгубили би ову заједницу.
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } је доступан само преко I2P-а. Чланови који користе Vector преко Стандардне мреже или Tor-а неће допрети до њега.
    [few] { $relays } су доступни само преко I2P-а. Чланови који користе Vector преко Стандардне мреже или Tor-а неће допрети до њих.
   *[other] { $relays } су доступни само преко I2P-а. Чланови који користе Vector преко Стандардне мреже или Tor-а неће допрети до њих.
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } је доступан само преко I2P-а. Чланови који користе Vector преко Стандардне мреже или Tor-а неће допрети до њега, а без другог релеја изгубили би ову заједницу.
    [few] { $relays } су доступни само преко I2P-а. Чланови који користе Vector преко Стандардне мреже или Tor-а неће допрети до њих, а без другог релеја изгубили би ову заједницу.
   *[other] { $relays } су доступни само преко I2P-а. Чланови који користе Vector преко Стандардне мреже или Tor-а неће допрети до њих, а без другог релеја изгубили би ову заједницу.
}

community-art-upload-stopped = Отпремање је заустављено
community-art-icon-failed = Икона није могла да се ажурира
community-art-pick-icon = Изабери икону заједнице
community-art-pick-image = Изабери слику
community-art-unreadable = Та слика није могла да се прочита
