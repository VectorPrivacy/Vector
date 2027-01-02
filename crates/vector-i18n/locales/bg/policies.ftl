policies-relaxed = Спокойна
    .desc = Две попадения в едно съобщение, преди да реагира, с по-ниска увереност.
policies-balanced = Балансирана
    .desc = Едно попадение стига, при собствената увереност на този шаблон.
policies-strict = Строга
    .desc = Едно попадение стига, с по-висока увереност.
policies-sensitivity = Чувствителност
policies-sensitivity-intro = Чувствителността определя колко е нужно, за да се задейства правило, и колко сигурен е резултатът.
policies-sensitivity-relaxed = Спокойна: две попадения в едно съобщение, с по-ниска увереност.
policies-sensitivity-balanced = Балансирана: едно попадение, при собствената увереност на шаблона.
policies-sensitivity-strict = Строга: едно попадение, с по-висока увереност.

policies-not-ready = Тази политика още не е готова.
policies-no-rules = Добави поне едно правило преди прегледа.
policies-no-domains = Едно от правилата ти няма домейни.
policies-no-words = Едно от правилата ти няма думи.
policies-invalid = Тази политика не е валидна.
policies-save-failed = Политиката не можа да се запази

policies-builtin = Стандартните на Vector
policies-builtin-running = Следи за вълни от рейдове · работи
policies-builtin-replaced = Заменена от твоя версия по-долу.
policies-inspect = Виж правилата
policies-active = { $count ->
    [one] { $count } правило · активно
   *[other] { $count } правила · активни
}
policies-paused = { $count ->
    [one] { $count } правило · на пауза
   *[other] { $count } правила · на пауза
}
policies-not-running = Не работи: { $reason }
policies-not-running-invalid = Не работи: невалидна

policies-templates = Започни от шаблон
policies-catches = Хваща: { $example }
policies-after-another = само след като се задейства друго правило
policies-no-channels = Тази общност няма канали.
policies-loading-channels = Зареждане на каналите…
policies-words-placeholder = по една дума на ред
policies-spoiler-placeholder = Филтър за спойлери

policies-preview-failed = Не е готово: { $reason }
policies-preview-head = През последните 7 дни това би маркирало { $count ->
    [one] <b>{ $count }</b> член
   *[other] <b>{ $count }</b> члена
} и би цитирало { $cited ->
    [one] <b>{ $cited }</b> съобщение
   *[other] <b>{ $cited }</b> съобщения
}.
policies-preview-nothing = { $count ->
    [one] Проверено срещу { $count } съобщение и нищо не задейства това правило. Обикновено е добра новина, но означава и че прегледът не може да ти каже дали правилото работи. Опитай с дума, за която знаеш, че някой я е използвал.
   *[other] Проверено срещу { $count } съобщения и нищо не задейства това правило. Обикновено е добра новина, но означава и че прегледът не може да ти каже дали правилото работи. Опитай с дума, за която знаеш, че някой я е използвал.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } съобщ.)
   *[other] { $name } ({ $count } съобщ.)
}
policies-shielded = { $count ->
    [one] { $count } доверен член също съвпадна с това правило и беше пощаден само заради репутацията си: { $names }. Ако правилото е за рейдъри, то хваща обикновен разговор.
   *[other] { $count } доверени члена също съвпаднаха с това правило и бяха пощадени само заради репутацията си: { $names }. Ако правилото е за рейдъри, то хваща обикновен разговор.
}
policies-unchecked = Не е проверено тук: { $rules }
policies-suspected = { $score } · подозрителен
policies-provable = { $score } · доказуем
policies-checking = Проверка на реална история…
policies-preview = Преглед върху реална история
policies-enable = Включи тази политика
policies-preview-first = Прегледай преди включване
