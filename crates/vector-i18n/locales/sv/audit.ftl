### sv: machine-drafted, awaiting review by native speakers.

audit-family-all = Alla åtgärder

audit-family-community = Community

audit-family-roles = Roller

audit-family-members = Medlemmar

audit-family-channels = Kanaler

audit-family-messages = Meddelanden

audit-family-voice = Röst

audit-someone = Någon

audit-deleted-role = en borttagen roll

audit-private-channel = en privat kanal

audit-unknown-category = en kategori

audit-permission-unknown = Behörighet { $bit }

audit-community-create = { $actor } skapade communityn

audit-community-update = { $actor } uppdaterade communityn

audit-roles-activate = { $actor } bytte communityn till de nya rollerna

audit-everyone-update = { $actor } ändrade vad { $role } kan göra

audit-role-create = { $actor } skapade rollen { $role }

audit-role-update = { $actor } uppdaterade rollen { $role }

audit-role-delete = { $actor } tog bort rollen { $role }

audit-member-role-give = { $actor } gav { $member } rollen { $role }

audit-member-role-take = { $actor } tog { $role } från { $member }

audit-member-roles-update = { $actor } ändrade rollerna för { $member }

audit-member-ban = { $actor } bannlyste { $member }

audit-member-unban = { $actor } hävde bannlysningen av { $member }

audit-banlist-update = { $actor } uppdaterade bannlistan

audit-member-kick = { $actor } sparkade ut { $member }

audit-member-timeout = { $actor } gav { $member } timeout

audit-member-timeout-until = { $actor } gav { $member } timeout till { $until }

audit-member-timeout-remove = { $actor } hävde timeouten för { $member }

audit-nick-set-own = { $actor } satte sitt smeknamn till { $nick }

audit-nick-set = { $actor } satte smeknamnet för { $member } till { $nick }

audit-nick-remove-own = { $actor } tog bort sitt smeknamn

audit-nick-remove = { $actor } tog bort smeknamnet för { $member }

audit-channel-create = { $actor } skapade kanalen { $channel }

audit-channel-create-private = { $actor } skapade den privata kanalen { $channel }

audit-channel-create-voice = { $actor } skapade röstkanalen { $channel }

audit-channel-create-private-voice = { $actor } skapade den privata röstkanalen { $channel }

audit-channel-update = { $actor } uppdaterade { $channel }

audit-channel-delete = { $actor } tog bort kanalen { $channel }

audit-category-create = { $actor } skapade kategorin { $category }

audit-category-update = { $actor } uppdaterade kategorin { $category }

audit-category-delete = { $actor } tog bort kategorin { $category }

audit-overwrite-create = { $actor } satte behörigheter för { $target } i { $channel }

audit-overwrite-update = { $actor } ändrade behörigheter för { $target } i { $channel }

audit-overwrite-delete = { $actor } rensade behörigheterna för { $target } i { $channel }

audit-channel-sync = { $actor } synkade { $channel } med { $category }

audit-channel-unsync = { $actor } avsynkade { $channel } från sin kategori

audit-message-pin = { $actor } fäste ett meddelande av { $author } i { $channel }

audit-message-unpin = { $actor } lossade ett meddelande av { $author } i { $channel }

audit-pins-update = { $actor } ändrade de fästa meddelandena i { $channel }

audit-message-delete = { $actor } tog bort ett meddelande av { $author } i { $channel }

audit-invite-create = { $count ->
    [one] { $actor } skapade en inbjudningslänk
   *[other] { $actor } skapade { $count } inbjudningslänkar
}

audit-invite-delete = { $count ->
    [one] { $actor } återkallade en inbjudningslänk
   *[other] { $actor } återkallade { $count } inbjudningslänkar
}

audit-keys-lockdown = { $actor } låste ner communityn och roterade dess nycklar

audit-keys-rotate = { $actor } roterade communityns nycklar

audit-voice-mute = { $actor } tystade { $member } i { $channel }

audit-voice-unmute = { $actor } slog på ljudet för { $member } i { $channel }

audit-voice-deafen = { $actor } stängde av ljudet för { $member } i { $channel }

audit-voice-undeafen = { $actor } slog på ljudet igen för { $member } i { $channel }

audit-voice-move = { $actor } flyttade { $member } till { $channel }

audit-voice-disconnect = { $actor } kopplade från { $member } från { $channel }

audit-unknown = { $actor } gjorde en ändring

audit-view-chat = Text

audit-view-voice = Röst

audit-view-forum = Forum

audit-colour-none = ingen

audit-detail-rename = Namn: { $old } → { $new }

audit-detail-name = Namn: { $new }

audit-detail-description = Ändrade beskrivningen

audit-detail-description-removed = Tog bort beskrivningen

audit-detail-topic = Ämne: { $topic }

audit-detail-topic-removed = Tog bort ämnet

audit-detail-icon-added = Lade till ikonen

audit-detail-icon-removed = Tog bort ikonen

audit-detail-icon-changed = Ändrade ikonen

audit-detail-banner-added = Lade till bannern

audit-detail-banner-removed = Tog bort bannern

audit-detail-banner-changed = Ändrade bannern

audit-detail-landing = Nya medlemmar börjar i { $channel }

audit-detail-landing-default = Nya medlemmar börjar i standardkanalen

audit-detail-system-off = Stängde av meddelanden om att gå med och lämna

audit-detail-system = Meddelanden om att gå med och lämna går till { $channel }

audit-detail-system-default = Meddelanden om att gå med och lämna går till standardkanalen

audit-detail-relay-added = Lade till reläet { $relay }

audit-detail-relay-removed = Tog bort reläet { $relay }

audit-detail-voice-relay-added = Lade till röstreläet { $relay }

audit-detail-voice-relay-removed = Tog bort röstreläet { $relay }

audit-detail-recolour = Färg: { $old } → { $new }

audit-detail-colour = Färg: { $new }

audit-detail-permissions = Behörigheter: { $list }

audit-detail-granted = Beviljade: { $list }

audit-detail-revoked = Återkallade: { $list }

audit-detail-allowed = Tillåtna: { $list }

audit-detail-unallowed = Inte längre tillåtna: { $list }

audit-detail-denied = Nekade: { $list }

audit-detail-undenied = Inte längre nekade: { $list }

audit-detail-position = Flyttade den i listan

audit-detail-display = Visas separat i medlemslistan

audit-detail-display-off = Visas inte längre separat i medlemslistan

audit-detail-mentionable = Vem som helst kan nämna den

audit-detail-mentionable-off = Kan inte längre nämnas av alla

audit-detail-view = Typ: { $old } → { $new }

audit-detail-private = Gjorde den privat

audit-detail-moved = Flyttad till { $category }

audit-detail-uncategorised = Flyttad ut från sin kategori

audit-detail-role-added = Lade till { $role }

audit-detail-role-removed = Tog bort { $role }

audit-detail-no-roles = Har inga roller

audit-detail-roles = Har { $roles }

audit-detail-renick = Smeknamn: { $old } → { $new }

audit-detail-nick-removed = Var { $old }

audit-detail-no-bans = Ingen är bannlyst

audit-detail-bans = Bannlysta: { $members }

audit-detail-partial = Det som kom före detta komprimerades när communityns nycklar roterades, så det är okänt vad som ändrades.

audit-just-now = Nyss

audit-minutes-ago = { $count ->
    [one] För en minut sedan
   *[other] För { $count } minuter sedan
}

audit-today-at = Idag kl. { $time }

audit-yesterday-at = Igår kl. { $time }
