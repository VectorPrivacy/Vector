### fa: machine-drafted, awaiting review by native speakers.

## Sections

roles-section-role-list = فهرست نقش‌ها
    .keys = نقش‌ها فهرست نقش ترتیب رتبه ساخت دسترسی‌ها roles role list order rank create permissions
roles-section-everyone-permissions = دسترسی‌ها
    .keys = همه نقش دسترسی‌ها بن اخراج مدیریت everyone role permissions ban kick manage
roles-section-role-display = نمایش
    .keys = نام نقش رنگ دسترسی کانال محدوده role name colour color access channel scope
roles-section-role-permissions = دسترسی‌ها
    .keys = نقش دسترسی‌ها بن اخراج مدیریت role permissions ban kick manage
roles-section-role-members = اعضا
    .keys = نقش اعضا دارندگان اختصاص دادن role members holders assign give

## Permissions

roles-perm-manage-community = مدیریت انجمن
    .desc = تغییر اسم، آیکون و توضیحات انجمن.
roles-perm-manage-channels = مدیریت کانال‌ها
    .desc = ساخت، تغییر نام و حذف کانال‌ها.
roles-perm-manage-roles = مدیریت نقش‌ها
    .desc = ساخت و ویرایش نقش‌های پایین‌تر از خود و دادنشان به اعضا.
roles-perm-create-invites = ساخت دعوت
    .desc = ساخت لینک دعوت و دعوت مستقیم.
roles-perm-view-audit-log = دیدن گزارش فعالیت‌ها
    .desc = دیدن سابقه کارهای مدیریت و نظارت.
roles-perm-kick = اخراج اعضا
    .desc = بیرون کردن اعضای پایین‌تر. کسی که اخراج شود می‌تواند برگردد.
roles-perm-ban = بن کردن اعضا
    .desc = بن کردن اعضای پایین‌تر، تا دیگر نتوانند بنویسند یا برگردند.
roles-perm-manage-messages = مدیریت پیام‌ها
    .desc = پنهان کردن پیام اعضای پایین‌تر.
roles-perm-pin = سنجاق کردن پیام‌ها
    .desc = سنجاق کردن پیام در کانال تا همه ببینند.
roles-perm-manage-threads = مدیریت رشته‌ها
    .desc = قفل کردن پست‌ها و ویرایش عنوان و تگ هر پست.
roles-perm-timeout = تایم‌اوت دادن به اعضا
    .desc = بستن دهان اعضای پایین‌تر برای مدتی.
roles-perm-manage-nicknames = مدیریت نام‌های مستعار
    .desc = تغییر نام مستعار اعضای پایین‌تر.
roles-perm-view-channels = دیدن کانال‌ها
    .desc = دیدن کانال‌ها و خواندن پیام‌هایشان.
roles-perm-view-channels-locks = تا وقتی خاموش باشد، کانال‌ها خصوصی می‌شوند: فقط نقش‌ها و اعضایی که کانال اجازه می‌دهد می‌توانند آن‌ها را بخوانند.
roles-perm-send = فرستادن پیام
    .desc = نوشتن در کانال‌ها.
roles-perm-threads = فرستادن پیام در رشته‌ها
    .desc = جواب دادن در رشته‌ها.
roles-perm-attach = پیوست فایل
    .desc = فرستادن عکس، ویدیو و فایل.
roles-perm-react = گذاشتن واکنش
    .desc = واکنش دادن به پیام‌ها.
roles-perm-history = خواندن پیام‌های قبلی
    .desc = خواندن پیام‌هایی که قبل از دیدن کانال فرستاده شده.
roles-perm-connect = ورود به تماس
    .desc = پیوستن به تماس‌ها.
roles-perm-speak = صحبت کردن
    .desc = حرف زدن در تماس‌ها.
roles-perm-video = ویدیو
    .desc = اشتراک دوربین یا صفحه در تماس‌ها.
roles-perm-priority = صدای اصلی
    .desc = موقع حرف زدن، صدایش از بقیه بلندتر باشد.
roles-perm-mute = بستن میکروفون اعضا
    .desc = بستن میکروفون اعضای پایین‌تر در تماس‌ها.
roles-perm-deafen = قطع صدای تماس برای اعضا
    .desc = قطع صدای تماس برای اعضای پایین‌تر.
roles-perm-move = جابه‌جا کردن اعضا
    .desc = بردن اعضای پایین‌تر از یک تماس به تماس دیگر.
roles-perm-mention-everyone = منشن @everyone
    .desc = خبر کردن همه یکجا و منشن هر نقشی.
roles-perm-change-nickname = تغییر نام مستعار خود
    .desc = انتخاب اسمی که در این انجمن دیده می‌شود.

## The groups

roles-group-community = انجمن
roles-group-moderation = نظارت
roles-group-channels = کانال‌ها
roles-group-voice = صوتی
roles-group-chat = چت

## The role list

roles-title = نقش‌ها
roles-loading = در حال بار کردن…
roles-private-channel = یک کانال خصوصی
roles-owner = مالک
roles-none = هنوز نقشی نیست. یکی بسازید تا به اعضا دسترسی بدهید.
roles-unnamed = نقش بی‌نام
roles-held = { $count ->
    [one] { $count } عضو
   *[other] { $count } عضو
}
roles-held-everyone = همه اعضا
roles-upgrade-title = نقش‌های جدید آمده‌اند
roles-upgrade-text = @everyone، دسترسی کانال و صدا، و نقش‌هایی که می‌شود حذفشان کرد. همه نقش‌ها منتقل می‌شوند و خواننده‌های کانال‌های خصوصی همان می‌مانند.
roles-upgrade = عوض کن
roles-create = ساخت نقش
roles-lede = هر عضو دسترسی‌های همه نقش‌هایش را دارد. هر نقش فقط نقش‌های پایین‌تر از خودش را مدیریت می‌کند، پس ترتیب مهم است: بکشید تا مرتب شوند.
roles-count = { $max ->
    [one] { $count } از { $max } نقش
   *[other] { $count } از { $max } نقش
}

## One role's pages

roles-back = همه نقش‌ها
roles-everyone-lede = چیزی که هر عضو بدون هیچ نقشی دارد. نقش‌ها فقط به آن اضافه می‌کنند و چیزی کم نمی‌کنند.
roles-custom-colour = رنگ دلخواه
roles-preview-unnamed = نقش جدید
roles-new = نقش جدید
roles-read-only = این نقش هم‌سطح نقش شما یا بالاتر است. می‌توانید ببینیدش ولی نمی‌توانید تغییرش دهید.
roles-name = نام نقش
roles-colour = رنگ نقش
roles-display-separately = نمایش جدای اعضا
    .desc = اعضایش در فهرست اعضا زیر اسم نقش می‌آیند.
roles-mentionable = همه بتوانند این نقش را منشن کنند
    .desc = وگرنه فقط اعضایی که می‌توانند @everyone بزنند، این نقش را خبر می‌کنند.
roles-access = دسترسی
roles-access-every-channel = همه کانال‌ها
roles-access-only = فقط #{ $channel }
roles-access-hint = نقشی که فقط برای یک کانال خصوصی است، فهرست دسترسی همان کانال است: هر کس آن را داشته باشد کانال را می‌خواند. بعد از ساخت نقش نمی‌شود این را عوض کرد.
roles-access-scoped = فقط #{ $channel }. هر کس این نقش را داشته باشد آن کانال را می‌خواند.
roles-access-everywhere = همه کانال‌ها.
roles-permissions-lede = فقط دسترسی‌هایی را که خودتان دارید می‌توانید روشن کنید.
roles-all-hold = همه این نقش را دارند.
roles-no-matches = چیزی پیدا نشد.
roles-cancel = لغو
roles-adding = در حال افزودن...
roles-add = افزودن
roles-add-count = افزودن { $count } نفر
roles-nobody = هنوز کسی این نقش را ندارد.
roles-remove = گرفتن این نقش
roles-members = اعضا
roles-add-members = افزودن اعضا
roles-delete = حذف نقش

## Deleting a role

roles-new-name = نقش جدید
roles-this-role = این نقش
roles-delete-title = حذف نقش
roles-delete-text = { $holders ->
    [0] { $name } حذف شود؟ این کار برگشت ندارد.
    [one] { $name } حذف شود؟ عضوی که این نقش را دارد دسترسی‌هایش را از دست می‌دهد. این کار برگشت ندارد.
   *[other] { $name } حذف شود؟ { $holders } عضوی که این نقش را دارند دسترسی‌هایشان را از دست می‌دهند. این کار برگشت ندارد.
}
roles-switch-title = رفتن به نقش‌های جدید
roles-switch-text = @everyone، دسترسی کانال‌ها و حذف نقش اضافه می‌شود. همه نقش‌ها منتقل می‌شوند. اعضایی که Vector قدیمی دارند نقش‌های قبلی را می‌بینند و تا به‌روز نکنند تغییرات بعدی را نمی‌بینند.
roles-switch = عوض کن
roles-name-required = نقش باید اسم داشته باشد
roles-change-failed = نقش‌ها عوض نشد
roles-holders-failed = دارنده‌های این نقش عوض نشدند
