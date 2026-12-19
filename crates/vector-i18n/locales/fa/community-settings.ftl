### fa: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = نمای کلی
community-settings-page-relays = رله‌ها
community-settings-page-roles = نقش‌ها
community-settings-page-bans = مسدودشدگان
community-settings-page-audit = گزارش حسابرسی

## Sections

community-settings-section-identity = نماد و نام
    .keys = نماد آیکون آواتار لوگو تصویر عکس نام عنوان تغییر نام icon avatar logo name rename
community-settings-section-banner = بنر
    .keys = بنر جلد سرصفحه پس‌زمینه تصویر عکس banner cover header background
community-settings-section-description = توضیحات
    .keys = توضیحات درباره معرفی خلاصه description about bio
community-settings-section-system-messages = پیام‌های سیستمی
    .keys = پیام‌های سیستمی پیوستن ترک خوش‌آمد کانال system messages join leave welcome
community-settings-section-landing-channel = کانال ورودی
    .keys = کانال ورودی اولین شروع اعضای جدید قوانین خوش‌آمد تأیید کپچا landing channel rules welcome onboarding
community-settings-section-relay-list = رله‌های میزبان
    .keys = رله‌ها سرورها میزبانی شبکه نوستر relays servers hosting nostr
community-settings-section-voice-relays = رله‌های صوتی
    .keys = رله‌های صوتی تماس صدا iroh voice relays calls audio
community-settings-section-ban-list = اعضای مسدودشده
    .keys = مسدود مسدودشدگان رفع مسدودیت بلاک حذف‌شده bans banned unban blocked removed
community-settings-section-audit-list = گزارش حسابرسی
    .keys = حسابرسی گزارش تاریخچه تغییرات اقدامات چه کسی چه زمانی سابقه audit log history changes actions

## Checking a relay address as it's added

community-settings-relay-invalid = این نشانی رله نیست.
community-settings-relay-scheme = از wss:// استفاده کنید، یا برای نشانی .onion یا .i2p از ws://.
community-settings-relay-listed = این رله از قبل در فهرست است.
community-settings-voice-relay-scheme = رله صوتی یک نشانی https:// است.
community-settings-voice-relays-max = { $count ->
    [one] حداکثر { $count } رله صوتی.
   *[other] حداکثر { $count } رله صوتی.
}

## Overview

community-settings-new = جدید
community-settings-add-banner = افزودن بنر
community-settings-no-banner = بدون بنر
community-settings-change-icon = تغییر نماد
community-settings-change-banner = تغییر بنر
community-settings-remove = حذف
community-settings-remove-banner = حذف بنر
community-settings-name = نام انجمن
community-settings-icon-hint = نماد روی نوار انجمن‌ها و کنار هر دعوت‌نامه نشان داده می‌شود. تصاویر مربع بهتر برش می‌خورند.
community-settings-description-hint = این انجمن درباره چیست
community-settings-system-messages = پیام‌های پیوستن و ترک
community-settings-system-messages-hint = در کانال خصوصی فقط اعضایی که می‌توانند آن را بخوانند این پیام‌ها را می‌بینند.
community-settings-landing = جایی که اعضای جدید شروع می‌کنند
community-settings-landing-hint = پس از پیوستن ابتدا همین باز می‌شود، تا زمانی که کانال دیگری انتخاب کنند.
community-settings-landing-first = اولین کانالی که می‌توانند بخوانند
community-settings-system-messages-off = خاموش

## Relays

community-settings-auth-tip = AUTH یعنی چه
community-settings-add = افزودن
community-settings-no-relays = هیچ رله‌ای برای این انجمن ثبت نشده است.
community-settings-iroh-relays = استفاده از رله‌های عمومی iroh که n0 اداره می‌کند.
community-settings-learn-more = بیشتر بدانید
community-settings-relays-lede = همه پیام‌ها، کانال‌ها و فهرست اعضای این انجمن روی این رله‌ها قرار دارند، با رمزگذاری سرتاسری.
community-settings-relays-hint = رله جدید پیش از اینکه کسی به آن منتقل شود بررسی می‌شود و کل تاریخچه این انجمن به آن داده می‌شود، و رله‌های قدیمی به اعضا می‌گویند همه به کجا رفته‌اند.
community-settings-relay-auth = AUTH
community-settings-voice-relays-lede = کانال‌های صوتی از طریق این رله‌ها وصل می‌شوند، با رمزگذاری سرتاسری. هر رله می‌بیند تماس‌گیرندگان از کجا وصل می‌شوند.

## Bans

community-settings-no-matches = موردی پیدا نشد.
community-settings-no-bans = هیچ‌کس از این انجمن مسدود نشده است.
community-settings-select-all = انتخاب همه ({ $count })
community-settings-deselect-all = لغو انتخاب همه ({ $count })
community-settings-select-matches = انتخاب نتایج ({ $count })
community-settings-deselect-matches = لغو انتخاب نتایج ({ $count })
community-settings-bans-lede = عضو مسدودشده در همه جای این انجمن ساکت می‌شود و تا زمانی که رفع مسدودیت نشود نمی‌تواند دوباره بپیوندد.
community-settings-bans-count = { $count } از { $max }
community-settings-unban-all = رفع مسدودیت همه
community-settings-unban = رفع مسدودیت { $count }
community-settings-unbanning = در حال رفع مسدودیت { $count }...
community-settings-selected = { $count ->
    [one] { $count } عضو انتخاب شد
   *[other] { $count } عضو انتخاب شدند
}
community-settings-clear = پاک کردن

## Audit Log

community-settings-audit-reading = در حال خواندن تاریخچه این انجمن…
community-settings-audit-empty = هنوز اینجا اتفاقی نیفتاده است.
community-settings-show-more = نمایش بیشتر
community-settings-audit-compacted = بخشی از تاریخچه پیش از یک چرخش کلید که این دستگاه در آن حضور نداشت قابل بازخوانی نیست.
community-settings-sync-report = گزارش همگام‌سازی
community-settings-refresh = تازه‌سازی
community-settings-audit-lede = هر تغییر در این انجمن، با امضای کسی که آن را انجام داده.

## The save bar

community-settings-saving-progress = در حال ذخیره { $percent }٪
community-settings-saving = در حال ذخیره...
community-settings-save-before-closing = پیش از بستن، تغییرات را ذخیره یا بازنشانی کنید
community-settings-unsaved = تغییرات ذخیره‌نشده دارید
community-settings-reset = بازنشانی
community-settings-save = ذخیره تغییرات

community-settings-unnamed = انجمن

## Sync Report

community-settings-report-reading = در حال خواندن صفحه کنترل…
community-settings-report-flagged = قابل بررسی
community-settings-report-full = گزارش کامل
community-settings-report-lede = این دستگاه انجمن را چگونه می‌خواند. فقط نسخه‌ها و شناسه‌های کوتاه، امن برای اشتراک‌گذاری.
community-settings-report-close = بستن
community-settings-report-copy = کپی گزارش

## Leaving or deleting a community

community-settings-not-deleted = حذف نشد
community-settings-not-deleted-text = نام مطابقت نداشت، پس چیزی تغییر نکرد.
community-settings-delete-failed = حذف ناموفق بود
community-settings-leave-failed = ترک ناموفق بود

## Relays

community-settings-auth-title = این رله از AUTH استفاده می‌کند
community-settings-auth-text = رله‌های AUTH از هر برنامه می‌خواهند با کلید Nostr خود وارد شود. Vector به‌جای شما وارد می‌شود، پس رله می‌تواند هر بار که وصل می‌شوید npub شما را به این انجمن مرتبط کند. بدون AUTH، رله این انجمن را فقط از طریق کلیدهای ناشناس Concord می‌بیند.

    برای اتصال سریع‌تر و حریم خصوصی بیشتر، از رله‌های بدون AUTH استفاده کنید.
community-settings-relays-max = حداکثر { $max } رله.
community-settings-relays-checking = در حال بررسی رله‌های جدید
community-settings-relay-refused = این رله نمی‌تواند میزبان انجمن باشد
community-settings-relay-cant-hold = { $relay } نمی‌تواند این انجمن را نگه دارد.
community-settings-move-title = پیش از انتقال این انجمن
community-settings-move-text = { $cautions }<br><br>با این حال منتقل شود؟
community-settings-move-anyway = با این حال منتقل کن
community-settings-moving = در حال انتقال به رله‌های جدید
community-settings-moved = همه انجمن را به رله‌های جدیدش دنبال می‌کنند
community-settings-moved-gaps = منتقل شد، با چند شکاف
community-settings-unban-failed = رفع مسدودیت ناموفق بود
community-settings-report-copied = گزارش همگام‌سازی کپی شد
community-settings-report-unread = گزارش خوانده نشد.
community-settings-audit-unread = گزارش حسابرسی خوانده نشد.

## What could go wrong moving to these relays.

community-settings-caution-throttled = { $relays } یک رگبار کوتاه از رویدادهای آزمایشی را کند کرد. انجمنی که روی رله دارای محدودیت نرخ باشد ممکن است هنگام شلوغی پست‌ها را از دست بدهد و از همگام‌سازی خارج شود.
community-settings-caution-tor = { $count ->
    [one] { $relays } فقط از طریق Tor در دسترس است. اعضایی که از Vector روی حالت استاندارد یا I2P استفاده می‌کنند به آن نمی‌رسند.
   *[other] { $relays } فقط از طریق Tor در دسترس‌اند. اعضایی که از Vector روی حالت استاندارد یا I2P استفاده می‌کنند به آن‌ها نمی‌رسند.
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } فقط از طریق Tor در دسترس است. اعضایی که از Vector روی حالت استاندارد یا I2P استفاده می‌کنند به آن نمی‌رسند و چون رله دیگری نمی‌ماند، این انجمن را از دست می‌دهند.
   *[other] { $relays } فقط از طریق Tor در دسترس‌اند. اعضایی که از Vector روی حالت استاندارد یا I2P استفاده می‌کنند به آن‌ها نمی‌رسند و چون رله دیگری نمی‌ماند، این انجمن را از دست می‌دهند.
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } فقط از طریق I2P در دسترس است. اعضایی که از Vector روی حالت استاندارد یا Tor استفاده می‌کنند به آن نمی‌رسند.
   *[other] { $relays } فقط از طریق I2P در دسترس‌اند. اعضایی که از Vector روی حالت استاندارد یا Tor استفاده می‌کنند به آن‌ها نمی‌رسند.
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } فقط از طریق I2P در دسترس است. اعضایی که از Vector روی حالت استاندارد یا Tor استفاده می‌کنند به آن نمی‌رسند و چون رله دیگری نمی‌ماند، این انجمن را از دست می‌دهند.
   *[other] { $relays } فقط از طریق I2P در دسترس‌اند. اعضایی که از Vector روی حالت استاندارد یا Tor استفاده می‌کنند به آن‌ها نمی‌رسند و چون رله دیگری نمی‌ماند، این انجمن را از دست می‌دهند.
}

## Changing a community's icon or banner

community-art-upload-stopped = بارگذاری متوقف شد
community-art-icon-failed = به‌روزرسانی نماد ممکن نشد
community-art-pick-icon = انتخاب نماد انجمن
community-art-pick-image = انتخاب تصویر
community-art-unreadable = این تصویر خوانده نشد
