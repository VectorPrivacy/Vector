### ml: machine-drafted, awaiting review by native speakers.

audit-family-all = എല്ലാ പ്രവർത്തനങ്ങളും
audit-family-community = കമ്മ്യൂണിറ്റി
audit-family-roles = റോളുകൾ
audit-family-members = അംഗങ്ങൾ
audit-family-channels = ചാനലുകൾ
audit-family-messages = സന്ദേശങ്ങൾ
audit-family-voice = വോയ്‌സ്

audit-someone = ആരോ ഒരാൾ
audit-deleted-role = ഇല്ലാതാക്കിയ ഒരു റോൾ
audit-private-channel = ഒരു സ്വകാര്യ ചാനൽ
audit-unknown-category = ഒരു വിഭാഗം
audit-permission-unknown = അനുമതി { $bit }

audit-community-create = { $actor } കമ്മ്യൂണിറ്റി സൃഷ്ടിച്ചു
audit-community-update = { $actor } കമ്മ്യൂണിറ്റി അപ്‌ഡേറ്റ് ചെയ്തു
audit-roles-activate = { $actor } കമ്മ്യൂണിറ്റിയെ അതിന്റെ പുതിയ റോളുകളിലേക്ക് മാറ്റി
audit-everyone-update = { $actor } { $role } റോളിന് ചെയ്യാനാകുന്ന കാര്യങ്ങൾ മാറ്റി
audit-role-create = { $actor } ഒരു റോൾ സൃഷ്ടിച്ചു: { $role }
audit-role-update = { $actor } ഒരു റോൾ അപ്‌ഡേറ്റ് ചെയ്തു: { $role }
audit-role-delete = { $actor } ഒരു റോൾ ഇല്ലാതാക്കി: { $role }
audit-member-role-give = { $actor } { $member } എന്നയാൾക്ക് { $role } റോൾ നൽകി
audit-member-role-take = { $actor } { $member } എന്നയാളിൽനിന്ന് { $role } റോൾ എടുത്തുമാറ്റി
audit-member-roles-update = { $actor } { $member } എന്നയാളുടെ റോളുകൾ മാറ്റി
audit-member-ban = { $actor } ബാൻ ചെയ്തു: { $member }
audit-member-unban = { $actor } ബാൻ നീക്കി: { $member }
audit-banlist-update = { $actor } ബാൻ പട്ടിക അപ്‌ഡേറ്റ് ചെയ്തു
audit-member-kick = { $actor } പുറത്താക്കി: { $member }
audit-member-timeout = { $actor } ടൈംഔട്ട് നൽകി: { $member }
audit-member-timeout-until = { $actor } { $until } വരെ ടൈംഔട്ട് നൽകി: { $member }
audit-member-timeout-remove = { $actor } ടൈംഔട്ട് നീക്കി: { $member }
audit-nick-set-own = { $actor } സ്വന്തം വിളിപ്പേര് സജ്ജമാക്കി: { $nick }
audit-nick-set = { $actor } { $member } എന്നയാളുടെ വിളിപ്പേര് സജ്ജമാക്കി: { $nick }
audit-nick-remove-own = { $actor } സ്വന്തം വിളിപ്പേര് നീക്കി
audit-nick-remove = { $actor } { $member } എന്നയാളുടെ വിളിപ്പേര് നീക്കി
audit-channel-create = { $actor } ഒരു ചാനൽ സൃഷ്ടിച്ചു: { $channel }
audit-channel-create-private = { $actor } ഒരു സ്വകാര്യ ചാനൽ സൃഷ്ടിച്ചു: { $channel }
audit-channel-create-voice = { $actor } ഒരു വോയ്‌സ് ചാനൽ സൃഷ്ടിച്ചു: { $channel }
audit-channel-create-private-voice = { $actor } ഒരു സ്വകാര്യ വോയ്‌സ് ചാനൽ സൃഷ്ടിച്ചു: { $channel }
audit-channel-update = { $actor } അപ്‌ഡേറ്റ് ചെയ്തു: { $channel }
audit-channel-delete = { $actor } ഒരു ചാനൽ ഇല്ലാതാക്കി: { $channel }
audit-category-create = { $actor } ഒരു വിഭാഗം സൃഷ്ടിച്ചു: { $category }
audit-category-update = { $actor } ഒരു വിഭാഗം അപ്‌ഡേറ്റ് ചെയ്തു: { $category }
audit-category-delete = { $actor } ഒരു വിഭാഗം ഇല്ലാതാക്കി: { $category }
audit-overwrite-create = { $actor } { $channel } എന്നതിൽ { $target } എന്നതിനുള്ള അനുമതികൾ സജ്ജമാക്കി
audit-overwrite-update = { $actor } { $channel } എന്നതിൽ { $target } എന്നതിനുള്ള അനുമതികൾ മാറ്റി
audit-overwrite-delete = { $actor } { $channel } എന്നതിൽ { $target } എന്നതിനുള്ള അനുമതികൾ മായ്ച്ചു
audit-channel-sync = { $actor } { $channel } എന്ന ചാനലിനെ { $category } എന്ന വിഭാഗവുമായി സിങ്ക് ചെയ്തു
audit-channel-unsync = { $actor } { $channel } എന്ന ചാനലിനെ അതിന്റെ വിഭാഗത്തിൽനിന്ന് അൺസിങ്ക് ചെയ്തു
audit-message-pin = { $actor } { $channel } എന്നതിൽ { $author } അയച്ച ഒരു സന്ദേശം പിൻ ചെയ്തു
audit-message-unpin = { $actor } { $channel } എന്നതിൽ { $author } അയച്ച ഒരു സന്ദേശം അൺപിൻ ചെയ്തു
audit-pins-update = { $actor } { $channel } എന്നതിലെ പിന്നുകൾ മാറ്റി
audit-message-delete = { $actor } { $channel } എന്നതിൽ { $author } അയച്ച ഒരു സന്ദേശം ഇല്ലാതാക്കി
audit-invite-create = { $count ->
    [one] { $actor } ഒരു ക്ഷണ ലിങ്ക് സൃഷ്ടിച്ചു
   *[other] { $actor } { $count } ക്ഷണ ലിങ്കുകൾ സൃഷ്ടിച്ചു
}
audit-invite-delete = { $count ->
    [one] { $actor } ഒരു ക്ഷണ ലിങ്ക് റദ്ദാക്കി
   *[other] { $actor } { $count } ക്ഷണ ലിങ്കുകൾ റദ്ദാക്കി
}
audit-keys-lockdown = { $actor } കമ്മ്യൂണിറ്റി ലോക്ക്ഡൗൺ ചെയ്ത് അതിന്റെ കീകൾ മാറ്റി
audit-keys-rotate = { $actor } കമ്മ്യൂണിറ്റിയുടെ കീകൾ മാറ്റി
audit-voice-mute = { $actor } { $channel } എന്നതിൽ മ്യൂട്ട് ചെയ്തു: { $member }
audit-voice-unmute = { $actor } { $channel } എന്നതിൽ അൺമ്യൂട്ട് ചെയ്തു: { $member }
audit-voice-deafen = { $actor } { $channel } എന്നതിൽ ഡെഫൻ ചെയ്തു: { $member }
audit-voice-undeafen = { $actor } { $channel } എന്നതിൽ അൺഡെഫൻ ചെയ്തു: { $member }
audit-voice-move = { $actor } { $member } എന്നയാളെ { $channel } എന്നതിലേക്ക് മാറ്റി
audit-voice-disconnect = { $actor } { $member } എന്നയാളെ { $channel } എന്നതിൽനിന്ന് വിച്ഛേദിച്ചു
audit-unknown = { $actor } ഒരു മാറ്റം വരുത്തി

audit-view-chat = ടെക്സ്റ്റ്
audit-view-voice = വോയ്‌സ്
audit-view-forum = ഫോറം
audit-colour-none = ഒന്നുമില്ല
audit-detail-rename = പേര്: { $old } → { $new }
audit-detail-name = പേര്: { $new }
audit-detail-description = വിവരണം മാറ്റി
audit-detail-description-removed = വിവരണം നീക്കി
audit-detail-topic = വിഷയം: { $topic }
audit-detail-topic-removed = വിഷയം നീക്കി
audit-detail-icon-added = ഐക്കൺ ചേർത്തു
audit-detail-icon-removed = ഐക്കൺ നീക്കി
audit-detail-icon-changed = ഐക്കൺ മാറ്റി
audit-detail-banner-added = ബാനർ ചേർത്തു
audit-detail-banner-removed = ബാനർ നീക്കി
audit-detail-banner-changed = ബാനർ മാറ്റി
audit-detail-landing = പുതിയ അംഗങ്ങൾ തുടങ്ങുന്നത്: { $channel }
audit-detail-landing-default = പുതിയ അംഗങ്ങൾ സ്ഥിരസ്ഥിതി ചാനലിൽ തുടങ്ങുന്നു
audit-detail-system-off = ചേരൽ, വിടൽ സന്ദേശങ്ങൾ ഓഫാക്കി
audit-detail-system = ചേരൽ, വിടൽ സന്ദേശങ്ങൾ പോകുന്നത്: { $channel }
audit-detail-system-default = ചേരൽ, വിടൽ സന്ദേശങ്ങൾ സ്ഥിരസ്ഥിതി ചാനലിലേക്ക് പോകുന്നു
audit-detail-relay-added = റിലേ ചേർത്തു: { $relay }
audit-detail-relay-removed = റിലേ നീക്കി: { $relay }
audit-detail-voice-relay-added = വോയ്‌സ് റിലേ ചേർത്തു: { $relay }
audit-detail-voice-relay-removed = വോയ്‌സ് റിലേ നീക്കി: { $relay }
audit-detail-recolour = നിറം: { $old } → { $new }
audit-detail-colour = നിറം: { $new }
audit-detail-permissions = അനുമതികൾ: { $list }
audit-detail-granted = നൽകിയത്: { $list }
audit-detail-revoked = പിൻവലിച്ചത്: { $list }
audit-detail-allowed = അനുവദിച്ചത്: { $list }
audit-detail-unallowed = ഇനി അനുവദിക്കാത്തത്: { $list }
audit-detail-denied = നിഷേധിച്ചത്: { $list }
audit-detail-undenied = ഇനി നിഷേധിക്കാത്തത്: { $list }
audit-detail-position = പട്ടികയിൽ സ്ഥാനം മാറ്റി
audit-detail-display = അംഗങ്ങളുടെ പട്ടികയിൽ വേറിട്ട് കാണിക്കുന്നു
audit-detail-display-off = ഇനി അംഗങ്ങളുടെ പട്ടികയിൽ വേറിട്ട് കാണിക്കില്ല
audit-detail-mentionable = ആർക്കും മെൻഷൻ ചെയ്യാം
audit-detail-mentionable-off = ഇനി എല്ലാവർക്കും മെൻഷൻ ചെയ്യാനാവില്ല
audit-detail-view = തരം: { $old } → { $new }
audit-detail-private = സ്വകാര്യമാക്കി
audit-detail-moved = വിഭാഗം മാറ്റി: { $category }
audit-detail-uncategorised = വിഭാഗത്തിൽനിന്ന് പുറത്തെടുത്തു
audit-detail-role-added = ചേർത്തു: { $role }
audit-detail-role-removed = നീക്കി: { $role }
audit-detail-no-roles = റോളുകളൊന്നുമില്ല
audit-detail-roles = റോളുകൾ: { $roles }
audit-detail-renick = വിളിപ്പേര്: { $old } → { $new }
audit-detail-nick-removed = മുമ്പ്: { $old }
audit-detail-no-bans = ആരും ബാൻ ചെയ്യപ്പെട്ടിട്ടില്ല
audit-detail-bans = ബാൻ ചെയ്തവർ: { $members }
audit-detail-partial = കമ്മ്യൂണിറ്റിയുടെ കീകൾ മാറ്റിയപ്പോൾ ഇതിന് മുമ്പുള്ളത് ചുരുക്കി, അതിനാൽ എന്താണ് മാറ്റിയതെന്ന് അറിയില്ല.

audit-just-now = ഇപ്പോൾ
audit-minutes-ago = { $count ->
    [one] ഒരു മിനിറ്റ് മുമ്പ്
   *[other] { $count } മിനിറ്റ് മുമ്പ്
}
audit-today-at = ഇന്ന് { $time }
audit-yesterday-at = ഇന്നലെ { $time }
