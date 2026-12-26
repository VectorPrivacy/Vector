### fa: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = نمای کلی
community-settings-page-relays = رله‌ها
community-settings-page-roles = نقش‌ها
community-settings-page-bans = بن‌شده‌ها
community-settings-page-audit = گزارش فعالیت‌ها

## Sections

community-settings-section-identity = آیکون و نام
    .keys = آیکون آیکون آواتار لوگو تصویر عکس نام عنوان تغییر نام icon avatar logo name rename
community-settings-section-banner = بنر
    .keys = بنر جلد سرصفحه پس‌زمینه تصویر عکس banner cover header background
community-settings-section-description = توضیحات
    .keys = توضیحات درباره معرفی خلاصه description about bio
community-settings-section-system-messages = پیام‌های سیستمی
    .keys = پیام‌های سیستمی پیوستن ترک خوش‌آمد کانال system messages join leave welcome
community-settings-section-landing-channel = کانال شروع
    .keys = کانال ورودی اولین شروع اعضای جدید قوانین خوش‌آمد تأیید کپچا landing channel rules welcome onboarding
community-settings-section-relay-list = رله‌های میزبان
    .keys = رله‌ها سرورها میزبانی شبکه نوستر relays servers hosting nostr
community-settings-section-voice-relays = رله‌های صوتی
    .keys = رله‌های صوتی تماس صدا iroh voice relays calls audio
community-settings-section-ban-list = اعضای بن‌شده
    .keys = بن بن‌شده‌ها رفع بن بلاک حذف‌شده bans banned unban blocked removed
community-settings-section-audit-list = گزارش فعالیت‌ها
    .keys = گزارش فعالیت‌ها تاریخچه تغییرات کارها چه کسی چه وقت سابقه audit log history changes actions who when record

## Checking a relay address as it's added

community-settings-relay-invalid = این آدرس رله نیست.
community-settings-relay-scheme = از wss:// استفاده کنید، یا برای آدرس .onion یا .i2p از ws://.
community-settings-relay-listed = این رله از قبل در فهرست هست.
community-settings-voice-relay-scheme = رله صوتی یک آدرس https:// است.
community-settings-voice-relays-max = { $count ->
    [one] حداکثر { $count } رله صوتی.
   *[other] حداکثر { $count } رله صوتی.
}

## Overview

community-settings-new = جدید
community-settings-add-banner = افزودن بنر
community-settings-no-banner = بدون بنر
community-settings-change-icon = تغییر آیکون
community-settings-change-banner = تغییر بنر
community-settings-remove = حذف
community-settings-remove-banner = حذف بنر
community-settings-name = نام انجمن
community-settings-icon-hint = آیکون در نوار انجمن‌ها و کنار هر دعوت دیده می‌شود. تصویر مربعی بهتر جا می‌افتد.
community-settings-description-hint = این انجمن درباره چیست
community-settings-system-messages = پیام‌های ورود و خروج
community-settings-system-messages-hint = در کانال خصوصی، فقط اعضایی که آن را می‌خوانند این پیام‌ها را می‌بینند.
community-settings-landing = اعضای جدید از کجا شروع کنند
community-settings-landing-hint = بعد از پیوستن اول این باز می‌شود، تا وقتی کانال دیگری را باز کنند.
community-settings-landing-first = اولین کانالی که می‌توانند بخوانند
community-settings-system-messages-off = خاموش

## Relays

community-settings-auth-tip = AUTH یعنی چه
community-settings-add = افزودن
community-settings-no-relays = برای این انجمن رله‌ای ثبت نشده است.
community-settings-iroh-relays = با رله‌های عمومی iroh کار می‌کند که n0 می‌گرداندشان.
community-settings-learn-more = بیشتر بدانید
community-settings-relays-lede = همه پیام‌ها، کانال‌ها و فهرست اعضای این انجمن روی این رله‌ها هستند، با رمزگذاری سرتاسری.
community-settings-relays-hint = قبل از این که کسی به رله جدید برود، آن رله بررسی می‌شود و کل تاریخچه انجمن رویش کپی می‌شود. رله‌های قدیمی هم به اعضا می‌گویند همه کجا رفته‌اند.
community-settings-relay-auth = AUTH
community-settings-voice-relays-lede = کانال‌های صوتی از این رله‌ها رد می‌شوند، با رمزگذاری سرتاسری. هر رله می‌بیند که تماس‌گیرنده‌ها از کجا وصل شده‌اند.

## Bans

community-settings-no-matches = چیزی پیدا نشد.
community-settings-no-bans = هیچ‌کس در این انجمن بن نیست.
community-settings-select-all = انتخاب همه ({ $count })
community-settings-deselect-all = برداشتن انتخاب همه ({ $count })
community-settings-select-matches = انتخاب نتایج ({ $count })
community-settings-deselect-matches = برداشتن انتخاب نتایج ({ $count })
community-settings-bans-lede = عضو بن‌شده هیچ جای این انجمن نمی‌تواند حرف بزند و تا وقتی بن هست نمی‌تواند برگردد.
community-settings-bans-count = { $count } از { $max }
community-settings-unban-all = لغو بن همه
community-settings-unban = لغو بن { $count } نفر
community-settings-unbanning = در حال لغو بن { $count } نفر...
community-settings-selected = { $count ->
    [one] { $count } عضو انتخاب شد
   *[other] { $count } عضو انتخاب شدند
}
community-settings-clear = پاک کردن

## Audit Log

community-settings-audit-reading = در حال خواندن تاریخچه این انجمن…
community-settings-audit-empty = هنوز اینجا اتفاقی نیفتاده.
community-settings-show-more = بیشتر
community-settings-audit-compacted = بخشی از تاریخچه مال قبل از تعویض کلیدهایی است که این دستگاه آن موقع حضور نداشته، و خوانده نمی‌شود.
community-settings-sync-report = گزارش همگام‌سازی
community-settings-refresh = تازه‌سازی
community-settings-audit-lede = همه تغییرات این انجمن، با امضای کسی که انجامش داده.

## The save bar

community-settings-saving-progress = در حال ذخیره { $percent }٪
community-settings-saving = در حال ذخیره...
community-settings-save-before-closing = قبل از بستن، تغییرات را ذخیره یا بازنشانی کنید
community-settings-unsaved = تغییرات ذخیره نشده‌اند
community-settings-reset = بازنشانی
community-settings-save = ذخیره تغییرات

community-settings-unnamed = انجمن

## Sync Report

community-settings-report-reading = در حال خواندن تنظیمات انجمن…
community-settings-report-flagged = ارزش نگاه کردن دارد
community-settings-report-full = گزارش کامل
community-settings-report-lede = این دستگاه انجمن را چطور می‌خواند. فقط نسخه‌ها و شناسه‌های کوتاه است و می‌شود با خیال راحت برای کسی فرستاد.
community-settings-report-close = بستن
community-settings-report-copy = کپی گزارش

## Leaving or deleting a community

community-settings-not-deleted = حذف نشد
community-settings-not-deleted-text = اسم یکی نبود، پس چیزی عوض نشد.
community-settings-delete-failed = حذف نشد
community-settings-leave-failed = خارج نشدید

## Relays

community-settings-auth-title = این رله از AUTH استفاده می‌کند
community-settings-auth-text = رله‌های AUTH از هر برنامه می‌خواهند با کلید Nostr وارد شود. Vector با حساب شما وارد می‌شود، پس رله هر بار که وصل می‌شوید می‌تواند npub شما را به این انجمن ربط بدهد. بدون AUTH، رله انجمن را فقط از پشت کلیدهای ناشناس Concord می‌بیند.

    برای اتصال سریع‌تر و حریم خصوصی بیشتر، از رله‌های بدون AUTH استفاده کنید.
community-settings-relays-max = حداکثر { $max } رله.
community-settings-relays-checking = در حال بررسی رله‌های جدید
community-settings-relay-refused = این رله نمی‌تواند میزبان انجمن باشد
community-settings-relay-cant-hold = { $relay } نمی‌تواند این انجمن را نگه دارد.
community-settings-move-title = قبل از جابه‌جایی انجمن
community-settings-move-text = { $cautions }<br><br>باز هم جابه‌جا شود؟
community-settings-move-anyway = جابه‌جا کن
community-settings-moving = در حال رفتن به رله‌های جدید
community-settings-moved = همه همراه انجمن به رله‌های جدید می‌روند
community-settings-moved-gaps = جابه‌جا شد، با چند جاافتادگی
community-settings-unban-failed = لغو بن انجام نشد
community-settings-report-copied = گزارش همگام‌سازی کپی شد
community-settings-report-unread = گزارش خوانده نشد.
community-settings-audit-unread = گزارش حسابرسی خوانده نشد.

## What could go wrong moving to these relays.

community-settings-caution-throttled = { $relays } جلوی چند پیام آزمایشی پشت سر هم را گرفت. انجمنی که روی چنین رله‌ای باشد، وقتی شلوغ شود ممکن است پیام‌هایش جا بیفتد و همگام نماند.
community-settings-caution-tor = { $count ->
    [one] { $relays } فقط با Tor در دسترس است. اعضایی که Vector را روی حالت معمولی یا I2P دارند به آن نمی‌رسند.
   *[other] { $relays } فقط با Tor در دسترس‌اند. اعضایی که Vector را روی حالت معمولی یا I2P دارند به آن‌ها نمی‌رسند.
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } فقط با Tor در دسترس است. اعضایی که Vector را روی حالت معمولی یا I2P دارند به آن نمی‌رسند و چون رله دیگری نمی‌ماند، این انجمن را از دست می‌دهند.
   *[other] { $relays } فقط با Tor در دسترس‌اند. اعضایی که Vector را روی حالت معمولی یا I2P دارند به آن‌ها نمی‌رسند و چون رله دیگری نمی‌ماند، این انجمن را از دست می‌دهند.
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } فقط با I2P در دسترس است. اعضایی که Vector را روی حالت معمولی یا Tor دارند به آن نمی‌رسند.
   *[other] { $relays } فقط با I2P در دسترس‌اند. اعضایی که Vector را روی حالت معمولی یا Tor دارند به آن‌ها نمی‌رسند.
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } فقط با I2P در دسترس است. اعضایی که Vector را روی حالت معمولی یا Tor دارند به آن نمی‌رسند و چون رله دیگری نمی‌ماند، این انجمن را از دست می‌دهند.
   *[other] { $relays } فقط با I2P در دسترس‌اند. اعضایی که Vector را روی حالت معمولی یا Tor دارند به آن‌ها نمی‌رسند و چون رله دیگری نمی‌ماند، این انجمن را از دست می‌دهند.
}

## Changing a community's icon or banner

community-art-upload-stopped = آپلود قطع شد
community-art-icon-failed = آیکون عوض نشد
community-art-pick-icon = انتخاب آیکون انجمن
community-art-pick-image = انتخاب تصویر
community-art-unreadable = این تصویر خوانده نشد
