policies-relaxed = Опуштено
    .desc = Два поготка у једној поруци пре него што се огласи, са мањом поузданошћу.
policies-balanced = Уравнотежено
    .desc = Довољан је један поготак, са поузданошћу самог шаблона.
policies-strict = Строго
    .desc = Довољан је један поготак, са већом поузданошћу.
policies-sensitivity = Осетљивост
policies-sensitivity-intro = Осетљивост одређује колико је потребно да се правило активира и колико је резултат поуздан.
policies-sensitivity-relaxed = Опуштено: два поготка у једној поруци, са мањом поузданошћу.
policies-sensitivity-balanced = Уравнотежено: један поготак, са поузданошћу самог шаблона.
policies-sensitivity-strict = Строго: један поготак, са већом поузданошћу.

policies-not-ready = Ова политика још није спремна.
policies-no-rules = Додај бар једно правило пре прегледа.
policies-no-domains = Једно од твојих правила нема ниједан домен.
policies-no-words = Једно од твојих правила нема ниједну реч.
policies-invalid = Ова политика није исправна.
policies-save-failed = Политика није могла да се сачува

policies-builtin = Vector-ова подразумевана
policies-builtin-running = Прати таласе рејдова · ради
policies-builtin-replaced = Замењено твојом верзијом испод.
policies-inspect = Погледај правила
policies-active = { $count ->
    [one] { $count } правило · активно
    [few] { $count } правила · активна
   *[other] { $count } правила · активна
}
policies-paused = { $count ->
    [one] { $count } правило · паузирано
    [few] { $count } правила · паузирана
   *[other] { $count } правила · паузирана
}
policies-not-running = Не ради: { $reason }
policies-not-running-invalid = Не ради: неисправно

policies-templates = Почни од шаблона
policies-catches = Хвата: { $example }
policies-after-another = тек након што се активира друго правило
policies-no-channels = Ова заједница нема канале.
policies-loading-channels = Учитавање канала…
policies-words-placeholder = једна реч по реду
policies-spoiler-placeholder = Филтер спојлера

policies-preview-failed = Није спремно: { $reason }
policies-preview-head = У последњих 7 дана ово би означило { $count ->
    [one] <b>{ $count }</b> члана
    [few] <b>{ $count }</b> члана
   *[other] <b>{ $count }</b> чланова
} и цитирало { $cited ->
    [one] <b>{ $cited }</b> поруку
    [few] <b>{ $cited }</b> поруке
   *[other] <b>{ $cited }</b> порука
}.
policies-preview-nothing = { $count ->
    [one] Проверено на { $count } поруци и ништа није активирало ово правило. Обично је то добра вест, али значи и да преглед не може да ти каже да ли правило функционише. Пробај реч за коју знаш да ју је неко употребио.
    [few] Проверено на { $count } поруке и ништа није активирало ово правило. Обично је то добра вест, али значи и да преглед не може да ти каже да ли правило функционише. Пробај реч за коју знаш да ју је неко употребио.
   *[other] Проверено на { $count } порука и ништа није активирало ово правило. Обично је то добра вест, али значи и да преглед не може да ти каже да ли правило функционише. Пробај реч за коју знаш да ју је неко употребио.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } пор.)
   *[other] { $name } ({ $count } пор.)
}
policies-shielded = { $count ->
    [one] { $count } члан од поверења такође се поклопио са овим правилом и поштеђен је само због свог угледа: { $names }. Ако је ово правило намењено рејдерима, хвата обичан разговор.
    [few] { $count } члана од поверења такође су се поклопила са овим правилом и поштеђена су само због свог угледа: { $names }. Ако је ово правило намењено рејдерима, хвата обичан разговор.
   *[other] { $count } чланова од поверења такође се поклопило са овим правилом и поштеђено је само због свог угледа: { $names }. Ако је ово правило намењено рејдерима, хвата обичан разговор.
}
policies-unchecked = Овде није проверено: { $rules }
policies-suspected = { $score } · сумњиво
policies-provable = { $score } · доказиво
policies-checking = Проверавам стварну историју…
policies-preview = Преглед на стварној историји
policies-enable = Укључи ову политику
policies-preview-first = Прегледај пре укључивања
