### uk: machine-drafted, awaiting review by native speakers.

community-hide-banner = Сховати банер
community-show-banner = Показати банер

## The community's menu

community-invite = Запросити людей
community-nickname = Змінити псевдонім
community-settings = Налаштування спільноти
community-moderation = Модерація
community-flagged = Позначено: { $count }
community-delete = Видалити спільноту
community-leave = Вийти зі спільноти

## A channel's or category's menu

channel-menu-delete = Видалити канал
channel-menu-edit-category = Редагувати категорію
channel-menu-delete-category = Видалити категорію

## Leaving or deleting a community

community-delete-title = Видалити цю спільноту?
community-delete-text = Це назавжди закриє «<b>{ $name }</b>» для всіх, зокрема й для вас. Нові повідомлення надсилати буде неможливо, а приєднатися знову ніхто не зможе. Люди й надалі зможуть видаляти власні минулі повідомлення. Цю дію не можна скасувати.<br><br>Введіть назву спільноти для підтвердження:
community-leave-text = Вийти з «<b>{ $name }</b>»? Щоб приєднатися знову, знадобиться нове запрошення.

## A member posting without a membership on record

community-departed-title = Учасник, що вийшов
community-departed-text = Він вийшов або був вилучений, але досі пише. Це може бути підозріло, пильнуйте його.
community-unannounced-title = Учасник без оголошення
community-unannounced-text = Він приєднався й пише, жодного разу не опублікувавши події приєднання. Це може бути підозріло, пильнуйте його.

community-private-channel = приватний канал
community-name-placeholder = Назва спільноти
community-description-placeholder = Розкажіть, що об’єднує всіх тут

## Setting a nickname in a community

community-nickname-title = Змінити псевдонім
community-nickname-title-other = Змінити псевдонім: { $name }
community-nickname-placeholder = Псевдонім
community-nickname-text-mine = Його бачитимуть усі в цій спільноті. Залиште порожнім, щоб використовувати власне ім’я.
community-nickname-text-theirs = Його бачитимуть усі в цій спільноті. Залиште порожнім, щоб використовувати їхнє власне ім’я.
community-nickname-failed = Не вдалося встановити псевдонім

## Joining

community-invalid-invite = Недійсне запрошення
community-invalid-invite-text = Не вдалося завантажити це посилання-запрошення.
community-invalid-invite-why = Не вдалося завантажити це посилання-запрошення.

    { $error }
community-invite-loading = Завантаження запрошення до спільноти…
community-join-title = Приєднатися до { $name }?
community-join-text = Вас запрошено приєднатися до { $name }.
community-joining = Приєднання до { $name }…
community-join-failed = Не вдалося приєднатися
community-join-refused = Приєднатися не вдалося
community-removed-by-admin = Адміністратор вилучив вас із цієї спільноти
community-move-failed = Не вдалося перенести

## Opening a go link

go-broken = Це посилання пошкоджене
go-not-member = Ви не в цій спільноті
go-channel-unavailable = Цей канал вам недоступний
go-message-deleted = Це повідомлення видалено
go-message-not-yet = Цього повідомлення ще немає на цьому пристрої
go-message-missing = Цього повідомлення немає на цьому пристрої

## A channel row's buttons, and the header's

community-channel-invite = Запросити людей
community-channel-edit = Редагувати канал
community-channel-chat = Відкрити чат
community-add-channel-to = Додати канал до { $category }
community-chat-options = Параметри чату
community-details-hide = Сховати подробиці
community-details-show = Показати подробиці
community-member-count = { $count ->
    [one] { $count } учасник
    [few] { $count } учасники
    [many] { $count } учасників
   *[other] { $count } учасника
}

## Unread hints

community-unread-messages = Непрочитані повідомлення
community-unread-mentions = Непрочитані згадки

community-no-access-title = Доступу ще немає
community-no-access-text = Ви поки не бачите тут жодного каналу. Вони з’являться, коли вам нададуть роль, яка їх відкриває.
community-keys-wait-title = Відкриваємо ваші канали
community-keys-wait-text = Вас впустили. Канали з’являться, коли їхні ключі дійдуть до цього пристрою.
community-no-channels-title = Каналів поки немає
community-no-channels-wait = У цій спільноті немає каналів. Вони з’являться тут, коли хтось їх додасть.
community-no-channels-create = Створіть перший канал, щоб людям було де поговорити.

## The member list

community-section-admin = Адміністратор
community-section-members = Учасники
community-owner = Власник
community-bot = Бот
community-departed = Пише після виходу
community-unannounced = Приєднання не оголошено
community-members-loading = Завантаження учасників…
community-members-quiet = Ніхто ще не писав. Учасники з’являться тут, щойно щось опублікують.
community-members-no-matches = Збігів немає.

## An invite to a community

community-invite-card = Запрошення до спільноти
community-invite-accept = Прийняти запрошення
community-invite-decline = Відхилити запрошення
community-invite-from = Від
community-invite-owner = Власник
community-invite-sent = Надіслано
community-invite-received = Отримано
community-invite-expires = Спливає
community-invite-accept-short = Прийняти
community-invite-decline-short = Відхилити

## Why a community step failed

community-not-found = Спільноту не знайдено
community-unknown-channel = Невідомий канал спільноти
community-channel-not-found = Канал у спільноті не знайдено
community-channel-needs-name = Каналу потрібна назва
community-no-relays = Немає реле для розміщення спільноти
community-no-media-servers = Серверів Blossom не налаштовано.
community-first-channel = Перший канал спільноти не можна видалити
community-empty-attachment = Порожнє вкладення
community-signer-unavailable = Застосунок підпису недоступний: { $error }
community-upload-failed = Не вдалося вивантажити: { $error }
