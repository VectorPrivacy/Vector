security-pin = ПИН
security-password = Парола
security-pin-desc = 6-цифрен код. Бърз и удобен.
security-password-desc = Текстова парола. По-сигурна, но по-бавна за въвеждане.
security-continue = Продължи

security-checking-pin = Проверка на ПИН…
security-checking-password = Проверка на паролата…
security-incorrect-pin = Грешен ПИН, опитай пак.
security-incorrect-password = Грешна парола, опитай пак.
security-locked-minutes = Твърде много грешни опити. Опитай пак след { $count } мин.
security-locked-seconds = Твърде много грешни опити. Опитай пак след { $count } сек.
security-verify-failed = Проверката не можа да се извърши

security-pin-rules = Въведи 6-цифрен ПИН.
security-password-rules = Въведи парола (поне 4 знака).
security-password-short = Твърде къса. Ползвай поне 4 знака.
security-create-pin = Създай ПИН
security-create-password = Създай парола
security-confirm-pin = Потвърди ПИН
security-confirm-password = Потвърди паролата
security-reenter-pin = Въведи ПИН отново.
security-reenter-password = Въведи паролата отново.
security-mismatch-pin = ПИН кодовете не съвпадат. Опитай пак.
security-mismatch-password = Паролите не съвпадат. Опитай пак.

security-enable-title = Настройване на криптиране
security-enable-text = Избери как да защитиш локалните си данни. Ако забравиш, няма възстановяване!
security-enabling = Включване на криптирането
security-enabled = Криптирането е включено
security-enable-failed = Криптирането не успя
security-enable-failed-text = Криптирането не можа да се включи: { $error }

security-disable-title = Да изключим ли криптирането?
security-disable-text = Това ще декриптира всичките ти локални данни и ще премахне защитата с ПИН.<br><br><b>Съобщенията и ключовете ти ще се пазят като обикновен текст.</b><br><br>Това е полезно за по-бързо стартиране на приложението на лични устройства, но намалява сигурността, ако устройството бъде изгубено или откраднато.
security-disable-enter-pin = Въведи ПИН
security-disable-enter-password = Въведи парола
security-disable-lead-pin = Въведи ПИН, за да изключиш локалното криптиране.
security-disable-lead-password = Въведи паролата си, за да изключиш локалното криптиране.
security-disabling = Изключване на криптирането
security-disabled = Криптирането е изключено
security-disable-failed = Декриптирането не успя
security-disable-failed-text = Криптирането не можа да се изключи: { $error }

security-current-pin = Въведи текущия ПИН
security-current-password = Въведи текущата парола
security-current-lead-pin = Въведи текущия си ПИН, за да продължиш.
security-current-lead-password = Въведи текущата си парола, за да продължиш.
security-change-pin = Смяна на ПИН
security-change-password = Смяна на паролата
security-change-text = Избери нов вид защита и данни за достъп.
security-changing = Смяна на данните за достъп
security-changed = Начинът за отключване е обновен
security-change-failed = Смяната на ключа не успя
security-change-failed-text = Данните за достъп не можаха да се сменят: { $error }

security-preparing = Подготовка...
security-phase-decrypting = Декриптиране на съобщения... { $done } / { $total }
security-phase-encrypting = Криптиране на съобщения... { $done } / { $total }
security-phase-rekeying = Повторно криптиране на съобщения... { $done } / { $total }
security-phase-finalizing = Завършване...
security-dont-close = Не затваряй приложението, докато това трае

security-keys-ask = Да покажем ли личните ключове?
security-keys-title = Твоите ключове
security-keys-enter = Покажи личните ключове
security-keys-lead-pin = Въведи ПИН, за да покажеш ключовете си.
security-keys-lead-password = Въведи паролата си, за да покажеш ключовете си.
security-keys-transfer = Вход на друго устройство
security-keys-transfer-hint = За да ползваш Vector на друго устройство, ползвай <b>{ $button }</b>. По-бързо е, а ключовете ти никога не напускат това устройство във вид, който друг може да прочете.
security-keys-warning = Показвай ключовете си само за да ги архивираш офлайн или да ги ползваш в друго приложение за Nostr. Който ги види, може да чете съобщенията ти и да действа като теб.
security-keys-proceed = Покажи ключовете въпреки това
security-keys-lead = Ключовете ти са твоят акаунт. Който ги има, може да чете съобщенията ти и да говори като теб. <b>Запиши ги офлайн и никога не ги споделяй.</b>
security-keys-seed = Фраза за възстановяване
security-keys-nsec = Личен ключ
security-keys-copy = Копирай
security-keys-reveal = Докосни, за да покажеш
security-keys-done = Готово
security-keys-moving = Местиш се на друго устройство? Влез там с код
security-export-failed = Експортирането не успя

security-migration-running = Миграцията вече върви
security-wait-for-change = Изчакай промяната в криптирането да приключи
security-not-enabled = Локалното криптиране не е включено
security-already-enabled = Криптирането вече е включено
security-account-changed = Акаунтът е сменен, нищо не е променено
security-export-external = Това е акаунт с отдалечен подписващ. Ключът за самоличност е в приложението ти за подписване, никога на това устройство, така че тук няма какво да се експортира.
security-export-account-changed = Акаунтът е сменен, така че нищо не е експортирано

security-rekey-starting = Стартиране...
security-rekey-keep-open = Не затваряй приложението, докато това трае

security-biometric-offer-title = Да защитим ли с биометрия?
security-biometric-offer-text = Отключвай Vector с пръстов отпечатък, лице или ПИН на устройството. Без ПИН на Vector за помнене.<br><br>Избери „Отказ“, за да зададеш ПИН или парола вместо това.
security-use-biometrics = Ползвай биометрия
security-biometric-warning-title = Преди да продължиш
security-biometric-warning-text = Vector ще бъде защитен със заключването на екрана на устройството ти: пръстов отпечатък, лице или ПИН на устройството.<br><br><b>Не махай заключването на екрана на телефона, без първо да изключиш локалното криптиране във Vector</b>, иначе това устройство губи достъп до криптираните си данни и ще трябва да влезеш отново с ключовете си.<br><br>Смяната на ПИН или добавянето на отпечатъци винаги е безопасно.
security-biometric-rejected = Биометричният хардуер отхвърли ключа, опитай пак
security-biometric-failed = Биометрията не можа да се включи
security-switch-credential-title = Преминаване към ПИН или парола
security-switch-credential-text = Избери данните за достъп, с които ще се отключва Vector оттук нататък. Ако ги забравиш, няма възстановяване!
security-switch-biometric-lead-pin = Въведи текущия си ПИН, за да преминеш към биометрично отключване.
security-switch-biometric-lead-password = Въведи текущата си парола, за да преминеш към биометрично отключване.
security-now-biometric = Вече се отключва с биометрия
security-switch-failed = Преминаването не успя
