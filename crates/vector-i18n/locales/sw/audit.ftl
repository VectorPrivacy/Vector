### sw: machine-drafted, awaiting review by native speakers.

## The filter

audit-family-all = Vitendo Vyote
audit-family-community = Jumuiya
audit-family-roles = Majukumu
audit-family-members = Wanachama
audit-family-channels = Chaneli
audit-family-messages = Jumbe
audit-family-voice = Sauti

## Names standing in for what can't be named

audit-someone = Mtu fulani
audit-deleted-role = jukumu lililofutwa
audit-private-channel = chaneli ya faragha
audit-unknown-category = kategoria
audit-permission-unknown = Ruhusa { $bit }

## Sentences

audit-community-create = { $actor } aliunda jumuiya
audit-community-update = { $actor } alisasisha jumuiya
audit-roles-activate = { $actor } alihamishia jumuiya kwenye majukumu mapya
audit-everyone-update = { $actor } alibadilisha kile { $role } wanaweza kufanya
audit-role-create = { $actor } aliunda jukumu { $role }
audit-role-update = { $actor } alisasisha jukumu { $role }
audit-role-delete = { $actor } alifuta jukumu { $role }
audit-member-role-give = { $actor } alimpa { $member } jukumu { $role }
audit-member-role-take = { $actor } alimwondolea { $member } jukumu { $role }
audit-member-roles-update = { $actor } alibadilisha majukumu ya { $member }
audit-member-ban = { $actor } alimpiga marufuku { $member }
audit-member-unban = { $actor } alimwondolea marufuku { $member }
audit-banlist-update = { $actor } alisasisha orodha ya marufuku
audit-member-kick = { $actor } alimwondoa { $member }
audit-member-timeout = { $actor } alimzuia { $member } kwa muda
audit-member-timeout-until = { $actor } alimzuia { $member } hadi { $until }
audit-member-timeout-remove = { $actor } alimwondolea { $member } zuio la muda
audit-nick-set-own = { $actor } alijipa jina la utani { $nick }
audit-nick-set = { $actor } alimpa { $member } jina la utani { $nick }
audit-nick-remove-own = { $actor } aliondoa jina lake la utani
audit-nick-remove = { $actor } aliondoa jina la utani la { $member }
audit-channel-create = { $actor } aliunda chaneli { $channel }
audit-channel-create-private = { $actor } aliunda chaneli ya faragha { $channel }
audit-channel-create-voice = { $actor } aliunda chaneli ya sauti { $channel }
audit-channel-create-private-voice = { $actor } aliunda chaneli ya sauti ya faragha { $channel }
audit-channel-update = { $actor } alisasisha { $channel }
audit-channel-delete = { $actor } alifuta chaneli { $channel }
audit-category-create = { $actor } aliunda kategoria { $category }
audit-category-update = { $actor } alisasisha kategoria { $category }
audit-category-delete = { $actor } alifuta kategoria { $category }
audit-overwrite-create = { $actor } aliweka ruhusa za { $target } katika { $channel }
audit-overwrite-update = { $actor } alibadilisha ruhusa za { $target } katika { $channel }
audit-overwrite-delete = { $actor } alifuta ruhusa za { $target } katika { $channel }
audit-channel-sync = { $actor } alisawazisha { $channel } na { $category }
audit-channel-unsync = { $actor } alitenganisha { $channel } na kategoria yake
audit-message-pin = { $actor } alibandika ujumbe wa { $author } katika { $channel }
audit-message-unpin = { $actor } alibandua ujumbe wa { $author } katika { $channel }
audit-pins-update = { $actor } alibadilisha jumbe zilizobandikwa katika { $channel }
audit-message-delete = { $actor } alifuta ujumbe wa { $author } katika { $channel }
audit-invite-create = { $count ->
    [one] { $actor } alitengeneza kiungo cha mwaliko
   *[other] { $actor } alitengeneza viungo { $count } vya mwaliko
}
audit-invite-delete = { $count ->
    [one] { $actor } alibatilisha kiungo cha mwaliko
   *[other] { $actor } alibatilisha viungo { $count } vya mwaliko
}
audit-keys-lockdown = { $actor } alifunga jumuiya kwa dharura na kubadilisha funguo zake
audit-keys-rotate = { $actor } alibadilisha funguo za jumuiya
audit-voice-mute = { $actor } alizima maikrofoni ya { $member } katika { $channel }
audit-voice-unmute = { $actor } aliwasha maikrofoni ya { $member } katika { $channel }
audit-voice-deafen = { $actor } alimzimia { $member } sauti ya { $channel }
audit-voice-undeafen = { $actor } alimwashia { $member } sauti ya { $channel }
audit-voice-move = { $actor } alimhamishia { $member } kwenye { $channel }
audit-voice-disconnect = { $actor } alimtoa { $member } kwenye { $channel }
audit-unknown = { $actor } alifanya mabadiliko

## Details, one line each

audit-view-chat = Maandishi
audit-view-voice = Sauti
audit-view-forum = Jukwaa
audit-colour-none = hakuna
audit-detail-rename = Jina: { $old } → { $new }
audit-detail-name = Jina: { $new }
audit-detail-description = Alibadilisha maelezo
audit-detail-description-removed = Aliondoa maelezo
audit-detail-topic = Mada: { $topic }
audit-detail-topic-removed = Aliondoa mada
audit-detail-icon-added = Aliongeza aikoni
audit-detail-icon-removed = Aliondoa aikoni
audit-detail-icon-changed = Alibadilisha aikoni
audit-detail-banner-added = Aliongeza bango
audit-detail-banner-removed = Aliondoa bango
audit-detail-banner-changed = Alibadilisha bango
audit-detail-landing = Wanachama wapya huanzia { $channel }
audit-detail-landing-default = Wanachama wapya huanzia chaneli ya chaguomsingi
audit-detail-system-off = Alizima jumbe za wanaojiunga na kuondoka
audit-detail-system = Jumbe za wanaojiunga na kuondoka huenda { $channel }
audit-detail-system-default = Jumbe za wanaojiunga na kuondoka huenda chaneli ya chaguomsingi
audit-detail-relay-added = Aliongeza relay { $relay }
audit-detail-relay-removed = Aliondoa relay { $relay }
audit-detail-voice-relay-added = Aliongeza relay ya sauti { $relay }
audit-detail-voice-relay-removed = Aliondoa relay ya sauti { $relay }
audit-detail-recolour = Rangi: { $old } → { $new }
audit-detail-colour = Rangi: { $new }
audit-detail-permissions = Ruhusa: { $list }
audit-detail-granted = Zilizotolewa: { $list }
audit-detail-revoked = Zilizoondolewa: { $list }
audit-detail-allowed = Zinazoruhusiwa: { $list }
audit-detail-unallowed = Haziruhusiwi tena: { $list }
audit-detail-denied = Zilizokataliwa: { $list }
audit-detail-undenied = Hazikataliwi tena: { $list }
audit-detail-position = Alibadilisha nafasi yake kwenye orodha
audit-detail-display = Huonyeshwa peke yake kwenye orodha ya wanachama
audit-detail-display-off = Haionyeshwi tena peke yake kwenye orodha ya wanachama
audit-detail-mentionable = Mtu yeyote anaweza kulitaja
audit-detail-mentionable-off = Haliwezi tena kutajwa na kila mtu
audit-detail-view = Aina: { $old } → { $new }
audit-detail-private = Aliifanya ya faragha
audit-detail-moved = Ilihamishiwa { $category }
audit-detail-uncategorised = Ilitolewa kwenye kategoria yake
audit-detail-role-added = Aliongeza { $role }
audit-detail-role-removed = Aliondoa { $role }
audit-detail-no-roles = Hana majukumu
audit-detail-roles = Ana { $roles }
audit-detail-renick = Jina la utani: { $old } → { $new }
audit-detail-nick-removed = Lilikuwa { $old }
audit-detail-no-bans = Hakuna aliyepigwa marufuku
audit-detail-bans = Waliopigwa marufuku: { $members }
audit-detail-partial = Yaliyotangulia hapa yalifupishwa funguo za jumuiya zilipobadilishwa, kwa hiyo haijulikani nini kilibadilika.

## When an entry happened

audit-just-now = Sasa hivi
audit-minutes-ago = { $count ->
    [one] Dakika moja iliyopita
   *[other] Dakika { $count } zilizopita
}
audit-today-at = Leo saa { $time }
audit-yesterday-at = Jana saa { $time }
