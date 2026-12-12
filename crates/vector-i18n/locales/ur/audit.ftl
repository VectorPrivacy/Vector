### ur: machine-drafted, awaiting review by native speakers.

audit-family-all = تمام اقدامات
audit-family-community = کمیونٹی
audit-family-roles = کردار
audit-family-members = اراکین
audit-family-channels = چینلز
audit-family-messages = پیغامات
audit-family-voice = صوتی

audit-someone = کسی نے
audit-deleted-role = حذف شدہ کردار
audit-private-channel = ایک نجی چینل
audit-unknown-category = ایک زمرہ
audit-permission-unknown = اجازت { $bit }

audit-community-create = { $actor } نے کمیونٹی بنائی
audit-community-update = { $actor } نے کمیونٹی کو اپ ڈیٹ کیا
audit-roles-activate = { $actor } نے کمیونٹی کو نئے کرداروں پر منتقل کر دیا
audit-everyone-update = { $actor } نے بدل دیا کہ { $role } کیا کر سکتا ہے
audit-role-create = { $actor } نے کردار { $role } بنایا
audit-role-update = { $actor } نے کردار { $role } کو اپ ڈیٹ کیا
audit-role-delete = { $actor } نے کردار { $role } حذف کیا
audit-member-role-give = { $actor } نے { $member } کو کردار { $role } دیا
audit-member-role-take = { $actor } نے { $member } سے { $role } واپس لیا
audit-member-roles-update = { $actor } نے { $member } کے کردار بدلے
audit-member-ban = { $actor } نے { $member } پر پابندی لگائی
audit-member-unban = { $actor } نے { $member } پر سے پابندی ہٹائی
audit-banlist-update = { $actor } نے پابندی کی فہرست اپ ڈیٹ کی
audit-member-kick = { $actor } نے { $member } کو نکال دیا
audit-member-timeout = { $actor } نے { $member } پر عارضی پابندی لگائی
audit-member-timeout-until = { $actor } نے { $member } پر { $until } تک عارضی پابندی لگائی
audit-member-timeout-remove = { $actor } نے { $member } پر سے عارضی پابندی ہٹائی
audit-nick-set-own = { $actor } نے اپنا عرف { $nick } رکھا
audit-nick-set = { $actor } نے { $member } کا عرف { $nick } رکھا
audit-nick-remove-own = { $actor } نے اپنا عرف ہٹایا
audit-nick-remove = { $actor } نے { $member } کا عرف ہٹایا
audit-channel-create = { $actor } نے چینل { $channel } بنایا
audit-channel-create-private = { $actor } نے نجی چینل { $channel } بنایا
audit-channel-create-voice = { $actor } نے صوتی چینل { $channel } بنایا
audit-channel-create-private-voice = { $actor } نے نجی صوتی چینل { $channel } بنایا
audit-channel-update = { $actor } نے { $channel } کو اپ ڈیٹ کیا
audit-channel-delete = { $actor } نے چینل { $channel } حذف کیا
audit-category-create = { $actor } نے زمرہ { $category } بنایا
audit-category-update = { $actor } نے زمرہ { $category } کو اپ ڈیٹ کیا
audit-category-delete = { $actor } نے زمرہ { $category } حذف کیا
audit-overwrite-create = { $actor } نے { $channel } میں { $target } کے لیے اجازتیں مقرر کیں
audit-overwrite-update = { $actor } نے { $channel } میں { $target } کی اجازتیں بدلیں
audit-overwrite-delete = { $actor } نے { $channel } میں { $target } کی اجازتیں صاف کیں
audit-channel-sync = { $actor } نے { $channel } کو { $category } کے ساتھ ہم آہنگ کیا
audit-channel-unsync = { $actor } نے { $channel } کو اس کے زمرے سے الگ کیا
audit-message-pin = { $actor } نے { $channel } میں { $author } کا پیغام پن کیا
audit-message-unpin = { $actor } نے { $channel } میں { $author } کے پیغام کا پن ہٹایا
audit-pins-update = { $actor } نے { $channel } میں پن بدلے
audit-message-delete = { $actor } نے { $channel } میں { $author } کا پیغام حذف کیا
audit-invite-create = { $count ->
    [one] { $actor } نے ایک دعوتی لنک بنایا
   *[other] { $actor } نے { $count } دعوتی لنک بنائے
}
audit-invite-delete = { $count ->
    [one] { $actor } نے ایک دعوتی لنک منسوخ کیا
   *[other] { $actor } نے { $count } دعوتی لنک منسوخ کیے
}
audit-keys-lockdown = { $actor } نے کمیونٹی کو مقفل کر کے اس کی کلیدیں بدل دیں
audit-keys-rotate = { $actor } نے کمیونٹی کی کلیدیں بدل دیں
audit-voice-mute = { $actor } نے { $channel } میں { $member } کو خاموش کیا
audit-voice-unmute = { $actor } نے { $channel } میں { $member } کی خاموشی ختم کی
audit-voice-deafen = { $actor } نے { $channel } میں { $member } کی آواز بند کی
audit-voice-undeafen = { $actor } نے { $channel } میں { $member } کی آواز بحال کی
audit-voice-move = { $actor } نے { $member } کو { $channel } میں منتقل کیا
audit-voice-disconnect = { $actor } نے { $member } کو { $channel } سے منقطع کیا
audit-unknown = { $actor } نے تبدیلی کی

audit-view-chat = متنی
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
audit-detail-landing = نئے اراکین { $channel } میں شروع کرتے ہیں
audit-detail-landing-default = نئے اراکین ڈیفالٹ چینل میں شروع کرتے ہیں
audit-detail-system-off = شمولیت اور رخصتی کے پیغامات بند کیے
audit-detail-system = شمولیت اور رخصتی کے پیغامات { $channel } میں جاتے ہیں
audit-detail-system-default = شمولیت اور رخصتی کے پیغامات ڈیفالٹ چینل میں جاتے ہیں
audit-detail-relay-added = ریلے { $relay } شامل کیا
audit-detail-relay-removed = ریلے { $relay } ہٹایا
audit-detail-voice-relay-added = صوتی ریلے { $relay } شامل کیا
audit-detail-voice-relay-removed = صوتی ریلے { $relay } ہٹایا
audit-detail-recolour = رنگ: { $old } ← { $new }
audit-detail-colour = رنگ: { $new }
audit-detail-permissions = اجازتیں: { $list }
audit-detail-granted = عطا کی گئیں: { $list }
audit-detail-revoked = واپس لی گئیں: { $list }
audit-detail-allowed = اجازت دی گئی: { $list }
audit-detail-unallowed = اب اجازت نہیں: { $list }
audit-detail-denied = ممنوع: { $list }
audit-detail-undenied = اب ممنوع نہیں: { $list }
audit-detail-position = فہرست میں جگہ بدلی
audit-detail-display = اراکین کی فہرست میں الگ دکھایا جاتا ہے
audit-detail-display-off = اراکین کی فہرست میں اب الگ نہیں دکھایا جاتا
audit-detail-mentionable = کوئی بھی اس کا ذکر کر سکتا ہے
audit-detail-mentionable-off = اب ہر کوئی اس کا ذکر نہیں کر سکتا
audit-detail-view = قسم: { $old } ← { $new }
audit-detail-private = نجی بنایا
audit-detail-moved = { $category } میں منتقل کیا
audit-detail-uncategorised = اس کے زمرے سے باہر منتقل کیا
audit-detail-role-added = { $role } شامل کیا
audit-detail-role-removed = { $role } ہٹایا
audit-detail-no-roles = کوئی کردار نہیں
audit-detail-roles = { $roles } حاصل ہیں
audit-detail-renick = عرف: { $old } ← { $new }
audit-detail-nick-removed = پہلے { $old } تھا
audit-detail-no-bans = کسی پر پابندی نہیں
audit-detail-bans = پابندی والے: { $members }
audit-detail-partial = اس سے پہلے کا ریکارڈ کمیونٹی کی کلیدیں بدلنے کے وقت مختصر کر دیا گیا تھا، اس لیے معلوم نہیں کہ اس نے کیا بدلا۔

audit-just-now = ابھی
audit-minutes-ago = { $count ->
    [one] ایک منٹ پہلے
   *[other] { $count } منٹ پہلے
}
audit-today-at = آج { $time } بجے
audit-yesterday-at = کل { $time } بجے
