### de: machine-drafted, awaiting review by native speakers.

audit-family-all = Alle Aktionen
audit-family-community = Community
audit-family-roles = Rollen
audit-family-members = Mitglieder
audit-family-channels = Kanäle
audit-family-messages = Nachrichten
audit-family-voice = Sprache

audit-someone = Jemand
audit-deleted-role = eine gelöschte Rolle
audit-private-channel = ein privater Kanal
audit-unknown-category = eine Kategorie
audit-permission-unknown = Berechtigung { $bit }

audit-community-create = { $actor } hat die Community erstellt
audit-community-update = { $actor } hat die Community aktualisiert
audit-roles-activate = { $actor } hat die Community auf ihre neuen Rollen umgestellt
audit-everyone-update = { $actor } hat geändert, was { $role } darf
audit-role-create = { $actor } hat die Rolle { $role } erstellt
audit-role-update = { $actor } hat die Rolle { $role } aktualisiert
audit-role-delete = { $actor } hat die Rolle { $role } gelöscht
audit-member-role-give = { $actor } hat { $member } die Rolle { $role } gegeben
audit-member-role-take = { $actor } hat { $member } die Rolle { $role } entzogen
audit-member-roles-update = { $actor } hat die Rollen von { $member } geändert
audit-member-ban = { $actor } hat { $member } gesperrt
audit-member-unban = { $actor } hat die Sperre von { $member } aufgehoben
audit-banlist-update = { $actor } hat die Sperrliste aktualisiert
audit-member-kick = { $actor } hat { $member } rausgeworfen
audit-member-timeout = { $actor } hat { $member } eine Auszeit gegeben
audit-member-timeout-until = { $actor } hat { $member } eine Auszeit bis { $until } gegeben
audit-member-timeout-remove = { $actor } hat die Auszeit von { $member } aufgehoben
audit-nick-set-own = { $actor } hat den eigenen Spitznamen auf { $nick } gesetzt
audit-nick-set = { $actor } hat den Spitznamen von { $member } auf { $nick } gesetzt
audit-nick-remove-own = { $actor } hat den eigenen Spitznamen entfernt
audit-nick-remove = { $actor } hat den Spitznamen von { $member } entfernt
audit-channel-create = { $actor } hat den Kanal { $channel } erstellt
audit-channel-create-private = { $actor } hat den privaten Kanal { $channel } erstellt
audit-channel-create-voice = { $actor } hat den Sprachkanal { $channel } erstellt
audit-channel-create-private-voice = { $actor } hat den privaten Sprachkanal { $channel } erstellt
audit-channel-update = { $actor } hat { $channel } aktualisiert
audit-channel-delete = { $actor } hat den Kanal { $channel } gelöscht
audit-category-create = { $actor } hat die Kategorie { $category } erstellt
audit-category-update = { $actor } hat die Kategorie { $category } aktualisiert
audit-category-delete = { $actor } hat die Kategorie { $category } gelöscht
audit-overwrite-create = { $actor } hat Berechtigungen für { $target } in { $channel } festgelegt
audit-overwrite-update = { $actor } hat Berechtigungen für { $target } in { $channel } geändert
audit-overwrite-delete = { $actor } hat die Berechtigungen für { $target } in { $channel } zurückgesetzt
audit-channel-sync = { $actor } hat { $channel } mit { $category } synchronisiert
audit-channel-unsync = { $actor } hat die Synchronisierung von { $channel } mit seiner Kategorie aufgehoben
audit-message-pin = { $actor } hat eine Nachricht von { $author } in { $channel } angeheftet
audit-message-unpin = { $actor } hat eine Nachricht von { $author } in { $channel } gelöst
audit-pins-update = { $actor } hat die angehefteten Nachrichten in { $channel } geändert
audit-message-delete = { $actor } hat eine Nachricht von { $author } in { $channel } gelöscht
audit-invite-create = { $count ->
    [one] { $actor } hat einen Einladungslink erstellt
   *[other] { $actor } hat { $count } Einladungslinks erstellt
}
audit-invite-delete = { $count ->
    [one] { $actor } hat einen Einladungslink widerrufen
   *[other] { $actor } hat { $count } Einladungslinks widerrufen
}
audit-keys-lockdown = { $actor } hat die Community abgeriegelt und ihre Schlüssel rotiert
audit-keys-rotate = { $actor } hat die Schlüssel der Community rotiert
audit-voice-mute = { $actor } hat { $member } in { $channel } stummgeschaltet
audit-voice-unmute = { $actor } hat die Stummschaltung von { $member } in { $channel } aufgehoben
audit-voice-deafen = { $actor } hat bei { $member } in { $channel } den Ton ausgeschaltet
audit-voice-undeafen = { $actor } hat bei { $member } in { $channel } den Ton wieder eingeschaltet
audit-voice-move = { $actor } hat { $member } nach { $channel } verschoben
audit-voice-disconnect = { $actor } hat { $member } von { $channel } getrennt
audit-unknown = { $actor } hat eine Änderung vorgenommen

audit-view-chat = Text
audit-view-voice = Sprache
audit-view-forum = Forum
audit-colour-none = keine
audit-detail-rename = Name: { $old } → { $new }
audit-detail-name = Name: { $new }
audit-detail-description = Beschreibung geändert
audit-detail-description-removed = Beschreibung entfernt
audit-detail-topic = Thema: { $topic }
audit-detail-topic-removed = Thema entfernt
audit-detail-icon-added = Symbol hinzugefügt
audit-detail-icon-removed = Symbol entfernt
audit-detail-icon-changed = Symbol geändert
audit-detail-banner-added = Banner hinzugefügt
audit-detail-banner-removed = Banner entfernt
audit-detail-banner-changed = Banner geändert
audit-detail-landing = Neue Mitglieder starten in { $channel }
audit-detail-landing-default = Neue Mitglieder starten im Standardkanal
audit-detail-system-off = Beitritts- und Austrittsmeldungen ausgeschaltet
audit-detail-system = Beitritts- und Austrittsmeldungen gehen an { $channel }
audit-detail-system-default = Beitritts- und Austrittsmeldungen gehen an den Standardkanal
audit-detail-relay-added = Relay { $relay } hinzugefügt
audit-detail-relay-removed = Relay { $relay } entfernt
audit-detail-voice-relay-added = Sprach-Relay { $relay } hinzugefügt
audit-detail-voice-relay-removed = Sprach-Relay { $relay } entfernt
audit-detail-recolour = Farbe: { $old } → { $new }
audit-detail-colour = Farbe: { $new }
audit-detail-permissions = Berechtigungen: { $list }
audit-detail-granted = Erteilt: { $list }
audit-detail-revoked = Entzogen: { $list }
audit-detail-allowed = Erlaubt: { $list }
audit-detail-unallowed = Nicht mehr erlaubt: { $list }
audit-detail-denied = Verweigert: { $list }
audit-detail-undenied = Nicht mehr verweigert: { $list }
audit-detail-position = In der Liste verschoben
audit-detail-display = Wird in der Mitgliederliste separat angezeigt
audit-detail-display-off = Wird in der Mitgliederliste nicht mehr separat angezeigt
audit-detail-mentionable = Alle können sie erwähnen
audit-detail-mentionable-off = Nicht mehr von allen erwähnbar
audit-detail-view = Typ: { $old } → { $new }
audit-detail-private = Auf privat gestellt
audit-detail-moved = Nach { $category } verschoben
audit-detail-uncategorised = Aus seiner Kategorie verschoben
audit-detail-role-added = { $role } hinzugefügt
audit-detail-role-removed = { $role } entfernt
audit-detail-no-roles = Hat keine Rollen
audit-detail-roles = Hat { $roles }
audit-detail-renick = Spitzname: { $old } → { $new }
audit-detail-nick-removed = War { $old }
audit-detail-no-bans = Niemand ist gesperrt
audit-detail-bans = Gesperrt: { $members }
audit-detail-partial = Was davor geschah, wurde beim Rotieren der Community-Schlüssel zusammengefasst, daher ist nicht bekannt, was geändert wurde.

audit-just-now = Gerade eben
audit-minutes-ago = { $count ->
    [one] Vor einer Minute
   *[other] Vor { $count } Minuten
}
audit-today-at = Heute um { $time }
audit-yesterday-at = Gestern um { $time }
