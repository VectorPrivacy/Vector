### mk: machine-drafted, awaiting review by native speakers.

policies-relaxed = Опуштено
    .desc = Реагира дури по две совпаѓања во една порака, со помала сигурност.

policies-balanced = Избалансирано
    .desc = Доволно е едно совпаѓање, со сигурноста на самиот шаблон.

policies-strict = Строго
    .desc = Доволно е едно совпаѓање, со поголема сигурност.

policies-sensitivity = Чувствителност

policies-sensitivity-intro = Чувствителноста одредува колку е потребно за да се активира правило и колку е сигурен резултатот.

policies-sensitivity-relaxed = Опуштено: две совпаѓања во една порака, со помала сигурност.

policies-sensitivity-balanced = Избалансирано: едно совпаѓање, со сигурноста на шаблонот.

policies-sensitivity-strict = Строго: едно совпаѓање, со поголема сигурност.

policies-not-ready = Политиката сè уште не е подготвена.

policies-no-rules = Додај барем едно правило пред прегледот.

policies-no-domains = Во едно од правилата нема домени.

policies-no-words = Во едно од правилата нема зборови.

policies-invalid = Политиката не е важечка.

policies-save-failed = Политиката не се зачува

policies-builtin = Стандардни правила на Vector

policies-builtin-running = Внимава на рејдови · работи

policies-builtin-replaced = Заменето со твојата верзија подолу.

policies-inspect = Види ги правилата

policies-active = { $count ->
    [one] { $count } правило · активно
   *[other] { $count } правила · активни
}

policies-paused = { $count ->
    [one] { $count } правило · паузирано
   *[other] { $count } правила · паузирани
}

policies-not-running = Не работи: { $reason }

policies-not-running-invalid = Не работи: неважечка

policies-templates = Почни од шаблон

policies-catches = Фаќа: { $example }

policies-after-another = само откако ќе се активира друго правило

policies-no-channels = Заедницата нема канали.

policies-loading-channels = Се вчитуваат каналите…

policies-words-placeholder = по еден збор во ред

policies-spoiler-placeholder = Филтер за спојлери

policies-preview-failed = Не е подготвено: { $reason }

policies-preview-head = Во последните 7 дена ова би означило { $count ->
    [one] <b>{ $count }</b> член
   *[other] <b>{ $count }</b> членови
} и би посочило { $cited ->
    [one] <b>{ $cited }</b> порака
   *[other] <b>{ $cited }</b> пораки
}.

policies-preview-nothing = { $count ->
    [one] Проверена е { $count } порака и ништо не го активира правилото. Тоа обично е добра вест, но значи и дека прегледот не може да каже дали правилото работи. Пробај со збор за кој знаеш дека бил употребен.
   *[other] Проверени се { $count } пораки и ништо не го активира правилото. Тоа обично е добра вест, но значи и дека прегледот не може да каже дали правилото работи. Пробај со збор за кој знаеш дека бил употребен.
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } порака)
   *[other] { $name } ({ $count } пораки)
}

policies-shielded = { $count ->
    [one] Правилото фати и { $count } доверлив член, поштеден само поради угледот: { $names }. Ако правилото е наменето за рејдови, тогаш фаќа обичен разговор.
   *[other] Правилото фати и { $count } доверливи членови, поштедени само поради угледот: { $names }. Ако правилото е наменето за рејдови, тогаш фаќа обичен разговор.
}

policies-unchecked = Не е проверено тука: { $rules }

policies-suspected = { $score } · сомнително

policies-provable = { $score } · докажливо

policies-checking = Се проверува вистинската историја…

policies-preview = Преглед врз вистинска историја

policies-enable = Вклучи ја политиката

policies-preview-first = Направи преглед пред да ја вклучиш
