security-pin = PIN
security-password = Лозинка
security-pin-desc = Шестоцифрени кôд. Брзо и згодно.
security-password-desc = Текстуална лозинка. Безбедније, али спорије за унос.
security-continue = Настави

security-checking-pin = Проверавам твој PIN…
security-checking-password = Проверавам твоју лозинку…
security-incorrect-pin = Нетачан PIN, покушај поново.
security-incorrect-password = Нетачна лозинка, покушај поново.
security-locked-minutes = Превише погрешних покушаја. Покушај поново за { $count } мин.
security-locked-seconds = Превише погрешних покушаја. Покушај поново за { $count } с.
security-verify-failed = Верификација није успела

security-pin-rules = Унеси шестоцифрени PIN.
security-password-rules = Унеси лозинку (4+ знака).
security-password-short = Прекратко. Користи најмање 4 знака.
security-create-pin = Направи PIN
security-create-password = Направи лозинку
security-confirm-pin = Потврди PIN
security-confirm-password = Потврди лозинку
security-reenter-pin = Поново унеси свој PIN.
security-reenter-password = Поново унеси своју лозинку.
security-mismatch-pin = PIN-ови се нису поклопили. Покушај поново.
security-mismatch-password = Лозинке се нису поклопиле. Покушај поново.

security-enable-title = Подеси шифровање
security-enable-text = Изабери како да заштитиш своје локалне податке. Опоравка нема ако заборавиш!
security-enabling = Укључујем шифровање
security-enabled = Шифровање је укључено
security-enable-failed = Шифровање није успело
security-enable-failed-text = Укључивање шифровања није успело: { $error }

security-disable-title = Искључити шифровање?
security-disable-text = Ово ће дешифровати све твоје локалне податке и уклонити заштиту PIN-ом.<br><br><b>Твоје поруке и кључеви биће чувани као обичан текст.</b><br><br>Ово је корисно за бржи почетак апликације на личним уређајима, али смањује безбедност ако се твој уређај изгуби или украде.
security-disable-enter-pin = Унеси PIN
security-disable-enter-password = Унеси лозинку
security-disable-lead-pin = Унеси свој PIN да искључиш локално шифровање.
security-disable-lead-password = Унеси своју лозинку да искључиш локално шифровање.
security-disabling = Искључујем шифровање
security-disabled = Шифровање је искључено
security-disable-failed = Дешифровање није успело
security-disable-failed-text = Искључивање шифровања није успело: { $error }

security-current-pin = Унеси тренутни PIN
security-current-password = Унеси тренутну лозинку
security-current-lead-pin = Унеси свој тренутни PIN да наставиш.
security-current-lead-password = Унеси своју тренутну лозинку да наставиш.
security-change-pin = Промени PIN
security-change-password = Промени лозинку
security-change-text = Изабери нову врсту заштите и приступни податак.
security-changing = Мењам приступни податак
security-changed = Начин откључавања је ажуриран
security-change-failed = Промена кључа није успела
security-change-failed-text = Промена приступног податка није успела: { $error }

security-preparing = Припрема...
security-phase-decrypting = Дешифровање порука... { $done } / { $total }
security-phase-encrypting = Шифровање порука... { $done } / { $total }
security-phase-rekeying = Поновно шифровање порука... { $done } / { $total }
security-phase-finalizing = Завршавање...
security-dont-close = Не затварај апликацију током овог процеса

security-keys-ask = Приказати приватне кључеве?
security-keys-title = Твоји кључеви
security-keys-enter = Прикажи приватне кључеве
security-keys-lead-pin = Унеси свој PIN да прикажеш своје кључеве.
security-keys-lead-password = Унеси своју лозинку да прикажеш своје кључеве.
security-keys-transfer = Пријави се на другом уређају
security-keys-transfer-hint = Да користиш Vector на другом уређају, употреби <b>{ $button }</b>. Брже је, а твоји кључеви никада не напуштају овај уређај у облику који неко други може да прочита.
security-keys-warning = Приказуј своје кључеве само да направиш резервну копију ван мреже или да их користиш у другој Nostr апликацији. Свако ко их види може да чита твоје поруке и да се представља као ти.
security-keys-proceed = Ипак прикажи кључеве
security-keys-lead = Твоји кључеви су твој налог. Свако ко их има може да чита твоје поруке и да говори у твоје име. <b>Запиши их ван мреже и никада их не дели.</b>
security-keys-seed = Фраза за опоравак
security-keys-nsec = Приватни кључ
security-keys-copy = Копирај
security-keys-reveal = Додирни да прикажеш
security-keys-done = Готово
security-keys-moving = Селиш се на други уређај? Пријави се тамо кôдом
security-export-failed = Извоз није успео

security-migration-running = Миграција је већ у току
security-wait-for-change = Сачекај да се промена шифровања заврши
security-not-enabled = Локално шифровање није укључено
security-already-enabled = Шифровање је већ укључено
security-account-changed = Налог је промењен, ништа није измењено
security-export-external = Ово је налог спољног потписника. Твој кључ идентитета налази се у твојој апликацији потписника, никада на овом уређају, па овде нема шта да се извезе.
security-export-account-changed = Налог се променио, па ништа није извезено

security-rekey-starting = Покретање...
security-rekey-keep-open = Не затварај апликацију током овог процеса

security-biometric-offer-title = Заштити биометријом?
security-biometric-offer-text = Откључај Vector отиском прста, лицем или PIN-ом уређаја. Без Vector PIN-а који треба да памтиш.<br><br>Изабери „Откажи“ да уместо тога поставиш PIN или лозинку.
security-use-biometrics = Користи биометрију
security-biometric-warning-title = Пре него што наставиш
security-biometric-warning-text = Vector ће бити заштићен закључавањем екрана твог уређаја: отиском прста, лицем или PIN-ом уређаја.<br><br><b>Не уклањај закључавање екрана на телефону а да прво не искључиш локално шифровање у Vector-у</b>, иначе овај уређај губи приступ својим шифрованим подацима и мораћеш поново да се пријавиш својим кључевима.<br><br>Промена PIN-а или додавање отисака прстију увек је безбедно.
security-biometric-rejected = Биометријски хардвер је одбио кључ, покушај поново
security-biometric-failed = Биометрија није могла да се укључи
security-switch-credential-title = Пређи на PIN или лозинку
security-switch-credential-text = Изабери приступни податак који ће убудуће откључавати Vector. Опоравка нема ако га заборавиш!
security-switch-biometric-lead-pin = Унеси свој тренутни PIN да пређеш на биометријско откључавање.
security-switch-biometric-lead-password = Унеси своју тренутну лозинку да пређеш на биометријско откључавање.
security-now-biometric = Сада се откључава биометријом
security-switch-failed = Прелазак није успео
