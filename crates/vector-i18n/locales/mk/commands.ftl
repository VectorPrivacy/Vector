### mk: machine-drafted, awaiting review by native speakers.

command-text-arg = Пораката што ќе се обои

command-message-arg = Што да стои пред тоа

command-rainbow = Испрати ја пораката во боите на виножитото

command-gradient = Прелеј ја пораката од една боја во друга

command-gradient-from = Почетна боја: име или #hex

command-gradient-to = Крајна боја: име или #hex

command-colour = Испрати ја пораката во една боја

command-colour-arg = Боја: име или #hex

command-time = Време што секој го гледа во својата временска зона

command-time-arg = На пример „friday 8pm“ или „in 2 hours“

command-face = Додај { $face } во пораката

command-coinflip = Фрли паричка: глава или петка

command-coinflip-heads = 🪙 Фрлање паричка: **глава**

command-coinflip-tails = 🪙 Фрлање паричка: **петка**

command-translate = Преведи ја пораката, па доуреди ја пред испраќање

command-translate-language = Јазик или неговиот код, на пример „ja“ или „German“

command-translate-text = Што да се преведе

command-translate-unknown = /translate: Vector не може да преведува на „{ $language }“

command-arg-too-long = „{ $name }“ е предолго (најмногу 1024 знаци)

command-arg-whole-number = „{ $name }“ мора да биде цел број

command-arg-number = „{ $name }“ мора да биде број

command-arg-bool = „{ $name }“ мора да биде true или false

command-arg-user = „{ $name }“ мора да биде корисник (npub)

command-arg-choice = „{ $name }“ мора да биде едно од: { $choices }

command-arg-colour = „{ $name }“ мора да биде име на боја или #hex

command-arg-missing = Недостига задолжителниот аргумент „{ $name }“

command-unclosed-quote = Незатворен наводник во /{ $command }

command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] Се вчитува { $count } бот…
   *[other] Се вчитуваат { $count } ботови…
}

command-finding-bots = Се бараат ботови…

command-recent = Неодамна користени

command-checking-updates = Се проверува за ажурирања

command-using = Се користи <b>{ $command }</b> од <bot>{ $bot }</bot>
