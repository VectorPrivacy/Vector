### be: machine-drafted, awaiting review by native speakers.

policies-relaxed = Мяккая
    .desc = Спрацоўвае толькі пасля двух супадзенняў у адным паведамленні, з меншай упэўненасцю.

policies-balanced = Збалансаваная
    .desc = Дастаткова аднаго супадзення, упэўненасць — як у шаблоне.

policies-strict = Строгая
    .desc = Дастаткова аднаго супадзення, з большай упэўненасцю.

policies-sensitivity = Адчувальнасць

policies-sensitivity-intro = Адчувальнасць вызначае, як лёгка спрацоўваюць умовы і наколькі пэўны вынік.

policies-sensitivity-relaxed = Мяккая: два супадзенні ў адным паведамленні, меншая ўпэўненасць.

policies-sensitivity-balanced = Збалансаваная: адно супадзенне, упэўненасць як у шаблоне.

policies-sensitivity-strict = Строгая: адно супадзенне, большая ўпэўненасць.

policies-not-ready = Гэта правіла яшчэ не гатова.

policies-no-rules = Каб праверыць правіла, дадайце хаця б адну ўмову.

policies-no-domains = У адной з умоў няма ніводнага дамена.

policies-no-words = У адной з умоў няма ніводнага слова.

policies-invalid = У правіле ёсць памылка.

policies-save-failed = Не ўдалося захаваць правіла

policies-builtin = Убудаванае правіла Vector

policies-builtin-running = Сочыць за хвалямі рэйдаў · працуе

policies-builtin-replaced = Заменена вашай версіяй ніжэй.

policies-inspect = Паглядзець умовы

policies-active = { $count ->
    [one] { $count } умова · працуе
    [few] { $count } умовы · працуе
    [many] { $count } умоў · працуе
   *[other] { $count } умовы · працуе
}

policies-paused = { $count ->
    [one] { $count } умова · прыпынена
    [few] { $count } умовы · прыпынена
    [many] { $count } умоў · прыпынена
   *[other] { $count } умовы · прыпынена
}

policies-not-running = Не працуе: { $reason }

policies-not-running-invalid = Не працуе: у правіле памылка

policies-templates = Пачаць з шаблона

policies-catches = Ловіць: { $example }

policies-after-another = толькі пасля спрацоўвання іншай умовы

policies-no-channels = У гэтай супольнасці няма каналаў.

policies-loading-channels = Загрузка каналаў…

policies-words-placeholder = па адным слове ў радку

policies-spoiler-placeholder = Фільтр спойлераў

policies-preview-failed = Не гатова: { $reason }

policies-preview-head = За апошнія 7 дзён гэта правіла адзначыла б { $count ->
    [one] <b>{ $count }</b> удзельніка
    [few] <b>{ $count }</b> удзельнікаў
    [many] <b>{ $count }</b> удзельнікаў
   *[other] <b>{ $count }</b> удзельніка
} на падставе { $cited ->
    [one] <b>{ $cited }</b> паведамлення
    [few] <b>{ $cited }</b> паведамленняў
    [many] <b>{ $cited }</b> паведамленняў
   *[other] <b>{ $cited }</b> паведамлення
}.

policies-preview-nothing = Праверана паведамленняў: { $count }, правіла ні разу не спрацавала. Звычайна гэта добрая навіна, але тады і невядома, ці працуе яно наогул. Паспрабуйце слова, якое ў супольнасці дакладна ўжывалі.

policies-shielded-name = { $name } (паведамленняў: { $count })

policies-shielded = { $count ->
    [one] Пад правіла трапіў і { $count } давераны ўдзельнік. Ад пазнакі ўратаваў толькі давер: { $names }.
    [few] Пад правіла трапілі і { $count } давераныя ўдзельнікі. Ад пазнакі ўратаваў толькі давер: { $names }.
    [many] Пад правіла трапілі і { $count } давераных удзельнікаў. Ад пазнакі ўратаваў толькі давер: { $names }.
   *[other] Пад правіла трапілі і { $count } даверанага ўдзельніка. Ад пазнакі ўратаваў толькі давер: { $names }.
} Калі правіла супраць рэйдараў, то цяпер яно ловіць і звычайныя размовы.

policies-unchecked = Тут не праверана: { $rules }

policies-suspected = { $score } · падазрэнне

policies-provable = { $score } · ёсць доказы

policies-checking = Праверка на сапраўднай гісторыі…

policies-preview = Праверыць на сапраўднай гісторыі

policies-enable = Уключыць гэта правіла

policies-preview-first = Спачатку праверце
