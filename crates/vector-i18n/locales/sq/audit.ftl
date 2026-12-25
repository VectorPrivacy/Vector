### sq: machine-drafted, awaiting review by native speakers.

audit-family-all = Të gjitha veprimet

audit-family-community = Komuniteti

audit-family-roles = Rolet

audit-family-members = Anëtarët

audit-family-channels = Kanalet

audit-family-messages = Mesazhet

audit-family-voice = Zëri

audit-someone = Dikush

audit-deleted-role = një rol i fshirë

audit-private-channel = një kanal privat

audit-unknown-category = një kategori

audit-permission-unknown = Leja { $bit }

audit-community-create = { $actor } krijoi komunitetin

audit-community-update = { $actor } përditësoi komunitetin

audit-roles-activate = { $actor } e kaloi komunitetin te rolet e reja

audit-everyone-update = { $actor } ndryshoi lejet e rolit { $role }

audit-role-create = { $actor } krijoi rolin { $role }

audit-role-update = { $actor } përditësoi rolin { $role }

audit-role-delete = { $actor } fshiu rolin { $role }

audit-member-role-give = { $actor } i dha anëtarit { $member } rolin { $role }

audit-member-role-take = { $actor } i hoqi anëtarit { $member } rolin { $role }

audit-member-roles-update = { $actor } ndryshoi rolet e anëtarit { $member }

audit-member-ban = { $actor } përjashtoi anëtarin { $member }

audit-member-unban = { $actor } ia hoqi përjashtimin anëtarit { $member }

audit-banlist-update = { $actor } përditësoi listën e përjashtimeve

audit-member-kick = { $actor } nxori anëtarin { $member }

audit-member-timeout = { $actor } pezulloi anëtarin { $member }

audit-member-timeout-until = { $actor } pezulloi anëtarin { $member } deri më { $until }

audit-member-timeout-remove = { $actor } ia hoqi pezullimin anëtarit { $member }

audit-nick-set-own = { $actor } vendosi nofkën { $nick }

audit-nick-set = { $actor } i vendosi anëtarit { $member } nofkën { $nick }

audit-nick-remove-own = { $actor } hoqi nofkën e vet

audit-nick-remove = { $actor } hoqi nofkën e anëtarit { $member }

audit-channel-create = { $actor } krijoi kanalin { $channel }

audit-channel-create-private = { $actor } krijoi kanalin privat { $channel }

audit-channel-create-voice = { $actor } krijoi kanalin zanor { $channel }

audit-channel-create-private-voice = { $actor } krijoi kanalin zanor privat { $channel }

audit-channel-update = { $actor } përditësoi { $channel }

audit-channel-delete = { $actor } fshiu kanalin { $channel }

audit-category-create = { $actor } krijoi kategorinë { $category }

audit-category-update = { $actor } përditësoi kategorinë { $category }

audit-category-delete = { $actor } fshiu kategorinë { $category }

audit-overwrite-create = { $actor } caktoi lejet për { $target } në { $channel }

audit-overwrite-update = { $actor } ndryshoi lejet për { $target } në { $channel }

audit-overwrite-delete = { $actor } pastroi lejet për { $target } në { $channel }

audit-channel-sync = { $actor } sinkronizoi { $channel } me kategorinë { $category }

audit-channel-unsync = { $actor } hoqi sinkronizimin e kanalit { $channel } me kategorinë

audit-message-pin = { $actor } fiksoi një mesazh nga { $author } në { $channel }

audit-message-unpin = { $actor } ia hoqi fiksimin një mesazhi nga { $author } në { $channel }

audit-pins-update = { $actor } ndryshoi mesazhet e fiksuara në { $channel }

audit-message-delete = { $actor } fshiu një mesazh nga { $author } në { $channel }

audit-invite-create = { $count ->
    [one] { $actor } krijoi një lidhje ftese
   *[other] { $actor } krijoi { $count } lidhje ftese
}

audit-invite-delete = { $count ->
    [one] { $actor } anuloi një lidhje ftese
   *[other] { $actor } anuloi { $count } lidhje ftese
}

audit-keys-lockdown = { $actor } bllokoi komunitetin dhe rinovoi çelësat e tij

audit-keys-rotate = { $actor } rinovoi çelësat e komunitetit

audit-voice-mute = { $actor } i çaktivizoi mikrofonin anëtarit { $member } në { $channel }

audit-voice-unmute = { $actor } i aktivizoi mikrofonin anëtarit { $member } në { $channel }

audit-voice-deafen = { $actor } i çaktivizoi zërin anëtarit { $member } në { $channel }

audit-voice-undeafen = { $actor } i aktivizoi zërin anëtarit { $member } në { $channel }

audit-voice-move = { $actor } zhvendosi anëtarin { $member } te { $channel }

audit-voice-disconnect = { $actor } shkëputi anëtarin { $member } nga { $channel }

audit-unknown = { $actor } bëri një ndryshim

audit-view-chat = Tekst

audit-view-voice = Zë

audit-view-forum = Forum

audit-colour-none = pa ngjyrë

audit-detail-rename = Emri: { $old } → { $new }

audit-detail-name = Emri: { $new }

audit-detail-description = Ndryshoi përshkrimin

audit-detail-description-removed = Hoqi përshkrimin

audit-detail-topic = Tema: { $topic }

audit-detail-topic-removed = Hoqi temën

audit-detail-icon-added = Shtoi ikonën

audit-detail-icon-removed = Hoqi ikonën

audit-detail-icon-changed = Ndryshoi ikonën

audit-detail-banner-added = Shtoi banderolën

audit-detail-banner-removed = Hoqi banderolën

audit-detail-banner-changed = Ndryshoi banderolën

audit-detail-landing = Anëtarët e rinj fillojnë në { $channel }

audit-detail-landing-default = Anëtarët e rinj fillojnë në kanalin e parazgjedhur

audit-detail-system-off = Çaktivizoi mesazhet e hyrjes dhe të daljes

audit-detail-system = Mesazhet e hyrjes dhe të daljes shkojnë te { $channel }

audit-detail-system-default = Mesazhet e hyrjes dhe të daljes shkojnë te kanali i parazgjedhur

audit-detail-relay-added = Shtoi relenë { $relay }

audit-detail-relay-removed = Hoqi relenë { $relay }

audit-detail-voice-relay-added = Shtoi relenë e zërit { $relay }

audit-detail-voice-relay-removed = Hoqi relenë e zërit { $relay }

audit-detail-recolour = Ngjyra: { $old } → { $new }

audit-detail-colour = Ngjyra: { $new }

audit-detail-permissions = Lejet: { $list }

audit-detail-granted = Leje të dhëna: { $list }

audit-detail-revoked = Leje të hequra: { $list }

audit-detail-allowed = Lejohet: { $list }

audit-detail-unallowed = Nuk lejohet më: { $list }

audit-detail-denied = Ndalohet: { $list }

audit-detail-undenied = Nuk ndalohet më: { $list }

audit-detail-position = E zhvendosi në listë

audit-detail-display = Shfaqet më vete në listën e anëtarëve

audit-detail-display-off = Nuk shfaqet më vete në listën e anëtarëve

audit-detail-mentionable = Mund ta përmendë kushdo

audit-detail-mentionable-off = Nuk mund ta përmendë më kushdo

audit-detail-view = Lloji: { $old } → { $new }

audit-detail-private = E bëri privat

audit-detail-moved = U zhvendos te { $category }

audit-detail-uncategorised = U hoq nga kategoria

audit-detail-role-added = U shtua { $role }

audit-detail-role-removed = U hoq { $role }

audit-detail-no-roles = Nuk ka asnjë rol

audit-detail-roles = Rolet: { $roles }

audit-detail-renick = Nofka: { $old } → { $new }

audit-detail-nick-removed = Ishte { $old }

audit-detail-no-bans = Askush nuk është i përjashtuar

audit-detail-bans = Të përjashtuar: { $members }

audit-detail-partial = Historiku i mëparshëm u ngjesh kur u rinovuan çelësat e komunitetit, ndaj nuk dihet çfarë ndryshoi këtu.

audit-just-now = Tani

audit-minutes-ago = { $count ->
    [one] Para një minute
   *[other] Para { $count } minutash
}

audit-today-at = Sot në { $time }

audit-yesterday-at = Dje në { $time }
