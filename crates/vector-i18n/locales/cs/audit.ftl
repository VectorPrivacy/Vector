### cs: machine-drafted, awaiting review by native speakers.

audit-family-all = Všechny akce

audit-family-community = Komunita

audit-family-roles = Role

audit-family-members = Členové

audit-family-channels = Kanály

audit-family-messages = Zprávy

audit-family-voice = Hlas

audit-someone = Někdo

audit-deleted-role = smazaná role

audit-private-channel = soukromý kanál

audit-unknown-category = kategorie

audit-permission-unknown = Oprávnění { $bit }

audit-community-create = { $actor } vytvořil(a) komunitu

audit-community-update = { $actor } upravil(a) komunitu

audit-roles-activate = { $actor } přepnul(a) komunitu na nové role

audit-everyone-update = { $actor } změnil(a), co může { $role }

audit-role-create = { $actor } vytvořil(a) roli { $role }

audit-role-update = { $actor } upravil(a) roli { $role }

audit-role-delete = { $actor } smazal(a) roli { $role }

audit-member-role-give = { $actor } přidělil(a) { $member } roli { $role }

audit-member-role-take = { $actor } odebral(a) roli { $role } uživateli { $member }

audit-member-roles-update = { $actor } změnil(a) role uživatele { $member }

audit-member-ban = { $actor } zabanoval(a) uživatele { $member }

audit-member-unban = { $actor } zrušil(a) ban uživateli { $member }

audit-banlist-update = { $actor } upravil(a) seznam banů

audit-member-kick = { $actor } vyhodil(a) uživatele { $member }

audit-member-timeout = { $actor } dal(a) uživateli { $member } timeout

audit-member-timeout-until = { $actor } dal(a) uživateli { $member } timeout do { $until }

audit-member-timeout-remove = { $actor } zrušil(a) timeout uživateli { $member }

audit-nick-set-own = { $actor } si nastavil(a) přezdívku na { $nick }

audit-nick-set = { $actor } nastavil(a) uživateli { $member } přezdívku { $nick }

audit-nick-remove-own = { $actor } si odebral(a) přezdívku

audit-nick-remove = { $actor } odebral(a) přezdívku uživateli { $member }

audit-channel-create = { $actor } vytvořil(a) kanál { $channel }

audit-channel-create-private = { $actor } vytvořil(a) soukromý kanál { $channel }

audit-channel-create-voice = { $actor } vytvořil(a) hlasový kanál { $channel }

audit-channel-create-private-voice = { $actor } vytvořil(a) soukromý hlasový kanál { $channel }

audit-channel-update = { $actor } upravil(a) { $channel }

audit-channel-delete = { $actor } smazal(a) kanál { $channel }

audit-category-create = { $actor } vytvořil(a) kategorii { $category }

audit-category-update = { $actor } upravil(a) kategorii { $category }

audit-category-delete = { $actor } smazal(a) kategorii { $category }

audit-overwrite-create = { $actor } nastavil(a) oprávnění pro { $target } v { $channel }

audit-overwrite-update = { $actor } změnil(a) oprávnění pro { $target } v { $channel }

audit-overwrite-delete = { $actor } vymazal(a) oprávnění pro { $target } v { $channel }

audit-channel-sync = { $actor } synchronizoval(a) { $channel } s kategorií { $category }

audit-channel-unsync = { $actor } zrušil(a) synchronizaci { $channel } s kategorií

audit-message-pin = { $actor } připnul(a) zprávu od { $author } v { $channel }

audit-message-unpin = { $actor } odepnul(a) zprávu od { $author } v { $channel }

audit-pins-update = { $actor } změnil(a) připnuté zprávy v { $channel }

audit-message-delete = { $actor } smazal(a) zprávu od { $author } v { $channel }

audit-invite-create = { $count ->
    [one] { $actor } vytvořil(a) odkaz s pozvánkou
    [few] { $actor } vytvořil(a) { $count } odkazy s pozvánkou
    [many] { $actor } vytvořil(a) { $count } odkazu s pozvánkou
   *[other] { $actor } vytvořil(a) { $count } odkazů s pozvánkou
}

audit-invite-delete = { $count ->
    [one] { $actor } zrušil(a) odkaz s pozvánkou
    [few] { $actor } zrušil(a) { $count } odkazy s pozvánkou
    [many] { $actor } zrušil(a) { $count } odkazu s pozvánkou
   *[other] { $actor } zrušil(a) { $count } odkazů s pozvánkou
}

audit-keys-lockdown = { $actor } zamkl(a) komunitu a vyměnil(a) její klíče

audit-keys-rotate = { $actor } vyměnil(a) klíče komunity

audit-voice-mute = { $actor } ztlumil(a) uživatele { $member } v { $channel }

audit-voice-unmute = { $actor } zrušil(a) ztlumení uživatele { $member } v { $channel }

audit-voice-deafen = { $actor } vypnul(a) uživateli { $member } poslech v { $channel }

audit-voice-undeafen = { $actor } zapnul(a) uživateli { $member } poslech v { $channel }

audit-voice-move = { $actor } přesunul(a) uživatele { $member } do { $channel }

audit-voice-disconnect = { $actor } odpojil(a) uživatele { $member } z { $channel }

audit-unknown = { $actor } provedl(a) změnu

audit-view-chat = Text

audit-view-voice = Hlas

audit-view-forum = Fórum

audit-colour-none = žádná

audit-detail-rename = Název: { $old } → { $new }

audit-detail-name = Název: { $new }

audit-detail-description = Změnil(a) popis

audit-detail-description-removed = Odebral(a) popis

audit-detail-topic = Téma: { $topic }

audit-detail-topic-removed = Odebral(a) téma

audit-detail-icon-added = Přidal(a) ikonu

audit-detail-icon-removed = Odebral(a) ikonu

audit-detail-icon-changed = Změnil(a) ikonu

audit-detail-banner-added = Přidal(a) banner

audit-detail-banner-removed = Odebral(a) banner

audit-detail-banner-changed = Změnil(a) banner

audit-detail-landing = Noví členové začínají v { $channel }

audit-detail-landing-default = Noví členové začínají ve výchozím kanálu

audit-detail-system-off = Vypnul(a) zprávy o příchodech a odchodech

audit-detail-system = Zprávy o příchodech a odchodech chodí do { $channel }

audit-detail-system-default = Zprávy o příchodech a odchodech chodí do výchozího kanálu

audit-detail-relay-added = Přidal(a) relay { $relay }

audit-detail-relay-removed = Odebral(a) relay { $relay }

audit-detail-voice-relay-added = Přidal(a) hlasový relay { $relay }

audit-detail-voice-relay-removed = Odebral(a) hlasový relay { $relay }

audit-detail-recolour = Barva: { $old } → { $new }

audit-detail-colour = Barva: { $new }

audit-detail-permissions = Oprávnění: { $list }

audit-detail-granted = Uděleno: { $list }

audit-detail-revoked = Odebráno: { $list }

audit-detail-allowed = Povoleno: { $list }

audit-detail-unallowed = Už nepovoleno: { $list }

audit-detail-denied = Zakázáno: { $list }

audit-detail-undenied = Už nezakázáno: { $list }

audit-detail-position = Přesunul(a) v seznamu

audit-detail-display = Zobrazuje se samostatně v seznamu členů

audit-detail-display-off = Už se nezobrazuje samostatně v seznamu členů

audit-detail-mentionable = Může ji zmínit kdokoli

audit-detail-mentionable-off = Už ji nemůže zmínit každý

audit-detail-view = Typ: { $old } → { $new }

audit-detail-private = Nastavil(a) jako soukromý

audit-detail-moved = Přesunuto do { $category }

audit-detail-uncategorised = Přesunuto mimo kategorii

audit-detail-role-added = Přidána role { $role }

audit-detail-role-removed = Odebrána role { $role }

audit-detail-no-roles = Nemá žádné role

audit-detail-roles = Má role: { $roles }

audit-detail-renick = Přezdívka: { $old } → { $new }

audit-detail-nick-removed = Byla { $old }

audit-detail-no-bans = Nikdo není zabanovaný

audit-detail-bans = Zabanovaní: { $members }

audit-detail-partial = Záznamy před tímto byly zhuštěny při výměně klíčů komunity, takže není známo, co změnil(a).

audit-just-now = Právě teď

audit-minutes-ago = { $count ->
    [one] Před minutou
    [few] Před { $count } minutami
    [many] Před { $count } minuty
   *[other] Před { $count } minutami
}

audit-today-at = Dnes v { $time }

audit-yesterday-at = Včera v { $time }
