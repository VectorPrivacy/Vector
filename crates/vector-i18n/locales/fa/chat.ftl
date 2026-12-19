### fa: machine-drafted, awaiting review by native speakers.

day-today = امروز
day-yesterday = دیروز

typing-dm = در حال نوشتن...

typing-group = { $count ->
    [1] { $first } در حال نوشتن است...
    [2] { $first } و { $second } در حال نوشتن هستند...
    [3] { $first }، { $second } و { $third } در حال نوشتن هستند...
   *[other] چند نفر در حال نوشتن هستند...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> در حال نوشتن است
    [2] <b>{ $first }</b> و <b>{ $second }</b> در حال نوشتن هستند
    [3] <b>{ $first }</b>، <b>{ $second }</b> و <b>{ $third }</b> در حال نوشتن هستند
   *[other] چند نفر در حال نوشتن هستند
}

hidden-blocked = پیام فرد بلاک‌شده
hidden-unauthorized = فرستنده فاقد مجوز
hidden-no-send = ارسال‌شده از جایی که اجازه ارسال نداشته
hidden-timed-out = ارسال‌شده در زمان محدودیت موقت
hidden-blocked-run = { $count ->
    [one] { $count } پیام بلاک‌شده
   *[other] { $count } پیام بلاک‌شده
}
hidden-hide = { $what } · پنهان کردن

system-left = <b>{ $name }</b> خارج شد
system-joined = <b>{ $name }</b> پیوست
system-joined-via = <b>{ $name }</b> از طریق { $link } پیوست
system-removed = <b>{ $name }</b> حذف شد
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> تصویر زمینه را تغییر داد
   *[other] <b>{ $name }</b> تصویر زمینه را { $count } بار تغییر داد
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> تصویر زمینه را حذف کرد
   *[other] <b>{ $name }</b> تصویر زمینه را { $count } بار حذف کرد
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> سنجاق‌ها را ویرایش کرد
   *[other] <b>{ $name }</b> سنجاق‌ها را { $count } بار ویرایش کرد
}
system-timer-set = <b>{ $name }</b> تایمر خودتخریبی را روی { $duration } تنظیم کرد
system-timer-off = <b>{ $name }</b> تایمر خودتخریبی را خاموش کرد
system-via-tip = پیوند دعوت { $name }

compose-lock-blocked = برای ارسال پیام، بلاک را بردارید
compose-lock-dissolved = این انجمن منحل شده است.
compose-lock-no-permission = شما اجازه ارسال پیام در این کانال را ندارید
compose-lock-key-pending = کلید ارسال شما در اینجا در راه است
compose-lock-timed-out = تا { $until } در محدودیت موقت هستید

chat-end-blocked = بلاک‌شده: پیام جدیدی از او دریافت نخواهید کرد
chat-end-dissolved = این انجمن توسط مالک منحل شد.
chat-end-dissolved-named = { $name } توسط مالک منحل شد.

wallpaper-remove-title = تصویر زمینه حذف شود؟
wallpaper-remove-text = تصویر زمینه حذف می‌شود و به زمینه پیش‌فرض بازمی‌گردد. این تغییر با مخاطب شما و دستگاه‌های دیگرتان همگام می‌شود.
wallpaper-uploading = در حال بارگذاری…
wallpaper-uploading-percent = در حال بارگذاری… { $percent }٪

block-user-title = بلاک کردن کاربر
block-user-text = آیا مطمئن هستید که می‌خواهید این کاربر را بلاک کنید؟ دیگر پیام مستقیمی از او دریافت نخواهید کرد.

chat-notify-failed = تنظیمات اعلان
chat-mute-failed = بی‌صدا

unread-jump-syncing = در حال همگام‌سازی…
unread-jump-syncing-percent = در حال همگام‌سازی… { $percent }٪
unread-jump-unreachable = دسترسی به اولین پیام نخوانده ممکن نشد.

emoji-unavailable-title = ایموجی در دسترس نیست
emoji-unavailable-text = بارگذاری این ایموجی ممکن نشد (ممکن است میزبان آفلاین باشد یا فایل حذف شده باشد).
emoji-unavailable-why = بارگذاری این ایموجی ممکن نشد ({ $why }).

block-user-done = کاربر بلاک شد
unblock-user-done = بلاک کاربر برداشته شد
unblock-user-title = برداشتن بلاک کاربر
unblock-user-text = آیا مطمئن هستید که می‌خواهید بلاک { $name } را بردارید؟
request-accept-failed = پذیرفتن ناموفق بود
wallpaper-remove-failed = تصویر زمینه حذف نشد
wallpaper-processing = در حال پردازش تصویر...
wallpaper-bad-image = استفاده از این تصویر ممکن نشد
wallpaper-edit-mode = حالت ویرایش فعال است.
wallpaper-static-title = فقط تصویر زمینه ثابت
wallpaper-static-text = تصویر زمینه Vector متحرک نمی‌شود. اولین فریم تصویر شما به‌جای آن استفاده شد.
wallpaper-hidden-title = تصویر زمینه پس‌زمینه
wallpaper-hidden-text = تصویر زمینه شما تنظیم شده است. برای دیدن آن، <b>تنظیمات ← نمایش ← تصویر زمینه پس‌زمینه</b> را فعال کنید.
wallpaper-not-sent = تصویر زمینه ارسال نشد

chat-notes = یادداشت‌ها
chat-notes-subtitle = یادداشت‌های رمزگذاری‌شده برای خود
chat-call = تماس
chat-options = گزینه‌های گفتگو
chat-menu-self-destruct = تایمر خودتخریبی
chat-menu-auto-translate = ترجمه خودکار
chat-menu-edit-channel = ویرایش کانال
chat-menu-wallpaper-change = تغییر تصویر زمینه
chat-menu-wallpaper-remove = حذف تصویر زمینه

self-destruct-permanent = دائمی
self-destruct-channel = تایمر کانال ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } سال
   *[other] { $count } سال
}
self-destruct-weeks = { $count ->
    [one] { $count } هفته
   *[other] { $count } هفته
}
self-destruct-days = { $count ->
    [one] { $count } روز
   *[other] { $count } روز
}
self-destruct-hours = { $count ->
    [one] { $count } ساعت
   *[other] { $count } ساعت
}
self-destruct-minutes = { $count ->
    [one] { $count } دقیقه
   *[other] { $count } دقیقه
}
self-destruct-seconds = { $count ->
    [one] { $count } ثانیه
   *[other] { $count } ثانیه
}

chat-timeline = پیام‌ها
day-divider = <b>{ $day }</b>، { $time }
history-loading = در حال بارگذاری پیام‌های قدیمی‌تر…
history-failed = بارگذاری پیام‌های قدیمی‌تر ممکن نشد
history-retry = تلاش مجدد
chat-unread-divider = جدید
chat-start-channel-title = به #{ $name } خوش آمدید
chat-start-channel = اینجا آغاز کانال است.
chat-start-channel-alone = اینجا آغاز کانال است، سلام کنید! 👋
chat-start-limited = اینجا آغاز تاریخچه شماست.
chat-start-notes = اینجا آغاز یادداشت‌های شماست.
chat-start-dm = اینجا آغاز گفتگوی شماست.
unread-jump-lots = تاریخچه نخوانده زیادی هست: بارگذاری ادامه یابد؟
unread-jump-count = +{ NUMBER($count) } پیام جدید

request-title = درخواست پیام
request-load-pictures = برای بارگذاری رسانه و نمایه بپذیرید
request-load = برای بارگذاری رسانه بپذیرید
request-block = بلاک کردن
request-accept = پذیرفتن
emoji-why-cancelled = لغو شد
emoji-why-not-found = پیدا نشد
emoji-why-invalid = تصویر نامعتبر
emoji-why-too-large = تصویر بیش از حد بزرگ است
emoji-why-no-cache = پوشه حافظه نهان وجود ندارد
emoji-why-bad-url = نشانی ایموجی نامعتبر است
emoji-why-integrity = تصویر در بررسی یکپارچگی ناموفق بود
wallpaper-blur = محو
wallpaper-brightness = روشنایی

react-by-1 = واکنش از { $a }
react-by-2 = واکنش از { $a } و { $b }
react-by-3 = واکنش از { $a }، { $b } و { $c }
react-by-more = { $count ->
    [one] واکنش از { $a }، { $b }، { $c } و { $count } نفر دیگر
   *[other] واکنش از { $a }، { $b }، { $c } و { $count } نفر دیگر
}
react-details = برای جزئیات راست‌کلیک کنید

jump-present = رفتن به آخرین پیام
jump-new = { $count ->
    [one] { $count } پیام جدید
   *[other] { $count } پیام جدید
}
jump-new-many = +۹۹ پیام جدید
share-choose-chat = گفتگویی را برای ارسال انتخاب کنید
