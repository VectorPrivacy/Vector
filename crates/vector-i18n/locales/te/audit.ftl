### te: machine-drafted, awaiting review by native speakers.

audit-family-all = అన్ని చర్యలు
audit-family-community = కమ్యూనిటీ
audit-family-roles = రోల్‌లు
audit-family-members = సభ్యులు
audit-family-channels = ఛానెల్‌లు
audit-family-messages = సందేశాలు
audit-family-voice = వాయిస్

audit-someone = ఎవరో
audit-deleted-role = తొలగించబడిన రోల్
audit-private-channel = ఒక ప్రైవేట్ ఛానెల్
audit-unknown-category = ఒక వర్గం
audit-permission-unknown = అనుమతి { $bit }

audit-community-create = { $actor } కమ్యూనిటీని సృష్టించారు
audit-community-update = { $actor } కమ్యూనిటీని అప్‌డేట్ చేశారు
audit-roles-activate = { $actor } కమ్యూనిటీని కొత్త రోల్‌లకు మార్చారు
audit-everyone-update = { $actor } { $role } చేయగలిగే వాటిని మార్చారు
audit-role-create = { $actor } { $role } రోల్‌ను సృష్టించారు
audit-role-update = { $actor } { $role } రోల్‌ను అప్‌డేట్ చేశారు
audit-role-delete = { $actor } { $role } రోల్‌ను తొలగించారు
audit-member-role-give = { $actor } { $member }-కు { $role } రోల్ ఇచ్చారు
audit-member-role-take = { $actor } { $member } నుండి { $role } రోల్‌ను తీసివేశారు
audit-member-roles-update = { $actor } { $member } రోల్‌లను మార్చారు
audit-member-ban = { $actor } { $member }-ను బ్యాన్ చేశారు
audit-member-unban = { $actor } { $member } బ్యాన్ తొలగించారు
audit-banlist-update = { $actor } బ్యాన్ జాబితాను అప్‌డేట్ చేశారు
audit-member-kick = { $actor } { $member }-ను కిక్ చేశారు
audit-member-timeout = { $actor } { $member }-ను టైమ్‌అవుట్ చేశారు
audit-member-timeout-until = { $actor } { $member }-ను { $until } వరకు టైమ్‌అవుట్ చేశారు
audit-member-timeout-remove = { $actor } { $member } టైమ్‌అవుట్ తొలగించారు
audit-nick-set-own = { $actor } తమ మారుపేరును { $nick }-గా సెట్ చేసుకున్నారు
audit-nick-set = { $actor } { $member } మారుపేరును { $nick }-గా సెట్ చేశారు
audit-nick-remove-own = { $actor } తమ మారుపేరును తొలగించుకున్నారు
audit-nick-remove = { $actor } { $member } మారుపేరును తొలగించారు
audit-channel-create = { $actor } { $channel } ఛానెల్‌ను సృష్టించారు
audit-channel-create-private = { $actor } { $channel } ప్రైవేట్ ఛానెల్‌ను సృష్టించారు
audit-channel-create-voice = { $actor } { $channel } వాయిస్ ఛానెల్‌ను సృష్టించారు
audit-channel-create-private-voice = { $actor } { $channel } ప్రైవేట్ వాయిస్ ఛానెల్‌ను సృష్టించారు
audit-channel-update = { $actor } { $channel }-ను అప్‌డేట్ చేశారు
audit-channel-delete = { $actor } { $channel } ఛానెల్‌ను తొలగించారు
audit-category-create = { $actor } { $category } వర్గాన్ని సృష్టించారు
audit-category-update = { $actor } { $category } వర్గాన్ని అప్‌డేట్ చేశారు
audit-category-delete = { $actor } { $category } వర్గాన్ని తొలగించారు
audit-overwrite-create = { $actor } { $channel }-లో { $target } కోసం అనుమతులు సెట్ చేశారు
audit-overwrite-update = { $actor } { $channel }-లో { $target } అనుమతులను మార్చారు
audit-overwrite-delete = { $actor } { $channel }-లో { $target } అనుమతులను క్లియర్ చేశారు
audit-channel-sync = { $actor } { $channel }-ను { $category }-తో సింక్ చేశారు
audit-channel-unsync = { $actor } { $channel }-ను దాని వర్గంతో సింక్ నుండి తొలగించారు
audit-message-pin = { $actor } { $channel }-లో { $author } సందేశాన్ని పిన్ చేశారు
audit-message-unpin = { $actor } { $channel }-లో { $author } సందేశం పిన్ తొలగించారు
audit-pins-update = { $actor } { $channel }-లో పిన్‌లను మార్చారు
audit-message-delete = { $actor } { $channel }-లో { $author } సందేశాన్ని తొలగించారు
audit-invite-create = { $count ->
    [one] { $actor } ఒక ఆహ్వాన లింక్‌ను సృష్టించారు
   *[other] { $actor } { $count } ఆహ్వాన లింక్‌లను సృష్టించారు
}
audit-invite-delete = { $count ->
    [one] { $actor } ఒక ఆహ్వాన లింక్‌ను రద్దు చేశారు
   *[other] { $actor } { $count } ఆహ్వాన లింక్‌లను రద్దు చేశారు
}
audit-keys-lockdown = { $actor } కమ్యూనిటీని లాక్‌డౌన్ చేసి, దాని కీలను మార్చారు
audit-keys-rotate = { $actor } కమ్యూనిటీ కీలను మార్చారు
audit-voice-mute = { $actor } { $channel }-లో { $member }-ను మ్యూట్ చేశారు
audit-voice-unmute = { $actor } { $channel }-లో { $member }-ను అన్‌మ్యూట్ చేశారు
audit-voice-deafen = { $actor } { $channel }-లో { $member }-ను డెఫెన్ చేశారు
audit-voice-undeafen = { $actor } { $channel }-లో { $member } డెఫెన్ తొలగించారు
audit-voice-move = { $actor } { $member }-ను { $channel }-కు తరలించారు
audit-voice-disconnect = { $actor } { $member }-ను { $channel } నుండి డిస్‌కనెక్ట్ చేశారు
audit-unknown = { $actor } ఒక మార్పు చేశారు

audit-view-chat = టెక్స్ట్
audit-view-voice = వాయిస్
audit-view-forum = ఫోరమ్
audit-colour-none = ఏదీ లేదు
audit-detail-rename = పేరు: { $old } → { $new }
audit-detail-name = పేరు: { $new }
audit-detail-description = వివరణను మార్చారు
audit-detail-description-removed = వివరణను తొలగించారు
audit-detail-topic = అంశం: { $topic }
audit-detail-topic-removed = అంశాన్ని తొలగించారు
audit-detail-icon-added = ఐకాన్ జోడించారు
audit-detail-icon-removed = ఐకాన్ తొలగించారు
audit-detail-icon-changed = ఐకాన్ మార్చారు
audit-detail-banner-added = బ్యానర్ జోడించారు
audit-detail-banner-removed = బ్యానర్ తొలగించారు
audit-detail-banner-changed = బ్యానర్ మార్చారు
audit-detail-landing = కొత్త సభ్యులు { $channel }-లో ప్రారంభిస్తారు
audit-detail-landing-default = కొత్త సభ్యులు డిఫాల్ట్ ఛానెల్‌లో ప్రారంభిస్తారు
audit-detail-system-off = చేరిక, నిష్క్రమణ సందేశాలను ఆఫ్ చేశారు
audit-detail-system = చేరిక, నిష్క్రమణ సందేశాలు { $channel }-కు వెళ్తాయి
audit-detail-system-default = చేరిక, నిష్క్రమణ సందేశాలు డిఫాల్ట్ ఛానెల్‌కు వెళ్తాయి
audit-detail-relay-added = { $relay } రిలేను జోడించారు
audit-detail-relay-removed = { $relay } రిలేను తొలగించారు
audit-detail-voice-relay-added = { $relay } వాయిస్ రిలేను జోడించారు
audit-detail-voice-relay-removed = { $relay } వాయిస్ రిలేను తొలగించారు
audit-detail-recolour = రంగు: { $old } → { $new }
audit-detail-colour = రంగు: { $new }
audit-detail-permissions = అనుమతులు: { $list }
audit-detail-granted = ఇచ్చినవి: { $list }
audit-detail-revoked = రద్దు చేసినవి: { $list }
audit-detail-allowed = అనుమతించినవి: { $list }
audit-detail-unallowed = ఇకపై అనుమతించనివి: { $list }
audit-detail-denied = నిరాకరించినవి: { $list }
audit-detail-undenied = ఇకపై నిరాకరించనివి: { $list }
audit-detail-position = జాబితాలో దాని స్థానాన్ని మార్చారు
audit-detail-display = సభ్యుల జాబితాలో విడిగా చూపబడుతుంది
audit-detail-display-off = సభ్యుల జాబితాలో ఇకపై విడిగా చూపబడదు
audit-detail-mentionable = ఎవరైనా మెన్షన్ చేయవచ్చు
audit-detail-mentionable-off = ఇకపై అందరూ మెన్షన్ చేయలేరు
audit-detail-view = రకం: { $old } → { $new }
audit-detail-private = ప్రైవేట్‌గా మార్చారు
audit-detail-moved = { $category }-కు తరలించారు
audit-detail-uncategorised = దాని వర్గం నుండి తరలించారు
audit-detail-role-added = { $role } జోడించారు
audit-detail-role-removed = { $role } తొలగించారు
audit-detail-no-roles = ఏ రోల్‌లూ లేవు
audit-detail-roles = { $roles } ఉన్నాయి
audit-detail-renick = మారుపేరు: { $old } → { $new }
audit-detail-nick-removed = ఇది { $old } గా ఉండేది
audit-detail-no-bans = ఎవరూ బ్యాన్ కాలేదు
audit-detail-bans = బ్యాన్ అయినవారు: { $members }
audit-detail-partial = కమ్యూనిటీ కీలను మార్చినప్పుడు దీనికి ముందున్నవి సంక్షిప్తం చేయబడ్డాయి, కాబట్టి ఇది ఏమి మార్చిందో తెలియదు.

audit-just-now = ఇప్పుడే
audit-minutes-ago = { $count ->
    [one] ఒక నిమిషం క్రితం
   *[other] { $count } నిమిషాల క్రితం
}
audit-today-at = ఈ రోజు { $time }కు
audit-yesterday-at = నిన్న { $time }కు
