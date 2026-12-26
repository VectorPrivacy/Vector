### sv: machine-drafted, awaiting review by native speakers.

audit-family-all = Alla åtgärder

audit-family-community = Community

audit-family-roles = Roller

audit-family-members = Medlemmar

audit-family-channels = Kanaler

audit-family-messages = Meddelanden

audit-family-voice = Röst

audit-someone = Någon

audit-deleted-role = en raderad roll

audit-private-channel = en privat kanal

audit-unknown-category = en kategori

audit-permission-unknown = Behörighet { $bit }

audit-community-create = { $actor } skapade communityn

audit-community-update = { $actor } uppdaterade communityn

audit-roles-activate = { $actor } bytte communityn till de nya rollerna

audit-everyone-update = { $actor } ändrade vad { $role } kan göra

audit-role-create = { $actor } skapade rollen { $role }

audit-role-update = { $actor } uppdaterade rollen { $role }

audit-role-delete = { $actor } raderade rollen { $role }

audit-member-role-give = { $actor } gav { $member } rollen { $role }

audit-member-role-take = { $actor } tog bort rollen { $role } från { $member }

audit-member-roles-update = { $actor } ändrade rollerna för { $member }

audit-member-ban = { $actor } bannlyste { $member }

audit-member-unban = { $actor } hävde bannlysningen av { $member }

audit-banlist-update = { $actor } uppdaterade listan över bannlysta

audit-member-kick = { $actor } sparkade ut { $member }

audit-member-timeout = { $actor } gav { $member } timeout

audit-member-timeout-until = { $actor } gav { $member } timeout till { $until }

audit-member-timeout-remove = { $actor } hävde timeouten för { $member }

audit-nick-set-own = { $actor } bytte smeknamn till { $nick }

audit-nick-set = { $actor } gav { $member } smeknamnet { $nick }

audit-nick-remove-own = { $actor } tog bort sitt smeknamn

audit-nick-remove = { $actor } tog bort smeknamnet för { $member }

audit-channel-create = { $actor } skapade kanalen { $channel }

audit-channel-create-private = { $actor } skapade den privata kanalen { $channel }

audit-channel-create-voice = { $actor } skapade röstkanalen { $channel }

audit-channel-create-private-voice = { $actor } skapade den privata röstkanalen { $channel }

audit-channel-update = { $actor } uppdaterade { $channel }

audit-channel-delete = { $actor } raderade kanalen { $channel }

audit-category-create = { $actor } skapade kategorin { $category }

audit-category-update = { $actor } uppdaterade kategorin { $category }

audit-category-delete = { $actor } raderade kategorin { $category }

audit-overwrite-create = { $actor } ställde in behörigheter för { $target } i { $channel }

audit-overwrite-update = { $actor } ändrade behörigheter för { $target } i { $channel }

audit-overwrite-delete = { $actor } rensade behörigheterna för { $target } i { $channel }

audit-channel-sync = { $actor } synkade { $channel } med { $category }

audit-channel-unsync = { $actor } slutade synka { $channel } med dess kategori

audit-message-pin = { $actor } fäste ett meddelande av { $author } i { $channel }

audit-message-unpin = { $actor } lossade ett meddelande av { $author } i { $channel }

audit-pins-update = { $actor } ändrade de fästa meddelandena i { $channel }

audit-message-delete = { $actor } raderade ett meddelande av { $author } i { $channel }

audit-invite-create = { $count ->
    [one] { $actor } skapade en inbjudningslänk
   *[other] { $actor } skapade { $count } inbjudningslänkar
}

audit-invite-delete = { $count ->
    [one] { $actor } återkallade en inbjudningslänk
   *[other] { $actor } återkallade { $count } inbjudningslänkar
}

audit-keys-lockdown = { $actor } låste ner communityn och bytte dess nycklar

audit-keys-rotate = { $actor } bytte communityns nycklar

audit-voice-mute = { $actor } stängde av mikrofonen för { $member } i { $channel }

audit-voice-unmute = { $actor } slog på mikrofonen för { $member } i { $channel }

audit-voice-deafen = { $actor } stängde av ljudet för { $member } i { $channel }

audit-voice-undeafen = { $actor } slog på ljudet igen för { $member } i { $channel }

audit-voice-move = { $actor } flyttade { $member } till { $channel }

audit-voice-disconnect = { $actor } kopplade bort { $member } från { $channel }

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

audit-detail-system-off = Stängde av meddelanden när någon går med eller lämnar

audit-detail-system = Meddelanden när någon går med eller lämnar visas i { $channel }

audit-detail-system-default = Meddelanden när någon går med eller lämnar visas i standardkanalen

audit-detail-relay-added = Lade till reläet { $relay }

audit-detail-relay-removed = Tog bort reläet { $relay }

audit-detail-voice-relay-added = Lade till röstreläet { $relay }

audit-detail-voice-relay-removed = Tog bort röstreläet { $relay }

audit-detail-recolour = Färg: { $old } → { $new }

audit-detail-colour = Färg: { $new }

audit-detail-permissions = Behörigheter: { $list }

audit-detail-granted = Gav: { $list }

audit-detail-revoked = Tog bort: { $list }

audit-detail-allowed = Tillåter: { $list }

audit-detail-unallowed = Tillåter inte längre: { $list }

audit-detail-denied = Nekar: { $list }

audit-detail-undenied = Nekar inte längre: { $list }

audit-detail-position = Flyttade i listan

audit-detail-display = Visas för sig i medlemslistan

audit-detail-display-off = Visas inte längre för sig i medlemslistan

audit-detail-mentionable = Alla kan nämna den

audit-detail-mentionable-off = Alla kan inte längre nämna den

audit-detail-view = Typ: { $old } → { $new }

audit-detail-private = Gjorde den privat

audit-detail-moved = Flyttade till { $category }

audit-detail-uncategorised = Flyttade ut ur kategorin

audit-detail-role-added = Lade till { $role }

audit-detail-role-removed = Tog bort { $role }

audit-detail-no-roles = Har inga roller

audit-detail-roles = Har { $roles }

audit-detail-renick = Smeknamn: { $old } → { $new }

audit-detail-nick-removed = Hette { $old }

audit-detail-no-bans = Ingen är bannlyst

audit-detail-bans = Bannlysta: { $members }

audit-detail-partial = Det som hände tidigare slogs ihop när communityns nycklar byttes, så det går inte att se vad som ändrades.

audit-just-now = Nyss

audit-minutes-ago = { $count ->
    [one] För en minut sedan
   *[other] För { $count } minuter sedan
}

audit-today-at = Idag kl. { $time }

audit-yesterday-at = Igår kl. { $time }
