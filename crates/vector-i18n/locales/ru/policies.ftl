### ru: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = Мягкая
    .desc = Срабатывает после двух совпадений в одном сообщении, уверенность ниже.
policies-balanced = Обычная
    .desc = Хватает одного совпадения, уверенность обычная для этого шаблона.
policies-strict = Строгая
    .desc = Хватает одного совпадения, уверенность выше.
policies-sensitivity = Чувствительность
policies-sensitivity-intro = От чувствительности зависит, легко ли срабатывает правило и насколько можно верить результату.
policies-sensitivity-relaxed = Мягкая: два совпадения в одном сообщении, уверенность ниже.
policies-sensitivity-balanced = Обычная: одно совпадение, уверенность как в шаблоне.
policies-sensitivity-strict = Строгая: одно совпадение, уверенность выше.

## Why a policy can't be previewed yet

policies-not-ready = Набор правил ещё не готов.
policies-no-rules = Чтобы посмотреть, что получится, добавьте хотя бы одно правило.
policies-no-domains = В одном из правил не указан ни один домен.
policies-no-words = В одном из правил нет ни одного слова.
policies-invalid = В этом наборе правил ошибка.
policies-save-failed = Не удалось сохранить набор правил

## The policy list

policies-builtin = Настройки Vector по умолчанию
policies-builtin-running = Следит за рейдами · работает
policies-builtin-replaced = Заменено вашей версией, она ниже.
policies-inspect = Посмотреть правила
policies-active = { $count ->
    [one] { $count } правило · работает
    [few] { $count } правила · работают
    [many] { $count } правил · работают
   *[other] { $count } правила · работают
}
policies-paused = { $count ->
    [one] { $count } правило · на паузе
    [few] { $count } правила · на паузе
    [many] { $count } правил · на паузе
   *[other] { $count } правила · на паузе
}
policies-not-running = Не работает: { $reason }
policies-not-running-invalid = Не работает: в наборе ошибка

## Templates and the editor

policies-templates = Начать с шаблона
policies-catches = Ловит: { $example }
policies-after-another = только если уже сработало другое правило
policies-no-channels = В этом сообществе нет каналов.
policies-loading-channels = Загрузка каналов…
policies-words-placeholder = по одному слову в строке
policies-spoiler-placeholder = Фильтр спойлеров

## The preview

policies-preview-failed = Не готово: { $reason }
policies-preview-head = За последние 7 дней отметились бы { $count ->
    [one] <b>{ $count }</b> участник
    [few] <b>{ $count }</b> участника
    [many] <b>{ $count }</b> участников
   *[other] <b>{ $count }</b> участника
} и { $cited ->
    [one] <b>{ $cited }</b> сообщение
    [few] <b>{ $cited }</b> сообщения
    [many] <b>{ $cited }</b> сообщений
   *[other] <b>{ $cited }</b> сообщения
}.
policies-preview-nothing = { $count ->
    [one] Проверено { $count } сообщение, правило ни разу не сработало. Обычно это хорошо, но непонятно, работает ли оно вообще. Попробуйте слово, которое точно кто-то писал.
    [few] Проверено { $count } сообщения, правило ни разу не сработало. Обычно это хорошо, но непонятно, работает ли оно вообще. Попробуйте слово, которое точно кто-то писал.
    [many] Проверено { $count } сообщений, правило ни разу не сработало. Обычно это хорошо, но непонятно, работает ли оно вообще. Попробуйте слово, которое точно кто-то писал.
   *[other] Проверено { $count } сообщения, правило ни разу не сработало. Обычно это хорошо, но непонятно, работает ли оно вообще. Попробуйте слово, которое точно кто-то писал.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } сообщ.)
    [few] { $name } ({ $count } сообщ.)
    [many] { $name } ({ $count } сообщ.)
   *[other] { $name } ({ $count } сообщ.)
}
policies-shielded = { $count ->
    [one] Под правило попал и { $count } проверенный участник, его спасла только репутация: { $names }. Если правило задумано против рейдов, оно цепляет обычное общение.
    [few] Под правило попали и { $count } проверенных участника, их спасла только репутация: { $names }. Если правило задумано против рейдов, оно цепляет обычное общение.
    [many] Под правило попали и { $count } проверенных участников, их спасла только репутация: { $names }. Если правило задумано против рейдов, оно цепляет обычное общение.
   *[other] Под правило попали и { $count } проверенного участника, их спасла только репутация: { $names }. Если правило задумано против рейдов, оно цепляет обычное общение.
}
policies-unchecked = Здесь не проверяется: { $rules }
policies-suspected = { $score } · под подозрением
policies-provable = { $score } · доказано
policies-checking = Проверяем настоящую историю…
policies-preview = Проверить на настоящей истории
policies-enable = Включить этот набор правил
policies-preview-first = Сначала посмотрите, что получится
