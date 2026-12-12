### ru: machine-drafted, awaiting review by native speakers.

command-text-arg = Сообщение, которое нужно раскрасить
command-message-arg = Что сказать перед ним
command-rainbow = Отправьте сообщение в цветах радуги
command-gradient = Плавно перейдите в сообщении от одного цвета к другому
command-gradient-from = Начальный цвет: название или #hex
command-gradient-to = Конечный цвет: название или #hex
command-colour = Отправьте сообщение одним цветом
command-colour-arg = Цвет: название или #hex
command-time = Время, которое каждый видит в своём часовом поясе
command-time-arg = Например “friday 8pm” или “in 2 hours”
command-face = Добавьте { $face } к сообщению
command-coinflip = Подбросьте монету: орёл или решка
command-coinflip-heads = 🪙 Подбрасывание монеты: **Орёл**
command-coinflip-tails = 🪙 Подбрасывание монеты: **Решка**

command-arg-too-long = «{ $name }» слишком длинное (максимум 1024 символа)
command-arg-whole-number = «{ $name }» должно быть целым числом
command-arg-number = «{ $name }» должно быть числом
command-arg-bool = «{ $name }» должно быть true или false
command-arg-user = «{ $name }» должно быть пользователем (npub)
command-arg-choice = «{ $name }» должно быть одним из: { $choices }
command-arg-colour = «{ $name }» должно быть названием цвета или #hex
command-arg-missing = Не указан обязательный аргумент «{ $name }»
command-unclosed-quote = Не закрыта кавычка в /{ $command }
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] Загрузка { $count } бота…
    [few] Загрузка { $count } ботов…
    [many] Загрузка { $count } ботов…
   *[other] Загрузка { $count } бота…
}
command-finding-bots = Поиск ботов…
command-recent = Недавние
command-checking-updates = Проверка обновлений
command-using = Используется <b>{ $command }</b> с ботом <bot>{ $bot }</bot>
