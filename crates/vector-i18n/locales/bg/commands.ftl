command-text-arg = Съобщението за оцветяване
command-message-arg = Какво да се каже преди него
command-rainbow = Изпрати съобщението си в цветовете на дъгата
command-gradient = Премини в съобщението си от един цвят към друг
command-gradient-from = Цветът в началото: име или #hex
command-gradient-to = Цветът в края: име или #hex
command-colour = Изпрати съобщението си в един цвят
command-colour-arg = Цветът: име или #hex
command-time = Час, който всеки вижда в своя часови пояс
command-time-arg = Като “friday 8pm” или “in 2 hours”
command-face = Добави { $face } към съобщението си
command-coinflip = Хвърли монета: ези или тура
command-coinflip-heads = 🪙 Хвърляне на монета: **Ези**
command-coinflip-tails = 🪙 Хвърляне на монета: **Тура**
command-translate = Преведи съобщението си и го редактирай, преди да го изпратиш
command-translate-language = Език или неговият код, например „ja“ или „German“
command-translate-text = Какво да се преведе
command-translate-unknown = /translate: „{ $language }“ не е език, на който Vector може да превежда

command-arg-too-long = „{ $name }“ е твърде дълго (най-много 1024 знака)
command-arg-whole-number = „{ $name }“ трябва да е цяло число
command-arg-number = „{ $name }“ трябва да е число
command-arg-bool = „{ $name }“ трябва да е true или false
command-arg-user = „{ $name }“ трябва да е потребител (npub)
command-arg-choice = „{ $name }“ трябва да е едно от: { $choices }
command-arg-colour = „{ $name }“ трябва да е име на цвят или #hex
command-arg-missing = Липсва задължителният аргумент „{ $name }“
command-unclosed-quote = Незатворена кавичка в /{ $command }
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] Зареждане на { $count } бот…
   *[other] Зареждане на { $count } бота…
}
command-finding-bots = Търсене на ботове…
command-recent = Наскоро ползвани
command-checking-updates = Проверка за актуализации
command-using = Ползваш <b>{ $command }</b> с <bot>{ $bot }</bot>
