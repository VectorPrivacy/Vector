audit-family-all = Všetky akcie
audit-family-community = Komunita
audit-family-roles = Roly
audit-family-members = Členovia
audit-family-channels = Kanály
audit-family-messages = Správy
audit-family-voice = Hlas

audit-someone = Niekto
audit-deleted-role = odstránená rola
audit-private-channel = súkromný kanál
audit-unknown-category = kategória
audit-permission-unknown = Oprávnenie { $bit }

audit-community-create = { $actor } vytvoril komunitu
audit-community-update = { $actor } upravil komunitu
audit-roles-activate = { $actor } prepol komunitu na nové roly
audit-everyone-update = { $actor } zmenil, čo môže { $role }
audit-role-create = { $actor } vytvoril rolu { $role }
audit-role-update = { $actor } upravil rolu { $role }
audit-role-delete = { $actor } odstránil rolu { $role }
audit-member-role-give = { $actor } pridelil člena { $member } do roly { $role }
audit-member-role-take = { $actor } odobral rolu { $role } členovi { $member }
audit-member-roles-update = { $actor } zmenil roly člena { $member }
audit-member-ban = { $actor } zabanoval člena { $member }
audit-member-unban = { $actor } zrušil ban člena { $member }
audit-banlist-update = { $actor } upravil zoznam banov
audit-member-kick = { $actor } vyhodil člena { $member }
audit-member-timeout = { $actor } dočasne umlčal člena { $member }
audit-member-timeout-until = { $actor } dočasne umlčal člena { $member } do { $until }
audit-member-timeout-remove = { $actor } zrušil dočasné umlčanie člena { $member }
audit-nick-set-own = { $actor } si nastavil prezývku { $nick }
audit-nick-set = { $actor } nastavil členovi { $member } prezývku { $nick }
audit-nick-remove-own = { $actor } si odstránil prezývku
audit-nick-remove = { $actor } odstránil prezývku člena { $member }
audit-channel-create = { $actor } vytvoril kanál { $channel }
audit-channel-create-private = { $actor } vytvoril súkromný kanál { $channel }
audit-channel-create-voice = { $actor } vytvoril hlasový kanál { $channel }
audit-channel-create-private-voice = { $actor } vytvoril súkromný hlasový kanál { $channel }
audit-channel-update = { $actor } upravil { $channel }
audit-channel-delete = { $actor } odstránil kanál { $channel }
audit-category-create = { $actor } vytvoril kategóriu { $category }
audit-category-update = { $actor } upravil kategóriu { $category }
audit-category-delete = { $actor } odstránil kategóriu { $category }
audit-overwrite-create = { $actor } nastavil oprávnenia pre { $target } v { $channel }
audit-overwrite-update = { $actor } zmenil oprávnenia pre { $target } v { $channel }
audit-overwrite-delete = { $actor } zrušil oprávnenia pre { $target } v { $channel }
audit-channel-sync = { $actor } synchronizoval { $channel } s kategóriou { $category }
audit-channel-unsync = { $actor } zrušil synchronizáciu { $channel } s kategóriou
audit-message-pin = { $actor } pripol správu od { $author } v { $channel }
audit-message-unpin = { $actor } odopol správu od { $author } v { $channel }
audit-pins-update = { $actor } zmenil pripnuté správy v { $channel }
audit-message-delete = { $actor } odstránil správu od { $author } v { $channel }
audit-invite-create = { $count ->
    [one] { $actor } vytvoril pozývací odkaz
    [few] { $actor } vytvoril { $count } pozývacie odkazy
    [many] { $actor } vytvoril { $count } pozývacieho odkazu
   *[other] { $actor } vytvoril { $count } pozývacích odkazov
}
audit-invite-delete = { $count ->
    [one] { $actor } zrušil pozývací odkaz
    [few] { $actor } zrušil { $count } pozývacie odkazy
    [many] { $actor } zrušil { $count } pozývacieho odkazu
   *[other] { $actor } zrušil { $count } pozývacích odkazov
}
audit-keys-lockdown = { $actor } zamkol komunitu a vymenil jej kľúče
audit-keys-rotate = { $actor } vymenil kľúče komunity
audit-voice-mute = { $actor } stlmil člena { $member } v { $channel }
audit-voice-unmute = { $actor } zrušil stlmenie člena { $member } v { $channel }
audit-voice-deafen = { $actor } ohlušil člena { $member } v { $channel }
audit-voice-undeafen = { $actor } zrušil ohlušenie člena { $member } v { $channel }
audit-voice-move = { $actor } presunul člena { $member } do { $channel }
audit-voice-disconnect = { $actor } odpojil člena { $member } z { $channel }
audit-unknown = { $actor } vykonal zmenu

audit-view-chat = Text
audit-view-voice = Hlas
audit-view-forum = Fórum
audit-colour-none = žiadna
audit-detail-rename = Názov: { $old } → { $new }
audit-detail-name = Názov: { $new }
audit-detail-description = Zmenený popis
audit-detail-description-removed = Odstránený popis
audit-detail-topic = Téma: { $topic }
audit-detail-topic-removed = Odstránená téma
audit-detail-icon-added = Pridaná ikona
audit-detail-icon-removed = Odstránená ikona
audit-detail-icon-changed = Zmenená ikona
audit-detail-banner-added = Pridaný banner
audit-detail-banner-removed = Odstránený banner
audit-detail-banner-changed = Zmenený banner
audit-detail-landing = Noví členovia začínajú v { $channel }
audit-detail-landing-default = Noví členovia začínajú vo východiskovom kanáli
audit-detail-system-off = Vypnuté správy o pripojení a odchode
audit-detail-system = Správy o pripojení a odchode idú do { $channel }
audit-detail-system-default = Správy o pripojení a odchode idú do východiskového kanála
audit-detail-relay-added = Pridané relé { $relay }
audit-detail-relay-removed = Odstránené relé { $relay }
audit-detail-voice-relay-added = Pridané hlasové relé { $relay }
audit-detail-voice-relay-removed = Odstránené hlasové relé { $relay }
audit-detail-recolour = Farba: { $old } → { $new }
audit-detail-colour = Farba: { $new }
audit-detail-permissions = Oprávnenia: { $list }
audit-detail-granted = Udelené: { $list }
audit-detail-revoked = Odobrané: { $list }
audit-detail-allowed = Povolené: { $list }
audit-detail-unallowed = Už nie sú povolené: { $list }
audit-detail-denied = Zamietnuté: { $list }
audit-detail-undenied = Už nie sú zamietnuté: { $list }
audit-detail-position = Presunuté v zozname
audit-detail-display = Zobrazená samostatne v zozname členov
audit-detail-display-off = Už sa nezobrazuje samostatne v zozname členov
audit-detail-mentionable = Môže ju spomenúť ktokoľvek
audit-detail-mentionable-off = Už ju nemôže spomenúť každý
audit-detail-view = Typ: { $old } → { $new }
audit-detail-private = Nastavený ako súkromný
audit-detail-moved = Presunuté do { $category }
audit-detail-uncategorised = Presunuté mimo kategórie
audit-detail-role-added = Pridaná { $role }
audit-detail-role-removed = Odobraná { $role }
audit-detail-no-roles = Nemá žiadne roly
audit-detail-roles = Má roly: { $roles }
audit-detail-renick = Prezývka: { $old } → { $new }
audit-detail-nick-removed = Bola { $old }
audit-detail-no-bans = Nikto nie je zabanovaný
audit-detail-bans = Zabanovaní: { $members }
audit-detail-partial = Staršie záznamy sa pri výmene kľúčov komunity zhustili, takže nie je známe, čo zmenil.

audit-just-now = Práve teraz
audit-minutes-ago = { $count ->
    [one] Pred minútou
    [few] Pred { $count } minútami
    [many] Pred { $count } minúty
   *[other] Pred { $count } minútami
}
audit-today-at = Dnes o { $time }
audit-yesterday-at = Včera o { $time }
