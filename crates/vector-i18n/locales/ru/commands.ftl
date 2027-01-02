### ru: machine-drafted, awaiting review by native speakers.

command-text-arg = Сообщение, которое раскрасить
command-message-arg = Что написать перед ним
command-rainbow = Отправьте сообщение в цветах радуги
command-gradient = Плавный переход от одного цвета к другому
command-gradient-from = Начальный цвет: название или #hex
command-gradient-to = Конечный цвет: название или #hex
command-colour = Отправьте сообщение одним цветом
command-colour-arg = Цвет: название или #hex
command-time = Время, которое каждый видит в своём часовом поясе
command-time-arg = Например «friday 8pm» или «in 2 hours»
command-face = Добавьте { $face } к сообщению
command-coinflip = Подбросьте монету: орёл или решка
command-coinflip-heads = 🪙 Монетка: **орёл**
command-coinflip-tails = 🪙 Монетка: **решка**
command-translate = Перевести сообщение и поправить его перед отправкой
command-translate-language = Язык или его код, например ja или German
command-translate-text = Что перевести
command-translate-unknown = /translate: на «{ $language }» Vector переводить не умеет

command-arg-too-long = «{ $name }»: слишком длинно (максимум 1024 символа)
command-arg-whole-number = «{ $name }»: нужно целое число
command-arg-number = «{ $name }»: нужно число
command-arg-bool = «{ $name }»: нужно true или false
command-arg-user = «{ $name }»: нужен пользователь (npub)
command-arg-choice = «{ $name }»: выберите одно из: { $choices }
command-arg-colour = «{ $name }»: нужно название цвета или #hex
command-arg-missing = Не заполнено: «{ $name }»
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
command-using = <b>{ $command }</b> через бота <bot>{ $bot }</bot>
