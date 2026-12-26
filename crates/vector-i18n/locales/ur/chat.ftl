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
hidden-unauthorized = بغیر اجازت لکھنے والا
hidden-no-send = ایسی جگہ بھیجا جہاں انہیں اجازت نہیں
hidden-timed-out = ٹائم آؤٹ کے دوران بھیجا گیا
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
   *[other] <b>{ $name }</b> نے { $count } بار وال پیپر بدلا
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> نے وال پیپر ہٹایا
   *[other] <b>{ $name }</b> نے { $count } بار وال پیپر ہٹایا
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> نے پن بدلے
   *[other] <b>{ $name }</b> نے { $count } بار پن بدلے
}
system-hide-title = { $count ->
    [one] یہ سسٹم پیغام چھپائیں؟
   *[other] یہ { $count } سسٹم پیغامات چھپائیں؟
}
system-hide-text = { $count ->
    [one] یہ سسٹم پیغام کمیونٹی میں سب کے لیے ہمیشہ کے لیے چھپ جائے گا۔ یہ واپس نہیں ہو سکتا۔
   *[other] یہ سسٹم پیغامات کمیونٹی میں سب کے لیے ہمیشہ کے لیے چھپ جائیں گے۔ یہ واپس نہیں ہو سکتا۔
}
system-timer-set = <b>{ $name }</b> نے خودکار ڈیلیٹ ٹائمر { $duration } پر رکھا
system-timer-off = <b>{ $name }</b> نے خودکار ڈیلیٹ ٹائمر بند کر دیا
system-via-tip = { $name } کا دعوتی لنک

compose-lock-blocked = پیغام بھیجنے کے لیے بلاک ہٹائیں
compose-lock-dissolved = یہ کمیونٹی ختم کر دی گئی ہے۔
compose-lock-no-permission = آپ اس چینل میں پیغام نہیں بھیج سکتے
compose-lock-key-pending = یہاں لکھنے کی کلید ابھی پہنچ رہی ہے
compose-lock-timed-out = آپ { $until } تک ٹائم آؤٹ پر ہیں

chat-end-blocked = بلاک ہے: ان کے نئے پیغامات آپ کو نہیں ملیں گے
chat-end-dissolved = یہ کمیونٹی مالک نے ختم کر دی۔
chat-end-dissolved-named = { $name } کو مالک نے ختم کر دیا۔

wallpaper-remove-title = وال پیپر ہٹائیں؟
wallpaper-remove-text = وال پیپر ہٹ جائے گا اور عام تھیم واپس آ جائے گی۔ یہ تبدیلی سامنے والے کو بھی نظر آئے گی اور آپ کی دوسری ڈیوائسز پر بھی۔
wallpaper-uploading = اپ لوڈ ہو رہا ہے…
wallpaper-uploading-percent = اپ لوڈ ہو رہا ہے… { $percent }%

block-user-title = صارف کو بلاک کریں
block-user-text = کیا آپ واقعی اس صارف کو بلاک کرنا چاہتے ہیں؟ ان کے ڈائریکٹ میسجز آپ کو نہیں ملیں گے۔

chat-notify-failed = اطلاعات کی ترتیبات
chat-mute-failed = میوٹ کریں

unread-jump-syncing = سنک ہو رہا ہے…
unread-jump-syncing-percent = سنک ہو رہا ہے… { $percent }%
unread-jump-unreachable = پہلا نہ پڑھا پیغام نہیں مل سکا۔

emoji-unavailable-title = ایموجی دستیاب نہیں
emoji-unavailable-text = یہ ایموجی لوڈ نہیں ہو سکا (شاید سرور بند ہے یا فائل ہٹا دی گئی ہے)۔
emoji-unavailable-why = یہ ایموجی لوڈ نہیں ہو سکا ({ $why })۔

block-user-done = صارف بلاک ہو گیا
unblock-user-done = صارف کا بلاک ہٹ گیا
unblock-user-title = صارف کا بلاک ہٹائیں
unblock-user-text = کیا آپ واقعی { $name } کا بلاک ہٹانا چاہتے ہیں؟
request-accept-failed = قبول نہیں ہو سکا
wallpaper-remove-failed = وال پیپر نہیں ہٹا
self-destruct-share-failed = خودکار ڈیلیٹ ٹائمر نہیں بدلا
self-destruct-unshared = { $name } کے تازہ پیغام پر ٹائمر نہیں لگا۔ شاید ان کی ایپ میں یہ ٹائمر ابھی نہیں ہے۔
wallpaper-processing = تصویر تیار ہو رہی ہے...
wallpaper-bad-image = یہ تصویر استعمال نہیں ہو سکی
wallpaper-edit-mode = آپ ترمیم کر رہے ہیں
wallpaper-static-title = صرف ساکن وال پیپر
wallpaper-static-text = Vector کے وال پیپر حرکت نہیں کرتے، اس لیے ہم نے آپ کی تصویر کا پہلا فریم لے لیا ہے۔
wallpaper-hidden-title = چیٹ وال پیپر
wallpaper-hidden-text = وال پیپر لگ گیا۔ اسے دیکھنے کے لیے <b>ترتیبات ← ڈسپلے ← چیٹ وال پیپر</b> آن کریں۔
wallpaper-not-sent = وال پیپر نہیں بھیجا گیا

chat-notes = نوٹس
chat-notes-subtitle = خود کے لیے انکرپٹڈ نوٹس
chat-call = کال
chat-options = چیٹ کے اختیارات
chat-menu-self-destruct = خودکار ڈیلیٹ ٹائمر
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
chat-unread-divider = نئے
chat-start-channel-title = #{ $name } میں خوش آمدید
chat-start-channel = یہ چینل یہاں سے شروع ہوتا ہے۔
chat-start-channel-alone = چینل یہیں سے شروع ہوتا ہے، سلام دعا کریں! 👋
chat-start-limited = آپ کے پیغامات یہاں سے شروع ہوتے ہیں۔
chat-start-notes = آپ کے نوٹس یہاں سے شروع ہوتے ہیں۔
chat-start-dm = آپ کی گفتگو یہاں سے شروع ہوتی ہے۔
unread-jump-lots = نہ پڑھے پیغامات بہت زیادہ ہیں۔ اور لوڈ کریں؟
unread-jump-count = { NUMBER($count) }+ نئے پیغامات

request-title = پیغام کی درخواست
request-load-pictures = میڈیا اور پروفائل دیکھنے کے لیے قبول کریں
request-load = میڈیا دیکھنے کے لیے قبول کریں
request-block = بلاک کریں
request-accept = قبول کریں
emoji-why-cancelled = منسوخ ہو گیا
emoji-why-not-found = نہیں ملا
emoji-why-invalid = تصویر نہیں کھل سکی
emoji-why-too-large = تصویر بہت بڑی ہے
emoji-why-no-cache = کیش فولڈر نہیں ملا
emoji-why-bad-url = ایموجی کا پتہ غلط ہے
emoji-why-integrity = تصویر خراب ہے
wallpaper-blur = دھندلا پن
wallpaper-brightness = روشنی

react-by-1 = { $a } نے ری ایکشن دیا
react-by-2 = { $a } اور { $b } نے ری ایکشن دیا
react-by-3 = { $a }، { $b } اور { $c } نے ری ایکشن دیا
react-by-more = { $count ->
    [one] { $a }، { $b }، { $c } اور { $count } اور نے ری ایکشن دیا
   *[other] { $a }، { $b }، { $c } اور مزید { $count } نے ری ایکشن دیا
}
react-details = تفصیل کے لیے رائٹ کلک کریں

jump-present = تازہ پیغامات پر جائیں
jump-new = { $count ->
    [one] { $count } نیا پیغام
   *[other] { $count } نئے پیغامات
}
jump-new-many = 99+ نئے پیغامات
share-choose-chat = کس چیٹ میں فارورڈ کرنا ہے؟
