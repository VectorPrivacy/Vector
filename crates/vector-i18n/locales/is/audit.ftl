### is: machine-drafted, awaiting review by native speakers.

audit-family-all = Allar aðgerðir

audit-family-community = Samfélag

audit-family-roles = Hlutverk

audit-family-members = Meðlimir

audit-family-channels = Rásir

audit-family-messages = Skilaboð

audit-family-voice = Raddspjall

audit-someone = Einhver

audit-deleted-role = (eytt hlutverk)

audit-private-channel = (einkarás)

audit-unknown-category = (óþekktur flokkur)

audit-permission-unknown = Heimild { $bit }

audit-community-create = { $actor } stofnaði samfélagið

audit-community-update = { $actor } breytti stillingum samfélagsins

audit-roles-activate = { $actor } skipti samfélaginu yfir í nýju hlutverkin

audit-everyone-update = { $actor } breytti heimildum hlutverksins { $role }

audit-role-create = { $actor } bjó til hlutverkið { $role }

audit-role-update = { $actor } breytti hlutverkinu { $role }

audit-role-delete = { $actor } eyddi hlutverkinu { $role }

audit-member-role-give = { $actor } gaf notandanum { $member } hlutverkið { $role }

audit-member-role-take = { $actor } tók hlutverkið { $role } af notandanum { $member }

audit-member-roles-update = { $actor } breytti hlutverkum notandans { $member }

audit-member-ban = { $actor } setti notandann { $member } í bann

audit-member-unban = { $actor } aflétti banni notandans { $member }

audit-banlist-update = { $actor } uppfærði bannlistann

audit-member-kick = { $actor } rak notandann { $member } úr samfélaginu

audit-member-timeout = { $actor } þaggaði notandann { $member } tímabundið

audit-member-timeout-until = { $actor } þaggaði notandann { $member } til { $until }

audit-member-timeout-remove = { $actor } aflétti þöggun notandans { $member }

audit-nick-set-own = { $actor } valdi sér gælunafnið { $nick }

audit-nick-set = { $actor } gaf notandanum { $member } gælunafnið { $nick }

audit-nick-remove-own = { $actor } fjarlægði gælunafnið sitt

audit-nick-remove = { $actor } fjarlægði gælunafn notandans { $member }

audit-channel-create = { $actor } bjó til rásina { $channel }

audit-channel-create-private = { $actor } bjó til einkarásina { $channel }

audit-channel-create-voice = { $actor } bjó til raddrásina { $channel }

audit-channel-create-private-voice = { $actor } bjó til lokuðu raddrásina { $channel }

audit-channel-update = { $actor } breytti rásinni { $channel }

audit-channel-delete = { $actor } eyddi rásinni { $channel }

audit-category-create = { $actor } bjó til flokkinn { $category }

audit-category-update = { $actor } breytti flokknum { $category }

audit-category-delete = { $actor } eyddi flokknum { $category }

audit-overwrite-create = { $actor } stillti heimildir fyrir { $target } í { $channel }

audit-overwrite-update = { $actor } breytti heimildum fyrir { $target } í { $channel }

audit-overwrite-delete = { $actor } hreinsaði heimildir fyrir { $target } í { $channel }

audit-channel-sync = { $actor } samstillti rásina { $channel } við flokkinn { $category }

audit-channel-unsync = { $actor } hætti að samstilla rásina { $channel } við flokk hennar

audit-message-pin = { $actor } festi skilaboð frá notandanum { $author } á rásinni { $channel }

audit-message-unpin = { $actor } losaði skilaboð frá notandanum { $author } á rásinni { $channel }

audit-pins-update = { $actor } breytti festum skilaboðum á rásinni { $channel }

audit-message-delete = { $actor } eyddi skilaboðum frá notandanum { $author } á rásinni { $channel }

audit-invite-create = { $count ->
    [1] { $actor } bjó til boðshlekk
    [one] { $actor } bjó til { $count } boðshlekk
   *[other] { $actor } bjó til { $count } boðshlekki
}

audit-invite-delete = { $count ->
    [1] { $actor } afturkallaði boðshlekk
    [one] { $actor } afturkallaði { $count } boðshlekk
   *[other] { $actor } afturkallaði { $count } boðshlekki
}

audit-keys-lockdown = { $actor } læsti samfélaginu og skipti um lykla þess

audit-keys-rotate = { $actor } skipti um lykla samfélagsins

audit-voice-mute = { $actor } slökkti á hljóðnema notandans { $member } á rásinni { $channel }

audit-voice-unmute = { $actor } kveikti á hljóðnema notandans { $member } á rásinni { $channel }

audit-voice-deafen = { $actor } slökkti á hljóði hjá notandanum { $member } á rásinni { $channel }

audit-voice-undeafen = { $actor } kveikti á hljóði hjá notandanum { $member } á rásinni { $channel }

audit-voice-move = { $actor } færði notandann { $member } yfir á rásina { $channel }

audit-voice-disconnect = { $actor } aftengdi notandann { $member } frá rásinni { $channel }

audit-unknown = { $actor } gerði breytingu

audit-view-chat = Textarás

audit-view-voice = Raddrás

audit-view-forum = Spjallborð

audit-colour-none = enginn

audit-detail-rename = Heiti: { $old } → { $new }

audit-detail-name = Heiti: { $new }

audit-detail-description = Lýsingu breytt

audit-detail-description-removed = Lýsing fjarlægð

audit-detail-topic = Umræðuefni: { $topic }

audit-detail-topic-removed = Umræðuefni fjarlægt

audit-detail-icon-added = Táknmynd bætt við

audit-detail-icon-removed = Táknmynd fjarlægð

audit-detail-icon-changed = Skipt um táknmynd

audit-detail-banner-added = Forsíðumynd bætt við

audit-detail-banner-removed = Forsíðumynd fjarlægð

audit-detail-banner-changed = Skipt um forsíðumynd

audit-detail-landing = Nýir meðlimir byrja á rásinni { $channel }

audit-detail-landing-default = Nýir meðlimir byrja á sjálfgefnu rásinni

audit-detail-system-off = Slökkt á skilaboðum um þá sem koma og fara

audit-detail-system = Skilaboð um þá sem koma og fara birtast á rásinni { $channel }

audit-detail-system-default = Skilaboð um þá sem koma og fara birtast á sjálfgefnu rásinni

audit-detail-relay-added = Endurvarpa bætt við: { $relay }

audit-detail-relay-removed = Endurvarpi fjarlægður: { $relay }

audit-detail-voice-relay-added = Raddendurvarpa bætt við: { $relay }

audit-detail-voice-relay-removed = Raddendurvarpi fjarlægður: { $relay }

audit-detail-recolour = Litur: { $old } → { $new }

audit-detail-colour = Litur: { $new }

audit-detail-permissions = Heimildir: { $list }

audit-detail-granted = Veitt: { $list }

audit-detail-revoked = Afturkallað: { $list }

audit-detail-allowed = Leyft: { $list }

audit-detail-unallowed = Ekki lengur leyft: { $list }

audit-detail-denied = Bannað: { $list }

audit-detail-undenied = Ekki lengur bannað: { $list }

audit-detail-position = Fært til í listanum

audit-detail-display = Birtist sérstaklega í meðlimalistanum

audit-detail-display-off = Birtist ekki lengur sérstaklega í meðlimalistanum

audit-detail-mentionable = Allir geta minnst á hlutverkið

audit-detail-mentionable-off = Ekki geta lengur allir minnst á hlutverkið

audit-detail-view = Tegund: { $old } → { $new }

audit-detail-private = Gert að einkarás

audit-detail-moved = Fært í flokkinn { $category }

audit-detail-uncategorised = Tekið úr flokknum

audit-detail-role-added = Bætt við: { $role }

audit-detail-role-removed = Fjarlægt: { $role }

audit-detail-no-roles = Hefur engin hlutverk

audit-detail-roles = Hlutverk: { $roles }

audit-detail-renick = Gælunafn: { $old } → { $new }

audit-detail-nick-removed = Var { $old }

audit-detail-no-bans = Enginn er í banni

audit-detail-bans = Í banni: { $members }

audit-detail-partial = Eldri færslur voru teknar saman þegar skipt var um lykla samfélagsins, svo ekki er vitað hverju var breytt hér.

audit-just-now = Rétt í þessu

audit-minutes-ago = { $count ->
    [1] Fyrir mínútu
    [one] Fyrir { $count } mínútu
   *[other] Fyrir { $count } mínútum
}

audit-today-at = Í dag kl. { $time }

audit-yesterday-at = Í gær kl. { $time }
