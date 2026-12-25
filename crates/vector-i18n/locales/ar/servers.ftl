### ar: machine-drafted, awaiting review by native speakers.

server-notice-offline = لم يستطع Vector الوصول إلى هذا الخادم مؤخرًا. ستُرفع الملفات إلى خادم آخر حتى يعود.
server-notice-maxed = استهلكت أحد حدودك على هذا الخادم. ستُرفع الملفات إلى خادم آخر حتى يتجدد.
server-notice-no-access = لا يقبل هذا الخادم رفع الملفات من حسابك.
server-notice-disabled = معطّل، ولن تُرفع الملفات إلى هنا.
server-remove = إزالة
server-add-failed = تعذّرت إضافة الخادم
server-disable = تعطيل
server-enable = تفعيل
server-latency = زمن الاستجابة
server-upload = سرعة الرفع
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
server-resets = يتجدد عند 00:00 UTC
server-caps-title = ما عرفناه عنه
server-caps-blurb = لا يوضّح هذا الخادم ما يقبله، لذا يتعلّم Vector كلما أرسلت: أكبر ملف قبله من كل نوع، والأنواع التي رفضها. ثم يختار الخادم الأنسب لكل ملف تلقائيًا.
server-caps-loading = جارٍ التحميل…
server-caps-error = تعذّر معرفة ما يقبله الخادم.
server-caps-none = لا معلومات بعد. يتعلّم Vector ما يقبله كل خادم من أنواع الملفات وأحجامها كلما أرسلت ملفات.
server-caps-accepts = يقبل
server-caps-limited = بحد للحجم
server-caps-rejects = يرفض
server-cap-encrypted = مشفّر
    .tip = جُرّب بملفات محادثات مشفّرة
server-cap-public = عام
    .tip = جُرّب بملفات عامة (الصورة الشخصية والغلاف وغيرهما)
server-cap-max = الحد الأقصى { $size }
server-cap-rejects-from = يرفض { $size } فأكثر

server-exists = الخادم موجود بالفعل
server-not-found = لم يُعثر على الخادم
server-is-default = هذا خادم افتراضي، ولا يمكن إضافته كخادم مخصص
