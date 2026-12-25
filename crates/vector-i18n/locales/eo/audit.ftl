### eo: machine-drafted, awaiting review by native speakers.

audit-family-all = Ĉiuj agoj

audit-family-community = Komunumo

audit-family-roles = Roloj

audit-family-members = Membroj

audit-family-channels = Kanaloj

audit-family-messages = Mesaĝoj

audit-family-voice = Voĉo

audit-someone = Iu

audit-deleted-role = forigita rolo

audit-private-channel = privata kanalo

audit-unknown-category = nekonata kategorio

audit-permission-unknown = Permeso { $bit }

audit-community-create = { $actor } kreis la komunumon

audit-community-update = { $actor } ŝanĝis la komunumon

audit-roles-activate = { $actor } ŝanĝis la komunumon al la novaj roloj

audit-everyone-update = { $actor } ŝanĝis la permesojn de { $role }

audit-role-create = { $actor } kreis rolon: { $role }

audit-role-update = { $actor } ŝanĝis rolon: { $role }

audit-role-delete = { $actor } forigis rolon: { $role }

audit-member-role-give = { $actor } donis al { $member } rolon: { $role }

audit-member-role-take = { $actor } forprenis de { $member } rolon: { $role }

audit-member-roles-update = { $actor } ŝanĝis la rolojn de { $member }

audit-member-ban = { $actor } forbaris { $member }

audit-member-unban = { $actor } malforbaris { $member }

audit-banlist-update = { $actor } ŝanĝis la liston de forbaritoj

audit-member-kick = { $actor } forpelis { $member }

audit-member-timeout = { $actor } portempe silentigis { $member }

audit-member-timeout-until = { $actor } silentigis { $member } ĝis { $until }

audit-member-timeout-remove = { $actor } nuligis la portempan silentigon de { $member }

audit-nick-set-own = { $actor } elektis por si la kromnomon { $nick }

audit-nick-set = { $actor } donis al { $member } la kromnomon { $nick }

audit-nick-remove-own = { $actor } forigis sian kromnomon

audit-nick-remove = { $actor } forigis la kromnomon de { $member }

audit-channel-create = { $actor } kreis kanalon: { $channel }

audit-channel-create-private = { $actor } kreis privatan kanalon: { $channel }

audit-channel-create-voice = { $actor } kreis voĉkanalon: { $channel }

audit-channel-create-private-voice = { $actor } kreis privatan voĉkanalon: { $channel }

audit-channel-update = { $actor } ŝanĝis kanalon: { $channel }

audit-channel-delete = { $actor } forigis kanalon: { $channel }

audit-category-create = { $actor } kreis kategorion: { $category }

audit-category-update = { $actor } ŝanĝis kategorion: { $category }

audit-category-delete = { $actor } forigis kategorion: { $category }

audit-overwrite-create = { $actor } aldonis permesojn por { $target } en { $channel }

audit-overwrite-update = { $actor } ŝanĝis la permesojn por { $target } en { $channel }

audit-overwrite-delete = { $actor } forigis la permesojn por { $target } en { $channel }

audit-channel-sync = { $actor } sinkronigis la permesojn de { $channel } kun { $category }

audit-channel-unsync = { $actor } ĉesigis la sinkronigon de { $channel } kun ĝia kategorio

audit-message-pin = { $actor } alpinglis mesaĝon de { $author } en { $channel }

audit-message-unpin = { $actor } malalpinglis mesaĝon de { $author } en { $channel }

audit-pins-update = { $actor } ŝanĝis la alpinglitajn mesaĝojn en { $channel }

audit-message-delete = { $actor } forigis mesaĝon de { $author } en { $channel }

audit-invite-create = { $count ->
    [one] { $actor } kreis invitligilon
   *[other] { $actor } kreis { $count } invitligilojn
}

audit-invite-delete = { $count ->
    [one] { $actor } nuligis invitligilon
   *[other] { $actor } nuligis { $count } invitligilojn
}

audit-keys-lockdown = { $actor } sekurigis la komunumon kaj renovigis ĝiajn ŝlosilojn

audit-keys-rotate = { $actor } renovigis la ŝlosilojn de la komunumo

audit-voice-mute = { $actor } silentigis { $member } en { $channel }

audit-voice-unmute = { $actor } malsilentigis { $member } en { $channel }

audit-voice-deafen = { $actor } surdigis { $member } en { $channel }

audit-voice-undeafen = { $actor } malsurdigis { $member } en { $channel }

audit-voice-move = { $actor } movis { $member } al { $channel }

audit-voice-disconnect = { $actor } malkonektis { $member } de { $channel }

audit-unknown = { $actor } ŝanĝis ion

audit-view-chat = Teksto

audit-view-voice = Voĉo

audit-view-forum = Forumo

audit-colour-none = neniu

audit-detail-rename = Nomo: { $old } → { $new }

audit-detail-name = Nomo: { $new }

audit-detail-description = Ŝanĝis la priskribon

audit-detail-description-removed = Forigis la priskribon

audit-detail-topic = Temo: { $topic }

audit-detail-topic-removed = Forigis la temon

audit-detail-icon-added = Aldonis la bildeton

audit-detail-icon-removed = Forigis la bildeton

audit-detail-icon-changed = Ŝanĝis la bildeton

audit-detail-banner-added = Aldonis la rubandon

audit-detail-banner-removed = Forigis la rubandon

audit-detail-banner-changed = Ŝanĝis la rubandon

audit-detail-landing = Novaj membroj komencas en { $channel }

audit-detail-landing-default = Novaj membroj komencas en la kutima kanalo

audit-detail-system-off = Malŝaltis mesaĝojn pri aliĝoj kaj foriroj

audit-detail-system = Mesaĝoj pri aliĝoj kaj foriroj aperas en { $channel }

audit-detail-system-default = Mesaĝoj pri aliĝoj kaj foriroj aperas en la kutima kanalo

audit-detail-relay-added = Aldonis relajson: { $relay }

audit-detail-relay-removed = Forigis relajson: { $relay }

audit-detail-voice-relay-added = Aldonis voĉan relajson: { $relay }

audit-detail-voice-relay-removed = Forigis voĉan relajson: { $relay }

audit-detail-recolour = Koloro: { $old } → { $new }

audit-detail-colour = Koloro: { $new }

audit-detail-permissions = Permesoj: { $list }

audit-detail-granted = Aldonitaj: { $list }

audit-detail-revoked = Forprenitaj: { $list }

audit-detail-allowed = Permesataj: { $list }

audit-detail-unallowed = Ne plu permesataj: { $list }

audit-detail-denied = Malpermesataj: { $list }

audit-detail-undenied = Ne plu malpermesataj: { $list }

audit-detail-position = Movis ĝin en la listo

audit-detail-display = Aperas aparte en la membrolisto

audit-detail-display-off = Ne plu aperas aparte en la membrolisto

audit-detail-mentionable = Ĉiuj povas mencii ĝin

audit-detail-mentionable-off = Ne plu ĉiuj povas mencii ĝin

audit-detail-view = Speco: { $old } → { $new }

audit-detail-private = Igis ĝin privata

audit-detail-moved = Movis ĝin al { $category }

audit-detail-uncategorised = Movis ĝin el ĝia kategorio

audit-detail-role-added = Aldonis rolon: { $role }

audit-detail-role-removed = Forprenis rolon: { $role }

audit-detail-no-roles = Havas neniun rolon

audit-detail-roles = Havas: { $roles }

audit-detail-renick = Kromnomo: { $old } → { $new }

audit-detail-nick-removed = Antaŭe: { $old }

audit-detail-no-bans = Neniu estas forbarita

audit-detail-bans = Forbaritaj: { $members }

audit-detail-partial = La pli fruaj agoj estis kunigitaj, kiam la ŝlosiloj de la komunumo renoviĝis, do ne eblas scii, kion ĉi tiu ago ŝanĝis.

audit-just-now = Ĵus

audit-minutes-ago = { $count ->
    [one] Antaŭ minuto
   *[other] Antaŭ { $count } minutoj
}

audit-today-at = Hodiaŭ je { $time }

audit-yesterday-at = Hieraŭ je { $time }
