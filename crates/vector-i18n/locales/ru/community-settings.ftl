### ru: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = Обзор
community-settings-page-relays = Релеи
community-settings-page-roles = Роли
community-settings-page-bans = Баны
community-settings-page-audit = Журнал аудита

## Sections

community-settings-section-identity = Значок и название
    .keys = значок иконка аватар логотип картинка изображение название имя переименовать icon avatar logo name rename
community-settings-section-banner = Баннер
    .keys = баннер обложка шапка фон картинка изображение banner cover header background
community-settings-section-description = Описание
    .keys = описание о сообществе био кратко description about bio
community-settings-section-system-messages = Системные сообщения
    .keys = системные сообщения вход выход вступил покинул приветствие канал system messages join leave welcome
community-settings-section-landing-channel = Стартовый канал
    .keys = стартовый канал первый начало новые участники правила приветствие проверка капча landing channel rules welcome verify captcha onboarding
community-settings-section-relay-list = Релеи размещения
    .keys = релеи серверы размещение хостинг сеть nostr relays servers hosting network
community-settings-section-voice-relays = Голосовые релеи
    .keys = голосовые релеи iroh звонки аудио voice relays calls audio
community-settings-section-ban-list = Участники в бане
    .keys = бан баны забанить разбанить блокировка исключённые bans banned unban blocked removed
community-settings-section-audit-list = Журнал аудита
    .keys = аудит журнал история изменения действия кто когда запись audit log history changes actions

## Checking a relay address as it's added

community-settings-relay-invalid = Это не адрес релея.
community-settings-relay-scheme = Начните с wss://, а для адреса .onion или .i2p с ws://.
community-settings-relay-listed = Этот релей уже в списке.
community-settings-voice-relay-scheme = Адрес голосового релея начинается с https://.
community-settings-voice-relays-max = { $count ->
    [one] Не более { $count } голосового релея.
    [few] Не более { $count } голосовых релеев.
    [many] Не более { $count } голосовых релеев.
   *[other] Не более { $count } голосового релея.
}

## Overview

community-settings-new = Новое
community-settings-add-banner = Добавить баннер
community-settings-no-banner = Нет баннера
community-settings-change-icon = Сменить значок
community-settings-change-banner = Сменить баннер
community-settings-remove = Удалить
community-settings-remove-banner = Удалить баннер
community-settings-name = Название сообщества
community-settings-icon-hint = Значок виден на панели и рядом с каждым приглашением. Лучше всего подходят квадратные картинки.
community-settings-description-hint = О чём это сообщество
community-settings-system-messages = Сообщения о новых и ушедших участниках
community-settings-system-messages-hint = В приватном канале их видят только те, у кого есть к нему доступ.
community-settings-landing = Куда попадают новые участники
community-settings-landing-hint = Этот канал откроется сразу после вступления и будет открываться, пока участник не выберет другой.
community-settings-landing-first = Первый канал, доступный участнику
community-settings-system-messages-off = Выкл.

## Relays

community-settings-auth-tip = Что означает AUTH
community-settings-add = Добавить
community-settings-no-relays = У этого сообщества не указано ни одного релея.
community-settings-iroh-relays = Используются общие релеи iroh, их держит n0.
community-settings-learn-more = Подробнее
community-settings-relays-lede = На этих релеях хранятся все сообщения, каналы и списки участников сообщества, со сквозным шифрованием.
community-settings-relays-hint = Новый релей сначала проверяется и получает всю историю сообщества, и только потом на него переходят участники. Старые релеи подскажут им, куда всё переехало.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Голосовые каналы работают через эти релеи со сквозным шифрованием. Релей видит, откуда подключаются участники звонка.

## Bans

community-settings-no-matches = Ничего не найдено.
community-settings-no-bans = В этом сообществе никто не в бане.
community-settings-select-all = Выбрать всех ({ $count })
community-settings-deselect-all = Снять выбор со всех ({ $count })
community-settings-select-matches = Выбрать найденных ({ $count })
community-settings-deselect-matches = Снять выбор с найденных ({ $count })
community-settings-bans-lede = Участник в бане не может ни писать в сообществе, ни вернуться в него, пока бан не снимут.
community-settings-bans-count = { $count } из { $max }
community-settings-unban-all = Снять все баны
community-settings-unban = Снять бан: { $count }
community-settings-unbanning = Снимаем бан: { $count }...
community-settings-selected = { $count ->
    [one] Выбран { $count } участник
    [few] Выбрано { $count } участника
    [many] Выбрано { $count } участников
   *[other] Выбрано { $count } участника
}
community-settings-clear = Сбросить

## Audit Log

community-settings-audit-reading = Чтение истории сообщества…
community-settings-audit-empty = Здесь пока ничего не происходило.
community-settings-show-more = Показать ещё
community-settings-audit-compacted = Ключи сменились, когда этого устройства здесь ещё не было, поэтому часть более ранней истории прочитать нельзя.
community-settings-sync-report = Отчёт о синхронизации
community-settings-refresh = Обновить
community-settings-audit-lede = Все изменения в сообществе, каждое подписано тем, кто его внёс.

## The save bar

community-settings-saving-progress = Сохранение { $percent }%
community-settings-saving = Сохранение...
community-settings-save-before-closing = Сохраните или сбросьте изменения перед закрытием
community-settings-unsaved = Есть несохранённые изменения
community-settings-reset = Сбросить
community-settings-save = Сохранить изменения

community-settings-unnamed = Сообщество

## Sync Report

community-settings-report-reading = Чтение данных управления…
community-settings-report-flagged = Стоит взглянуть
community-settings-report-full = Полный отчёт
community-settings-report-lede = Каким сообщество видит это устройство. Здесь только версии и короткие ID, этим можно спокойно делиться.
community-settings-report-close = Закрыть
community-settings-report-copy = Скопировать отчёт

## Leaving or deleting a community

community-settings-not-deleted = Не удалено
community-settings-not-deleted-text = Название не совпало, поэтому ничего не изменилось.
community-settings-delete-failed = Не удалось удалить
community-settings-leave-failed = Не удалось выйти

## Relays

community-settings-auth-title = Этот релей использует AUTH
community-settings-auth-text = Релеи с AUTH просят каждое приложение войти с ключом Nostr. Vector входит от вашего имени, поэтому такой релей при каждом подключении может связать ваш npub с этим сообществом. Без AUTH релей видит только анонимные ключи Concord.

    Для более быстрых подключений и большей приватности используйте релеи без AUTH.
community-settings-relays-max = Не более { $max } релеев.
community-settings-relays-checking = Проверка новых релеев
community-settings-relay-refused = Этот релей не подходит для сообщества
community-settings-relay-cant-hold = { $relay } не подходит для этого сообщества.
community-settings-move-title = Прежде чем переносить сообщество
community-settings-move-text = { $cautions }<br><br>Всё равно перенести?
community-settings-move-anyway = Всё равно перенести
community-settings-moving = Перенос на новые релеи
community-settings-moved = Все участники перейдут на новые релеи вместе с сообществом
community-settings-moved-gaps = Перенесено, но не всё
community-settings-unban-failed = Не удалось снять бан
community-settings-report-copied = Отчёт о синхронизации скопирован
community-settings-report-unread = Не удалось прочитать отчёт.
community-settings-audit-unread = Не удалось прочитать журнал аудита.

## What could go wrong moving to these relays

community-settings-caution-throttled = Проверка показала, что { $relays } ограничивает частые отправки. Когда в сообществе много общения, часть сообщений там может потеряться.
community-settings-caution-tor = { $count ->
    [1] { $relays } доступен только через Tor. Участники, использующие Vector через обычную сеть или I2P, до него не доберутся.
    [one] { $relays } доступны только через Tor. Участники, использующие Vector через обычную сеть или I2P, до них не доберутся.
    [few] { $relays } доступны только через Tor. Участники, использующие Vector через обычную сеть или I2P, до них не доберутся.
    [many] { $relays } доступны только через Tor. Участники, использующие Vector через обычную сеть или I2P, до них не доберутся.
   *[other] { $relays } доступны только через Tor. Участники, использующие Vector через обычную сеть или I2P, до них не доберутся.
}
community-settings-caution-tor-last = { $count ->
    [1] { $relays } доступен только через Tor. Участники, использующие Vector через обычную сеть или I2P, до него не доберутся, а без других релеев они потеряют это сообщество.
    [one] { $relays } доступны только через Tor. Участники, использующие Vector через обычную сеть или I2P, до них не доберутся, а без других релеев они потеряют это сообщество.
    [few] { $relays } доступны только через Tor. Участники, использующие Vector через обычную сеть или I2P, до них не доберутся, а без других релеев они потеряют это сообщество.
    [many] { $relays } доступны только через Tor. Участники, использующие Vector через обычную сеть или I2P, до них не доберутся, а без других релеев они потеряют это сообщество.
   *[other] { $relays } доступны только через Tor. Участники, использующие Vector через обычную сеть или I2P, до них не доберутся, а без других релеев они потеряют это сообщество.
}
community-settings-caution-i2p = { $count ->
    [1] { $relays } доступен только через I2P. Участники, использующие Vector через обычную сеть или Tor, до него не доберутся.
    [one] { $relays } доступны только через I2P. Участники, использующие Vector через обычную сеть или Tor, до них не доберутся.
    [few] { $relays } доступны только через I2P. Участники, использующие Vector через обычную сеть или Tor, до них не доберутся.
    [many] { $relays } доступны только через I2P. Участники, использующие Vector через обычную сеть или Tor, до них не доберутся.
   *[other] { $relays } доступны только через I2P. Участники, использующие Vector через обычную сеть или Tor, до них не доберутся.
}
community-settings-caution-i2p-last = { $count ->
    [1] { $relays } доступен только через I2P. Участники, использующие Vector через обычную сеть или Tor, до него не доберутся, а без других релеев они потеряют это сообщество.
    [one] { $relays } доступны только через I2P. Участники, использующие Vector через обычную сеть или Tor, до них не доберутся, а без других релеев они потеряют это сообщество.
    [few] { $relays } доступны только через I2P. Участники, использующие Vector через обычную сеть или Tor, до них не доберутся, а без других релеев они потеряют это сообщество.
    [many] { $relays } доступны только через I2P. Участники, использующие Vector через обычную сеть или Tor, до них не доберутся, а без других релеев они потеряют это сообщество.
   *[other] { $relays } доступны только через I2P. Участники, использующие Vector через обычную сеть или Tor, до них не доберутся, а без других релеев они потеряют это сообщество.
}

## Changing a community's icon or banner

community-art-upload-stopped = Загрузка остановлена
community-art-icon-failed = Не удалось обновить значок
community-art-pick-icon = Выберите значок сообщества
community-art-pick-image = Выберите изображение
community-art-unreadable = Не удалось прочитать это изображение
