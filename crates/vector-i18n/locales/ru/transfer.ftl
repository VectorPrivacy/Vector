### ru: machine-drafted, awaiting review by native speakers.

## Approving the transfer with your PIN or password

transfer-approve-title = Подтвердите перенос
transfer-approve-pin = Введите PIN-код, чтобы отправить этот аккаунт на новое устройство.
transfer-approve-password = Введите пароль, чтобы отправить этот аккаунт на новое устройство.

## The card's title at each step

transfer-title-match = Проверьте число
transfer-title-approve = Войти на новом устройстве?
transfer-title-finishing = Вход
transfer-title-sent = Отправлено
transfer-title-done = Готово
transfer-title-stopped = Перенос остановлен
transfer-title-send = Вход на другом устройстве
transfer-title-receive = Вход с другого устройства

## Scanning the other device's code

transfer-pick-lead = На устройстве, где вы уже вошли, откройте «Настройки» и выберите «Вход на другом устройстве». Затем отсканируйте показанный QR-код.
transfer-scan = Сканировать QR-код
transfer-text-instead = Ввести текстовый код
transfer-scan-other-instead = Сканировать код другого устройства
transfer-scan-instead = Сканировать

## Showing a code

transfer-unnamed = Аккаунт без имени
transfer-code-lead-send = На новом устройстве нажмите «Войти», затем «Вход с другого устройства» и отсканируйте этот код или введите его.
transfer-code-lead-receive = На устройстве, где вы уже вошли, откройте «Настройки», выберите «Вход на другом устройстве», затем отсканируйте этот код или введите его.
transfer-copy = Копировать
transfer-code-copied = Код скопирован
transfer-expires = Истекает через { $clock }
transfer-expired = Истёк
transfer-new-code = Получить новый код
transfer-type-instead = Ввести код другого устройства

## Typing a code

transfer-enter-lead = Введите код, показанный на другом устройстве. Это число и три слова.
transfer-connect = Подключить
transfer-connecting = Подключение…
transfer-show-instead = Показать код на этом устройстве

## Matching the number

transfer-match-lead = На другом устройстве введите это число для подтверждения.
transfer-signing-in-as = Вход как
transfer-approve-warning = Вы передаёте полный и бессрочный контроль над этим аккаунтом другому устройству. <b>Продолжайте, только если сейчас настраиваете своё собственное устройство.</b> Vector никогда не просит этого для проверки, разблокировки или вступления куда-либо.
transfer-number-label = Число на новом устройстве
transfer-approve = Подтвердить
transfer-deny = Отклонить
transfer-wrong-number = { $count ->
    [one] Это не число на новом устройстве. Осталась { $count } попытка.
    [few] Это не число на новом устройстве. Осталось { $count } попытки.
    [many] Это не число на новом устройстве. Осталось { $count } попыток.
   *[other] Это не число на новом устройстве. Осталось { $count } попытки.
}

## Sending and finishing

transfer-sending = Отправка аккаунта…
transfer-sent-unconfirmed = Ваш аккаунт в пути. Завершите вход на новом устройстве.
transfer-sent = Новое устройство входит в аккаунт. Чаты и сообщества синхронизируются там сами.
transfer-done = Готово
transfer-signing-in = Вход…
transfer-try-again = Повторить

## When it stops

transfer-stopped-early = Перенос остановился, не начавшись
transfer-ended = Перенос завершён
transfer-stopped = Перенос остановлен.
transfer-arrival-expired = Полученный аккаунт устарел. Начните заново.
transfer-finish-failed = Не удалось завершить вход: { $error }

## Why an account transfer was refused

transfer-not-waiting = Перенос больше не ждёт подтверждения
transfer-signer-account = Ключ этого аккаунта хранится в вашем подписывающем приложении, поэтому отсюда отправлять нечего. Войдите через него на другом устройстве.
transfer-sign-in-first = Сначала войдите
transfer-account-changed = Аккаунт сменился, поэтому ничего не отправлено
transfer-key-mismatch = Сохранённый на этом устройстве ключ не соответствует аккаунту, поэтому ничего не отправлено
