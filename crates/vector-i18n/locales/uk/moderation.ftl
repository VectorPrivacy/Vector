### uk: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = Модерація
moderation-unnamed = Спільнота
moderation-epoch = Епоха { $epoch }
moderation-close = Закрити
moderation-tab-members = Учасники
moderation-tab-policies = Політики
moderation-search = Пошук учасників...

## Lengths of time, written short

moderation-ago-unknown = невідомо
moderation-ago-seconds = { $count } с
moderation-ago-minutes = { $count } хв
moderation-ago-hours = { $count } год
moderation-ago-days = { $count } д
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } р.

## The raid warning

moderation-raid = Рейд: позначених облікових записів — { $count }.
moderation-raid-cohort = Опублікували «{ $sample }»: { $count }.
moderation-raid-burst = Приєдналися протягом { $span } один від одного: { $count }.
moderation-raid-unticked = Позначку з них знято, тож саме їх буде вилучено.
moderation-publishing = Публікація. Не закривайте, доки не завершиться.

## Counts across the top

moderation-stat-members = Учасники
moderation-stat-trusted = Довірені
moderation-stat-staff = Персонал
moderation-stat-flagged = Позначені

## The member list

moderation-filter-all = Усі
moderation-filter-removing = Вилучаються
moderation-filter-staying = Залишаються
moderation-kept-note = Усіх за замовчуванням залишено. Зніміть позначку з учасника, щоб відрізати його під час наступної ротації.
moderation-no-match = Немає відповідних учасників.
moderation-protected = Захищено
moderation-badge-owner = Власник
moderation-badge-you = Ви
moderation-badge-staff = Персонал
moderation-badge-regular = Звичайний
moderation-badge-check = Перевірити
moderation-meta-here = тут <b>{ $age }</b>
moderation-meta-age-unknown = вік невідомий
moderation-meta-messages = <b>{ $count }</b> повід.
moderation-meta-distinct = <b>{ $count }</b> різних
moderation-meta-via = через { $label }

## The footer

moderation-staying = залишаються: <b>{ $count }</b>
moderation-removing = вилучаються: <b>{ $count }</b>
moderation-banlist = список блокувань { $count }/{ $max }
moderation-revoke = Відкликати запрошення: { $count }
moderation-no-invites = Немає посилань-запрошень
moderation-remove-rotate = Вилучити { $count } і змінити ключі
moderation-rotate = Ротація ключів
moderation-ban-rotate-count = Заблокувати { $count } і змінити ключі
moderation-ban-rotate = Заблокувати й змінити ключі
moderation-banlist-full = Список блокувань вміщує { $max }; вільних місць: { $room }. Натомість зробіть ротацію: вона не має обмежень.

## Confirming an action

moderation-revoke-title = Відкликати всі посилання-запрошення
moderation-revoke-text = { $count ->
    [one] Вивести з обігу публічне посилання-запрошення? Той, хто його має, більше не зможе приєднатися. Наявних учасників це не стосується.
   *[other] Вивести з обігу всі публічні посилання-запрошення ({ $count })? Той, хто має будь-яке з них, більше не зможе приєднатися. Наявних учасників це не стосується.
}
moderation-remove-title = Вилучити учасників і змінити ключі
moderation-remove-text = Вилучити зі спільноти учасників ({ $count }), а потім створити нову епоху, за якою зможуть слідувати лише ті, хто залишається ({ $kept }). Їх буде прибрано зі списків учасників у всіх, і вони втратять доступ, але не будуть заблоковані.
moderation-remove-slow = Для кожного учасника публікується окреме вилучення, тож { $count } займе деякий час.
moderation-rotate-title = Ротація ключів
moderation-rotate-text = Створює нову епоху для всіх, хто зараз у спільноті. Використовуйте, коли посилання-запрошення витекло, але всі учасники справжні.
moderation-links-live = Діючих посилань-запрошень: { $count }. Той, хто має будь-яке з них, зможе одразу після цього приєднатися знову. Спершу відкличте їх.
moderation-ban-title = Заблокувати й змінити ключі
moderation-ban-text = Заблокувати учасників ({ $count }) і змінити ключі навколо них. Їх буде додано до списку блокувань, позбавлено будь-яких ролей, і вони не зможуть приєднатися знову, доки їх не розблокують.

## Progress and results

moderation-revoking = Відкликання посилань-запрошень…
moderation-revoked = Відкликано посилань-запрошень: { $count }
moderation-revoked-some = Відкликано { $count }, не вдалося: { $failed }
moderation-revoke-failed = Не вдалося відкликати
moderation-banning = Блокування: { $count }…
moderation-removing-progress = Вилучення { $done }/{ $total }
moderation-removing-percent = { $percent }% — не закривайте, доки не завершиться.
moderation-rotating = Ротація ключів…
moderation-banned = Заблоковано: { $count }, ключі змінено.
moderation-removed = Вилучено: { $count }, ключі змінено.
moderation-removed-refused = Вилучено: { $count }, ключі змінено. Відмовилися: { $refused }.
moderation-rotated = Ключі змінено.
moderation-ban-failed = Не вдалося заблокувати
moderation-ban-unrotated = Заблоковано, але ключі НЕ змінено
moderation-ban-unrotated-text = Заблоковано облікових записів: { $count }; вони не можуть писати. Вони досі мають поточний ключ і можуть ЧИТАТИ, доки не відбудеться ротація. Щоб завершити, скористайтеся «Ротація ключів».
moderation-remove-failed = Не вдалося завершити вилучення
moderation-no-data = Немає даних модерації.
