### uk: machine-drafted, awaiting review by native speakers.

security-pin = PIN-код
security-password = Пароль
security-pin-desc = 6-значний код. Швидко й зручно.
security-password-desc = Текстовий пароль. Безпечніше, але повільніше вводити.
security-continue = Продовжити

security-checking-pin = Перевірка PIN-коду…
security-checking-password = Перевірка пароля…
security-incorrect-pin = Хибний PIN-код, спробуйте ще раз.
security-incorrect-password = Хибний пароль, спробуйте ще раз.
security-locked-minutes = Забагато хибних спроб. Спробуйте знову за { $count } хв.
security-locked-seconds = Забагато хибних спроб. Спробуйте знову за { $count } с.
security-verify-failed = Не вдалося перевірити

security-pin-rules = Введіть 6-значний PIN-код.
security-password-rules = Введіть пароль (від 4 символів).
security-password-short = Закороткий. Використайте щонайменше 4 символи.
security-create-pin = Створити PIN-код
security-create-password = Створити пароль
security-confirm-pin = Підтвердьте PIN-код
security-confirm-password = Підтвердьте пароль
security-reenter-pin = Введіть PIN-код ще раз.
security-reenter-password = Введіть пароль ще раз.
security-mismatch-pin = PIN-коди не збігаються. Спробуйте ще раз.
security-mismatch-password = Паролі не збігаються. Спробуйте ще раз.

security-enable-title = Налаштування шифрування
security-enable-text = Виберіть, як захистити ваші локальні дані. Відновлення неможливе, якщо ви забудете!
security-enabling = Увімкнення шифрування
security-enabled = Шифрування ввімкнено
security-enable-failed = Помилка шифрування
security-enable-failed-text = Не вдалося ввімкнути шифрування: { $error }

security-disable-title = Вимкнути шифрування?
security-disable-text = Усі ваші локальні дані буде розшифровано, а захист PIN-кодом знято.<br><br><b>Ваші повідомлення й ключі зберігатимуться відкритим текстом.</b><br><br>Це корисно для швидшого запуску застосунку на особистих пристроях, але знижує безпеку, якщо пристрій буде втрачено чи викрадено.
security-disable-enter-pin = Введіть PIN-код
security-disable-enter-password = Введіть пароль
security-disable-lead-pin = Введіть PIN-код, щоб вимкнути локальне шифрування.
security-disable-lead-password = Введіть пароль, щоб вимкнути локальне шифрування.
security-disabling = Вимкнення шифрування
security-disabled = Шифрування вимкнено
security-disable-failed = Не вдалося розшифрувати
security-disable-failed-text = Не вдалося вимкнути шифрування: { $error }

security-current-pin = Введіть поточний PIN-код
security-current-password = Введіть поточний пароль
security-current-lead-pin = Щоб продовжити, введіть поточний PIN-код.
security-current-lead-password = Щоб продовжити, введіть поточний пароль.
security-change-pin = Змінити PIN-код
security-change-password = Змінити пароль
security-change-text = Виберіть новий тип захисту й облікові дані.
security-changing = Зміна облікових даних
security-changed = Спосіб розблокування оновлено
security-change-failed = Не вдалося перешифрувати
security-change-failed-text = Не вдалося змінити облікові дані: { $error }

security-preparing = Підготовка...
security-phase-decrypting = Розшифрування повідомлень... { $done } / { $total }
security-phase-encrypting = Шифрування повідомлень... { $done } / { $total }
security-phase-rekeying = Перешифрування повідомлень... { $done } / { $total }
security-phase-finalizing = Завершення...
security-dont-close = Не закривайте застосунок під час цього процесу

security-keys-ask = Показати приватні ключі?
security-keys-title = Ваші ключі
security-keys-enter = Показати приватні ключі
security-keys-lead-pin = Введіть PIN-код, щоб показати ключі.
security-keys-lead-password = Введіть пароль, щоб показати ключі.
security-keys-transfer = Увійти на іншому пристрої
security-keys-transfer-hint = Щоб користуватися Vector на іншому пристрої, скористайтеся кнопкою <b>{ $button }</b>. Це швидше, і ваші ключі ніколи не залишають цей пристрій у вигляді, який міг би прочитати хтось інший.
security-keys-warning = Показуйте ключі лише для того, щоб зберегти їх офлайн або використати в іншому застосунку Nostr. Будь-хто, хто їх побачить, зможе читати ваші повідомлення й діяти від вашого імені.
security-keys-proceed = Усе одно показати ключі
security-keys-lead = Ваші ключі — це ваш обліковий запис. Будь-хто з ними може читати ваші повідомлення й говорити від вашого імені. <b>Запишіть їх офлайн і ніколи не діліться.</b>
security-keys-seed = Секретна фраза
security-keys-nsec = Приватний ключ
security-keys-copy = Копіювати
security-keys-reveal = Торкніться, щоб показати
security-keys-done = Готово
security-keys-moving = Переходите на інший пристрій? Увійдіть там за кодом
security-export-failed = Не вдалося експортувати

security-migration-running = Міграція вже триває
security-wait-for-change = Дочекайтеся завершення зміни шифрування
security-not-enabled = Локальне шифрування не ввімкнено
security-already-enabled = Шифрування вже ввімкнено
security-account-changed = Обліковий запис змінився, нічого не змінено
security-export-external = Це обліковий запис із зовнішнім застосунком підпису. Ваш ключ особи зберігається в застосунку підпису й ніколи не на цьому пристрої, тож експортувати тут нічого.
security-export-account-changed = Обліковий запис змінився, тож нічого не експортовано

security-rekey-starting = Запуск...
security-rekey-keep-open = Не закривайте застосунок під час цього процесу

security-biometric-offer-title = Захистити біометрією?
security-biometric-offer-text = Розблоковуйте Vector відбитком пальця, обличчям або PIN-кодом пристрою. Запам’ятовувати PIN-код Vector не потрібно.<br><br>Виберіть «Скасувати», щоб натомість встановити PIN-код або пароль.
security-use-biometrics = Використати біометрію
security-biometric-warning-title = Перш ніж продовжити
security-biometric-warning-text = Vector буде захищено блокуванням екрана вашого пристрою: відбитком пальця, обличчям або PIN-кодом пристрою.<br><br><b>Не вимикайте блокування екрана телефона, не вимкнувши спершу локальне шифрування у Vector</b>, інакше цей пристрій втратить доступ до своїх зашифрованих даних, і вам доведеться знову входити за своїми ключами.<br><br>Змінювати PIN-код чи додавати відбитки завжди безпечно.
security-biometric-rejected = Біометричне обладнання відхилило ключ, спробуйте ще раз
security-biometric-failed = Не вдалося ввімкнути біометрію
security-switch-credential-title = Перейти на PIN-код або пароль
security-switch-credential-text = Виберіть облікові дані, якими відтепер розблоковуватиметься Vector. Відновлення неможливе, якщо ви їх забудете!
security-switch-biometric-lead-pin = Введіть поточний PIN-код, щоб перейти на розблокування біометрією.
security-switch-biometric-lead-password = Введіть поточний пароль, щоб перейти на розблокування біометрією.
security-now-biometric = Тепер розблокування біометрією
security-switch-failed = Не вдалося перейти
