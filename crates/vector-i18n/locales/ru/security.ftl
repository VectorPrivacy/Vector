### ru: machine-drafted, awaiting review by native speakers.

## The two ways to protect local data.

security-pin = PIN-код
security-password = Пароль
security-pin-desc = 6-значный код. Быстро и удобно.
security-password-desc = Текстовый пароль. Надёжнее, но вводить дольше.
security-continue = Продолжить

## Checking the PIN or password you entered.

security-checking-pin = Проверка PIN-кода…
security-checking-password = Проверка пароля…
security-incorrect-pin = Неверный PIN-код, повторите.
security-incorrect-password = Неверный пароль, повторите.
security-locked-minutes = Слишком много неверных попыток. Повторите через { $count } мин.
security-locked-seconds = Слишком много неверных попыток. Повторите через { $count } с.
security-verify-failed = Не удалось проверить

## Choosing a new PIN or password

security-pin-rules = Введите 6-значный PIN-код.
security-password-rules = Введите пароль (от 4 символов).
security-password-short = Слишком короткий. Не менее 4 символов.
security-create-pin = Создайте PIN-код
security-create-password = Создайте пароль
security-confirm-pin = Подтвердите PIN-код
security-confirm-password = Подтвердите пароль
security-reenter-pin = Повторите PIN-код.
security-reenter-password = Повторите пароль.
security-mismatch-pin = PIN-коды не совпали. Повторите.
security-mismatch-password = Пароли не совпали. Повторите.

## Turning encryption on

security-enable-title = Настройка шифрования
security-enable-text = Выберите, как защитить локальные данные. Если вы забудете, восстановить доступ будет невозможно!
security-enabling = Включение шифрования
security-enabled = Шифрование включено
security-enable-failed = Ошибка шифрования
security-enable-failed-text = Не удалось включить шифрование: { $error }

## Turning encryption off

security-disable-title = Отключить шифрование?
security-disable-text = Все ваши локальные данные будут расшифрованы, а защита PIN-кодом снята.<br><br><b>Сообщения и ключи будут храниться в открытом виде.</b><br><br>Это ускоряет запуск приложения на личных устройствах, но снижает безопасность при потере или краже устройства.
security-disable-enter-pin = Введите PIN-код
security-disable-enter-password = Введите пароль
security-disable-lead-pin = Введите PIN-код, чтобы отключить локальное шифрование.
security-disable-lead-password = Введите пароль, чтобы отключить локальное шифрование.
security-disabling = Отключение шифрования
security-disabled = Шифрование отключено
security-disable-failed = Ошибка расшифровки
security-disable-failed-text = Не удалось отключить шифрование: { $error }

## Changing the PIN or password

security-current-pin = Введите текущий PIN-код
security-current-password = Введите текущий пароль
security-current-lead-pin = Введите текущий PIN-код, чтобы продолжить.
security-current-lead-password = Введите текущий пароль, чтобы продолжить.
security-change-pin = Сменить PIN-код
security-change-password = Сменить пароль
security-change-text = Выберите новый тип защиты и данные для входа.
security-changing = Смена данных для входа
security-changed = Способ разблокировки обновлён
security-change-failed = Не удалось сменить ключ
security-change-failed-text = Не удалось сменить данные для входа: { $error }

## While data is being encrypted or decrypted

security-preparing = Подготовка…
security-phase-decrypting = Расшифровка сообщений… { $done } / { $total }
security-phase-encrypting = Шифрование сообщений… { $done } / { $total }
security-phase-rekeying = Повторное шифрование сообщений… { $done } / { $total }
security-phase-finalizing = Завершение…
security-dont-close = Не закрывайте приложение, пока идёт процесс

## Showing your private keys

security-keys-ask = Показать приватные ключи?
security-keys-title = Ваши ключи
security-keys-enter = Показать приватные ключи
security-keys-lead-pin = Введите PIN-код, чтобы показать ключи.
security-keys-lead-password = Введите пароль, чтобы показать ключи.
security-keys-transfer = Вход на другом устройстве
security-keys-transfer-hint = Чтобы пользоваться Vector на другом устройстве, лучше выберите <b>{ $button }</b>. Это быстрее, а ваши ключи не покидают это устройство в виде, который может прочитать кто-то посторонний.
security-keys-warning = Показывайте ключи только для резервной копии офлайн или для другого приложения Nostr. Любой, кто их увидит, сможет читать ваши сообщения и действовать от вашего имени.
security-keys-proceed = Всё равно показать ключи
security-keys-lead = Ваши ключи — это ваш аккаунт. Любой, у кого они есть, может читать ваши сообщения и писать от вашего имени. <b>Запишите их офлайн и никому не передавайте.</b>
security-keys-seed = Секретная фраза
security-keys-nsec = Приватный ключ
security-keys-copy = Копировать
security-keys-reveal = Нажмите, чтобы показать
security-keys-done = Готово
security-keys-moving = Переезжаете на другое устройство? Войдите там по коду
security-export-failed = Ошибка экспорта

## Why an encryption change or key export was refused

security-migration-running = Миграция уже выполняется
security-wait-for-change = Дождитесь завершения смены шифрования
security-not-enabled = Локальное шифрование не включено
security-already-enabled = Шифрование уже включено
security-account-changed = Аккаунт сменился, ничего не изменено
security-export-external = Это аккаунт с внешним подписывающим приложением. Ключ вашей личности хранится в нём, а не на этом устройстве, поэтому экспортировать здесь нечего.
security-export-account-changed = Аккаунт сменился, поэтому ничего не экспортировано

## Changing how the account is encrypted

security-rekey-starting = Запуск…
security-rekey-keep-open = Не закрывайте приложение, пока идёт процесс

## The phone's fingerprint or screen lock as the only credential

security-biometric-offer-title = Защитить биометрией?
security-biometric-offer-text = Разблокируйте Vector отпечатком пальца, лицом или PIN-кодом устройства. Запоминать PIN-код Vector не нужно.<br><br>Нажмите «Отмена», чтобы вместо этого задать PIN-код или пароль.
security-use-biometrics = Использовать биометрию
security-biometric-warning-title = Прежде чем продолжить
security-biometric-warning-text = Vector будет защищён блокировкой экрана вашего устройства: отпечатком пальца, лицом или PIN-кодом устройства.<br><br><b>Не снимайте блокировку экрана телефона, предварительно не отключив локальное шифрование в Vector</b>, иначе это устройство потеряет доступ к своим зашифрованным данным, и вам придётся снова входить со своими ключами.<br><br>Смена PIN-кода или добавление отпечатков всегда безопасны.
security-biometric-rejected = Биометрическое оборудование отклонило ключ, повторите
security-biometric-failed = Не удалось включить биометрию
security-switch-credential-title = Переход на PIN-код или пароль
security-switch-credential-text = Выберите данные, которыми отныне будет разблокироваться Vector. Если вы забудете их, восстановить доступ будет невозможно!
security-switch-biometric-lead-pin = Введите текущий PIN-код, чтобы перейти на биометрическую разблокировку.
security-switch-biometric-lead-password = Введите текущий пароль, чтобы перейти на биометрическую разблокировку.
security-now-biometric = Теперь разблокировка по биометрии
security-switch-failed = Не удалось переключить
