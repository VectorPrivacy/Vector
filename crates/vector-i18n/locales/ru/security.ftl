### ru: machine-drafted, awaiting review by native speakers.

## The two ways to protect local data.

security-pin = PIN-код
security-password = Пароль
security-pin-desc = Код из 6 цифр. Быстро и удобно.
security-password-desc = Обычный пароль. Надёжнее, но вводить дольше.
security-continue = Продолжить

## Checking the PIN or password you entered.

security-checking-pin = Проверяем PIN-код…
security-checking-password = Проверяем пароль…
security-incorrect-pin = Неверный PIN-код, попробуйте ещё раз.
security-incorrect-password = Неверный пароль, попробуйте ещё раз.
security-locked-minutes = Слишком много попыток. Попробуйте через { $count } мин.
security-locked-seconds = Слишком много попыток. Попробуйте через { $count } с.
security-verify-failed = Не удалось проверить

## Choosing a new PIN or password

security-pin-rules = Введите PIN-код из 6 цифр.
security-password-rules = Введите пароль (от 4 символов).
security-password-short = Слишком коротко, нужно не меньше 4 символов.
security-create-pin = Придумайте PIN-код
security-create-password = Придумайте пароль
security-confirm-pin = Подтвердите PIN-код
security-confirm-password = Подтвердите пароль
security-reenter-pin = Введите PIN-код ещё раз.
security-reenter-password = Введите пароль ещё раз.
security-mismatch-pin = PIN-коды не совпали. Попробуйте ещё раз.
security-mismatch-password = Пароли не совпали. Попробуйте ещё раз.

## Turning encryption on

security-enable-title = Настройка шифрования
security-enable-text = Выберите, чем защитить данные на этом устройстве. Если забудете, восстановить доступ не получится!
security-enabling = Включаем шифрование
security-enabled = Шифрование включено
security-enable-failed = Не удалось зашифровать
security-enable-failed-text = Не удалось включить шифрование: { $error }

## Turning encryption off

security-disable-title = Отключить шифрование?
security-disable-text = Все данные на этом устройстве расшифруются, а PIN-код больше не понадобится.<br><br><b>Сообщения и ключи будут лежать в открытом виде.</b><br><br>На личном устройстве Vector станет запускаться быстрее, но если его потеряют или украдут, данные окажутся без защиты.
security-disable-enter-pin = Введите PIN-код
security-disable-enter-password = Введите пароль
security-disable-lead-pin = Введите PIN-код, чтобы отключить шифрование на устройстве.
security-disable-lead-password = Введите пароль, чтобы отключить шифрование на устройстве.
security-disabling = Отключаем шифрование
security-disabled = Шифрование отключено
security-disable-failed = Не удалось расшифровать
security-disable-failed-text = Не удалось отключить шифрование: { $error }

## Changing the PIN or password

security-current-pin = Введите нынешний PIN-код
security-current-password = Введите нынешний пароль
security-current-lead-pin = Чтобы продолжить, введите нынешний PIN-код.
security-current-lead-password = Чтобы продолжить, введите нынешний пароль.
security-change-pin = Сменить PIN-код
security-change-password = Сменить пароль
security-change-text = Выберите новый способ защиты и придумайте код или пароль.
security-changing = Меняем PIN-код или пароль
security-changed = Способ разблокировки изменён
security-change-failed = Не удалось сменить ключ
security-change-failed-text = Не удалось сменить PIN-код или пароль: { $error }

## While data is being encrypted or decrypted

security-preparing = Готовимся…
security-phase-decrypting = Расшифровываем сообщения… { $done } / { $total }
security-phase-encrypting = Шифруем сообщения… { $done } / { $total }
security-phase-rekeying = Перешифровываем сообщения… { $done } / { $total }
security-phase-finalizing = Заканчиваем…
security-dont-close = Не закрывайте приложение, пока всё не закончится

## Showing your private keys

security-keys-ask = Показать приватные ключи?
security-keys-title = Ваши ключи
security-keys-enter = Показать приватные ключи
security-keys-lead-pin = Введите PIN-код, чтобы показать ключи.
security-keys-lead-password = Введите пароль, чтобы показать ключи.
security-keys-transfer = Войти на другом устройстве
security-keys-transfer-hint = Чтобы пользоваться Vector на другом устройстве, лучше выберите <b>{ $button }</b>. Так быстрее, и никто посторонний ваши ключи не прочитает.
security-keys-warning = Показывайте ключи, только чтобы записать их на бумаге или войти в другое приложение Nostr. Любой, кто их увидит, сможет читать ваши сообщения и писать от вашего имени.
security-keys-proceed = Всё равно показать
security-keys-lead = Ваши ключи и есть ваш аккаунт. С ними кто угодно может читать ваши сообщения и писать от вашего имени. <b>Запишите их на бумаге и никому не показывайте.</b>
security-keys-seed = Фраза восстановления
security-keys-nsec = Приватный ключ
security-keys-copy = Скопировать
security-keys-reveal = Нажмите, чтобы показать
security-keys-done = Готово
security-keys-moving = Переходите на другое устройство? Там можно войти по коду
security-export-failed = Не удалось экспортировать

## Why an encryption change or key export was refused

security-migration-running = Шифрование уже меняется
security-wait-for-change = Подождите, пока шифрование закончит меняться
security-not-enabled = Шифрование на устройстве выключено
security-already-enabled = Шифрование уже включено
security-account-changed = Аккаунт сменился, ничего не изменено
security-export-external = Этот аккаунт работает через приложение для подписи. Ключ хранится в нём, а не на этом устройстве, поэтому показывать здесь нечего.
security-export-account-changed = Аккаунт сменился, поэтому ничего не экспортировано

## Changing how the account is encrypted

security-rekey-starting = Начинаем…
security-rekey-keep-open = Не закрывайте приложение, пока всё не закончится

## The phone's fingerprint or screen lock as the only credential

security-biometric-offer-title = Включить вход по отпечатку или лицу?
security-biometric-offer-text = Открывайте Vector отпечатком, лицом или PIN-кодом устройства. Отдельный PIN-код запоминать не нужно.<br><br>Если хотите PIN-код или пароль, нажмите «Отмена».
security-use-biometrics = По отпечатку или лицу
security-biometric-warning-title = Прежде чем продолжить
security-biometric-warning-text = Vector будет защищён блокировкой экрана вашего устройства: отпечатком, лицом или PIN-кодом.<br><br><b>Прежде чем убирать блокировку экрана на телефоне, отключите в Vector шифрование на устройстве.</b> Иначе зашифрованные данные здесь больше не открыть, и придётся снова входить со своими ключами.<br><br>Менять PIN-код и добавлять отпечатки можно спокойно.
security-biometric-rejected = Датчик устройства не принял ключ, попробуйте ещё раз
security-biometric-failed = Не удалось включить вход по отпечатку или лицу
security-switch-credential-title = Перейти на PIN-код или пароль
security-switch-credential-text = Выберите, чем теперь открывать Vector: PIN-кодом или паролем. Если забудете, восстановить доступ не получится!
security-switch-biometric-lead-pin = Введите нынешний PIN-код, чтобы перейти на отпечаток или лицо.
security-switch-biometric-lead-password = Введите нынешний пароль, чтобы перейти на отпечаток или лицо.
security-now-biometric = Теперь Vector открывается по отпечатку или лицу
security-switch-failed = Не удалось переключить
