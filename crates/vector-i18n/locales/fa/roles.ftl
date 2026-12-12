### fa: machine-drafted, awaiting review by native speakers.

## Sections

roles-section-role-list = فهرست نقش‌ها
    .keys = نقش‌ها فهرست نقش ترتیب رتبه ساخت مجوزها roles role list order rank create permissions
roles-section-everyone-permissions = مجوزها
    .keys = همه نقش مجوزها مسدود اخراج مدیریت everyone role permissions ban kick manage
roles-section-role-display = نمایش
    .keys = نام نقش رنگ دسترسی کانال محدوده role name colour color access channel scope
roles-section-role-permissions = مجوزها
    .keys = نقش مجوزها مسدود اخراج مدیریت role permissions ban kick manage
roles-section-role-members = اعضا
    .keys = نقش اعضا دارندگان اختصاص دادن role members holders assign give

## Permissions

roles-perm-manage-community = مدیریت انجمن
    .desc = تغییر نام، نماد و توضیحات انجمن.
roles-perm-manage-channels = مدیریت کانال‌ها
    .desc = ساختن، تغییر نام و حذف کانال‌ها.
roles-perm-manage-roles = مدیریت نقش‌ها
    .desc = ساختن و ویرایش نقش‌های پایین‌تر از نقش خود و دادن آن‌ها به اعضا.
roles-perm-create-invites = ساختن دعوت‌نامه
    .desc = ساختن پیوند دعوت و دعوت مستقیم افراد.
roles-perm-view-audit-log = مشاهده گزارش حسابرسی
    .desc = دیدن سابقه اقدامات نظارتی و مدیریتی.
roles-perm-kick = اخراج اعضا
    .desc = حذف اعضای پایین‌تر از خود. عضو اخراج‌شده می‌تواند دوباره بپیوندد.
roles-perm-ban = مسدود کردن اعضا
    .desc = مسدود کردن اعضای پایین‌تر از خود، که ساکت می‌شوند و برای همیشه از انجمن قطع می‌شوند.
roles-perm-manage-messages = مدیریت پیام‌ها
    .desc = پنهان کردن پیام‌های اعضای پایین‌تر از خود.
roles-perm-pin = سنجاق کردن پیام‌ها
    .desc = سنجاق کردن پیام‌ها در یک کانال تا همه ببینند.
roles-perm-timeout = محدودیت موقت اعضا
    .desc = ساکت کردن اعضای پایین‌تر از خود برای مدتی.
roles-perm-manage-nicknames = مدیریت نام‌های مستعار
    .desc = تغییر نام مستعار اعضای پایین‌تر از خود.
roles-perm-view-channels = مشاهده کانال‌ها
    .desc = دیدن کانال‌ها و خواندن آنچه در آن‌ها ارسال می‌شود.
roles-perm-send = ارسال پیام
    .desc = پیام گذاشتن در کانال‌ها.
roles-perm-threads = ارسال در رشته‌ها
    .desc = پاسخ دادن در رشته‌ها.
roles-perm-attach = پیوست فایل
    .desc = به اشتراک گذاشتن تصاویر، ویدیوها و فایل‌ها.
roles-perm-react = افزودن واکنش
    .desc = واکنش نشان دادن به پیام‌ها.
roles-perm-history = خواندن تاریخچه پیام‌ها
    .desc = خواندن آنچه پیش از دیدن کانال در آن ارسال شده است.
roles-perm-connect = اتصال
    .desc = پیوستن به تماس‌ها.
roles-perm-speak = صحبت کردن
    .desc = صحبت در تماس‌ها.
roles-perm-video = ویدیو
    .desc = اشتراک دوربین یا صفحه در تماس‌ها.
roles-perm-priority = گوینده اولویت‌دار
    .desc = شنیده شدن بالاتر از دیگران هنگام صحبت.
roles-perm-mute = بی‌صدا کردن اعضا
    .desc = بی‌صدا کردن اعضای پایین‌تر از خود در تماس‌ها.
roles-perm-deafen = قطع شنیدن اعضا
    .desc = قطع شنیدن اعضای پایین‌تر از خود در تماس‌ها.
roles-perm-move = جابه‌جا کردن اعضا
    .desc = جابه‌جا کردن اعضای پایین‌تر از خود بین تماس‌ها.
roles-perm-mention-everyone = منشن @everyone
    .desc = اطلاع دادن به همه یک‌جا و منشن هر نقش.
roles-perm-change-nickname = تغییر نام مستعار
    .desc = انتخاب نامی که در این انجمن با آن شناخته می‌شوند.

## The groups

roles-group-community = انجمن
roles-group-moderation = نظارت
roles-group-channels = کانال‌ها
roles-group-voice = صدا
roles-group-chat = گفتگو

## The role list

roles-title = نقش‌ها
roles-loading = در حال بارگیری...
roles-private-channel = یک کانال خصوصی
roles-owner = مالک
roles-none = هنوز نقشی نیست. یکی بسازید تا به اعضا مجوز بدهید.
roles-unnamed = نقش بی‌نام
roles-held = { $count ->
    [one] { $count } عضو
   *[other] { $count } عضو
}
roles-held-everyone = همه اعضا
roles-upgrade-title = نقش‌های جدید در دسترس‌اند
roles-upgrade-text = @everyone، مجوزهای کانال و صدا، و نقش‌هایی که می‌توانید حذف کنید. هر نقش منتقل می‌شود و کانال‌های خصوصی همچنان می‌دانند چه کسی می‌تواند آن‌ها را بخواند.
roles-upgrade = تغییر
roles-create = ساخت نقش
roles-lede = اعضا مجوزهای همه نقش‌هایی را که دارند می‌گیرند. یک نقش فقط می‌تواند نقش‌های پایین‌تر از خود را مدیریت کند، پس ترتیب مهم است: برای چیدن بکشید.
roles-count = { $max ->
    [one] { $count } از { $max } نقش
   *[other] { $count } از { $max } نقش
}

## One role's pages

roles-back = همه نقش‌ها
roles-everyone-lede = آنچه هر عضو پیش از هر نقشی دارد. نقش می‌تواند به آن اضافه کند، اما هرگز از آن کم نمی‌کند.
roles-custom-colour = رنگ سفارشی
roles-preview-unnamed = نقش جدید
roles-new = نقش جدید
roles-read-only = این نقش هم‌سطح یا بالاتر از نقش شماست، پس فقط می‌توانید آن را ببینید و نمی‌توانید تغییرش دهید.
roles-name = نام نقش
roles-colour = رنگ نقش
roles-display-separately = نمایش جداگانه اعضا
    .desc = اعضای آن را در فهرست اعضا زیر نام نقش فهرست می‌کند.
roles-mentionable = اجازه منشن این نقش برای همه
    .desc = در غیر این صورت فقط اعضایی که می‌توانند @everyone را منشن کنند به آن اطلاع می‌دهند.
roles-access = دسترسی
roles-access-every-channel = همه کانال‌ها
roles-access-only = فقط #{ $channel }
roles-access-hint = نقشی که به یک کانال خصوصی محدود شده، فهرست دسترسی همان کانال است: داشتن آن چیزی است که به فرد اجازه خواندن آنجا را می‌دهد. پس از ساخته شدن نقش این را نمی‌توان تغییر داد.
roles-access-scoped = فقط #{ $channel }. داشتن این نقش چیزی است که به فرد اجازه خواندن آن کانال را می‌دهد.
roles-access-everywhere = همه کانال‌ها.
roles-permissions-lede = فقط می‌توانید مجوزهایی را روشن کنید که خودتان دارید.
roles-all-hold = همه از قبل این نقش را دارند.
roles-no-matches = موردی پیدا نشد.
roles-cancel = لغو
roles-adding = در حال افزودن...
roles-add = افزودن
roles-add-count = افزودن { $count }
roles-nobody = هنوز هیچ‌کس این نقش را ندارد.
roles-remove = حذف از نقش
roles-members = اعضا
roles-add-members = افزودن اعضا
roles-delete = حذف نقش

## Deleting a role

roles-new-name = نقش جدید
roles-this-role = این نقش
roles-delete-title = حذف نقش
roles-delete-text = { $holders ->
    [0] { $name } حذف شود؟ این کار قابل بازگشت نیست.
    [one] { $name } حذف شود؟ عضوی که آن را دارد مجوزهایش را از دست می‌دهد. این کار قابل بازگشت نیست.
   *[other] { $name } حذف شود؟ { $holders } عضوی که آن را دارند مجوزهایشان را از دست می‌دهند. این کار قابل بازگشت نیست.
}
roles-switch-title = تغییر به نقش‌های جدید
roles-switch-text = @everyone، مجوزهای کانال و حذف نقش را اضافه می‌کند. هر نقش منتقل می‌شود. اعضایی که Vector قدیمی‌تر دارند نقش‌های پیش از تغییر را نگه می‌دارند و تا زمانی که به‌روز نکنند تغییرات بعدی را نمی‌بینند.
roles-switch = تغییر
roles-name-required = نقش به نام نیاز دارد
roles-change-failed = نقش‌ها تغییر نکردند
roles-holders-failed = تغییر دارندگان این نقش ممکن نشد
