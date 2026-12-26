### sr: machine-drafted, awaiting review by native speakers.

command-text-arg = Порука коју треба обојити

command-message-arg = Шта рећи пре тога

command-rainbow = Пошаљи поруку у дугиним бојама

command-gradient = Пошаљи поруку која прелази из једне боје у другу

command-gradient-from = Почетна боја: назив или #hex

command-gradient-to = Завршна боја: назив или #hex

command-colour = Пошаљи поруку у једној боји

command-colour-arg = Боја: назив или #hex

command-time = Време које свако види у својој временској зони

command-time-arg = Нпр. „friday 8pm” или „in 2 hours”

command-face = Додај { $face } у поруку

command-coinflip = Баци новчић: писмо или глава

command-coinflip-heads = 🪙 Новчић каже: **Глава**

command-coinflip-tails = 🪙 Новчић каже: **Писмо**

command-translate = Преведи поруку, па је измени пре слања

command-translate-language = Језик или његова ознака, нпр. „ja” или „German”

command-translate-text = Шта треба превести

command-translate-unknown = /translate: Vector не уме да преводи на језик „{ $language }”

command-arg-too-long = „{ $name }” је предугачко (највише 1024 знака)

command-arg-whole-number = „{ $name }” мора да буде цео број

command-arg-number = „{ $name }” мора да буде број

command-arg-bool = „{ $name }” мора да буде true или false

command-arg-user = „{ $name }” мора да буде корисник (npub)

command-arg-choice = „{ $name }” мора да буде једно од: { $choices }

command-arg-colour = „{ $name }” мора да буде назив боје или #hex

command-arg-missing = Недостаје обавезни аргумент „{ $name }”

command-unclosed-quote = Незатворен наводник у /{ $command }

command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] Учитавање { $count } бота…
    [few] Учитавање { $count } бота…
   *[other] Учитавање { $count } ботова…
}

command-finding-bots = Тражимо ботове…

command-recent = Недавно коришћено

command-checking-updates = Провера ажурирања

command-using = Користиш <b>{ $command }</b> уз бота <bot>{ $bot }</bot>
