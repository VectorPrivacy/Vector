### ru: machine-drafted, awaiting review by native speakers.

## Approving the transfer with your PIN or password

transfer-approve-title = Подтвердите перенос
transfer-approve-pin = Введите PIN-код, чтобы передать этот аккаунт на новое устройство.
transfer-approve-password = Введите пароль, чтобы передать этот аккаунт на новое устройство.

## The card's title at each step

transfer-title-match = Сверьте число
transfer-title-approve = Войти на новом устройстве?
transfer-title-finishing = Входим
transfer-title-sent = Отправлено
transfer-title-done = Всё готово
transfer-title-stopped = Перенос остановлен
transfer-title-send = Войти на другом устройстве
transfer-title-receive = Войти с другого устройства

## Scanning the other device's code

transfer-pick-lead = На устройстве, где вы уже вошли, откройте настройки и выберите «Войти на другом устройстве». Потом отсканируйте QR-код, который там появится.
transfer-scan = Сканировать QR-код
transfer-text-instead = Ввести код вручную
transfer-scan-other-instead = Отсканировать код другого устройства
transfer-scan-instead = Отсканировать

## Showing a code

transfer-unnamed = Аккаунт без имени
transfer-code-lead-send = На новом устройстве нажмите «Войти», потом «Войти с другого устройства» и отсканируйте этот код или введите его.
transfer-code-lead-receive = На устройстве, где вы уже вошли, откройте настройки, выберите «Войти на другом устройстве» и отсканируйте этот код или введите его.
transfer-copy = Скопировать
transfer-code-copied = Код скопирован
transfer-expires = Действует ещё { $clock }
transfer-expired = Код больше не действует
transfer-new-code = Получить новый код
transfer-type-instead = Ввести код другого устройства

## Typing a code

transfer-enter-lead = Введите код с другого устройства: это число и три слова.
transfer-connect = Подключить
transfer-connecting = Подключаемся…
transfer-show-instead = Показать код на этом устройстве

## Matching the number

transfer-match-lead = Чтобы подтвердить вход, введите это число на другом устройстве.
transfer-signing-in-as = Вы входите как
transfer-approve-warning = Вы даёте другому устройству полный доступ к этому аккаунту, навсегда. <b>Продолжайте, только если прямо сейчас настраиваете своё устройство.</b> Vector никогда не просит об этом, чтобы что-то проверить, разблокировать или куда-то вступить.
transfer-number-label = Число на новом устройстве
transfer-approve = Подтвердить
transfer-deny = Отклонить
transfer-wrong-number = { $count ->
    [one] На новом устройстве другое число. Осталась { $count } попытка.
    [few] На новом устройстве другое число. Осталось { $count } попытки.
    [many] На новом устройстве другое число. Осталось { $count } попыток.
   *[other] На новом устройстве другое число. Осталось { $count } попытки.
}

## Sending and finishing

transfer-sending = Отправляем аккаунт…
transfer-sent-unconfirmed = Аккаунт уже в пути. Закончите вход на новом устройстве.
transfer-sent = Новое устройство входит в аккаунт. Чаты и сообщества загрузятся там сами.
transfer-done = Готово
transfer-signing-in = Входим…
transfer-try-again = Повторить

## When it stops

transfer-stopped-early = Перенос прервался, не успев начаться
transfer-ended = Перенос завершён
transfer-stopped = Перенос остановлен.
transfer-arrival-expired = Полученные данные устарели. Начните заново.
transfer-finish-failed = Не удалось завершить вход: { $error }

## Why an account transfer was refused

transfer-not-waiting = Перенос больше не ждёт подтверждения
transfer-signer-account = Ключ этого аккаунта хранится в приложении для подписи, поэтому передавать отсюда нечего. На другом устройстве войдите через него же.
transfer-sign-in-first = Сначала войдите
transfer-account-changed = Аккаунт сменился, поэтому ничего не отправлено
transfer-key-mismatch = Ключ на этом устройстве не от этого аккаунта, поэтому ничего не отправлено
