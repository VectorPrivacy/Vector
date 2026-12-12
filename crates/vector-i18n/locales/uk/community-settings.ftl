### uk: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = Огляд
community-settings-page-relays = Реле
community-settings-page-roles = Ролі
community-settings-page-bans = Блокування
community-settings-page-audit = Журнал аудиту

## Sections

community-settings-section-identity = Значок і назва
    .keys = значок аватар логотип зображення картинка назва ім'я перейменувати icon avatar logo name rename
community-settings-section-banner = Банер
    .keys = банер обкладинка шапка зображення тло картинка banner cover header background
community-settings-section-description = Опис
    .keys = опис про спільноту інформація description about bio
community-settings-section-system-messages = Системні повідомлення
    .keys = системні повідомлення приєднання вихід приєднався вийшов вітання канал system messages join leave welcome
community-settings-section-landing-channel = Стартовий канал
    .keys = стартовий канал перший початок нові учасники правила вітання перевірка капча landing channel rules welcome verify captcha onboarding
community-settings-section-relay-list = Реле для розміщення
    .keys = реле сервери розміщення мережа nostr relays servers hosting network
community-settings-section-voice-relays = Голосові реле
    .keys = голосові реле iroh виклики аудіо voice relays calls audio
community-settings-section-ban-list = Заблоковані учасники
    .keys = блокування заблоковані розблокувати вилучені bans banned unban blocked removed
community-settings-section-audit-list = Журнал аудиту
    .keys = аудит журнал історія зміни дії хто коли запис audit log history changes actions who when record

## Checking a relay address as it's added

community-settings-relay-invalid = Це не адреса реле.
community-settings-relay-scheme = Використовуйте wss://, або ws:// для адреси .onion чи .i2p.
community-settings-relay-listed = Це реле вже є в списку.
community-settings-voice-relay-scheme = Голосове реле — це адреса https://.
# $count is the most voice relays a community can list.
community-settings-voice-relays-max = { $count ->
    [one] Щонайбільше { $count } голосове реле.
    [few] Щонайбільше { $count } голосові реле.
    [many] Щонайбільше { $count } голосових реле.
   *[other] Щонайбільше { $count } голосового реле.
}

## Overview

community-settings-new = Нове
community-settings-add-banner = Додати банер
community-settings-no-banner = Без банера
community-settings-change-icon = Змінити значок
community-settings-change-banner = Змінити банер
community-settings-remove = Видалити
community-settings-remove-banner = Видалити банер
community-settings-name = Назва спільноти
community-settings-icon-hint = Значок показується на панелі та поруч із кожним запрошенням. Квадратні зображення обрізаються найкраще.
community-settings-description-hint = Про що ця спільнота
community-settings-system-messages = Повідомлення про приєднання та вихід
community-settings-system-messages-hint = У приватному каналі їх бачать лише учасники, які можуть його читати.
community-settings-landing = Звідки починають нові учасники
community-settings-landing-hint = Він відкривається першим після приєднання, доки вони не оберуть інший канал.
community-settings-landing-first = Перший канал, який вони можуть читати
community-settings-system-messages-off = Вимкнено

## Relays

community-settings-auth-tip = Що означає AUTH
community-settings-add = Додати
community-settings-no-relays = Для цієї спільноти не записано жодного реле.
community-settings-iroh-relays = Використовуються публічні реле iroh від n0.
community-settings-learn-more = Докладніше
community-settings-relays-lede = Кожне повідомлення, канал і список учасників цієї спільноти живуть на цих реле з наскрізним шифруванням.
community-settings-relays-hint = Нове реле перевіряється й отримує всю історію спільноти, перш ніж хтось на нього перейде, а старі реле повідомляють учасникам, куди всі перейшли.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Голосові канали з’єднуються через ці реле з наскрізним шифруванням. Кожне реле бачить, звідки підключаються учасники виклику.

## Bans

community-settings-no-matches = Збігів немає.
community-settings-no-bans = У цій спільноті ніхто не заблокований.
# $count is how many banned members the list shows.
community-settings-select-all = Вибрати все ({ $count })
community-settings-deselect-all = Скасувати вибір ({ $count })
community-settings-select-matches = Вибрати збіги ({ $count })
community-settings-deselect-matches = Скасувати вибір збігів ({ $count })
community-settings-bans-lede = Заблокованого учасника заглушено в усій спільноті, і він не може приєднатися знову, доки його не розблокують.
# How full the ban list is. $count is how many are banned, $max the most it holds.
community-settings-bans-count = { $count } з { $max }
community-settings-unban-all = Розблокувати всіх
community-settings-unban = Розблокувати: { $count }
community-settings-unbanning = Розблокування: { $count }...
# $count is how many banned members are selected.
community-settings-selected = Вибрано учасників: { $count }
community-settings-clear = Очистити

## Audit Log

community-settings-audit-reading = Читання історії цієї спільноти…
community-settings-audit-empty = Тут ще нічого не відбувалося.
community-settings-show-more = Показати більше
community-settings-audit-compacted = Частину історії до ротації ключа, якої цей пристрій не застав, прочитати не вдається.
community-settings-sync-report = Звіт синхронізації
community-settings-refresh = Оновити
community-settings-audit-lede = Кожна зміна цієї спільноти, підписана тим, хто її зробив.

## The save bar

# $percent is how much of an upload has gone.
community-settings-saving-progress = Збереження { $percent }%
community-settings-saving = Збереження...
community-settings-save-before-closing = Збережіть або скиньте зміни перед закриттям
community-settings-unsaved = Є незбережені зміни
community-settings-reset = Скинути
community-settings-save = Зберегти зміни

community-settings-unnamed = Спільнота

## Sync Report

community-settings-report-reading = Читання площини керування…
community-settings-report-flagged = Варто переглянути
community-settings-report-full = Повний звіт
community-settings-report-lede = Як цей пристрій бачить спільноту. Лише версії та короткі ID, безпечно ділитися.
community-settings-report-close = Закрити
community-settings-report-copy = Копіювати звіт

## Leaving or deleting a community

community-settings-not-deleted = Не видалено
community-settings-not-deleted-text = Назва не збіглася, тож нічого не змінено.
community-settings-delete-failed = Не вдалося видалити
community-settings-leave-failed = Не вдалося вийти

## Relays

community-settings-auth-title = Це реле використовує AUTH
community-settings-auth-text = Реле з AUTH просять кожен застосунок входити за допомогою свого ключа Nostr. Vector входить від вашого імені, тож реле може пов’язати ваш npub із цією спільнотою щоразу, коли ви підключаєтеся. Без AUTH реле бачить цю спільноту лише через анонімні ключі Concord.

    Для швидших з’єднань і більшої приватності використовуйте реле без AUTH.
# $max is the most relays a community can have.
community-settings-relays-max = Щонайбільше реле: { $max }.
community-settings-relays-checking = Перевірка нових реле
community-settings-relay-refused = Це реле не може розміщувати спільноту
# $relay is the relay's address.
community-settings-relay-cant-hold = { $relay } не може вмістити цю спільноту.
community-settings-move-title = Перед перенесенням спільноти
community-settings-move-text = { $cautions }<br><br>Усе одно перенести?
community-settings-move-anyway = Усе одно перенести
community-settings-moving = Перенесення на нові реле
community-settings-moved = Усі підуть за спільнотою на її нові реле
community-settings-moved-gaps = Перенесено, з кількома прогалинами
community-settings-unban-failed = Не вдалося розблокувати
community-settings-report-copied = Звіт синхронізації скопійовано
community-settings-report-unread = Не вдалося прочитати звіт.
community-settings-audit-unread = Не вдалося прочитати журнал аудиту.

## What could go wrong moving to these relays

community-settings-caution-throttled = { $relays } уповільнили короткий сплеск тестових подій. Спільнота на реле з обмеженням швидкості може втрачати публікації та розсинхронізовуватися, коли навантаження високе.
community-settings-caution-tor = { $count ->
    [one] { $relays } доступне лише через Tor. Учасники, що користуються Vector через стандартне з’єднання або I2P, не зможуть до нього дістатися.
    [few] { $relays } доступні лише через Tor. Учасники, що користуються Vector через стандартне з’єднання або I2P, не зможуть до них дістатися.
    [many] { $relays } доступні лише через Tor. Учасники, що користуються Vector через стандартне з’єднання або I2P, не зможуть до них дістатися.
   *[other] { $relays } доступні лише через Tor. Учасники, що користуються Vector через стандартне з’єднання або I2P, не зможуть до них дістатися.
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } доступне лише через Tor. Учасники, що користуються Vector через стандартне з’єднання або I2P, не зможуть до нього дістатися, а без жодного іншого реле вони втратять цю спільноту.
    [few] { $relays } доступні лише через Tor. Учасники, що користуються Vector через стандартне з’єднання або I2P, не зможуть до них дістатися, а без жодного іншого реле вони втратять цю спільноту.
    [many] { $relays } доступні лише через Tor. Учасники, що користуються Vector через стандартне з’єднання або I2P, не зможуть до них дістатися, а без жодного іншого реле вони втратять цю спільноту.
   *[other] { $relays } доступні лише через Tor. Учасники, що користуються Vector через стандартне з’єднання або I2P, не зможуть до них дістатися, а без жодного іншого реле вони втратять цю спільноту.
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } доступне лише через I2P. Учасники, що користуються Vector через стандартне з’єднання або Tor, не зможуть до нього дістатися.
    [few] { $relays } доступні лише через I2P. Учасники, що користуються Vector через стандартне з’єднання або Tor, не зможуть до них дістатися.
    [many] { $relays } доступні лише через I2P. Учасники, що користуються Vector через стандартне з’єднання або Tor, не зможуть до них дістатися.
   *[other] { $relays } доступні лише через I2P. Учасники, що користуються Vector через стандартне з’єднання або Tor, не зможуть до них дістатися.
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } доступне лише через I2P. Учасники, що користуються Vector через стандартне з’єднання або Tor, не зможуть до нього дістатися, а без жодного іншого реле вони втратять цю спільноту.
    [few] { $relays } доступні лише через I2P. Учасники, що користуються Vector через стандартне з’єднання або Tor, не зможуть до них дістатися, а без жодного іншого реле вони втратять цю спільноту.
    [many] { $relays } доступні лише через I2P. Учасники, що користуються Vector через стандартне з’єднання або Tor, не зможуть до них дістатися, а без жодного іншого реле вони втратять цю спільноту.
   *[other] { $relays } доступні лише через I2P. Учасники, що користуються Vector через стандартне з’єднання або Tor, не зможуть до них дістатися, а без жодного іншого реле вони втратять цю спільноту.
}

## Changing a community's icon or banner

community-art-upload-stopped = Вивантаження зупинено
community-art-icon-failed = Не вдалося оновити значок
community-art-pick-icon = Виберіть значок спільноти
community-art-pick-image = Виберіть зображення
community-art-unreadable = Це зображення не вдалося прочитати
