### fa: machine-drafted, awaiting review by native speakers.

day-today = امروز
day-yesterday = دیروز

typing-dm = در حال نوشتن...

typing-group = { $count ->
    [1] { $first } دارد می‌نویسد...
    [2] { $first } و { $second } دارند می‌نویسند...
    [3] { $first }، { $second } و { $third } دارند می‌نویسند...
   *[other] چند نفر دارند می‌نویسند...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> دارد می‌نویسد
    [2] <b>{ $first }</b> و <b>{ $second }</b> دارند می‌نویسند
    [3] <b>{ $first }</b>، <b>{ $second }</b> و <b>{ $third }</b> دارند می‌نویسند
    [one] { $count } نفر دارد می‌نویسد
   *[other] { $count } نفر دارند می‌نویسند
}
doing-recording = <b>{ $name }</b> دارد پیام صوتی ضبط می‌کند
doing-recording-short = <b>{ $name }</b> دارد ضبط می‌کند
doing-sending-file = <b>{ $name }</b> دارد فایل می‌فرستد
doing-sending-image = <b>{ $name }</b> دارد عکس می‌فرستد
doing-sending-video = <b>{ $name }</b> دارد ویدیو می‌فرستد
doing-sending-audio = <b>{ $name }</b> دارد فایل صوتی می‌فرستد
doing-sending-voice = <b>{ $name }</b> دارد پیام صوتی می‌فرستد
doing-and-others = { $said }، { $count ->
    [one] { $count } نفر دیگر هم دارد می‌نویسد
   *[other] { $count } نفر دیگر هم دارند می‌نویسند
}
doing-as-yapping = <b>{ $name }</b> وراجی می‌کند
doing-as-scribing = <b>{ $name }</b> قلم می‌زند
doing-as-pondering = <b>{ $name }</b> در فکر است
doing-as-waffling = <b>{ $name }</b> آسمان‌ریسمان می‌بافد
doing-as-spilling-tea = <b>{ $name }</b> غیبت می‌کند
doing-as-ranting = <b>{ $name }</b> غر می‌زند
doing-as-cooking = <b>{ $name }</b> آشی می‌پزد
doing-as-scheming = <b>{ $name }</b> نقشه می‌کشد
doing-as-strongly-debating = <b>{ $name }</b> داغ بحث می‌کند
doing-as-daydreaming = <b>{ $name }</b> خیال‌بافی می‌کند
doing-as-overthinking = <b>{ $name }</b> زیادی فکر می‌کند
doing-as-typing-with-paws = <b>{ $name }</b> با پنجه تایپ می‌کند
doing-words-typing = می‌نویسد
doing-words-yapping = وراجی می‌کند
doing-words-scribing = قلم می‌زند
doing-words-pondering = در فکر است
doing-words-waffling = آسمان‌ریسمان می‌بافد
doing-words-spilling-tea = غیبت می‌کند
doing-words-ranting = غر می‌زند
doing-words-cooking = آشی می‌پزد
doing-words-scheming = نقشه می‌کشد
doing-words-strongly-debating = داغ بحث می‌کند
doing-words-daydreaming = خیال‌بافی می‌کند
doing-words-overthinking = زیادی فکر می‌کند
doing-words-typing-with-paws = با پنجه تایپ می‌کند
doing-own-hint = نقشه انتقام می‌کشد
doing-preview-recording = در حال ضبط پیام صوتی...
doing-preview-file = در حال فرستادن فایل...
doing-preview-image = در حال فرستادن عکس...
doing-preview-video = در حال فرستادن ویدیو...
doing-preview-audio = در حال فرستادن فایل صوتی...
doing-preview-voice = در حال فرستادن پیام صوتی...

hidden-blocked = پیام کاربر بلاک‌شده
hidden-unauthorized = بدون اجازه نوشته
hidden-no-send = جایی نوشته که اجازه نداشته
hidden-timed-out = در زمان تایم‌اوت فرستاده
hidden-blocked-run = { $count ->
    [one] { $count } پیام بلاک‌شده
   *[other] { $count } پیام بلاک‌شده
}
hidden-hide = { $what } · پنهان کردن

system-left = <b>{ $name }</b> رفت
system-joined = <b>{ $name }</b> آمد
system-joined-via = <b>{ $name }</b> با { $link } آمد
system-removed = <b>{ $name }</b> اخراج شد
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> تصویر زمینه را عوض کرد
   *[other] <b>{ $name }</b> { $count } بار تصویر زمینه را عوض کرد
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> تصویر زمینه را برداشت
   *[other] <b>{ $name }</b> { $count } بار تصویر زمینه را برداشت
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> سنجاق‌ها را تغییر داد
   *[other] <b>{ $name }</b> { $count } بار سنجاق‌ها را تغییر داد
}
system-hide-title = { $count ->
    [one] این پیام سیستم پنهان شود؟
   *[other] این { $count } پیام سیستم پنهان شوند؟
}
system-hide-text = { $count ->
    [one] این پیام سیستم برای همه اعضای انجمن و برای همیشه پنهان می‌شود. این کار برگشت ندارد.
   *[other] این پیام‌های سیستم برای همه اعضای انجمن و برای همیشه پنهان می‌شوند. این کار برگشت ندارد.
}
system-timer-set = <b>{ $name }</b> تایمر حذف خودکار را روی { $duration } گذاشت
system-timer-off = <b>{ $name }</b> تایمر حذف خودکار را خاموش کرد
system-via-tip = لینک دعوت { $name }

compose-lock-blocked = برای فرستادن پیام، از بلاک درش بیاورید
compose-lock-dissolved = این انجمن منحل شده است.
compose-lock-no-permission = نمی‌توانید در این کانال پیام بفرستید
compose-lock-key-pending = کلید نوشتن شما در اینجا در راه است
compose-lock-timed-out = تا { $until } تایم‌اوت دارید

chat-end-blocked = بلاک است: پیام جدیدی از این شخص نمی‌گیرید
chat-end-dissolved = مالک، این انجمن را منحل کرد.
chat-end-dissolved-named = مالک، { $name } را منحل کرد.

wallpaper-remove-title = تصویر زمینه حذف شود؟
wallpaper-remove-text = تصویر زمینه حذف می‌شود و پوسته پیش‌فرض برمی‌گردد. این تغییر برای مخاطبتان و بقیه دستگاه‌های خودتان هم اعمال می‌شود.
wallpaper-uploading = در حال آپلود…
wallpaper-uploading-percent = در حال آپلود… { $percent }٪

block-user-title = بلاک کردن کاربر
block-user-text = این کاربر بلاک شود؟ دیگر پیام خصوصی از او نمی‌گیرید.

chat-notify-failed = تنظیمات اعلان
chat-mute-failed = بی‌صدا

unread-jump-syncing = در حال همگام‌سازی…
unread-jump-syncing-percent = در حال همگام‌سازی… { $percent }٪
unread-jump-unreachable = اولین پیام نخوانده پیدا نشد.

emoji-unavailable-title = ایموجی در دسترس نیست
emoji-unavailable-text = این ایموجی بار نشد (شاید سرورش آفلاین باشد یا فایلش حذف شده باشد).
emoji-unavailable-why = این ایموجی بار نشد ({ $why }).

block-user-done = کاربر بلاک شد
unblock-user-done = کاربر از بلاک درآمد
unblock-user-title = لغو بلاک کاربر
unblock-user-text = { $name } از بلاک دربیاید؟
request-accept-failed = قبول نشد
wallpaper-remove-failed = تصویر زمینه حذف نشد
self-destruct-share-failed = تایمر حذف خودکار عوض نشد
self-destruct-unshared = آخرین پیام { $name } قرار نیست پاک شود. شاید برنامه‌اش هنوز این تایمر را ندارد.
wallpaper-processing = در حال پردازش تصویر...
wallpaper-bad-image = این تصویر قابل استفاده نیست
wallpaper-edit-mode = حالت ویرایش روشن است.
wallpaper-static-title = فقط تصویر ثابت
wallpaper-static-text = تصویر زمینه در Vector حرکت نمی‌کند. فریم اول تصویرتان را به‌جایش گذاشتیم.
wallpaper-hidden-title = تصویر زمینه چت
wallpaper-hidden-text = تصویر زمینه گذاشته شد. برای دیدنش، <b>تنظیمات ← نمایش ← تصویر زمینه چت</b> را روشن کنید.
wallpaper-not-sent = تصویر زمینه فرستاده نشد

chat-notes = یادداشت‌ها
chat-notes-subtitle = یادداشت‌های رمزگذاری‌شده برای خودتان
chat-call = تماس
chat-options = گزینه‌های چت
chat-menu-self-destruct = تایمر حذف خودکار
chat-menu-auto-translate = ترجمه خودکار
chat-menu-edit-channel = ویرایش کانال
chat-menu-wallpaper-change = تغییر تصویر زمینه
chat-menu-wallpaper-remove = حذف تصویر زمینه

self-destruct-permanent = همیشگی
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
history-failed = پیام‌های قدیمی‌تر بار نشدند
history-retry = دوباره
chat-unread-divider = جدید
chat-start-channel-title = به #{ $name } خوش آمدید
chat-start-channel = این کانال از اینجا شروع می‌شود.
chat-start-channel-alone = این کانال از همین‌جا شروع می‌شود، سلام کنید! 👋
chat-start-limited = پیام‌هایتان از اینجا شروع می‌شود.
chat-start-notes = یادداشت‌هایتان از اینجا شروع می‌شود.
chat-start-dm = گفتگوی شما از اینجا شروع می‌شود.
unread-jump-lots = کلی پیام نخوانده هست: باز هم بار شود؟
unread-jump-count = +{ NUMBER($count) } پیام جدید

request-title = درخواست پیام
request-load-pictures = برای دیدن عکس‌ها و پروفایل قبول کنید
request-load = برای دیدن عکس‌ها قبول کنید
request-block = بلاک
request-accept = قبول
emoji-why-cancelled = لغو شد
emoji-why-not-found = پیدا نشد
emoji-why-invalid = تصویر نامعتبر
emoji-why-too-large = تصویر بیش از حد بزرگ است
emoji-why-no-cache = پوشه کش وجود ندارد
emoji-why-bad-url = آدرس ایموجی نامعتبر است
emoji-why-integrity = تصویر سالم نرسیده است
wallpaper-blur = محو
wallpaper-brightness = روشنایی

react-by-1 = واکنش { $a }
react-by-2 = واکنش { $a } و { $b }
react-by-3 = واکنش { $a }، { $b } و { $c }
react-by-more = { $count ->
    [one] واکنش { $a }، { $b }، { $c } و { $count } نفر دیگر
   *[other] واکنش { $a }، { $b }، { $c } و { $count } نفر دیگر
}
react-details = برای جزئیات راست‌کلیک کنید

jump-present = رفتن به آخرین پیام
jump-new = { $count ->
    [one] { $count } پیام جدید
   *[other] { $count } پیام جدید
}
jump-new-many = +۹۹ پیام جدید
share-choose-chat = به کدام چت فرستاده شود؟
