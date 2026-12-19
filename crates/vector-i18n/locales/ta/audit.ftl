### ta: machine-drafted, awaiting review by native speakers.

audit-family-all = அனைத்துச் செயல்கள்
audit-family-community = சமூகம்
audit-family-roles = பங்குகள்
audit-family-members = உறுப்பினர்கள்
audit-family-channels = சேனல்கள்
audit-family-messages = செய்திகள்
audit-family-voice = குரல்

## Stand-ins

audit-someone = ஒருவர்
audit-deleted-role = நீக்கப்பட்ட பங்கு
audit-private-channel = ஒரு தனிப்பட்ட சேனல்
audit-unknown-category = ஒரு வகை
audit-permission-unknown = அனுமதி { $bit }

## Sentences

audit-community-create = { $actor } சமூகத்தை உருவாக்கினார்
audit-community-update = { $actor } சமூகத்தைப் புதுப்பித்தார்
audit-roles-activate = { $actor } சமூகத்தைப் புதிய பங்குகளுக்கு மாற்றினார்
audit-everyone-update = { $actor } { $role } செய்யக்கூடியவற்றை மாற்றினார்
audit-role-create = { $actor } பங்கை உருவாக்கினார்: { $role }
audit-role-update = { $actor } பங்கைப் புதுப்பித்தார்: { $role }
audit-role-delete = { $actor } பங்கை நீக்கினார்: { $role }
audit-member-role-give = { $actor } { $member } உறுப்பினருக்குப் பங்கை வழங்கினார்: { $role }
audit-member-role-take = { $actor } { $member } உறுப்பினரிடமிருந்து பங்கை நீக்கினார்: { $role }
audit-member-roles-update = { $actor } { $member } உறுப்பினரின் பங்குகளை மாற்றினார்
audit-member-ban = { $actor } தடை செய்தார்: { $member }
audit-member-unban = { $actor } தடையை நீக்கினார்: { $member }
audit-banlist-update = { $actor } தடை பட்டியலைப் புதுப்பித்தார்
audit-member-kick = { $actor } வெளியேற்றினார்: { $member }
audit-member-timeout = { $actor } டைம்அவுட் செய்தார்: { $member }
audit-member-timeout-until = { $actor } டைம்அவுட் செய்தார்: { $member } ({ $until } வரை)
audit-member-timeout-remove = { $actor } டைம்அவுட்டை நீக்கினார்: { $member }
audit-nick-set-own = { $actor } தம் புனைப்பெயரை { $nick } என அமைத்தார்
audit-nick-set = { $actor } { $member } உறுப்பினரின் புனைப்பெயரை { $nick } என அமைத்தார்
audit-nick-remove-own = { $actor } தம் புனைப்பெயரை நீக்கினார்
audit-nick-remove = { $actor } { $member } உறுப்பினரின் புனைப்பெயரை நீக்கினார்
audit-channel-create = { $actor } சேனலை உருவாக்கினார்: { $channel }
audit-channel-create-private = { $actor } தனிப்பட்ட சேனலை உருவாக்கினார்: { $channel }
audit-channel-create-voice = { $actor } குரல் சேனலை உருவாக்கினார்: { $channel }
audit-channel-create-private-voice = { $actor } தனிப்பட்ட குரல் சேனலை உருவாக்கினார்: { $channel }
audit-channel-update = { $actor } புதுப்பித்தார்: { $channel }
audit-channel-delete = { $actor } சேனலை நீக்கினார்: { $channel }
audit-category-create = { $actor } வகையை உருவாக்கினார்: { $category }
audit-category-update = { $actor } வகையைப் புதுப்பித்தார்: { $category }
audit-category-delete = { $actor } வகையை நீக்கினார்: { $category }
audit-overwrite-create = { $actor } { $channel }-இல் { $target }-க்கான அனுமதிகளை அமைத்தார்
audit-overwrite-update = { $actor } { $channel }-இல் { $target }-க்கான அனுமதிகளை மாற்றினார்
audit-overwrite-delete = { $actor } { $channel }-இல் { $target }-க்கான அனுமதிகளை அழித்தார்
audit-channel-sync = { $actor } { $channel } சேனலை { $category }-உடன் ஒத்திசைத்தார்
audit-channel-unsync = { $actor } { $channel } சேனலின் வகை ஒத்திசைவை நீக்கினார்
audit-message-pin = { $actor } { $channel }-இல் { $author } எழுதிய செய்தியைப் பின் செய்தார்
audit-message-unpin = { $actor } { $channel }-இல் { $author } எழுதிய செய்தியின் பின்னை நீக்கினார்
audit-pins-update = { $actor } { $channel }-இல் பின்களை மாற்றினார்
audit-message-delete = { $actor } { $channel }-இல் { $author } எழுதிய செய்தியை நீக்கினார்
audit-invite-create = { $count ->
    [one] { $actor } ஓர் அழைப்பு இணைப்பை உருவாக்கினார்
   *[other] { $actor } { $count } அழைப்பு இணைப்புகளை உருவாக்கினார்
}
audit-invite-delete = { $count ->
    [one] { $actor } ஓர் அழைப்பு இணைப்பை ரத்து செய்தார்
   *[other] { $actor } { $count } அழைப்பு இணைப்புகளை ரத்து செய்தார்
}
audit-keys-lockdown = { $actor } சமூகத்தை முடக்கி அதன் விசைகளை மாற்றினார்
audit-keys-rotate = { $actor } சமூகத்தின் விசைகளை மாற்றினார்
audit-voice-mute = { $actor } { $channel }-இல் { $member } உறுப்பினரை ஒலியடக்கினார்
audit-voice-unmute = { $actor } { $channel }-இல் { $member } உறுப்பினரின் ஒலியடக்கத்தை நீக்கினார்
audit-voice-deafen = { $actor } { $channel }-இல் { $member } உறுப்பினரைக் கேட்பதை நிறுத்தினார்
audit-voice-undeafen = { $actor } { $channel }-இல் { $member } உறுப்பினர் மீண்டும் கேட்க அனுமதித்தார்
audit-voice-move = { $actor } { $member } உறுப்பினரை { $channel } சேனலுக்கு நகர்த்தினார்
audit-voice-disconnect = { $actor } { $member } உறுப்பினரை { $channel } சேனலிலிருந்து துண்டித்தார்
audit-unknown = { $actor } ஒரு மாற்றத்தைச் செய்தார்

## Details

audit-view-chat = உரை
audit-view-voice = குரல்
audit-view-forum = மன்றம்
audit-colour-none = இல்லை
audit-detail-rename = பெயர்: { $old } → { $new }
audit-detail-name = பெயர்: { $new }
audit-detail-description = விளக்கத்தை மாற்றினார்
audit-detail-description-removed = விளக்கத்தை நீக்கினார்
audit-detail-topic = தலைப்பு: { $topic }
audit-detail-topic-removed = தலைப்பை நீக்கினார்
audit-detail-icon-added = ஐகானைச் சேர்த்தார்
audit-detail-icon-removed = ஐகானை நீக்கினார்
audit-detail-icon-changed = ஐகானை மாற்றினார்
audit-detail-banner-added = பேனரைச் சேர்த்தார்
audit-detail-banner-removed = பேனரை நீக்கினார்
audit-detail-banner-changed = பேனரை மாற்றினார்
audit-detail-landing = புதிய உறுப்பினர்கள் தொடங்குமிடம்: { $channel }
audit-detail-landing-default = புதிய உறுப்பினர்கள் இயல்புநிலை சேனலில் தொடங்குவர்
audit-detail-system-off = சேர்தல், வெளியேறுதல் செய்திகளை அணைத்தார்
audit-detail-system = சேர்தல், வெளியேறுதல் செய்திகள் செல்லுமிடம்: { $channel }
audit-detail-system-default = சேர்தல், வெளியேறுதல் செய்திகள் இயல்புநிலை சேனலுக்குச் செல்லும்
audit-detail-relay-added = ரிலேயைச் சேர்த்தார்: { $relay }
audit-detail-relay-removed = ரிலேயை நீக்கினார்: { $relay }
audit-detail-voice-relay-added = குரல் ரிலேயைச் சேர்த்தார்: { $relay }
audit-detail-voice-relay-removed = குரல் ரிலேயை நீக்கினார்: { $relay }
audit-detail-recolour = வண்ணம்: { $old } → { $new }
audit-detail-colour = வண்ணம்: { $new }
audit-detail-permissions = அனுமதிகள்: { $list }
audit-detail-granted = வழங்கப்பட்டவை: { $list }
audit-detail-revoked = திரும்பப் பெறப்பட்டவை: { $list }
audit-detail-allowed = அனுமதிக்கப்பட்டவை: { $list }
audit-detail-unallowed = இனி அனுமதிக்கப்படாதவை: { $list }
audit-detail-denied = மறுக்கப்பட்டவை: { $list }
audit-detail-undenied = இனி மறுக்கப்படாதவை: { $list }
audit-detail-position = பட்டியலில் இடத்தை மாற்றினார்
audit-detail-display = உறுப்பினர் பட்டியலில் தனியாகக் காட்டப்படுகிறது
audit-detail-display-off = உறுப்பினர் பட்டியலில் இனி தனியாகக் காட்டப்படாது
audit-detail-mentionable = யார் வேண்டுமானாலும் குறிப்பிடலாம்
audit-detail-mentionable-off = இனி அனைவரும் குறிப்பிட முடியாது
audit-detail-view = வகை: { $old } → { $new }
audit-detail-private = தனிப்பட்டதாக்கினார்
audit-detail-moved = நகர்த்தப்பட்ட இடம்: { $category }
audit-detail-uncategorised = அதன் வகையிலிருந்து வெளியே நகர்த்தப்பட்டது
audit-detail-role-added = சேர்க்கப்பட்டது: { $role }
audit-detail-role-removed = நீக்கப்பட்டது: { $role }
audit-detail-no-roles = பங்குகள் எதுவும் இல்லை
audit-detail-roles = பங்குகள்: { $roles }
audit-detail-renick = புனைப்பெயர்: { $old } → { $new }
audit-detail-nick-removed = முன்பு: { $old }
audit-detail-no-bans = யாரும் தடை செய்யப்படவில்லை
audit-detail-bans = தடை செய்யப்பட்டவர்கள்: { $members }
audit-detail-partial = சமூகத்தின் விசைகள் மாற்றப்பட்டபோது இதற்கு முந்தையவை சுருக்கப்பட்டன, எனவே இது எதை மாற்றியது என்று தெரியவில்லை.

## When

audit-just-now = இப்போதுதான்
audit-minutes-ago = { $count ->
    [one] ஒரு நிமிடம் முன்
   *[other] { $count } நிமிடங்களுக்கு முன்
}
audit-today-at = இன்று { $time }
audit-yesterday-at = நேற்று { $time }
