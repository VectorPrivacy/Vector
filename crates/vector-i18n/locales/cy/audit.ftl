### cy: machine-drafted, awaiting review by native speakers.

audit-family-all = Popeth

audit-family-community = Cymuned

audit-family-roles = Rolau

audit-family-members = Aelodau

audit-family-channels = Sianeli

audit-family-messages = Negeseuon

audit-family-voice = Llais

audit-someone = rhywun

audit-deleted-role = rôl wedi’i dileu

audit-private-channel = sianel breifat

audit-unknown-category = (categori anhysbys)

audit-permission-unknown = Caniatâd { $bit }

audit-community-create = Mae { $actor } wedi creu’r Gymuned

audit-community-update = Mae { $actor } wedi diweddaru’r Gymuned

audit-roles-activate = Mae { $actor } wedi newid y Gymuned i’r rolau newydd

audit-everyone-update = Mae { $actor } wedi newid beth all { $role } ei wneud

audit-role-create = Mae { $actor } wedi creu’r rôl { $role }

audit-role-update = Mae { $actor } wedi diweddaru’r rôl { $role }

audit-role-delete = Mae { $actor } wedi dileu’r rôl { $role }

audit-member-role-give = Mae { $actor } wedi rhoi’r rôl { $role } i { $member }

audit-member-role-take = Mae { $actor } wedi tynnu’r rôl { $role } oddi ar { $member }

audit-member-roles-update = Mae { $actor } wedi newid rolau { $member }

audit-member-ban = Mae { $actor } wedi gwahardd { $member }

audit-member-unban = Mae { $actor } wedi codi gwaharddiad { $member }

audit-banlist-update = Mae { $actor } wedi diweddaru’r rhestr waharddiadau

audit-member-kick = Mae { $actor } wedi cicio { $member } allan

audit-member-timeout = Mae { $actor } wedi rhoi saib i { $member }

audit-member-timeout-until = Mae { $actor } wedi rhoi saib i { $member } tan { $until }

audit-member-timeout-remove = Mae { $actor } wedi dod â saib { $member } i ben

audit-nick-set-own = Mae { $actor } wedi dewis y llysenw { $nick }

audit-nick-set = Mae { $actor } wedi rhoi’r llysenw { $nick } i { $member }

audit-nick-remove-own = Mae { $actor } wedi rhoi’r gorau i ddefnyddio llysenw

audit-nick-remove = Mae { $actor } wedi tynnu llysenw { $member }

audit-channel-create = Mae { $actor } wedi creu’r sianel { $channel }

audit-channel-create-private = Mae { $actor } wedi creu’r sianel breifat { $channel }

audit-channel-create-voice = Mae { $actor } wedi creu’r sianel lais { $channel }

audit-channel-create-private-voice = Mae { $actor } wedi creu’r sianel lais breifat { $channel }

audit-channel-update = Mae { $actor } wedi diweddaru { $channel }

audit-channel-delete = Mae { $actor } wedi dileu’r sianel { $channel }

audit-category-create = Mae { $actor } wedi creu’r categori { $category }

audit-category-update = Mae { $actor } wedi diweddaru’r categori { $category }

audit-category-delete = Mae { $actor } wedi dileu’r categori { $category }

audit-overwrite-create = Mae { $actor } wedi gosod caniatadau { $target } ar gyfer { $channel }

audit-overwrite-update = Mae { $actor } wedi newid caniatadau { $target } ar gyfer { $channel }

audit-overwrite-delete = Mae { $actor } wedi clirio caniatadau { $target } ar gyfer { $channel }

audit-channel-sync = Mae { $actor } wedi cysoni { $channel } â’r categori { $category }

audit-channel-unsync = Mae { $actor } wedi rhoi’r gorau i gysoni { $channel } â’i chategori

audit-message-pin = Mae { $actor } wedi pinio neges gan { $author } yn { $channel }

audit-message-unpin = Mae { $actor } wedi dad-binio neges gan { $author } yn { $channel }

audit-pins-update = Mae { $actor } wedi newid y negeseuon wedi’u pinio yn { $channel }

audit-message-delete = Mae { $actor } wedi dileu neges gan { $author } yn { $channel }

audit-invite-create = { $count ->
    [zero] Mae { $actor } wedi creu { $count } dolen wahodd
    [one] Mae { $actor } wedi creu dolen wahodd
    [two] Mae { $actor } wedi creu { $count } ddolen wahodd
    [few] Mae { $actor } wedi creu { $count } dolen wahodd
    [many] Mae { $actor } wedi creu { $count } dolen wahodd
   *[other] Mae { $actor } wedi creu { $count } dolen wahodd
}

audit-invite-delete = { $count ->
    [zero] Mae { $actor } wedi dirymu { $count } dolen wahodd
    [one] Mae { $actor } wedi dirymu dolen wahodd
    [two] Mae { $actor } wedi dirymu { $count } ddolen wahodd
    [few] Mae { $actor } wedi dirymu { $count } dolen wahodd
    [many] Mae { $actor } wedi dirymu { $count } dolen wahodd
   *[other] Mae { $actor } wedi dirymu { $count } dolen wahodd
}

audit-keys-lockdown = Mae { $actor } wedi cloi’r Gymuned a newid ei hallweddi

audit-keys-rotate = Mae { $actor } wedi newid allweddi’r Gymuned

audit-voice-mute = Mae { $actor } wedi tewi { $member } yn { $channel }

audit-voice-unmute = Mae { $actor } wedi dad-dewi { $member } yn { $channel }

audit-voice-deafen = Mae { $actor } wedi byddaru { $member } yn { $channel }

audit-voice-undeafen = Mae { $actor } wedi dad-fyddaru { $member } yn { $channel }

audit-voice-move = Mae { $actor } wedi symud { $member } i { $channel }

audit-voice-disconnect = Mae { $actor } wedi datgysylltu { $member } o { $channel }

audit-unknown = Mae { $actor } wedi gwneud newid

audit-view-chat = Testun

audit-view-voice = Llais

audit-view-forum = Fforwm

audit-colour-none = dim

audit-detail-rename = Enw: { $old } → { $new }

audit-detail-name = Enw: { $new }

audit-detail-description = Wedi newid y disgrifiad

audit-detail-description-removed = Wedi tynnu’r disgrifiad

audit-detail-topic = Pwnc: { $topic }

audit-detail-topic-removed = Wedi tynnu’r pwnc

audit-detail-icon-added = Wedi ychwanegu’r eicon

audit-detail-icon-removed = Wedi tynnu’r eicon

audit-detail-icon-changed = Wedi newid yr eicon

audit-detail-banner-added = Wedi ychwanegu’r faner

audit-detail-banner-removed = Wedi tynnu’r faner

audit-detail-banner-changed = Wedi newid y faner

audit-detail-landing = Mae aelodau newydd yn dechrau yn { $channel }

audit-detail-landing-default = Mae aelodau newydd yn dechrau yn y sianel ddiofyn

audit-detail-system-off = Wedi diffodd negeseuon ymuno a gadael

audit-detail-system = Mae negeseuon ymuno a gadael yn mynd i { $channel }

audit-detail-system-default = Mae negeseuon ymuno a gadael yn mynd i’r sianel ddiofyn

audit-detail-relay-added = Wedi ychwanegu’r relái { $relay }

audit-detail-relay-removed = Wedi tynnu’r relái { $relay }

audit-detail-voice-relay-added = Wedi ychwanegu’r relái llais { $relay }

audit-detail-voice-relay-removed = Wedi tynnu’r relái llais { $relay }

audit-detail-recolour = Lliw: { $old } → { $new }

audit-detail-colour = Lliw: { $new }

audit-detail-permissions = Caniatadau: { $list }

audit-detail-granted = Wedi rhoi: { $list }

audit-detail-revoked = Wedi tynnu: { $list }

audit-detail-allowed = Wedi caniatáu: { $list }

audit-detail-unallowed = Ddim yn cael ei ganiatáu mwyach: { $list }

audit-detail-denied = Wedi gwrthod: { $list }

audit-detail-undenied = Ddim yn cael ei wrthod mwyach: { $list }

audit-detail-position = Wedi’i symud yn y rhestr

audit-detail-display = Yn cael ei dangos ar wahân yn y rhestr aelodau

audit-detail-display-off = Ddim yn cael ei dangos ar wahân yn y rhestr aelodau mwyach

audit-detail-mentionable = Gall unrhyw un ei chrybwyll

audit-detail-mentionable-off = Ddim yn bosib i bawb ei chrybwyll mwyach

audit-detail-view = Math: { $old } → { $new }

audit-detail-private = Wedi’i gwneud yn breifat

audit-detail-moved = Wedi’i symud i { $category }

audit-detail-uncategorised = Wedi’i symud allan o’i chategori

audit-detail-role-added = Wedi ychwanegu { $role }

audit-detail-role-removed = Wedi tynnu { $role }

audit-detail-no-roles = Dim rolau

audit-detail-roles = Rolau: { $roles }

audit-detail-renick = Llysenw: { $old } → { $new }

audit-detail-nick-removed = { $old } gynt

audit-detail-no-bans = Does neb wedi’i wahardd

audit-detail-bans = Wedi’u gwahardd: { $members }

audit-detail-partial = Cafodd y cofnodion blaenorol eu crynhoi pan newidiwyd allweddi’r Gymuned, felly does dim modd gwybod beth newidiodd.

audit-just-now = Newydd ddigwydd

audit-minutes-ago = { $count ->
    [zero] { $count } munud yn ôl
    [one] Funud yn ôl
    [two] { $count } funud yn ôl
    [few] { $count } munud yn ôl
    [many] { $count } munud yn ôl
   *[other] { $count } munud yn ôl
}

audit-today-at = Heddiw am { $time }

audit-yesterday-at = Ddoe am { $time }
