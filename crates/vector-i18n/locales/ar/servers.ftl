### ar: machine-drafted, awaiting review by native speakers.

server-notice-offline = تعذّر على Vector الوصول إلى هذا الخادم مؤخرًا. تُوجَّه عمليات الرفع إلى مكان آخر حتى يردّ من جديد.
server-notice-maxed = استُنفدت حصة على هذا الخادم. تُوجَّه عمليات الرفع إلى مكان آخر حتى تتحرر.
server-notice-no-access = لن يقبل هذا الخادم عمليات رفع من حسابك.
server-notice-disabled = معطّل — لا تُوجَّه عمليات الرفع إلى هنا.
server-remove = إزالة
server-add-failed = تعذّرت إضافة الخادم
server-disable = تعطيل
server-enable = تفعيل
server-latency = زمن الاستجابة
server-upload = الرفع
server-best = الأفضل
server-unit-ms = مللي ثانية
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
    [zero] لا عمليات رفع
    [one] عملية رفع واحدة
    [two] عمليتا رفع
    [few] { $count } عمليات رفع
    [many] { $count } عملية رفع
   *[other] { $count } عملية رفع
}
server-speed-of-last = { $count ->
    [zero] سرعة عمليات الرفع الأخيرة
    [one] سرعة آخر عملية رفع
    [two] سرعة آخر عمليتي رفع
    [few] سرعة آخر { $count } عمليات رفع
    [many] سرعة آخر { $count } عملية رفع
   *[other] سرعة آخر { $count } عملية رفع
}
server-meter-of = من { $size }
server-accepts-up-to = يقبل ملفات حتى { $size }.
server-no-access = لا وصول
server-member = عضو
server-your-plan = خطتك
server-per-file = لكل ملف
server-storage = التخزين
server-files = { $count ->
    [zero] لا ملفات
    [one] ملف واحد
    [two] ملفان
    [few] { $count } ملفات
    [many] { $count } ملفًا
   *[other] { $count } ملف
}
server-today = اليوم
server-resets = يُعاد التعيين 00:00 UTC
server-caps-title = ما تعلّمناه
server-caps-blurb = لا يذكر هذا الخادم ما يقبله، لذا يتعلّم Vector أثناء إرسالك: أكبر ملف قبله من كل نوع، والأنواع التي رفضها. تُوجَّه عمليات الرفع تلقائيًا إلى الخادم الأنسب.
server-caps-loading = جارٍ التحميل…
server-caps-error = تعذّر تحميل بيانات القدرات.
server-caps-none = لا بيانات قدرات بعد. يتعلّم Vector حدود أنواع الملفات وأحجامها لكل خادم أثناء إرسالك للملفات.
server-caps-accepts = يقبل
server-caps-limited = محدود الحجم
server-caps-rejects = يرفض
server-cap-encrypted = مشفّر
    .tip = اختُبر ببيانات محادثة مشفّرة
server-cap-public = عام
    .tip = اختُبر بعمليات رفع عامة (الصورة الرمزية واللافتة وغيرها)
server-cap-max = { $size } كحد أقصى
server-cap-rejects-from = يرفض ≥ { $size }

server-exists = الخادم موجود بالفعل
server-not-found = لم يُعثر على الخادم
server-is-default = لا يمكن إضافة خادم افتراضي كخادم مخصص
