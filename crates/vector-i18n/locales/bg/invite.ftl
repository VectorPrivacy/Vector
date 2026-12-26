invite-label-title = Добави етикет на връзката
invite-label-text = По избор. Етикетът ти позволява да виждаш през коя връзка се присъединяват хората (напр. „Reddit“, „Twitter“). Остави празно, за да пропуснеш.
invite-label-create = Създай връзка
invite-label-placeholder = Етикет (по избор)

invite-creating = Създаване на връзката...
invite-revoking = Отмяна…
invite-privatizing = Правим общността лична
invite-privatized = Общността вече е лична
invite-privatize-failed = Не можа да стане лична

invite-public-title = Да направя ли общността публична?
invite-public-text = Създаването на връзка за покана прави тази общност <b>публична</b>: всеки с връзката може да се присъедини. Можеш отново да я направиш лична по-късно, като отмениш всички връзки.
invite-public-confirm = Направи публична
invite-private-title = Да направя ли общността лична?
invite-private-text = Отмяната на последната връзка за покана прави тази общност отново <b>лична</b>. Това може да отнеме няколко секунди.
invite-private-confirm = Направи лична

invite-sending = { $count ->
    [one] Канене на { $count } човек…
   *[other] Канене на { $count } души…
}
invite-sent = { $count ->
    [one] Поканен е { $count } човек!
   *[other] Поканени са { $count } души!
}
invite-partial = Поканени: { $ok }, неуспешни: { $failed }.

invite-public = Публична
invite-private = Лична

invite-public-tip = Всеки с връзка може да се присъедини
invite-private-tip = Само с покана — без публични връзки
invite-view-others = { $count ->
    [one] Виж още { $count } покана
   *[other] Виж още { $count } покани
}
invite-member-links = { $count ->
    [one] { $name } има { $count } активна връзка за покана
   *[other] { $name } има { $count } активни връзки за покана
}
invite-none-yet = Още няма активни връзки. Създай една, за да започнеш да каниш.
invite-none-own = Още нямаш собствени връзки. Създай една, за да започнеш да каниш.
invite-links-title = Връзки за покана
invite-links-text = Всеки с връзка може да се присъедини. Отмени всички връзки, за да станеш отново личен.
invite-link-unlabelled = Покана · { $tail }
invite-link-joins = { $count ->
    [one] { $count } член се присъедини през тази връзка
   *[other] { $count } члена се присъединиха през тази връзка
}
invite-copy-link = Копирай връзката
invite-revoke-link = Отмени връзката
invite-creating-short = Създаване…
invite-create-link = Създай връзка за покана
invite-title = Покана за { $name }
invite-lead = Доведи хора в общността си.
invite-direct-title = Директни покани
invite-direct-text = Избери контакти за покана или постави npub, за да добавиш нов човек.
invite-send = Покани { $count }
invite-done = Готово
