### ur: machine-drafted, awaiting review by native speakers.

audit-family-all = تمام اقدامات
audit-family-community = کمیونٹی
audit-family-roles = رولز
audit-family-members = اراکین
audit-family-channels = چینلز
audit-family-messages = پیغامات
audit-family-voice = وائس

audit-someone = کسی نے
audit-deleted-role = حذف شدہ رول
audit-private-channel = ایک نجی چینل
audit-unknown-category = ایک زمرہ
audit-permission-unknown = اجازت { $bit }

audit-community-create = { $actor } نے کمیونٹی بنائی
audit-community-update = { $actor } نے کمیونٹی کو اپ ڈیٹ کیا
audit-roles-activate = { $actor } نے کمیونٹی کو نئے رولز پر منتقل کر دیا
audit-everyone-update = { $actor } نے بدل دیا کہ { $role } کیا کر سکتا ہے
audit-role-create = { $actor } نے رول { $role } بنایا
audit-role-update = { $actor } نے رول { $role } کو اپ ڈیٹ کیا
audit-role-delete = { $actor } نے رول { $role } حذف کیا
audit-member-role-give = { $actor } نے { $member } کو رول { $role } دیا
audit-member-role-take = { $actor } نے { $member } سے { $role } واپس لیا
audit-member-roles-update = { $actor } نے { $member } کے رول بدلے
audit-member-ban = { $actor } نے { $member } پر پابندی لگائی
audit-member-unban = { $actor } نے { $member } پر سے پابندی ہٹائی
audit-banlist-update = { $actor } نے پابندی کی فہرست اپ ڈیٹ کی
audit-member-kick = { $actor } نے { $member } کو نکال دیا
audit-member-timeout = { $actor } نے { $member } کو ٹائم آؤٹ پر رکھا
audit-member-timeout-until = { $actor } نے { $member } کو { $until } تک ٹائم آؤٹ پر رکھا
audit-member-timeout-remove = { $actor } نے { $member } کا ٹائم آؤٹ ختم کیا
audit-nick-set-own = { $actor } نے اپنا نک نیم { $nick } رکھا
audit-nick-set = { $actor } نے { $member } کا نک نیم { $nick } رکھا
audit-nick-remove-own = { $actor } نے اپنا نک نیم ہٹایا
audit-nick-remove = { $actor } نے { $member } کا نک نیم ہٹایا
audit-channel-create = { $actor } نے چینل { $channel } بنایا
audit-channel-create-private = { $actor } نے نجی چینل { $channel } بنایا
audit-channel-create-voice = { $actor } نے وائس چینل { $channel } بنایا
audit-channel-create-private-voice = { $actor } نے نجی وائس چینل { $channel } بنایا
audit-channel-update = { $actor } نے { $channel } کو اپ ڈیٹ کیا
audit-channel-delete = { $actor } نے چینل { $channel } حذف کیا
audit-category-create = { $actor } نے زمرہ { $category } بنایا
audit-category-update = { $actor } نے زمرہ { $category } کو اپ ڈیٹ کیا
audit-category-delete = { $actor } نے زمرہ { $category } حذف کیا
audit-overwrite-create = { $actor } نے { $channel } میں { $target } کی اجازتیں طے کیں
audit-overwrite-update = { $actor } نے { $channel } میں { $target } کی اجازتیں بدلیں
audit-overwrite-delete = { $actor } نے { $channel } میں { $target } کی اجازتیں ہٹا دیں
audit-channel-sync = { $actor } نے { $channel } کو { $category } سے سنک کر دیا
audit-channel-unsync = { $actor } نے { $channel } کا اپنے زمرے سے سنک ختم کر دیا
audit-message-pin = { $actor } نے { $channel } میں { $author } کا پیغام پن کیا
audit-message-unpin = { $actor } نے { $channel } میں { $author } کے پیغام کا پن ہٹایا
audit-pins-update = { $actor } نے { $channel } کے پن بدلے
audit-message-delete = { $actor } نے { $channel } میں { $author } کا پیغام حذف کیا
audit-invite-create = { $count ->
    [one] { $actor } نے ایک دعوتی لنک بنایا
   *[other] { $actor } نے { $count } دعوتی لنک بنائے
}
audit-invite-delete = { $count ->
    [one] { $actor } نے ایک دعوتی لنک منسوخ کیا
   *[other] { $actor } نے { $count } دعوتی لنک منسوخ کیے
}
audit-keys-lockdown = { $actor } نے کمیونٹی پر لاک ڈاؤن لگا کر اس کی کلیدیں بدل دیں
audit-keys-rotate = { $actor } نے کمیونٹی کی کلیدیں بدل دیں
audit-voice-mute = { $actor } نے { $channel } میں { $member } کا مائیک بند کیا
audit-voice-unmute = { $actor } نے { $channel } میں { $member } کا مائیک کھولا
audit-voice-deafen = { $actor } نے { $channel } میں { $member } کی آواز بند کی
audit-voice-undeafen = { $actor } نے { $channel } میں { $member } کی آواز کھولی
audit-voice-move = { $actor } نے { $member } کو { $channel } میں منتقل کیا
audit-voice-disconnect = { $actor } نے { $member } کو { $channel } سے نکال دیا
audit-unknown = { $actor } نے تبدیلی کی

audit-view-chat = ٹیکسٹ
audit-view-voice = صوتی
audit-view-forum = فورم
audit-colour-none = کوئی نہیں
audit-detail-rename = نام: { $old } ← { $new }
audit-detail-name = نام: { $new }
audit-detail-description = تفصیل بدلی
audit-detail-description-removed = تفصیل ہٹائی
audit-detail-topic = موضوع: { $topic }
audit-detail-topic-removed = موضوع ہٹایا
audit-detail-icon-added = آئیکن شامل کیا
audit-detail-icon-removed = آئیکن ہٹایا
audit-detail-icon-changed = آئیکن بدلا
audit-detail-banner-added = بینر شامل کیا
audit-detail-banner-removed = بینر ہٹایا
audit-detail-banner-changed = بینر بدلا
audit-detail-landing = نئے اراکین سب سے پہلے { $channel } میں آتے ہیں
audit-detail-landing-default = نئے اراکین سب سے پہلے ڈیفالٹ چینل میں آتے ہیں
audit-detail-system-off = آنے جانے والوں کے پیغامات بند کیے
audit-detail-system = آنے جانے والوں کے پیغامات { $channel } میں آتے ہیں
audit-detail-system-default = آنے جانے والوں کے پیغامات ڈیفالٹ چینل میں آتے ہیں
audit-detail-relay-added = ریلے { $relay } شامل کیا
audit-detail-relay-removed = ریلے { $relay } ہٹایا
audit-detail-voice-relay-added = وائس ریلے { $relay } شامل کیا
audit-detail-voice-relay-removed = وائس ریلے { $relay } ہٹایا
audit-detail-recolour = رنگ: { $old } ← { $new }
audit-detail-colour = رنگ: { $new }
audit-detail-permissions = اجازتیں: { $list }
audit-detail-granted = دی گئیں: { $list }
audit-detail-revoked = واپس لی گئیں: { $list }
audit-detail-allowed = اجازت دی گئی: { $list }
audit-detail-unallowed = اب اجازت نہیں: { $list }
audit-detail-denied = منع: { $list }
audit-detail-undenied = اب منع نہیں: { $list }
audit-detail-position = فہرست میں جگہ بدلی
audit-detail-display = اراکین کی فہرست میں الگ نظر آتا ہے
audit-detail-display-off = اراکین کی فہرست میں اب الگ نظر نہیں آتا
audit-detail-mentionable = اسے کوئی بھی مینشن کر سکتا ہے
audit-detail-mentionable-off = اب اسے ہر کوئی مینشن نہیں کر سکتا
audit-detail-view = قسم: { $old } ← { $new }
audit-detail-private = نجی کر دیا
audit-detail-moved = { $category } میں لے جایا گیا
audit-detail-uncategorised = زمرے سے باہر نکالا گیا
audit-detail-role-added = { $role } شامل کیا
audit-detail-role-removed = { $role } ہٹایا
audit-detail-no-roles = کوئی رول نہیں
audit-detail-roles = رولز: { $roles }
audit-detail-renick = نک نیم: { $old } ← { $new }
audit-detail-nick-removed = پہلے: { $old }
audit-detail-no-bans = کسی پر پابندی نہیں
audit-detail-bans = پابندی: { $members }
audit-detail-partial = کمیونٹی کی کلیدیں بدلتے وقت پرانا ریکارڈ مختصر کر دیا گیا تھا، اس لیے معلوم نہیں کہ یہاں کیا بدلا تھا۔

audit-just-now = ابھی
audit-minutes-ago = { $count ->
    [one] ایک منٹ پہلے
   *[other] { $count } منٹ پہلے
}
audit-today-at = آج { $time }
audit-yesterday-at = کل { $time }
