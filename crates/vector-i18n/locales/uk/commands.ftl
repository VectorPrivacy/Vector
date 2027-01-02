### uk: machine-drafted, awaiting review by native speakers.

command-text-arg = Повідомлення, яке потрібно розфарбувати
command-message-arg = Що сказати перед ним
command-rainbow = Надіслати повідомлення в кольорах веселки
command-gradient = Плавно змінити колір повідомлення від одного до іншого
command-gradient-from = Початковий колір: назва або #hex
command-gradient-to = Кінцевий колір: назва або #hex
command-colour = Надіслати повідомлення одним кольором
command-colour-arg = Колір: назва або #hex
command-time = Час, який кожен бачить у своєму часовому поясі
command-time-arg = Наприклад, “friday 8pm” або “in 2 hours”
command-face = Додати { $face } до повідомлення
command-coinflip = Підкинути монету: орел чи решка
command-coinflip-heads = 🪙 Підкидання монети: **Орел**
command-coinflip-tails = 🪙 Підкидання монети: **Решка**
command-translate = Перекласти повідомлення й відредагувати перед надсиланням
command-translate-language = Мова або її код, наприклад “ja” чи “German”
command-translate-text = Що перекласти
command-translate-unknown = /translate: «{ $language }» — не та мова, якою Vector уміє перекладати

command-arg-too-long = «{ $name }» задовге (макс. 1024 символи)
command-arg-whole-number = «{ $name }» має бути цілим числом
command-arg-number = «{ $name }» має бути числом
command-arg-bool = «{ $name }» має бути true або false
command-arg-user = «{ $name }» має бути користувачем (npub)
command-arg-choice = «{ $name }» має бути одним із: { $choices }
command-arg-colour = «{ $name }» має бути назвою кольору або #hex
command-arg-missing = Бракує обов’язкового аргументу «{ $name }»
command-unclosed-quote = Незакриті лапки в /{ $command }
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] Завантаження { $count } бота…
    [few] Завантаження { $count } ботів…
    [many] Завантаження { $count } ботів…
   *[other] Завантаження { $count } бота…
}
command-finding-bots = Пошук ботів…
command-recent = Нещодавно використані
command-checking-updates = Перевірка оновлень
command-using = Використання <b>{ $command }</b> з <bot>{ $bot }</bot>
