### fa: machine-drafted, awaiting review by native speakers.

audit-family-all = همه اقدام‌ها
audit-family-community = انجمن
audit-family-roles = نقش‌ها
audit-family-members = اعضا
audit-family-channels = کانال‌ها
audit-family-messages = پیام‌ها
audit-family-voice = صوت

audit-someone = یک نفر
audit-deleted-role = یک نقش حذف‌شده
audit-private-channel = یک کانال خصوصی
audit-unknown-category = یک دسته‌بندی
audit-permission-unknown = مجوز { $bit }

audit-community-create = { $actor } انجمن را ساخت
audit-community-update = { $actor } انجمن را به‌روزرسانی کرد
audit-roles-activate = { $actor } انجمن را به نقش‌های جدید آن منتقل کرد
audit-everyone-update = { $actor } آنچه { $role } می‌تواند انجام دهد را تغییر داد
audit-role-create = { $actor } نقش { $role } را ساخت
audit-role-update = { $actor } نقش { $role } را به‌روزرسانی کرد
audit-role-delete = { $actor } نقش { $role } را حذف کرد
audit-member-role-give = { $actor } نقش { $role } را به { $member } داد
audit-member-role-take = { $actor } نقش { $role } را از { $member } گرفت
audit-member-roles-update = { $actor } نقش‌های { $member } را تغییر داد
audit-member-ban = { $actor } { $member } را مسدود کرد
audit-member-unban = { $actor } مسدودیت { $member } را برداشت
audit-banlist-update = { $actor } فهرست مسدودشدگان را به‌روزرسانی کرد
audit-member-kick = { $actor } { $member } را اخراج کرد
audit-member-timeout = { $actor } { $member } را در محدودیت موقت قرار داد
audit-member-timeout-until = { $actor } { $member } را تا { $until } در محدودیت موقت قرار داد
audit-member-timeout-remove = { $actor } محدودیت موقت { $member } را برداشت
audit-nick-set-own = { $actor } نام مستعار خود را روی { $nick } گذاشت
audit-nick-set = { $actor } نام مستعار { $member } را روی { $nick } گذاشت
audit-nick-remove-own = { $actor } نام مستعار خود را حذف کرد
audit-nick-remove = { $actor } نام مستعار { $member } را حذف کرد
audit-channel-create = { $actor } کانال { $channel } را ساخت
audit-channel-create-private = { $actor } کانال خصوصی { $channel } را ساخت
audit-channel-create-voice = { $actor } کانال صوتی { $channel } را ساخت
audit-channel-create-private-voice = { $actor } کانال صوتی خصوصی { $channel } را ساخت
audit-channel-update = { $actor } { $channel } را به‌روزرسانی کرد
audit-channel-delete = { $actor } کانال { $channel } را حذف کرد
audit-category-create = { $actor } دسته‌بندی { $category } را ساخت
audit-category-update = { $actor } دسته‌بندی { $category } را به‌روزرسانی کرد
audit-category-delete = { $actor } دسته‌بندی { $category } را حذف کرد
audit-overwrite-create = { $actor } مجوزهای { $target } را در { $channel } تنظیم کرد
audit-overwrite-update = { $actor } مجوزهای { $target } را در { $channel } تغییر داد
audit-overwrite-delete = { $actor } مجوزهای { $target } را در { $channel } پاک کرد
audit-channel-sync = { $actor } { $channel } را با { $category } همگام کرد
audit-channel-unsync = { $actor } همگامی { $channel } با دسته‌بندی‌اش را برداشت
audit-message-pin = { $actor } پیامی از { $author } را در { $channel } سنجاق کرد
audit-message-unpin = { $actor } سنجاق پیامی از { $author } را در { $channel } برداشت
audit-pins-update = { $actor } سنجاق‌های { $channel } را تغییر داد
audit-message-delete = { $actor } پیامی از { $author } را در { $channel } حذف کرد
audit-invite-create = { $count ->
    [one] { $actor } یک پیوند دعوت ساخت
   *[other] { $actor } { $count } پیوند دعوت ساخت
}
audit-invite-delete = { $count ->
    [one] { $actor } یک پیوند دعوت را ابطال کرد
   *[other] { $actor } { $count } پیوند دعوت را ابطال کرد
}
audit-keys-lockdown = { $actor } انجمن را قفل کرد و کلیدهای آن را چرخاند
audit-keys-rotate = { $actor } کلیدهای انجمن را چرخاند
audit-voice-mute = { $actor } { $member } را در { $channel } بی‌صدا کرد
audit-voice-unmute = { $actor } { $member } را در { $channel } از بی‌صدا درآورد
audit-voice-deafen = { $actor } شنیدن { $member } را در { $channel } قطع کرد
audit-voice-undeafen = { $actor } شنیدن { $member } را در { $channel } دوباره فعال کرد
audit-voice-move = { $actor } { $member } را به { $channel } منتقل کرد
audit-voice-disconnect = { $actor } { $member } را از { $channel } قطع کرد
audit-unknown = { $actor } تغییری ایجاد کرد

audit-view-chat = متنی
audit-view-voice = صوتی
audit-view-forum = تالار
audit-colour-none = هیچ
audit-detail-rename = نام: { $old } ← { $new }
audit-detail-name = نام: { $new }
audit-detail-description = توضیحات را تغییر داد
audit-detail-description-removed = توضیحات را حذف کرد
audit-detail-topic = موضوع: { $topic }
audit-detail-topic-removed = موضوع را حذف کرد
audit-detail-icon-added = نماد را افزود
audit-detail-icon-removed = نماد را حذف کرد
audit-detail-icon-changed = نماد را تغییر داد
audit-detail-banner-added = بنر را افزود
audit-detail-banner-removed = بنر را حذف کرد
audit-detail-banner-changed = بنر را تغییر داد
audit-detail-landing = اعضای جدید در { $channel } شروع می‌کنند
audit-detail-landing-default = اعضای جدید در کانال پیش‌فرض شروع می‌کنند
audit-detail-system-off = پیام‌های پیوستن و ترک را خاموش کرد
audit-detail-system = پیام‌های پیوستن و ترک به { $channel } می‌روند
audit-detail-system-default = پیام‌های پیوستن و ترک به کانال پیش‌فرض می‌روند
audit-detail-relay-added = رله { $relay } را افزود
audit-detail-relay-removed = رله { $relay } را حذف کرد
audit-detail-voice-relay-added = رله صوتی { $relay } را افزود
audit-detail-voice-relay-removed = رله صوتی { $relay } را حذف کرد
audit-detail-recolour = رنگ: { $old } ← { $new }
audit-detail-colour = رنگ: { $new }
audit-detail-permissions = مجوزها: { $list }
audit-detail-granted = اعطا شد: { $list }
audit-detail-revoked = لغو شد: { $list }
audit-detail-allowed = مجاز شد: { $list }
audit-detail-unallowed = دیگر مجاز نیست: { $list }
audit-detail-denied = ممنوع شد: { $list }
audit-detail-undenied = دیگر ممنوع نیست: { $list }
audit-detail-position = جای آن را در فهرست تغییر داد
audit-detail-display = در فهرست اعضا جداگانه نمایش داده می‌شود
audit-detail-display-off = دیگر در فهرست اعضا جداگانه نمایش داده نمی‌شود
audit-detail-mentionable = همه می‌توانند آن را منشن کنند
audit-detail-mentionable-off = دیگر همه نمی‌توانند آن را منشن کنند
audit-detail-view = نوع: { $old } ← { $new }
audit-detail-private = آن را خصوصی کرد
audit-detail-moved = به { $category } منتقل شد
audit-detail-uncategorised = از دسته‌بندی خود خارج شد
audit-detail-role-added = { $role } افزوده شد
audit-detail-role-removed = { $role } برداشته شد
audit-detail-no-roles = هیچ نقشی ندارد
audit-detail-roles = دارای { $roles }
audit-detail-renick = نام مستعار: { $old } ← { $new }
audit-detail-nick-removed = قبلاً { $old } بود
audit-detail-no-bans = هیچ‌کس مسدود نیست
audit-detail-bans = مسدودشدگان: { $members }
audit-detail-partial = موارد پیش از این هنگام چرخش کلیدهای انجمن فشرده شدند، بنابراین مشخص نیست چه چیزی را تغییر داده است.

audit-just-now = همین اکنون
audit-minutes-ago = { $count ->
    [one] یک دقیقه پیش
   *[other] { $count } دقیقه پیش
}
audit-today-at = امروز ساعت { $time }
audit-yesterday-at = دیروز ساعت { $time }
