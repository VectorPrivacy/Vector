### ur: machine-drafted, awaiting review by native speakers.

day-today = آج
day-yesterday = کل

typing-dm = لکھ رہے ہیں...

typing-group = { $count ->
    [1] { $first } لکھ رہے ہیں...
    [2] { $first } اور { $second } لکھ رہے ہیں...
    [3] { $first }، { $second } اور { $third } لکھ رہے ہیں...
   *[other] کئی لوگ لکھ رہے ہیں...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> لکھ رہے ہیں
    [2] <b>{ $first }</b> اور <b>{ $second }</b> لکھ رہے ہیں
    [3] <b>{ $first }</b>، <b>{ $second }</b> اور <b>{ $third }</b> لکھ رہے ہیں
   *[other] کئی لوگ لکھ رہے ہیں
}

hidden-blocked = بلاک شدہ پیغام
hidden-unauthorized = غیر مجاز پوسٹ کرنے والا
hidden-no-send = ایسی جگہ پوسٹ کیا جہاں وہ بھیج نہیں سکتے
hidden-timed-out = عارضی پابندی کے دوران بھیجا گیا
hidden-blocked-run = { $count ->
    [one] { $count } بلاک شدہ پیغام
   *[other] { $count } بلاک شدہ پیغامات
}
hidden-hide = { $what } · چھپائیں

system-left = <b>{ $name }</b> چلے گئے
system-joined = <b>{ $name }</b> شامل ہو گئے
system-joined-via = <b>{ $name }</b> { $link } کے ذریعے شامل ہوئے
system-removed = <b>{ $name }</b> کو ہٹا دیا گیا
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> نے وال پیپر بدلا
   *[other] <b>{ $name }</b> نے وال پیپر { $count } بار بدلا
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> نے وال پیپر ہٹایا
   *[other] <b>{ $name }</b> نے وال پیپر { $count } بار ہٹایا
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> نے پن میں ترمیم کی
   *[other] <b>{ $name }</b> نے پن میں { $count } بار ترمیم کی
}
system-timer-set = <b>{ $name }</b> نے خود بخود حذف ٹائمر { $duration } پر مقرر کیا
system-timer-off = <b>{ $name }</b> نے خود بخود حذف ٹائمر بند کر دیا
system-via-tip = { $name } کا دعوتی لنک

compose-lock-blocked = پیغام بھیجنے کے لیے بلاک ہٹائیں
compose-lock-dissolved = یہ کمیونٹی ختم کر دی گئی ہے۔
compose-lock-no-permission = آپ اس چینل میں پیغام نہیں بھیج سکتے
compose-lock-key-pending = یہاں پوسٹ کرنے کی آپ کی کلید آنے والی ہے
compose-lock-timed-out = آپ پر { $until } تک عارضی پابندی ہے

chat-end-blocked = بلاک شدہ: آپ کو ان کے نئے پیغامات موصول نہیں ہوں گے
chat-end-dissolved = یہ کمیونٹی مالک نے ختم کر دی۔
chat-end-dissolved-named = { $name } کو مالک نے ختم کر دیا۔

wallpaper-remove-title = وال پیپر ہٹائیں؟
wallpaper-remove-text = اس سے وال پیپر ہٹ جائے گا اور ڈیفالٹ تھیم بحال ہو جائے گی۔ یہ تبدیلی آپ کے رابطے اور آپ کے دوسرے آلات پر بھی مطابقت پذیر ہوتی ہے۔
wallpaper-uploading = اپ لوڈ ہو رہا ہے…
wallpaper-uploading-percent = اپ لوڈ ہو رہا ہے… { $percent }%

block-user-title = صارف کو بلاک کریں
block-user-text = کیا آپ واقعی اس صارف کو بلاک کرنا چاہتے ہیں؟ آپ کو ان کی طرف سے براہِ راست پیغامات موصول نہیں ہوں گے۔

chat-notify-failed = اطلاعات کی ترتیبات
chat-mute-failed = خاموش

unread-jump-syncing = ہم وقت سازی ہو رہی ہے…
unread-jump-syncing-percent = ہم وقت سازی ہو رہی ہے… { $percent }%
unread-jump-unreachable = پہلے نہ پڑھے پیغام تک رسائی نہیں ہو سکی۔

emoji-unavailable-title = ایموجی دستیاب نہیں
emoji-unavailable-text = یہ ایموجی لوڈ نہیں ہو سکا (ہو سکتا ہے میزبان آف لائن ہو، یا فائل ہٹا دی گئی ہو)۔
emoji-unavailable-why = یہ ایموجی لوڈ نہیں ہو سکا ({ $why })۔

block-user-done = صارف بلاک ہو گیا
unblock-user-done = صارف کا بلاک ہٹ گیا
unblock-user-title = صارف کا بلاک ہٹائیں
unblock-user-text = کیا آپ واقعی { $name } کا بلاک ہٹانا چاہتے ہیں؟
request-accept-failed = قبول کرنے میں ناکامی
wallpaper-remove-failed = وال پیپر نہیں ہٹا
wallpaper-processing = تصویر پر کارروائی ہو رہی ہے...
wallpaper-bad-image = وہ تصویر استعمال نہیں ہو سکی
wallpaper-edit-mode = ترمیمی موڈ فعال ہے۔
wallpaper-static-title = صرف ساکن وال پیپر
wallpaper-static-text = Vector کے وال پیپر حرکت نہیں کرتے۔ ہم نے آپ کی تصویر کا پہلا فریم استعمال کر لیا ہے۔
wallpaper-hidden-title = پس منظر کا وال پیپر
wallpaper-hidden-text = آپ کا وال پیپر لگ چکا ہے۔ اسے دیکھنے کے لیے <b>ترتیبات ← ڈسپلے ← پس منظر کا وال پیپر</b> فعال کریں۔
wallpaper-not-sent = وال پیپر نہیں بھیجا گیا

chat-notes = نوٹس
chat-notes-subtitle = خود کے لیے خفیہ نوٹس
chat-call = کال
chat-options = چیٹ کے اختیارات
chat-menu-self-destruct = خود بخود حذف ٹائمر
chat-menu-auto-translate = خودکار ترجمہ
chat-menu-edit-channel = چینل میں ترمیم کریں
chat-menu-wallpaper-change = وال پیپر بدلیں
chat-menu-wallpaper-remove = وال پیپر ہٹائیں

self-destruct-permanent = مستقل
self-destruct-channel = چینل ٹائمر ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } سال
   *[other] { $count } سال
}
self-destruct-weeks = { $count ->
    [one] { $count } ہفتہ
   *[other] { $count } ہفتے
}
self-destruct-days = { $count ->
    [one] { $count } دن
   *[other] { $count } دن
}
self-destruct-hours = { $count ->
    [one] { $count } گھنٹہ
   *[other] { $count } گھنٹے
}
self-destruct-minutes = { $count ->
    [one] { $count } منٹ
   *[other] { $count } منٹ
}
self-destruct-seconds = { $count ->
    [one] { $count } سیکنڈ
   *[other] { $count } سیکنڈ
}

chat-timeline = پیغامات
day-divider = <b>{ $day }</b>، { $time }
history-loading = پرانے پیغامات لوڈ ہو رہے ہیں…
history-failed = پرانے پیغامات لوڈ نہیں ہو سکے
history-retry = دوبارہ کوشش کریں
chat-unread-divider = نیا
chat-start-channel-title = #{ $name } میں خوش آمدید
chat-start-channel = یہ چینل کی ابتدا ہے۔
chat-start-channel-alone = یہ چینل کی بالکل ابتدا ہے، سلام کہیں! 👋
chat-start-limited = یہ آپ کی تاریخ کی ابتدا ہے۔
chat-start-notes = یہ آپ کے نوٹس کی ابتدا ہے۔
chat-start-dm = یہ آپ کی گفتگو کی ابتدا ہے۔
unread-jump-lots = بہت سی نہ پڑھی تاریخ ہے: لوڈ کرتے رہیں؟
unread-jump-count = { NUMBER($count) }+ نئے پیغامات

request-title = پیغام کی درخواست
request-load-pictures = میڈیا اور پروفائل لوڈ کرنے کے لیے قبول کریں
request-load = میڈیا لوڈ کرنے کے لیے قبول کریں
request-block = بلاک کریں
request-accept = قبول کریں
emoji-why-cancelled = منسوخ ہو گیا
emoji-why-not-found = نہیں ملا
emoji-why-invalid = غلط تصویر
emoji-why-too-large = تصویر بہت بڑی ہے
emoji-why-no-cache = کیش ڈائریکٹری موجود نہیں
emoji-why-bad-url = ایموجی کا غلط URL
emoji-why-integrity = تصویر سالمیت کی جانچ میں ناکام رہی
wallpaper-blur = دھندلاہٹ
wallpaper-brightness = روشنی

react-by-1 = { $a } نے ردِعمل دیا
react-by-2 = { $a } اور { $b } نے ردِعمل دیا
react-by-3 = { $a }، { $b } اور { $c } نے ردِعمل دیا
react-by-more = { $count ->
    [one] { $a }، { $b }، { $c } اور { $count } دوسرے نے ردِعمل دیا
   *[other] { $a }، { $b }، { $c } اور { $count } دوسروں نے ردِعمل دیا
}
react-details = تفصیل کے لیے رائٹ کلک کریں

jump-present = تازہ ترین پر جائیں
jump-new = { $count ->
    [one] { $count } نیا پیغام
   *[other] { $count } نئے پیغامات
}
jump-new-many = 99+ نئے پیغامات
share-choose-chat = آگے بھیجنے کے لیے چیٹ منتخب کریں
