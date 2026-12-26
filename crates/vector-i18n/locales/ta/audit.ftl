### ta: machine-drafted, awaiting review by native speakers.

audit-family-all = எல்லாச் செயல்கள்
audit-family-community = சமூகம்
audit-family-roles = ரோல்கள்
audit-family-members = உறுப்பினர்கள்
audit-family-channels = சேனல்கள்
audit-family-messages = மெசேஜ்கள்
audit-family-voice = குரல்

## Stand-ins

audit-someone = ஒருவர்
audit-deleted-role = நீக்கப்பட்ட ரோல்
audit-private-channel = ஒரு தனிப்பட்ட சேனல்
audit-unknown-category = ஒரு வகை
audit-permission-unknown = அனுமதி { $bit }

## Sentences

audit-community-create = { $actor } சமூகத்தை உருவாக்கினார்
audit-community-update = { $actor } சமூகத்தைப் புதுப்பித்தார்
audit-roles-activate = { $actor } சமூகத்தைப் புதிய ரோல்களுக்கு மாற்றினார்
audit-everyone-update = { $role } ரோலுக்கான அனுமதிகளை { $actor } மாற்றினார்
audit-role-create = { $role } ரோலை { $actor } உருவாக்கினார்
audit-role-update = { $role } ரோலை { $actor } புதுப்பித்தார்
audit-role-delete = { $role } ரோலை { $actor } நீக்கினார்
audit-member-role-give = { $member } என்பவருக்கு { $role } ரோலை { $actor } கொடுத்தார்
audit-member-role-take = { $member } என்பவரிடமிருந்து { $role } ரோலை { $actor } எடுத்துவிட்டார்
audit-member-roles-update = { $member } என்பவரின் ரோல்களை { $actor } மாற்றினார்
audit-member-ban = { $member } என்பவரை { $actor } தடை செய்தார்
audit-member-unban = { $member } மீதான தடையை { $actor } நீக்கினார்
audit-banlist-update = { $actor } தடைப் பட்டியலைப் புதுப்பித்தார்
audit-member-kick = { $member } என்பவரை { $actor } வெளியேற்றினார்
audit-member-timeout = { $member } என்பவருக்கு { $actor } டைம்அவுட் கொடுத்தார்
audit-member-timeout-until = { $member } என்பவருக்கு { $until } வரை { $actor } டைம்அவுட் கொடுத்தார்
audit-member-timeout-remove = { $member } என்பவரின் டைம்அவுட்டை { $actor } நீக்கினார்
audit-nick-set-own = { $actor } தன் நிக்நேமை { $nick } என மாற்றினார்
audit-nick-set = { $member } என்பவரின் நிக்நேமை { $actor } { $nick } என மாற்றினார்
audit-nick-remove-own = { $actor } தன் நிக்நேமை நீக்கினார்
audit-nick-remove = { $member } என்பவரின் நிக்நேமை { $actor } நீக்கினார்
audit-channel-create = { $channel } சேனலை { $actor } உருவாக்கினார்
audit-channel-create-private = { $channel } தனிப்பட்ட சேனலை { $actor } உருவாக்கினார்
audit-channel-create-voice = { $channel } குரல் சேனலை { $actor } உருவாக்கினார்
audit-channel-create-private-voice = { $channel } தனிப்பட்ட குரல் சேனலை { $actor } உருவாக்கினார்
audit-channel-update = { $channel } சேனலை { $actor } புதுப்பித்தார்
audit-channel-delete = { $channel } சேனலை { $actor } நீக்கினார்
audit-category-create = { $category } வகையை { $actor } உருவாக்கினார்
audit-category-update = { $category } வகையை { $actor } புதுப்பித்தார்
audit-category-delete = { $category } வகையை { $actor } நீக்கினார்
audit-overwrite-create = { $channel } சேனலில் { $target }-க்கான அனுமதிகளை { $actor } அமைத்தார்
audit-overwrite-update = { $channel } சேனலில் { $target }-க்கான அனுமதிகளை { $actor } மாற்றினார்
audit-overwrite-delete = { $channel } சேனலில் { $target }-க்கான அனுமதிகளை { $actor } அழித்தார்
audit-channel-sync = { $channel } சேனலை { $category } வகையுடன் { $actor } ஒத்திசைத்தார்
audit-channel-unsync = { $channel } சேனலின் வகை ஒத்திசைவை { $actor } நிறுத்தினார்
audit-message-pin = { $channel } சேனலில் { $author } அனுப்பிய மெசேஜை { $actor } பின் செய்தார்
audit-message-unpin = { $channel } சேனலில் { $author } அனுப்பிய மெசேஜின் பின்னை { $actor } நீக்கினார்
audit-pins-update = { $channel } சேனலின் பின்களை { $actor } மாற்றினார்
audit-message-delete = { $channel } சேனலில் { $author } அனுப்பிய மெசேஜை { $actor } நீக்கினார்
audit-invite-create = { $count ->
    [one] { $actor } ஒரு அழைப்பு லிங்கை உருவாக்கினார்
   *[other] { $actor } { $count } அழைப்பு லிங்குகளை உருவாக்கினார்
}
audit-invite-delete = { $count ->
    [one] { $actor } ஒரு அழைப்பு லிங்கை ரத்து செய்தார்
   *[other] { $actor } { $count } அழைப்பு லிங்குகளை ரத்து செய்தார்
}
audit-keys-lockdown = { $actor } சமூகத்தை லாக்டவுனில் வைத்து, அதன் கீகளை மாற்றினார்
audit-keys-rotate = { $actor } சமூகத்தின் கீகளை மாற்றினார்
audit-voice-mute = { $channel } சேனலில் { $member } என்பவரை { $actor } மியூட் செய்தார்
audit-voice-unmute = { $channel } சேனலில் { $member } என்பவரின் மியூட்டை { $actor } நீக்கினார்
audit-voice-deafen = { $channel } சேனலில் { $member } என்பவருக்கு { $actor } சவுண்டை ஆஃப் செய்தார்
audit-voice-undeafen = { $channel } சேனலில் { $member } என்பவருக்கு { $actor } சவுண்டை ஆன் செய்தார்
audit-voice-move = { $member } என்பவரை { $channel } சேனலுக்கு { $actor } நகர்த்தினார்
audit-voice-disconnect = { $member } என்பவரை { $channel } சேனலிலிருந்து { $actor } துண்டித்தார்
audit-unknown = { $actor } ஒரு மாற்றம் செய்தார்

## Details

audit-view-chat = உரை
audit-view-voice = குரல்
audit-view-forum = ஃபோரம்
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
audit-detail-landing-default = புதிய உறுப்பினர்கள் இயல்புநிலை சேனலில் தொடங்குவார்கள்
audit-detail-system-off = சேர்ந்தார், வெளியேறினார் மெசேஜ்களை ஆஃப் செய்தார்
audit-detail-system = சேர்ந்தார், வெளியேறினார் மெசேஜ்கள் { $channel } சேனலுக்குச் செல்லும்
audit-detail-system-default = சேர்ந்தார், வெளியேறினார் மெசேஜ்கள் இயல்புநிலை சேனலுக்குச் செல்லும்
audit-detail-relay-added = { $relay } ரிலேயைச் சேர்த்தார்
audit-detail-relay-removed = { $relay } ரிலேயை நீக்கினார்
audit-detail-voice-relay-added = { $relay } குரல் ரிலேயைச் சேர்த்தார்
audit-detail-voice-relay-removed = { $relay } குரல் ரிலேயை நீக்கினார்
audit-detail-recolour = வண்ணம்: { $old } → { $new }
audit-detail-colour = வண்ணம்: { $new }
audit-detail-permissions = அனுமதிகள்: { $list }
audit-detail-granted = கொடுத்தவை: { $list }
audit-detail-revoked = எடுத்தவை: { $list }
audit-detail-allowed = அனுமதித்தவை: { $list }
audit-detail-unallowed = இனி அனுமதி இல்லாதவை: { $list }
audit-detail-denied = மறுத்தவை: { $list }
audit-detail-undenied = இனி மறுக்கப்படாதவை: { $list }
audit-detail-position = பட்டியலில் இடத்தை மாற்றினார்
audit-detail-display = உறுப்பினர் பட்டியலில் தனியாகக் காட்டப்படுகிறது
audit-detail-display-off = இனி உறுப்பினர் பட்டியலில் தனியாகக் காட்டப்படாது
audit-detail-mentionable = இதை யார் வேண்டுமானாலும் குறிப்பிடலாம்
audit-detail-mentionable-off = இனி எல்லோராலும் குறிப்பிட முடியாது
audit-detail-view = வகை: { $old } → { $new }
audit-detail-private = தனிப்பட்டதாக மாற்றினார்
audit-detail-moved = { $category } வகைக்கு நகர்த்தினார்
audit-detail-uncategorised = வகையிலிருந்து வெளியே எடுத்தார்
audit-detail-role-added = { $role } சேர்க்கப்பட்டது
audit-detail-role-removed = { $role } நீக்கப்பட்டது
audit-detail-no-roles = ரோல்கள் எதுவும் இல்லை
audit-detail-roles = ரோல்கள்: { $roles }
audit-detail-renick = நிக்நேம்: { $old } → { $new }
audit-detail-nick-removed = முன்பு: { $old }
audit-detail-no-bans = யாரும் தடை செய்யப்படவில்லை
audit-detail-bans = தடை செய்யப்பட்டவர்கள்: { $members }
audit-detail-partial = சமூகத்தின் கீகள் மாறியபோது இதற்கு முந்தைய பதிவுகள் சுருக்கப்பட்டுவிட்டன. அதனால் இங்கே என்ன மாறியது என்று தெரியவில்லை.

## When

audit-just-now = இப்போதுதான்
audit-minutes-ago = { $count ->
    [one] ஒரு நிமிடத்துக்கு முன்
   *[other] { $count } நிமிடங்களுக்கு முன்
}
audit-today-at = இன்று { $time }
audit-yesterday-at = நேற்று { $time }
