command-text-arg = Порука коју треба обојити
command-message-arg = Шта да се каже пре тога
command-rainbow = Пошаљи поруку у боји дуге
command-gradient = Претопи поруку из једне боје у другу
command-gradient-from = Боја од које почиње: назив или #hex
command-gradient-to = Боја којом се завршава: назив или #hex
command-colour = Пошаљи поруку у једној боји
command-colour-arg = Њена боја: назив или #hex
command-time = Време које свако види у својој временској зони
command-time-arg = На пример „friday 8pm“ или „in 2 hours“
command-face = Додај { $face } својој поруци
command-coinflip = Баци новчић: глава или писмо
command-coinflip-heads = 🪙 Бацање новчића: **Глава**
command-coinflip-tails = 🪙 Бацање новчића: **Писмо**

command-arg-too-long = „{ $name }“ је предугачак (највише 1024 знака)
command-arg-whole-number = „{ $name }“ мора бити цео број
command-arg-number = „{ $name }“ мора бити број
command-arg-bool = „{ $name }“ мора бити true или false
command-arg-user = „{ $name }“ мора бити корисник (npub)
command-arg-choice = „{ $name }“ мора бити једно од: { $choices }
command-arg-colour = „{ $name }“ мора бити назив боје или #hex
command-arg-missing = Недостаје обавезан аргумент „{ $name }“
command-unclosed-quote = Незатворен наводник у /{ $command }
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] Учитавање { $count } бота…
    [few] Учитавање { $count } бота…
   *[other] Учитавање { $count } ботова…
}
command-finding-bots = Тражим ботове…
command-recent = Недавно коришћено
command-checking-updates = Провера ажурирања
command-using = Користиш <b>{ $command }</b> са ботом <bot>{ $bot }</bot>
