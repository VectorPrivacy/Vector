### ru: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = Обзор
community-settings-page-relays = Релеи
community-settings-page-roles = Роли
community-settings-page-bans = Блокировки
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
community-settings-section-ban-list = Заблокированные участники
    .keys = блокировки заблокированные разблокировать бан исключённые bans banned unban blocked removed
community-settings-section-audit-list = Журнал аудита
    .keys = аудит журнал история изменения действия кто когда запись audit log history changes actions

## Checking a relay address as it's added

community-settings-relay-invalid = Это не адрес релея.
community-settings-relay-scheme = Используйте wss:// или ws:// для адреса .onion или .i2p.
community-settings-relay-listed = Этот релей уже в списке.
community-settings-voice-relay-scheme = Голосовой релей — это адрес https://.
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
community-settings-icon-hint = Значок показывается на панели и рядом с каждым приглашением. Лучше всего обрезаются квадратные изображения.
community-settings-description-hint = О чём это сообщество
community-settings-system-messages = Сообщения о входе и выходе
community-settings-system-messages-hint = В приватном канале их видят только участники, которые могут его читать.
community-settings-landing = С чего начинают новые участники
community-settings-landing-hint = Открывается первым после вступления, пока они не выберут другой канал.
community-settings-landing-first = Первый канал, который они могут читать
community-settings-system-messages-off = Выкл.

## Relays

community-settings-auth-tip = Что означает AUTH
community-settings-add = Добавить
community-settings-no-relays = Для этого сообщества релеи не записаны.
community-settings-iroh-relays = Используются публичные релеи iroh от n0.
community-settings-learn-more = Подробнее
community-settings-relays-lede = Все сообщения, каналы и списки участников этого сообщества хранятся на этих релеях со сквозным шифрованием.
community-settings-relays-hint = Новый релей проверяется и получает всю историю сообщества, прежде чем кто-либо на него перейдёт, а старые релеи сообщают участникам, куда все переехали.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Голосовые каналы подключаются через эти релеи со сквозным шифрованием. Каждый релей видит, откуда подключаются участники звонка.

## Bans

community-settings-no-matches = Ничего не найдено.
community-settings-no-bans = В этом сообществе никто не заблокирован.
community-settings-select-all = Выбрать все ({ $count })
community-settings-deselect-all = Снять выбор со всех ({ $count })
community-settings-select-matches = Выбрать найденных ({ $count })
community-settings-deselect-matches = Снять выбор с найденных ({ $count })
community-settings-bans-lede = Заблокированный участник лишён голоса везде в этом сообществе и не может вернуться, пока его не разблокируют.
community-settings-bans-count = { $count } из { $max }
community-settings-unban-all = Разблокировать всех
community-settings-unban = Разблокировать: { $count }
community-settings-unbanning = Разблокировка: { $count }...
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
community-settings-audit-compacted = Часть истории до смены ключа, при которой это устройство не присутствовало, прочитать нельзя.
community-settings-sync-report = Отчёт синхронизации
community-settings-refresh = Обновить
community-settings-audit-lede = Все изменения этого сообщества, подписанные тем, кто их внёс.

## The save bar

community-settings-saving-progress = Сохранение { $percent }%
community-settings-saving = Сохранение...
community-settings-save-before-closing = Сохраните или сбросьте изменения перед закрытием
community-settings-unsaved = Есть несохранённые изменения
community-settings-reset = Сбросить
community-settings-save = Сохранить изменения

community-settings-unnamed = Сообщество

## Sync Report

community-settings-report-reading = Чтение плоскости управления…
community-settings-report-flagged = Стоит проверить
community-settings-report-full = Полный отчёт
community-settings-report-lede = Как это устройство видит сообщество. Только версии и короткие ID, можно безопасно передавать.
community-settings-report-close = Закрыть
community-settings-report-copy = Скопировать отчёт

## Leaving or deleting a community

community-settings-not-deleted = Не удалено
community-settings-not-deleted-text = Название не совпало, поэтому ничего не изменилось.
community-settings-delete-failed = Не удалось удалить
community-settings-leave-failed = Не удалось выйти

## Relays

community-settings-auth-title = Этот релей использует AUTH
community-settings-auth-text = Релеи с AUTH просят каждое приложение входить с помощью ключа Nostr. Vector входит от вашего имени, поэтому релей может связать ваш npub с этим сообществом при каждом подключении. Без AUTH релей видит это сообщество только через анонимные ключи Concord.

    Для более быстрых подключений и большей приватности используйте релеи без AUTH.
community-settings-relays-max = Не более { $max } релеев.
community-settings-relays-checking = Проверка новых релеев
community-settings-relay-refused = Этот релей не может разместить сообщество
community-settings-relay-cant-hold = { $relay } не может хранить это сообщество.
community-settings-move-title = Перед переносом сообщества
community-settings-move-text = { $cautions }<br><br>Всё равно перенести?
community-settings-move-anyway = Всё равно перенести
community-settings-moving = Перенос на новые релеи
community-settings-moved = Все последуют за сообществом на новые релеи
community-settings-moved-gaps = Перенесено, с небольшими пробелами
community-settings-unban-failed = Не удалось разблокировать
community-settings-report-copied = Отчёт синхронизации скопирован
community-settings-report-unread = Не удалось прочитать отчёт.
community-settings-audit-unread = Не удалось прочитать журнал аудита.

## What could go wrong moving to these relays

community-settings-caution-throttled = { $relays } замедлили короткую серию тестовых событий. Сообщество на релее с ограничением частоты может терять записи и выпадать из синхронизации при высокой нагрузке.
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
