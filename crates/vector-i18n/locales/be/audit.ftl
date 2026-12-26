### be: machine-drafted, awaiting review by native speakers.

audit-family-all = Усе дзеянні

audit-family-community = Супольнасць

audit-family-roles = Ролі

audit-family-members = Удзельнікі

audit-family-channels = Каналы

audit-family-messages = Паведамленні

audit-family-voice = Голас

audit-someone = Нехта

audit-deleted-role = выдаленая роля

audit-private-channel = прыватны канал

audit-unknown-category = катэгорыя

audit-permission-unknown = Дазвол { $bit }

audit-community-create = { $actor } стварае супольнасць

audit-community-update = { $actor } абнаўляе супольнасць

audit-roles-activate = { $actor } пераводзіць супольнасць на новыя ролі

audit-everyone-update = { $actor } змяняе дазволы для ролі { $role }

audit-role-create = { $actor } стварае ролю { $role }

audit-role-update = { $actor } абнаўляе ролю { $role }

audit-role-delete = { $actor } выдаляе ролю { $role }

audit-member-role-give = { $actor } дае ўдзельніку { $member } ролю { $role }

audit-member-role-take = { $actor } здымае з удзельніка { $member } ролю { $role }

audit-member-roles-update = { $actor } змяняе ролі ўдзельніка { $member }

audit-member-ban = { $actor } баніць удзельніка { $member }

audit-member-unban = { $actor } разбаньвае ўдзельніка { $member }

audit-banlist-update = { $actor } абнаўляе спіс забаненых

audit-member-kick = { $actor } выганяе ўдзельніка { $member }

audit-member-timeout = { $actor } дае тайм-аўт удзельніку { $member }

audit-member-timeout-until = { $actor } дае тайм-аўт удзельніку { $member } да { $until }

audit-member-timeout-remove = { $actor } здымае тайм-аўт з удзельніка { $member }

audit-nick-set-own = { $actor } змяняе свой нік на { $nick }

audit-nick-set = { $actor } змяняе нік удзельніка { $member } на { $nick }

audit-nick-remove-own = { $actor } выдаляе свой нік

audit-nick-remove = { $actor } выдаляе нік удзельніка { $member }

audit-channel-create = { $actor } стварае канал { $channel }

audit-channel-create-private = { $actor } стварае прыватны канал { $channel }

audit-channel-create-voice = { $actor } стварае галасавы канал { $channel }

audit-channel-create-private-voice = { $actor } стварае прыватны галасавы канал { $channel }

audit-channel-update = { $actor } абнаўляе канал { $channel }

audit-channel-delete = { $actor } выдаляе канал { $channel }

audit-category-create = { $actor } стварае катэгорыю { $category }

audit-category-update = { $actor } абнаўляе катэгорыю { $category }

audit-category-delete = { $actor } выдаляе катэгорыю { $category }

audit-overwrite-create = { $actor } задае дазволы: { $target } у { $channel }

audit-overwrite-update = { $actor } змяняе дазволы: { $target } у { $channel }

audit-overwrite-delete = { $actor } скідвае дазволы: { $target } у { $channel }

audit-channel-sync = { $actor } сінхранізуе канал { $channel } з катэгорыяй { $category }

audit-channel-unsync = { $actor } адключае сінхранізацыю канала { $channel } з катэгорыяй

audit-message-pin = { $actor } замацоўвае паведамленне ад { $author } у канале { $channel }

audit-message-unpin = { $actor } адмацоўвае паведамленне ад { $author } у канале { $channel }

audit-pins-update = { $actor } змяняе замацаваныя паведамленні ў канале { $channel }

audit-message-delete = { $actor } выдаляе паведамленне ад { $author } у канале { $channel }

audit-invite-create = { $count ->
    [1] { $actor } стварае спасылку-запрашэнне
    [one] { $actor } стварае { $count } спасылку-запрашэнне
    [few] { $actor } стварае { $count } спасылкі-запрашэнні
    [many] { $actor } стварае { $count } спасылак-запрашэнняў
   *[other] { $actor } стварае { $count } спасылкі-запрашэння
}

audit-invite-delete = { $count ->
    [1] { $actor } адклікае спасылку-запрашэнне
    [one] { $actor } адклікае { $count } спасылку-запрашэнне
    [few] { $actor } адклікае { $count } спасылкі-запрашэнні
    [many] { $actor } адклікае { $count } спасылак-запрашэнняў
   *[other] { $actor } адклікае { $count } спасылкі-запрашэння
}

audit-keys-lockdown = { $actor } уключае ізаляцыю супольнасці і абнаўляе яе ключы

audit-keys-rotate = { $actor } абнаўляе ключы супольнасці

audit-voice-mute = { $actor } выключае мікрафон удзельніка { $member } у канале { $channel }

audit-voice-unmute = { $actor } уключае мікрафон удзельніка { $member } у канале { $channel }

audit-voice-deafen = { $actor } выключае гук удзельніку { $member } у канале { $channel }

audit-voice-undeafen = { $actor } уключае гук удзельніку { $member } у канале { $channel }

audit-voice-move = { $actor } перамяшчае ўдзельніка { $member } у канал { $channel }

audit-voice-disconnect = { $actor } адключае ўдзельніка { $member } ад канала { $channel }

audit-unknown = { $actor } уносіць змену

audit-view-chat = Тэкст

audit-view-voice = Голас

audit-view-forum = Форум

audit-colour-none = няма

audit-detail-rename = Назва: { $old } → { $new }

audit-detail-name = Назва: { $new }

audit-detail-description = Апісанне зменена

audit-detail-description-removed = Апісанне выдалена

audit-detail-topic = Тэма: { $topic }

audit-detail-topic-removed = Тэма выдалена

audit-detail-icon-added = Значок дададзены

audit-detail-icon-removed = Значок выдалены

audit-detail-icon-changed = Значок зменены

audit-detail-banner-added = Банер дададзены

audit-detail-banner-removed = Банер выдалены

audit-detail-banner-changed = Банер зменены

audit-detail-landing = Новыя ўдзельнікі трапляюць у канал { $channel }

audit-detail-landing-default = Новыя ўдзельнікі трапляюць у прадвызначаны канал

audit-detail-system-off = Паведамленні пра далучэнне і выхад выключаны

audit-detail-system = Паведамленні пра далучэнне і выхад прыходзяць у канал { $channel }

audit-detail-system-default = Паведамленні пра далучэнне і выхад прыходзяць у прадвызначаны канал

audit-detail-relay-added = Дададзены рэлей { $relay }

audit-detail-relay-removed = Выдалены рэлей { $relay }

audit-detail-voice-relay-added = Дададзены галасавы рэлей { $relay }

audit-detail-voice-relay-removed = Выдалены галасавы рэлей { $relay }

audit-detail-recolour = Колер: { $old } → { $new }

audit-detail-colour = Колер: { $new }

audit-detail-permissions = Дазволы: { $list }

audit-detail-granted = Дададзена: { $list }

audit-detail-revoked = Адклікана: { $list }

audit-detail-allowed = Дазволена: { $list }

audit-detail-unallowed = Больш не дазволена: { $list }

audit-detail-denied = Забаронена: { $list }

audit-detail-undenied = Больш не забаронена: { $list }

audit-detail-position = Месца ў спісе зменена

audit-detail-display = Паказваецца асобна ў спісе ўдзельнікаў

audit-detail-display-off = Больш не паказваецца асобна ў спісе ўдзельнікаў

audit-detail-mentionable = Згадваць можа любы ўдзельнік

audit-detail-mentionable-off = Згадваць могуць ужо не ўсе

audit-detail-view = Тып: { $old } → { $new }

audit-detail-private = Цяпер прыватны

audit-detail-moved = Перамешчана ў катэгорыю { $category }

audit-detail-uncategorised = Прыбрана з катэгорыі

audit-detail-role-added = Дададзена роля { $role }

audit-detail-role-removed = Знята роля { $role }

audit-detail-no-roles = Без роляў

audit-detail-roles = Ролі: { $roles }

audit-detail-renick = Нік: { $old } → { $new }

audit-detail-nick-removed = Ранейшы нік: { $old }

audit-detail-no-bans = Ніхто не забанены

audit-detail-bans = Забаненыя: { $members }

audit-detail-partial = Больш раннія запісы былі сціснуты пры абнаўленні ключоў супольнасці, таму невядома, што менавіта змянілася.

audit-just-now = Толькі што

audit-minutes-ago = { $count ->
    [1] Хвіліну таму
    [one] { $count } хвіліну таму
    [few] { $count } хвіліны таму
    [many] { $count } хвілін таму
   *[other] { $count } хвіліны таму
}

audit-today-at = Сёння а { $time }

audit-yesterday-at = Учора а { $time }
