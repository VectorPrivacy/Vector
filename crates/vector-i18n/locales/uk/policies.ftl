### uk: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = М’яка
    .desc = Два збіги в одному повідомленні, перш ніж щось сказати, з меншою впевненістю.
policies-balanced = Збалансована
    .desc = Достатньо одного збігу, із власною впевненістю цього шаблону.
policies-strict = Сувора
    .desc = Достатньо одного збігу, з більшою впевненістю.
policies-sensitivity = Чутливість
policies-sensitivity-intro = Чутливість визначає, скільки потрібно, щоб спрацювало правило, і наскільки впевнений результат.
policies-sensitivity-relaxed = М’яка: два збіги в одному повідомленні, з меншою впевненістю.
policies-sensitivity-balanced = Збалансована: один збіг, із власною впевненістю шаблону.
policies-sensitivity-strict = Сувора: один збіг, з більшою впевненістю.

## Why a policy can't be previewed yet

policies-not-ready = Ця політика ще не готова.
policies-no-rules = Додайте принаймні одне правило перед попереднім переглядом.
policies-no-domains = В одному з ваших правил немає доменів.
policies-no-words = В одному з ваших правил немає слів.
policies-invalid = Ця політика недійсна.
policies-save-failed = Не вдалося зберегти політику

## The policy list

policies-builtin = Типові політики Vector
policies-builtin-running = Стеження за хвилями рейдів · працює
policies-builtin-replaced = Замінено вашою власною версією нижче.
policies-inspect = Переглянути правила
policies-active = { $count ->
    [one] { $count } правило · діє
    [few] { $count } правила · діє
    [many] { $count } правил · діє
   *[other] { $count } правила · діє
}
policies-paused = { $count ->
    [one] { $count } правило · призупинено
    [few] { $count } правила · призупинено
    [many] { $count } правил · призупинено
   *[other] { $count } правила · призупинено
}
policies-not-running = Не працює: { $reason }
policies-not-running-invalid = Не працює: недійсна

## Templates and the editor

policies-templates = Почати із шаблону
policies-catches = Ловить: { $example }
policies-after-another = лише після спрацювання іншого правила
policies-no-channels = У цій спільноті немає каналів.
policies-loading-channels = Завантаження каналів…
policies-words-placeholder = по одному слову в рядку
policies-spoiler-placeholder = Фільтр спойлерів

## The preview

policies-preview-failed = Не готово: { $reason }
policies-preview-head = За останні 7 днів це позначило б { $count ->
    [one] <b>{ $count }</b> учасника
    [few] <b>{ $count }</b> учасників
    [many] <b>{ $count }</b> учасників
   *[other] <b>{ $count }</b> учасника
} і процитувало б { $cited ->
    [one] <b>{ $cited }</b> повідомлення
    [few] <b>{ $cited }</b> повідомлення
    [many] <b>{ $cited }</b> повідомлень
   *[other] <b>{ $cited }</b> повідомлення
}.
policies-preview-nothing = { $count ->
    [one] Перевірено на { $count } повідомленні, і жодне не спрацювало за цим правилом. Зазвичай це добра новина, але вона також означає, що попередній перегляд не може сказати, чи працює правило. Спробуйте слово, яке, як ви знаєте, хтось вживав.
   *[other] Перевірено на { $count } повідомленнях, і жодне не спрацювало за цим правилом. Зазвичай це добра новина, але вона також означає, що попередній перегляд не може сказати, чи працює правило. Спробуйте слово, яке, як ви знаєте, хтось вживав.
}
policies-shielded-name = { $name } ({ $count } повід.)
policies-shielded = Довірених учасників, які також збіглися з цим правилом і були пощадені лише завдяки своєму статусу: { $count } ({ $names }). Якщо правило призначене для рейдерів, воно ловить звичайну розмову.
policies-unchecked = Тут не перевірено: { $rules }
policies-suspected = { $score } · підозра
policies-provable = { $score } · доведено
policies-checking = Перевірка реальної історії…
policies-preview = Попередній перегляд на реальній історії
policies-enable = Увімкнути цю політику
policies-preview-first = Перегляньте перед увімкненням
