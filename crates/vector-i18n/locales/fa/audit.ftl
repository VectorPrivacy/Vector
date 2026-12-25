### fa: machine-drafted, awaiting review by native speakers.

audit-family-all = همه کارها
audit-family-community = انجمن
audit-family-roles = نقش‌ها
audit-family-members = اعضا
audit-family-channels = کانال‌ها
audit-family-messages = پیام‌ها
audit-family-voice = صوت

audit-someone = یک نفر
audit-deleted-role = یک نقش حذف‌شده
audit-private-channel = یک کانال خصوصی
audit-unknown-category = یک دسته
audit-permission-unknown = دسترسی { $bit }

audit-community-create = { $actor } انجمن را ساخت
audit-community-update = { $actor } تنظیمات انجمن را تغییر داد
audit-roles-activate = { $actor } انجمن را به نقش‌های جدید برد
audit-everyone-update = { $actor } دسترسی‌های { $role } را تغییر داد
audit-role-create = { $actor } نقش { $role } را ساخت
audit-role-update = { $actor } نقش { $role } را ویرایش کرد
audit-role-delete = { $actor } نقش { $role } را حذف کرد
audit-member-role-give = { $actor } نقش { $role } را به { $member } داد
audit-member-role-take = { $actor } نقش { $role } را از { $member } گرفت
audit-member-roles-update = { $actor } نقش‌های { $member } را تغییر داد
audit-member-ban = { $actor }، { $member } را بن کرد
audit-member-unban = { $actor } بن { $member } را برداشت
audit-banlist-update = { $actor } فهرست بن‌شده‌ها را تغییر داد
audit-member-kick = { $actor }، { $member } را اخراج کرد
audit-member-timeout = { $actor } به { $member } تایم‌اوت داد
audit-member-timeout-until = { $actor } تا { $until } به { $member } تایم‌اوت داد
audit-member-timeout-remove = { $actor } تایم‌اوت { $member } را برداشت
audit-nick-set-own = { $actor } نام مستعارش را { $nick } گذاشت
audit-nick-set = { $actor } نام مستعار { $member } را { $nick } گذاشت
audit-nick-remove-own = { $actor } نام مستعارش را برداشت
audit-nick-remove = { $actor } نام مستعار { $member } را برداشت
audit-channel-create = { $actor } کانال { $channel } را ساخت
audit-channel-create-private = { $actor } کانال خصوصی { $channel } را ساخت
audit-channel-create-voice = { $actor } کانال صوتی { $channel } را ساخت
audit-channel-create-private-voice = { $actor } کانال صوتی خصوصی { $channel } را ساخت
audit-channel-update = { $actor }، { $channel } را ویرایش کرد
audit-channel-delete = { $actor } کانال { $channel } را حذف کرد
audit-category-create = { $actor } دسته { $category } را ساخت
audit-category-update = { $actor } دسته { $category } را ویرایش کرد
audit-category-delete = { $actor } دسته { $category } را حذف کرد
audit-overwrite-create = { $actor } برای { $target } در { $channel } دسترسی تعیین کرد
audit-overwrite-update = { $actor } دسترسی‌های { $target } در { $channel } را تغییر داد
audit-overwrite-delete = { $actor } دسترسی‌های { $target } در { $channel } را پاک کرد
audit-channel-sync = { $actor }، { $channel } را با { $category } همگام کرد
audit-channel-unsync = { $actor } همگامی { $channel } با دسته‌اش را قطع کرد
audit-message-pin = { $actor } پیامی از { $author } را در { $channel } سنجاق کرد
audit-message-unpin = { $actor } سنجاق پیامی از { $author } را در { $channel } برداشت
audit-pins-update = { $actor } سنجاق‌های { $channel } را تغییر داد
audit-message-delete = { $actor } پیامی از { $author } را در { $channel } حذف کرد
audit-invite-create = { $count ->
    [one] { $actor } یک لینک دعوت ساخت
   *[other] { $actor } { $count } لینک دعوت ساخت
}
audit-invite-delete = { $count ->
    [one] { $actor } یک لینک دعوت را باطل کرد
   *[other] { $actor } { $count } لینک دعوت را باطل کرد
}
audit-keys-lockdown = { $actor } انجمن را قفل و کلیدهایش را عوض کرد
audit-keys-rotate = { $actor } کلیدهای انجمن را عوض کرد
audit-voice-mute = { $actor } میکروفون { $member } را در { $channel } بست
audit-voice-unmute = { $actor } میکروفون { $member } را در { $channel } باز کرد
audit-voice-deafen = { $actor } صدای { $channel } را برای { $member } قطع کرد
audit-voice-undeafen = { $actor } صدای { $channel } را برای { $member } وصل کرد
audit-voice-move = { $actor }، { $member } را به { $channel } برد
audit-voice-disconnect = { $actor }، { $member } را از { $channel } بیرون کرد
audit-unknown = { $actor } تغییری داد

audit-view-chat = متنی
audit-view-voice = صوتی
audit-view-forum = فروم
audit-colour-none = هیچ‌کدام
audit-detail-rename = نام: { $old } ← { $new }
audit-detail-name = نام: { $new }
audit-detail-description = توضیحات را عوض کرد
audit-detail-description-removed = توضیحات را برداشت
audit-detail-topic = موضوع: { $topic }
audit-detail-topic-removed = موضوع را برداشت
audit-detail-icon-added = آیکون گذاشت
audit-detail-icon-removed = آیکون را برداشت
audit-detail-icon-changed = آیکون را عوض کرد
audit-detail-banner-added = بنر گذاشت
audit-detail-banner-removed = بنر را برداشت
audit-detail-banner-changed = بنر را عوض کرد
audit-detail-landing = اعضای جدید از { $channel } شروع می‌کنند
audit-detail-landing-default = اعضای جدید از کانال پیش‌فرض شروع می‌کنند
audit-detail-system-off = پیام‌های ورود و خروج را خاموش کرد
audit-detail-system = پیام‌های ورود و خروج به { $channel } می‌روند
audit-detail-system-default = پیام‌های ورود و خروج به کانال پیش‌فرض می‌روند
audit-detail-relay-added = رله { $relay } را اضافه کرد
audit-detail-relay-removed = رله { $relay } را برداشت
audit-detail-voice-relay-added = رله صوتی { $relay } را اضافه کرد
audit-detail-voice-relay-removed = رله صوتی { $relay } را برداشت
audit-detail-recolour = رنگ: { $old } ← { $new }
audit-detail-colour = رنگ: { $new }
audit-detail-permissions = دسترسی‌ها: { $list }
audit-detail-granted = داده شد: { $list }
audit-detail-revoked = گرفته شد: { $list }
audit-detail-allowed = مجاز شد: { $list }
audit-detail-unallowed = دیگر مجاز نیست: { $list }
audit-detail-denied = ممنوع شد: { $list }
audit-detail-undenied = دیگر ممنوع نیست: { $list }
audit-detail-position = جایش را در فهرست عوض کرد
audit-detail-display = در فهرست اعضا جدا نشان داده می‌شود
audit-detail-display-off = دیگر در فهرست اعضا جدا نشان داده نمی‌شود
audit-detail-mentionable = همه می‌توانند منشنش کنند
audit-detail-mentionable-off = دیگر همه نمی‌توانند منشنش کنند
audit-detail-view = نوع: { $old } ← { $new }
audit-detail-private = خصوصی‌اش کرد
audit-detail-moved = رفت به { $category }
audit-detail-uncategorised = از دسته‌اش بیرون آمد
audit-detail-role-added = { $role } اضافه شد
audit-detail-role-removed = { $role } برداشته شد
audit-detail-no-roles = نقشی ندارد
audit-detail-roles = نقش‌ها: { $roles }
audit-detail-renick = نام مستعار: { $old } ← { $new }
audit-detail-nick-removed = قبلاً { $old } بود
audit-detail-no-bans = هیچ‌کس بن نیست
audit-detail-bans = بن‌شده‌ها: { $members }
audit-detail-partial = جزئیات قبل از این، موقع تعویض کلیدهای انجمن خلاصه شده، برای همین معلوم نیست چه چیزی عوض شده است.

audit-just-now = همین الان
audit-minutes-ago = { $count ->
    [one] یک دقیقه پیش
   *[other] { $count } دقیقه پیش
}
audit-today-at = امروز ساعت { $time }
audit-yesterday-at = دیروز ساعت { $time }
