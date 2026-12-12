### pl: machine-drafted, awaiting review by native speakers.

audit-family-all = Wszystkie działania
audit-family-community = Społeczność
audit-family-roles = Role
audit-family-members = Członkowie
audit-family-channels = Kanały
audit-family-messages = Wiadomości
audit-family-voice = Głos

audit-someone = Ktoś
audit-deleted-role = usunięta rola
audit-private-channel = kanał prywatny
audit-unknown-category = kategoria
audit-permission-unknown = Uprawnienie { $bit }

audit-community-create = { $actor } – utworzono społeczność
audit-community-update = { $actor } – zaktualizowano społeczność
audit-roles-activate = { $actor } – przełączono społeczność na nowe role
audit-everyone-update = { $actor } – zmieniono, co może { $role }
audit-role-create = { $actor } – utworzono rolę { $role }
audit-role-update = { $actor } – zaktualizowano rolę { $role }
audit-role-delete = { $actor } – usunięto rolę { $role }
audit-member-role-give = { $actor } – nadano rolę { $role } użytkownikowi { $member }
audit-member-role-take = { $actor } – odebrano rolę { $role } użytkownikowi { $member }
audit-member-roles-update = { $actor } – zmieniono role użytkownika { $member }
audit-member-ban = { $actor } – zbanowano { $member }
audit-member-unban = { $actor } – odbanowano { $member }
audit-banlist-update = { $actor } – zaktualizowano listę banów
audit-member-kick = { $actor } – wyrzucono { $member }
audit-member-timeout = { $actor } – zawieszono { $member }
audit-member-timeout-until = { $actor } – zawieszono { $member } do { $until }
audit-member-timeout-remove = { $actor } – zniesiono zawieszenie użytkownika { $member }
audit-nick-set-own = { $actor } – ustawiono własny pseudonim: { $nick }
audit-nick-set = { $actor } – ustawiono pseudonim użytkownika { $member }: { $nick }
audit-nick-remove-own = { $actor } – usunięto własny pseudonim
audit-nick-remove = { $actor } – usunięto pseudonim użytkownika { $member }
audit-channel-create = { $actor } – utworzono kanał { $channel }
audit-channel-create-private = { $actor } – utworzono kanał prywatny { $channel }
audit-channel-create-voice = { $actor } – utworzono kanał głosowy { $channel }
audit-channel-create-private-voice = { $actor } – utworzono prywatny kanał głosowy { $channel }
audit-channel-update = { $actor } – zaktualizowano { $channel }
audit-channel-delete = { $actor } – usunięto kanał { $channel }
audit-category-create = { $actor } – utworzono kategorię { $category }
audit-category-update = { $actor } – zaktualizowano kategorię { $category }
audit-category-delete = { $actor } – usunięto kategorię { $category }
audit-overwrite-create = { $actor } – ustawiono uprawnienia dla { $target } w { $channel }
audit-overwrite-update = { $actor } – zmieniono uprawnienia dla { $target } w { $channel }
audit-overwrite-delete = { $actor } – wyczyszczono uprawnienia dla { $target } w { $channel }
audit-channel-sync = { $actor } – zsynchronizowano { $channel } z { $category }
audit-channel-unsync = { $actor } – przerwano synchronizację { $channel } z kategorią
audit-message-pin = { $actor } – przypięto wiadomość od { $author } w { $channel }
audit-message-unpin = { $actor } – odpięto wiadomość od { $author } w { $channel }
audit-pins-update = { $actor } – zmieniono przypięte w { $channel }
audit-message-delete = { $actor } – usunięto wiadomość od { $author } w { $channel }
audit-invite-create = { $count ->
    [one] { $actor } – utworzono link zapraszający
    [few] { $actor } – utworzono { $count } linki zapraszające
    [many] { $actor } – utworzono { $count } linków zapraszających
   *[other] { $actor } – utworzono { $count } linku zapraszającego
}
audit-invite-delete = { $count ->
    [one] { $actor } – unieważniono link zapraszający
    [few] { $actor } – unieważniono { $count } linki zapraszające
    [many] { $actor } – unieważniono { $count } linków zapraszających
   *[other] { $actor } – unieważniono { $count } linku zapraszającego
}
audit-keys-lockdown = { $actor } – zablokowano społeczność i obrócono jej klucze
audit-keys-rotate = { $actor } – obrócono klucze społeczności
audit-voice-mute = { $actor } – wyciszono { $member } w { $channel }
audit-voice-unmute = { $actor } – cofnięto wyciszenie { $member } w { $channel }
audit-voice-deafen = { $actor } – wyłączono dźwięk { $member } w { $channel }
audit-voice-undeafen = { $actor } – przywrócono dźwięk { $member } w { $channel }
audit-voice-move = { $actor } – przeniesiono { $member } do { $channel }
audit-voice-disconnect = { $actor } – rozłączono { $member } z { $channel }
audit-unknown = { $actor } – wprowadzono zmianę

audit-view-chat = Tekst
audit-view-voice = Głos
audit-view-forum = Forum
audit-colour-none = brak
audit-detail-rename = Nazwa: { $old } → { $new }
audit-detail-name = Nazwa: { $new }
audit-detail-description = Zmieniono opis
audit-detail-description-removed = Usunięto opis
audit-detail-topic = Temat: { $topic }
audit-detail-topic-removed = Usunięto temat
audit-detail-icon-added = Dodano ikonę
audit-detail-icon-removed = Usunięto ikonę
audit-detail-icon-changed = Zmieniono ikonę
audit-detail-banner-added = Dodano baner
audit-detail-banner-removed = Usunięto baner
audit-detail-banner-changed = Zmieniono baner
audit-detail-landing = Nowi członkowie zaczynają w { $channel }
audit-detail-landing-default = Nowi członkowie zaczynają na kanale domyślnym
audit-detail-system-off = Wyłączono komunikaty o dołączeniu i wyjściu
audit-detail-system = Komunikaty o dołączeniu i wyjściu trafiają na { $channel }
audit-detail-system-default = Komunikaty o dołączeniu i wyjściu trafiają na kanał domyślny
audit-detail-relay-added = Dodano przekaźnik { $relay }
audit-detail-relay-removed = Usunięto przekaźnik { $relay }
audit-detail-voice-relay-added = Dodano przekaźnik głosowy { $relay }
audit-detail-voice-relay-removed = Usunięto przekaźnik głosowy { $relay }
audit-detail-recolour = Kolor: { $old } → { $new }
audit-detail-colour = Kolor: { $new }
audit-detail-permissions = Uprawnienia: { $list }
audit-detail-granted = Przyznano: { $list }
audit-detail-revoked = Odebrano: { $list }
audit-detail-allowed = Zezwolono: { $list }
audit-detail-unallowed = Cofnięto zezwolenie: { $list }
audit-detail-denied = Zabroniono: { $list }
audit-detail-undenied = Cofnięto zakaz: { $list }
audit-detail-position = Zmieniono miejsce na liście
audit-detail-display = Wyświetlana osobno na liście członków
audit-detail-display-off = Już niewyświetlana osobno na liście członków
audit-detail-mentionable = Każdy może ją wspomnieć
audit-detail-mentionable-off = Nie każdy może ją już wspomnieć
audit-detail-view = Typ: { $old } → { $new }
audit-detail-private = Ustawiono jako prywatny
audit-detail-moved = Przeniesiono do { $category }
audit-detail-uncategorised = Przeniesiono poza kategorię
audit-detail-role-added = Dodano { $role }
audit-detail-role-removed = Usunięto { $role }
audit-detail-no-roles = Brak ról
audit-detail-roles = Role: { $roles }
audit-detail-renick = Pseudonim: { $old } → { $new }
audit-detail-nick-removed = Był: { $old }
audit-detail-no-bans = Nikt nie jest zbanowany
audit-detail-bans = Zbanowani: { $members }
audit-detail-partial = Wcześniejsze wpisy zostały scalone przy rotacji kluczy społeczności, więc nie wiadomo, co zmieniły.

audit-just-now = Przed chwilą
audit-minutes-ago = { $count ->
    [one] Minutę temu
    [few] { $count } minuty temu
    [many] { $count } minut temu
   *[other] { $count } minuty temu
}
audit-today-at = Dzisiaj o { $time }
audit-yesterday-at = Wczoraj o { $time }
