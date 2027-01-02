### ar: machine-drafted, awaiting review by native speakers.

day-today = اليوم
day-yesterday = أمس

typing-dm = جارٍ الكتابة...

typing-group = { $count ->
    [1] { $first } يكتب...
    [2] { $first } و{ $second } يكتبان...
    [3] { $first } و{ $second } و{ $third } يكتبون...
   *[other] عدة أشخاص يكتبون...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> يكتب
    [2] <b>{ $first }</b> و<b>{ $second }</b> يكتبان
    [3] <b>{ $first }</b> و<b>{ $second }</b> و<b>{ $third }</b> يكتبون
    [zero] لا أحد يكتب
    [one] شخص واحد يكتب
    [two] شخصان يكتبان
    [few] { $count } أشخاص يكتبون
    [many] { $count } شخصًا يكتبون
   *[other] { $count } شخص يكتبون
}
doing-recording = <b>{ $name }</b> يسجّل رسالة صوتية
doing-recording-short = <b>{ $name }</b> يسجّل
doing-sending-file = <b>{ $name }</b> يرسل ملفًا
doing-sending-image = <b>{ $name }</b> يرسل صورة
doing-sending-video = <b>{ $name }</b> يرسل فيديو
doing-sending-audio = <b>{ $name }</b> يرسل ملفًا صوتيًا
doing-sending-voice = <b>{ $name }</b> يرسل رسالة صوتية
doing-and-others = { $said }، { $count ->
    [zero] ولا أحد آخر يكتب
    [one] وشخص آخر يكتب
    [two] وشخصان آخران يكتبان
    [few] و{ $count } أشخاص آخرين يكتبون
    [many] و{ $count } شخصًا آخر يكتبون
   *[other] و{ $count } شخص آخر يكتبون
}
doing-as-yapping = <b>{ $name }</b> يثرثر
doing-as-scribing = <b>{ $name }</b> يخطّ بقلمه
doing-as-pondering = <b>{ $name }</b> يتأمّل
doing-as-waffling = <b>{ $name }</b> يلفّ ويدور
doing-as-spilling-tea = <b>{ $name }</b> يفضح المستور
doing-as-ranting = <b>{ $name }</b> يفشّ غليله
doing-as-cooking = <b>{ $name }</b> يطبخ شيئًا
doing-as-scheming = <b>{ $name }</b> يحيك مؤامرة
doing-as-strongly-debating = <b>{ $name }</b> يجادل بحرارة
doing-as-daydreaming = <b>{ $name }</b> سرحان في الخيال
doing-as-overthinking = <b>{ $name }</b> غارق في التفكير
doing-as-typing-with-paws = <b>{ $name }</b> يكتب بمخالبه
doing-words-typing = يكتب
doing-words-yapping = يثرثر
doing-words-scribing = يخطّ بقلمه
doing-words-pondering = يتأمّل
doing-words-waffling = يلفّ ويدور
doing-words-spilling-tea = يفضح المستور
doing-words-ranting = يفشّ غليله
doing-words-cooking = يطبخ شيئًا
doing-words-scheming = يحيك مؤامرة
doing-words-strongly-debating = يجادل بحرارة
doing-words-daydreaming = سرحان في الخيال
doing-words-overthinking = غارق في التفكير
doing-words-typing-with-paws = يكتب بمخالبه
doing-own-hint = يدبّر للانتقام
doing-preview-recording = يسجّل رسالة صوتية...
doing-preview-file = يرسل ملفًا...
doing-preview-image = يرسل صورة...
doing-preview-video = يرسل فيديو...
doing-preview-audio = يرسل ملفًا صوتيًا...
doing-preview-voice = يرسل رسالة صوتية...

hidden-blocked = رسالة محجوبة
hidden-unauthorized = ليس لديه إذن بالنشر
hidden-no-send = نُشرت حيث لا يُسمح له بالإرسال
hidden-timed-out = أُرسلت أثناء التقييد المؤقت
hidden-blocked-run = { $count ->
    [zero] لا رسائل محجوبة
    [one] رسالة محجوبة واحدة
    [two] رسالتان محجوبتان
    [few] { $count } رسائل محجوبة
    [many] { $count } رسالة محجوبة
   *[other] { $count } رسالة محجوبة
}
hidden-hide = { $what } · إخفاء

system-left = غادر <b>{ $name }</b>
system-joined = انضم <b>{ $name }</b>
system-joined-via = انضم <b>{ $name }</b> عبر { $link }
system-removed = تمت إزالة <b>{ $name }</b>
system-wallpaper-changed = { $count ->
    [zero] غيّر <b>{ $name }</b> الخلفية { $count } مرة
    [one] غيّر <b>{ $name }</b> الخلفية
    [two] غيّر <b>{ $name }</b> الخلفية مرتين
    [few] غيّر <b>{ $name }</b> الخلفية { $count } مرات
    [many] غيّر <b>{ $name }</b> الخلفية { $count } مرة
   *[other] غيّر <b>{ $name }</b> الخلفية { $count } مرة
}
system-wallpaper-removed = { $count ->
    [zero] أزال <b>{ $name }</b> الخلفية { $count } مرة
    [one] أزال <b>{ $name }</b> الخلفية
    [two] أزال <b>{ $name }</b> الخلفية مرتين
    [few] أزال <b>{ $name }</b> الخلفية { $count } مرات
    [many] أزال <b>{ $name }</b> الخلفية { $count } مرة
   *[other] أزال <b>{ $name }</b> الخلفية { $count } مرة
}
system-pins-modified = { $count ->
    [zero] عدّل <b>{ $name }</b> المثبّتات { $count } مرة
    [one] عدّل <b>{ $name }</b> المثبّتات
    [two] عدّل <b>{ $name }</b> المثبّتات مرتين
    [few] عدّل <b>{ $name }</b> المثبّتات { $count } مرات
    [many] عدّل <b>{ $name }</b> المثبّتات { $count } مرة
   *[other] عدّل <b>{ $name }</b> المثبّتات { $count } مرة
}
system-hide-title = { $count ->
    [one] إخفاء رسالة النظام هذه؟
    [two] إخفاء رسالتي النظام هاتين؟
    [few] إخفاء { $count } رسائل نظام؟
    [many] إخفاء { $count } رسالة نظام؟
   *[other] إخفاء { $count } رسالة نظام؟
}
system-hide-text = { $count ->
    [one] ستختفي رسالة النظام هذه نهائيًا لدى كل من في المجتمع. لا يمكن التراجع عن هذا.
    [two] ستختفي رسالتا النظام هاتان نهائيًا لدى كل من في المجتمع. لا يمكن التراجع عن هذا.
   *[other] ستختفي رسائل النظام هذه نهائيًا لدى كل من في المجتمع. لا يمكن التراجع عن هذا.
}
system-timer-set = ضبط <b>{ $name }</b> مؤقّت الحذف الذاتي على { $duration }
system-timer-off = أوقف <b>{ $name }</b> مؤقّت الحذف الذاتي
system-via-tip = رابط الدعوة الذي أنشأه { $name }

compose-lock-blocked = ألغِ الحظر لإرسال الرسائل
compose-lock-dissolved = تم حلّ هذا المجتمع.
compose-lock-no-permission = لا يمكنك إرسال الرسائل في هذه القناة
compose-lock-key-pending = مفتاح النشر هنا في طريقه إليك
compose-lock-timed-out = لا يمكنك الكتابة مؤقتًا حتى { $until }

chat-end-blocked = محظور: لن تصلك رسائل جديدة منه
chat-end-dissolved = حلّ المالك هذا المجتمع.
chat-end-dissolved-named = حلّ المالك { $name }.

wallpaper-remove-title = إزالة الخلفية؟
wallpaper-remove-text = ستُزال الخلفية ويعود المظهر الافتراضي. سيظهر هذا التغيير لدى الطرف الآخر وعلى أجهزتك الأخرى.
wallpaper-uploading = جارٍ الرفع…
wallpaper-uploading-percent = جارٍ الرفع… { $percent }%

block-user-title = حظر المستخدم
block-user-text = هل تريد حظر هذا المستخدم؟ لن تصلك رسائل خاصة منه بعد الآن.

chat-notify-failed = إعدادات الإشعارات
chat-mute-failed = كتم

unread-jump-syncing = جارٍ المزامنة…
unread-jump-syncing-percent = جارٍ المزامنة… { $percent }%
unread-jump-unreachable = تعذّر الوصول إلى أول رسالة غير مقروءة.

emoji-unavailable-title = الرمز التعبيري غير متاح
emoji-unavailable-text = تعذّر تحميل هذا الرمز التعبيري (ربما الخادم غير متصل، أو أُزيل الملف).
emoji-unavailable-why = تعذّر تحميل هذا الرمز التعبيري ({ $why }).

block-user-done = تم حظر المستخدم
unblock-user-done = تم إلغاء حظر المستخدم
unblock-user-title = إلغاء حظر المستخدم
unblock-user-text = هل تريد إلغاء حظر { $name }؟
request-accept-failed = تعذّر القبول
wallpaper-remove-failed = لم تتم إزالة الخلفية
self-destruct-share-failed = لم يتغيّر مؤقّت الحذف الذاتي
self-destruct-unshared = أحدث رسالة من { $name } غير مضبوطة على الحذف الذاتي. ربما لا يدعم التطبيق الآخر مشاركة المؤقّت بعد.
wallpaper-processing = جارٍ تجهيز الصورة...
wallpaper-bad-image = تعذّر استخدام هذه الصورة
wallpaper-edit-mode = وضع التعديل مفعّل
wallpaper-static-title = خلفيات ثابتة فقط
wallpaper-static-text = خلفيات Vector لا تتحرك، لذا استخدمنا اللقطة الأولى من صورتك.
wallpaper-hidden-title = خلفية المحادثة
wallpaper-hidden-text = تم تعيين خلفيتك. لتراها، فعّل <b>الإعدادات ← العرض ← خلفية المحادثة</b>.
wallpaper-not-sent = لم يتم إرسال الخلفية

chat-notes = الملاحظات
chat-notes-subtitle = ملاحظات مشفّرة لنفسك
chat-call = اتصال
chat-options = خيارات المحادثة
chat-menu-self-destruct = مؤقّت الحذف الذاتي
chat-menu-auto-translate = ترجمة تلقائية
chat-menu-edit-channel = تعديل القناة
chat-menu-wallpaper-change = تغيير الخلفية
chat-menu-wallpaper-remove = إزالة الخلفية

self-destruct-permanent = دائم
self-destruct-channel = مؤقّت القناة ({ $duration })
self-destruct-years = { $count ->
    [zero] { $count } سنة
    [one] سنة واحدة
    [two] سنتان
    [few] { $count } سنوات
    [many] { $count } سنة
   *[other] { $count } سنة
}
self-destruct-weeks = { $count ->
    [zero] { $count } أسبوع
    [one] أسبوع واحد
    [two] أسبوعان
    [few] { $count } أسابيع
    [many] { $count } أسبوعًا
   *[other] { $count } أسبوع
}
self-destruct-days = { $count ->
    [zero] { $count } يوم
    [one] يوم واحد
    [two] يومان
    [few] { $count } أيام
    [many] { $count } يومًا
   *[other] { $count } يوم
}
self-destruct-hours = { $count ->
    [zero] { $count } ساعة
    [one] ساعة واحدة
    [two] ساعتان
    [few] { $count } ساعات
    [many] { $count } ساعة
   *[other] { $count } ساعة
}
self-destruct-minutes = { $count ->
    [zero] { $count } دقيقة
    [one] دقيقة واحدة
    [two] دقيقتان
    [few] { $count } دقائق
    [many] { $count } دقيقة
   *[other] { $count } دقيقة
}
self-destruct-seconds = { $count ->
    [zero] { $count } ثانية
    [one] ثانية واحدة
    [two] ثانيتان
    [few] { $count } ثوانٍ
    [many] { $count } ثانية
   *[other] { $count } ثانية
}

chat-timeline = الرسائل
day-divider = <b>{ $day }</b>، { $time }
history-loading = جارٍ تحميل الرسائل الأقدم…
history-failed = تعذّر تحميل الرسائل الأقدم
history-retry = إعادة المحاولة
chat-unread-divider = جديد
chat-start-channel-title = مرحبًا بك في #{ $name }
chat-start-channel = هنا تبدأ القناة.
chat-start-channel-alone = هنا تبدأ القناة، ألقِ التحية! 👋
chat-start-limited = هنا يبدأ سجلّك.
chat-start-notes = هنا تبدأ ملاحظاتك.
chat-start-dm = هنا تبدأ محادثتكما.
unread-jump-lots = رسائل كثيرة غير مقروءة: هل تريد متابعة التحميل؟
unread-jump-count = +{ NUMBER($count) } رسالة جديدة

request-title = طلب مراسلة
request-load-pictures = اقبل لتحميل الوسائط والملف الشخصي
request-load = اقبل لتحميل الوسائط
request-block = حظر
request-accept = قبول
emoji-why-cancelled = تم الإلغاء
emoji-why-not-found = غير موجود
emoji-why-invalid = صورة غير صالحة
emoji-why-too-large = الصورة كبيرة جدًا
emoji-why-no-cache = لا يوجد مجلد للذاكرة المؤقتة
emoji-why-bad-url = رابط الرمز التعبيري غير صالح
emoji-why-integrity = الصورة تالفة أو تم العبث بها
wallpaper-blur = تمويه
wallpaper-brightness = السطوع

react-by-1 = تفاعل { $a }
react-by-2 = تفاعل { $a } و{ $b }
react-by-3 = تفاعل { $a } و{ $b } و{ $c }
react-by-more = { $count ->
    [zero] تفاعل { $a } و{ $b } و{ $c }
    [one] تفاعل { $a } و{ $b } و{ $c } وشخص آخر
    [two] تفاعل { $a } و{ $b } و{ $c } وشخصان آخران
    [few] تفاعل { $a } و{ $b } و{ $c } و{ $count } أشخاص آخرين
    [many] تفاعل { $a } و{ $b } و{ $c } و{ $count } شخصًا آخر
   *[other] تفاعل { $a } و{ $b } و{ $c } و{ $count } شخص آخر
}
react-details = انقر بزر الماوس الأيمن للتفاصيل

jump-present = الانتقال إلى الأحدث
jump-new = { $count ->
    [zero] لا رسائل جديدة
    [one] رسالة جديدة واحدة
    [two] رسالتان جديدتان
    [few] { $count } رسائل جديدة
    [many] { $count } رسالة جديدة
   *[other] { $count } رسالة جديدة
}
jump-new-many = +99 رسالة جديدة
share-choose-chat = اختر محادثة لإعادة التوجيه إليها
