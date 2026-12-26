### be: machine-drafted, awaiting review by native speakers.

command-text-arg = Паведамленне, якое трэба зрабіць каляровым

command-message-arg = Што напісаць перад ім

command-rainbow = Адправіць паведамленне ўсімі колерамі вясёлкі

command-gradient = Адправіць паведамленне з плаўным пераходам колераў

command-gradient-from = Пачатковы колер: назва або #hex

command-gradient-to = Канчатковы колер: назва або #hex

command-colour = Адправіць паведамленне адным колерам

command-colour-arg = Колер: назва або #hex

command-time = Час, які кожны бачыць у сваім гадзінным поясе

command-time-arg = Напрыклад, «friday 8pm» або «in 2 hours»

command-face = Дадаць { $face } да паведамлення

command-coinflip = Падкінуць манету: арол ці рэшка

command-coinflip-heads = 🪙 Манета падкінута: **арол**

command-coinflip-tails = 🪙 Манета падкінута: **рэшка**

command-translate = Перакласці паведамленне і паправіць яго перад адпраўкай

command-translate-language = Мова або яе код, напрыклад «ja» або «German»

command-translate-text = Што перакласці

command-translate-unknown = /translate: Vector не перакладае на мову «{ $language }»

command-arg-too-long = «{ $name }»: занадта доўгае значэнне (не больш за 1024 сімвалы)

command-arg-whole-number = «{ $name }»: тут павінен быць цэлы лік

command-arg-number = «{ $name }»: тут павінен быць лік

command-arg-bool = «{ $name }»: дапускаецца толькі true або false

command-arg-user = «{ $name }»: тут павінен быць карыстальнік (npub)

command-arg-choice = «{ $name }»: выберыце адно з гэтага: { $choices }

command-arg-colour = «{ $name }»: тут павінна быць назва колеру або #hex

command-arg-missing = Не хапае абавязковага аргумента «{ $name }»

command-unclosed-quote = Незакрытае двукоссе ў /{ $command }

command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] Загрузка { $count } бота…
    [few] Загрузка { $count } ботаў…
    [many] Загрузка { $count } ботаў…
   *[other] Загрузка { $count } бота…
}

command-finding-bots = Пошук ботаў…

command-recent = Нядаўнія

command-checking-updates = Праверка абнаўленняў

command-using = Каманда <b>{ $command }</b>, бот <bot>{ $bot }</bot>
