### sr: machine-drafted, awaiting review by native speakers.

policies-relaxed = Благо
    .desc = Јавља се тек после два поготка у једној поруци, уз нижу поузданост.

policies-balanced = Уравнотежено
    .desc = Довољан је један погодак, уз поузданост коју предвиђа шаблон.

policies-strict = Строго
    .desc = Довољан је један погодак, уз вишу поузданост.

policies-sensitivity = Осетљивост

policies-sensitivity-intro = Осетљивост одређује колико је потребно да се правило активира и колико је резултат поуздан.

policies-sensitivity-relaxed = Благо: два поготка у једној поруци, уз нижу поузданост.

policies-sensitivity-balanced = Уравнотежено: један погодак, уз поузданост коју предвиђа шаблон.

policies-sensitivity-strict = Строго: један погодак, уз вишу поузданост.

policies-not-ready = Ово правило модерације још није спремно.

policies-no-rules = За преглед је потребан бар један услов.

policies-no-domains = Један од услова нема ниједан домен.

policies-no-words = Један од услова нема ниједну реч.

policies-invalid = Ово правило модерације није исправно.

policies-save-failed = Правило модерације није сачувано

policies-builtin = Подразумевана заштита

policies-builtin-running = Пази на таласе рејдова · активно

policies-builtin-replaced = Замењено твојом верзијом испод.

policies-inspect = Погледај услове

policies-active = { $count ->
    [one] { $count } услов · активно
    [few] { $count } услова · активно
   *[other] { $count } услова · активно
}

policies-paused = { $count ->
    [one] { $count } услов · паузирано
    [few] { $count } услова · паузирано
   *[other] { $count } услова · паузирано
}

policies-not-running = Не ради: { $reason }

policies-not-running-invalid = Не ради: неисправно

policies-templates = Крени од шаблона

policies-catches = Хвата: { $example }

policies-after-another = само ако се пре тога активира други услов

policies-no-channels = Ова заједница нема канала.

policies-loading-channels = Учитавање канала…

policies-words-placeholder = по једна реч у реду

policies-spoiler-placeholder = Филтер за спојлере

policies-preview-failed = Није спремно: { $reason }

policies-preview-head = У последњих 7 дана ово би означило { $count ->
    [one] <b>{ $count }</b> члана
    [few] <b>{ $count }</b> члана
   *[other] <b>{ $count }</b> чланова
} и издвојило { $cited ->
    [one] <b>{ $cited }</b> поруку
    [few] <b>{ $cited }</b> поруке
   *[other] <b>{ $cited }</b> порука
}.

policies-preview-nothing = { $count ->
    [one] Проверена је { $count } порука и ништа није активирало ово правило. То је обично добра вест, али значи и да преглед не може да покаже да ли правило ради. Пробај с речју која се сигурно већ појавила у заједници.
    [few] Проверене су { $count } поруке и ништа није активирало ово правило. То је обично добра вест, али значи и да преглед не може да покаже да ли правило ради. Пробај с речју која се сигурно већ појавила у заједници.
   *[other] Проверено је { $count } порука и ништа није активирало ово правило. То је обично добра вест, али значи и да преглед не може да покаже да ли правило ради. Пробај с речју која се сигурно већ појавила у заједници.
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } порука)
    [few] { $name } ({ $count } поруке)
   *[other] { $name } ({ $count } порука)
}

policies-shielded = { $count ->
    [one] Ово правило хвата и { $count } поузданог члана, којег штити само његов статус: { $names }. Ако је правило намењено рејдерима, хвата и обичне разговоре.
    [few] Ово правило хвата и { $count } поуздана члана, које штити само њихов статус: { $names }. Ако је правило намењено рејдерима, хвата и обичне разговоре.
   *[other] Ово правило хвата и { $count } поузданих чланова, које штити само њихов статус: { $names }. Ако је правило намењено рејдерима, хвата и обичне разговоре.
}

policies-unchecked = Овде није проверено: { $rules }

policies-suspected = { $score } · сумњиво

policies-provable = { $score } · доказиво

policies-checking = Провера на стварној историји…

policies-preview = Преглед на стварној историји

policies-enable = Укључи ово правило

policies-preview-first = Преглед пре укључивања
