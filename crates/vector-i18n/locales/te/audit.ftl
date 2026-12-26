### te: machine-drafted, awaiting review by native speakers.

audit-family-all = అన్ని చర్యలు
audit-family-community = కమ్యూనిటీ
audit-family-roles = రోల్‌లు
audit-family-members = సభ్యులు
audit-family-channels = ఛానెల్‌లు
audit-family-messages = మెసేజ్‌లు
audit-family-voice = వాయిస్

audit-someone = ఎవరో
audit-deleted-role = తొలగించిన రోల్
audit-private-channel = ఒక ప్రైవేట్ ఛానెల్
audit-unknown-category = ఒక కేటగిరీ
audit-permission-unknown = అనుమతి { $bit }

audit-community-create = { $actor } కమ్యూనిటీని క్రియేట్ చేశారు
audit-community-update = { $actor } కమ్యూనిటీని అప్‌డేట్ చేశారు
audit-roles-activate = { $actor } కమ్యూనిటీని కొత్త రోల్‌లకు మార్చారు
audit-everyone-update = { $actor } { $role } రోల్ చేయగలిగే పనులను మార్చారు
audit-role-create = { $actor } { $role } రోల్‌ను క్రియేట్ చేశారు
audit-role-update = { $actor } { $role } రోల్‌ను అప్‌డేట్ చేశారు
audit-role-delete = { $actor } { $role } రోల్‌ను తీసేశారు
audit-member-role-give = { $actor } { $member }కు { $role } రోల్ ఇచ్చారు
audit-member-role-take = { $actor } { $member } నుండి { $role } రోల్‌ను తీసివేశారు
audit-member-roles-update = { $actor } { $member } రోల్‌లను మార్చారు
audit-member-ban = { $actor } { $member }ను బ్యాన్ చేశారు
audit-member-unban = { $actor } { $member } బ్యాన్ తీసేశారు
audit-banlist-update = { $actor } బ్యాన్ లిస్ట్‌ను అప్‌డేట్ చేశారు
audit-member-kick = { $actor } { $member }ను బయటకు పంపారు
audit-member-timeout = { $actor } { $member }ను టైమ్‌అవుట్ చేశారు
audit-member-timeout-until = { $actor } { $member }ను { $until } వరకు టైమ్‌అవుట్ చేశారు
audit-member-timeout-remove = { $actor } { $member } టైమ్‌అవుట్ తీసేశారు
audit-nick-set-own = { $actor } తమ నిక్‌నేమ్‌ను { $nick }గా పెట్టుకున్నారు
audit-nick-set = { $actor } { $member } నిక్‌నేమ్‌ను { $nick }గా పెట్టారు
audit-nick-remove-own = { $actor } తమ నిక్‌నేమ్‌ను తీసేసుకున్నారు
audit-nick-remove = { $actor } { $member } నిక్‌నేమ్‌ను తీసేశారు
audit-channel-create = { $actor } { $channel } ఛానెల్‌ను క్రియేట్ చేశారు
audit-channel-create-private = { $actor } { $channel } ప్రైవేట్ ఛానెల్‌ను క్రియేట్ చేశారు
audit-channel-create-voice = { $actor } { $channel } వాయిస్ ఛానెల్‌ను క్రియేట్ చేశారు
audit-channel-create-private-voice = { $actor } { $channel } ప్రైవేట్ వాయిస్ ఛానెల్‌ను క్రియేట్ చేశారు
audit-channel-update = { $actor } { $channel }ను అప్‌డేట్ చేశారు
audit-channel-delete = { $actor } { $channel } ఛానెల్‌ను తీసేశారు
audit-category-create = { $actor } { $category } కేటగిరీని క్రియేట్ చేశారు
audit-category-update = { $actor } { $category } కేటగిరీని అప్‌డేట్ చేశారు
audit-category-delete = { $actor } { $category } కేటగిరీని తీసేశారు
audit-overwrite-create = { $actor } { $channel }లో { $target } కోసం అనుమతులు పెట్టారు
audit-overwrite-update = { $actor } { $channel }లో { $target } అనుమతులను మార్చారు
audit-overwrite-delete = { $actor } { $channel }లో { $target } అనుమతులను తీసేశారు
audit-channel-sync = { $actor } { $channel }ను { $category }తో సింక్ చేశారు
audit-channel-unsync = { $actor } { $channel }ను దాని కేటగిరీతో సింక్ కాకుండా చేశారు
audit-message-pin = { $actor } { $channel }లో { $author } మెసేజ్‌ను పిన్ చేశారు
audit-message-unpin = { $actor } { $channel }లో { $author } మెసేజ్ పిన్ తీసేశారు
audit-pins-update = { $actor } { $channel }లో పిన్‌లను మార్చారు
audit-message-delete = { $actor } { $channel }లో { $author } మెసేజ్‌ను తీసేశారు
audit-invite-create = { $count ->
    [one] { $actor } ఒక ఆహ్వాన లింక్‌ను క్రియేట్ చేశారు
   *[other] { $actor } { $count } ఆహ్వాన లింక్‌లను క్రియేట్ చేశారు
}
audit-invite-delete = { $count ->
    [one] { $actor } ఒక ఆహ్వాన లింక్‌ను రద్దు చేశారు
   *[other] { $actor } { $count } ఆహ్వాన లింక్‌లను రద్దు చేశారు
}
audit-keys-lockdown = { $actor } కమ్యూనిటీని లాక్‌డౌన్ చేసి, కీలను మార్చారు
audit-keys-rotate = { $actor } కమ్యూనిటీ కీలను మార్చారు
audit-voice-mute = { $actor } { $channel }లో { $member }ను మ్యూట్ చేశారు
audit-voice-unmute = { $actor } { $channel }లో { $member }ను అన్‌మ్యూట్ చేశారు
audit-voice-deafen = { $actor } { $channel }లో { $member }కు సౌండ్ ఆఫ్ చేశారు
audit-voice-undeafen = { $actor } { $channel }లో { $member }కు సౌండ్ ఆన్ చేశారు
audit-voice-move = { $actor } { $member }ను { $channel }కు మార్చారు
audit-voice-disconnect = { $actor } { $member }ను { $channel } నుండి డిస్‌కనెక్ట్ చేశారు
audit-unknown = { $actor } ఒక మార్పు చేశారు

audit-view-chat = టెక్స్ట్
audit-view-voice = వాయిస్
audit-view-forum = ఫోరమ్
audit-colour-none = ఏదీ లేదు
audit-detail-rename = పేరు: { $old } → { $new }
audit-detail-name = పేరు: { $new }
audit-detail-description = వివరణను మార్చారు
audit-detail-description-removed = వివరణను తీసేశారు
audit-detail-topic = టాపిక్: { $topic }
audit-detail-topic-removed = టాపిక్‌ను తీసేశారు
audit-detail-icon-added = ఐకాన్ జోడించారు
audit-detail-icon-removed = ఐకాన్ తీసేశారు
audit-detail-icon-changed = ఐకాన్ మార్చారు
audit-detail-banner-added = బ్యానర్ జోడించారు
audit-detail-banner-removed = బ్యానర్ తీసేశారు
audit-detail-banner-changed = బ్యానర్ మార్చారు
audit-detail-landing = కొత్త సభ్యులు ముందుగా { $channel }లోకి వస్తారు
audit-detail-landing-default = కొత్త సభ్యులు ముందుగా డిఫాల్ట్ ఛానెల్‌లోకి వస్తారు
audit-detail-system-off = చేరిన, వెళ్లిన మెసేజ్‌లను ఆఫ్ చేశారు
audit-detail-system = చేరిన, వెళ్లిన మెసేజ్‌లు { $channel }కు వెళ్తాయి
audit-detail-system-default = చేరిన, వెళ్లిన మెసేజ్‌లు డిఫాల్ట్ ఛానెల్‌కు వెళ్తాయి
audit-detail-relay-added = { $relay } రిలేను జోడించారు
audit-detail-relay-removed = { $relay } రిలేను తీసేశారు
audit-detail-voice-relay-added = { $relay } వాయిస్ రిలేను జోడించారు
audit-detail-voice-relay-removed = { $relay } వాయిస్ రిలేను తీసేశారు
audit-detail-recolour = రంగు: { $old } → { $new }
audit-detail-colour = రంగు: { $new }
audit-detail-permissions = అనుమతులు: { $list }
audit-detail-granted = ఇచ్చినవి: { $list }
audit-detail-revoked = తీసేసినవి: { $list }
audit-detail-allowed = అనుమతించినవి: { $list }
audit-detail-unallowed = ఇక అనుమతి లేనివి: { $list }
audit-detail-denied = అనుమతి ఇవ్వనివి: { $list }
audit-detail-undenied = ఇక అడ్డు లేనివి: { $list }
audit-detail-position = లిస్ట్‌లో దాని స్థానాన్ని మార్చారు
audit-detail-display = సభ్యుల లిస్ట్‌లో విడిగా కనిపిస్తుంది
audit-detail-display-off = సభ్యుల లిస్ట్‌లో ఇక విడిగా కనిపించదు
audit-detail-mentionable = ఎవరైనా మెన్షన్ చేయవచ్చు
audit-detail-mentionable-off = ఇక అందరూ మెన్షన్ చేయలేరు
audit-detail-view = రకం: { $old } → { $new }
audit-detail-private = ప్రైవేట్‌గా మార్చారు
audit-detail-moved = { $category }కు మార్చారు
audit-detail-uncategorised = కేటగిరీ నుండి బయటకు తెచ్చారు
audit-detail-role-added = { $role } జోడించారు
audit-detail-role-removed = { $role } తీసేశారు
audit-detail-no-roles = ఏ రోల్ లేదు
audit-detail-roles = రోల్‌లు: { $roles }
audit-detail-renick = నిక్‌నేమ్: { $old } → { $new }
audit-detail-nick-removed = ఇంతకు ముందు: { $old }
audit-detail-no-bans = ఎవరూ బ్యాన్‌లో లేరు
audit-detail-bans = బ్యాన్‌లో ఉన్నవారు: { $members }
audit-detail-partial = కమ్యూనిటీ కీలు మారినప్పుడు దీనికి ముందున్న రికార్డులు కుదించుకుపోయాయి, కాబట్టి ఇందులో ఏమి మారిందో తెలియదు.

audit-just-now = ఇప్పుడే
audit-minutes-ago = { $count ->
    [one] ఒక నిమిషం క్రితం
   *[other] { $count } నిమిషాల క్రితం
}
audit-today-at = ఈ రోజు { $time }కి
audit-yesterday-at = నిన్న { $time }కి
