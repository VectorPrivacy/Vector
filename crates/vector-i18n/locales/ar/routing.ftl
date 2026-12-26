### ar: machine-drafted, awaiting review by native speakers.

routing-standard = عادي
routing-in-use = قيد الاستخدام
routing-choose = اختر كيف يتصل Vector.
routing-missing = لا تدعم هذه النسخة { $network }.
routing-direct-note = يتصل مباشرة بالمرحّلات والخوادم.
routing-connected = متصل.
routing-bootstrapping-at = جارٍ البدء { $percent }%…
routing-bootstrapping = جارٍ البدء…
routing-failed = تعذّر البدء.
routing-starting = جارٍ البدء…
routing-connected-inside = متصل داخل I2P فقط.
routing-finding-router = جارٍ البحث عن موجّهك…
routing-building-tunnels = جارٍ إنشاء الأنفاق…
routing-not-in-use = غير مستخدم.
routing-held-call = أنهِ المكالمة لتغيير الشبكات.
routing-held-tor = انتظر حتى ينتهي Tor من الاتصال.
routing-retrying-in = إعادة المحاولة بعد { $seconds } ث.
routing-retry-now = أعد المحاولة الآن
routing-retry = أعد المحاولة
routing-choose-title = اختر شبكة
routing-tor-title = توجيه الاتصال عبر Tor
routing-direct-title = اتصال مباشر
routing-route-through = توجيه الاتصال عبر { $network }
routing-spoken-connected = { $network } متصل.
routing-spoken-failed = تعذّر تشغيل { $network }.
routing-spoken-connecting = { $network } قيد الاتصال.
routing-visit-tor = زيارة torproject.org
routing-use = استخدام { $network }

## Tor

routing-tor-external = استخدام Tor المشغّل على الجهاز
routing-save = حفظ
routing-find = بحث
routing-port = المنفذ
routing-found-tor-browser = عُثر على متصفح Tor على المنفذ { $port }.
routing-found-tor = عُثر على Tor على المنفذ { $port }.
routing-no-tor = لم يُعثر على Tor. افتح متصفح Tor أو شغّل tor.
routing-bridges = استخدام الجسور
routing-multi-circuit = مسارات متعددة
routing-bridges-none = لم تُضف جسور.
routing-bridges-count = { $count ->
    [zero] لم تُضف جسور
    [one] أُضيف جسر واحد
    [two] أُضيف جسران
    [few] أُضيفت { $count } جسور
    [many] أُضيف { $count } جسرًا
   *[other] أُضيف { $count } جسر
}
routing-obfs4-missing = تحتاج جسور obfs4 إلى تثبيت obfs4proxy. لن يمكن الحفظ حتى يتوفر.
routing-bridges-hint = جسر واحد في كل سطر. يُنصح بـ obfs4 لأنه يتجاوز الفحص العميق للاتصال (DPI). وللجسور الخاصة يمكنك أيضًا استخدام صيغة IP:port العادية مع البصمة.
routing-bridges-get = احصل على جسور من bridges.torproject.org.
routing-apply-reconnect = تطبيق وإعادة الاتصال
routing-circuit-new-tip = إنشاء مسار جديد
routing-circuit-new = جديد
routing-circuits = المسارات
routing-circuit-active = المسار الحالي
routing-circuits-external = Tor المشغّل على جهازك هو من ينشئ المسارات. زر «جديد» يعطي كل خادم مسارًا جديدًا.
routing-circuits-active = { $count ->
    [zero] لا مسارات نشطة
    [one] مسار نشط
    [two] مساران نشطان
    [few] مسارات نشطة
    [many] مسارًا نشطًا
   *[other] مسار نشط
}
routing-circuits-across = { $hosts ->
    [zero] ولا يوجد اتصال بأي خادم.
    [one] إلى خادم واحد. تجد مساره في معلوماته.
    [two] إلى خادمين. تجد مسار كل منهما في معلوماته.
    [few] إلى { $hosts } مرحّلات وخوادم. تجد مسار كل منها في معلوماته.
    [many] إلى { $hosts } مرحّلًا وخادمًا. تجد مسار كل منها في معلوماته.
   *[other] إلى { $hosts } مرحّل وخادم. تجد مسار كل منها في معلوماته.
}
routing-circuit-building = جارٍ إنشاء المسار…
routing-circuit-failed = فشل: { $error }
routing-circuit-none = لا يوجد مسار نشط.
routing-hop-guard = الدخول
routing-hop-middle = الوسط
routing-hop-exit = الخروج
routing-hop-onion = Onion
routing-hop-rendezvous = نقطة اللقاء
routing-hop-bridge = { $position } · جسر

## I2P

routing-connection = الاتصال
routing-test = اختبار
routing-router = الموجّه
routing-signs-in-as = يسجّل الدخول باسم { $user }.
routing-remove = إزالة
routing-sam-password = كلمة مرور SAM
routing-username = اسم المستخدم
routing-password = كلمة المرور
routing-add-sam-password = إضافة كلمة مرور SAM
routing-address = العنوان
routing-address-account = مرحّلاتك
routing-address-shared = الخوادم الأخرى
routing-new-address = عنوان جديد
routing-renew = تجديد
routing-i2p-only = I2P فقط
routing-stranded = لا يوجد أي من مرحّلاتك على I2P.
routing-open-network = الشبكة المفتوحة
routing-only-note = الاتصال بخوادم I2P وعناوين I2P التي أضفتها فقط.
routing-outproxies = وكلاء الخروج
routing-reset = إعادة تعيين
routing-move-up = نقل لأعلى
routing-move-down = نقل لأسفل
routing-stale = آخر حالة معروفة. I2P غير متصل.
routing-on = مفعّل
routing-off = معطّل
routing-name = الاسم
routing-add-outproxy = إضافة وكيل خروج
routing-outproxies-max = الحد الأقصى لوكلاء الخروج: { $count }.
routing-foot = يعمل مع i2pd أو Java I2P عند تفعيل SAM.
routing-health-untried = لم يُجرَّب
routing-health-resting = متوقف مؤقتًا { $minutes } د
routing-health-failing = لا يعمل
routing-health-ok = سليم
routing-health-ok-except = سليم، عدا المنفذ { $ports }
routing-health-refuses = يرفض المنفذ { $ports }
routing-health-unreached = لم يُتصل به بعد

## Notices

routing-notice-router-unreachable = موجّه I2P لا يردّ.
routing-notice-sam-refused = هذا المنفذ ليس موجّه I2P.
routing-notice-sam-too-old = موجّه I2P أقدم من أن يعمل مع Vector.
routing-notice-sam-auth-required = موجّه I2P يطلب كلمة مرور.
routing-notice-sam-auth-failed = رفض موجّه I2P كلمة المرور.
routing-notice-session-failed = تعذّر على موجّه I2P فتح جلسة.
routing-notice-session-lost = جارٍ إعادة الاتصال بـ I2P.
routing-notice-tor-failed = تعذّر على Tor الاتصال.
routing-notice-not-starting = تعذّر بدء { $network }.
routing-notice-unnamed-not-starting = تعذّر بدء الشبكة.
routing-notice-stranded = وضع I2P فقط مفعّل، وليس أي من مرحّلاتك على I2P.
routing-notice-no-outproxy = لا يوجد وكيل خروج متاح حاليًا.

## Popups, toasts and notes

routing-new-address-toast = يستخدم Vector الآن عنوان I2P جديدًا.
routing-port-auto = تلقائي
routing-i2p-only-ask = تفعيل وضع I2P فقط؟
routing-i2p-only-ask-text = ليس أي من مرحّلاتك على I2P. هل تريد تفعيل وضع I2P فقط رغم ذلك؟
routing-i2p-only-ask-confirm = تفعيل
routing-outproxy-remove-ask = إزالة { $name }؟
routing-outproxy-remove-text = سيتوقف Vector عن استخدام وكيل الخروج هذا.
routing-outproxies-reset-ask = استخدام وكلاء الخروج المدمجين؟
routing-outproxies-reset-own = سيُزال وكلاء الخروج الذين أضفتهم.
routing-outproxies-reset-order = سيعود الترتيب الأصلي.
routing-address-copied = تم نسخ العنوان
routing-no-router = لم يردّ أي موجّه I2P على المنفذ { $port }.
routing-switch-i2p-ask = الانتقال إلى I2P؟
routing-switch-i2p-text = { $reason } هل تريد الانتقال رغم ذلك؟
routing-switch = الانتقال
routing-keep-realtime-ask = هل تريد إبقاء التطبيق المصغّر مفتوحًا؟
routing-keep-realtime-text = يتصل مباشرة، خارج { $network }.
routing-keep-realtime-end = أغلقه ليبقى كل شيء على { $network }.
routing-keep = إبقاء
routing-end = إنهاء
routing-bridges-add-apply = أضف الجسور، ثم اضغط «تطبيق وإعادة الاتصال».
routing-bridges-add-save = أضف الجسور، ثم اضغط «حفظ».
routing-bridges-enabling = جارٍ تفعيل الجسور وإعادة الاتصال…
routing-bridges-disabling = جارٍ تعطيل الجسور وإعادة الاتصال…
routing-bridges-applying = جارٍ التطبيق وإعادة الاتصال…
routing-bridges-saving = جارٍ الحفظ…
routing-bridges-enabled = فُعّلت الجسور، وعاد Tor إلى الاتصال.
routing-bridges-disabled = عُطّلت الجسور، وعاد Tor إلى الاتصال مباشرة.
routing-bridges-on = الجسور مفعّلة. سيتصل Tor عبرها.
routing-bridges-off = الجسور معطّلة. سيتصل Tor مباشرة.
routing-bridges-saved = حُفظت الجسور. سيستخدمها Tor.
routing-bridges-applied = طُبّقت الجسور، وعاد Tor إلى الاتصال.
routing-port-range = أدخل منفذًا من 1 إلى 65535.

## Why a network change was refused

routing-pref-not-loaded = لم يُحمَّل إعداد الشبكة بعد.
routing-change-before-login = لا يمكن تغيير الشبكة هنا إلا قبل تسجيل الدخول.
routing-finish-signer = أكمل الاتصال بتطبيق التوقيع أو ألغه أولًا.
routing-end-call = أنهِ المكالمة لتغيير الشبكات.
routing-save-failed = تعذّر حفظ اختيار الشبكة. سيبقى ساريًا حتى تعيد تشغيل Vector.
routing-alias-needs-network = استخدم Tor أو I2P للتحقق من هذا العنوان.
routing-alias-own-relays = لا يبحث Vector عن هذه العناوين إلا لمرحّلاتك أنت.
routing-tor-before-login = لا يمكن تفعيل Tor أو إيقافه هنا إلا قبل تسجيل الدخول.
routing-circuit-timeout = استغرق إنشاء المسار وقتًا طويلًا (20 ثانية)
