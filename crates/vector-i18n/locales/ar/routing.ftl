### ar: machine-drafted, awaiting review by native speakers.

routing-standard = عادي
routing-in-use = قيد الاستخدام
routing-choose = اختر كيف يتصل Vector.
routing-missing = لا يتضمن هذا الإصدار { $network }.
routing-direct-note = يتصل مباشرة بالمرحّلات والخوادم.
routing-connected = متصل.
routing-bootstrapping-at = جارٍ التهيئة { $percent }%…
routing-bootstrapping = جارٍ التهيئة…
routing-failed = تعذّر البدء.
routing-starting = جارٍ البدء…
routing-connected-inside = متصل داخل I2P فقط.
routing-finding-router = جارٍ البحث عن موجّهك…
routing-building-tunnels = جارٍ بناء الأنفاق…
routing-not-in-use = غير مستخدم.
routing-held-call = أنهِ المكالمة لتغيير الشبكات.
routing-held-tor = انتظر حتى ينتهي Tor من الاتصال.
routing-retrying-in = إعادة المحاولة خلال { $seconds } ثانية.
routing-retry-now = أعد المحاولة الآن
routing-retry = أعد المحاولة
routing-choose-title = اختر شبكة
routing-tor-title = تمرير الحركة عبر Tor
routing-direct-title = اتصال مباشر
routing-route-through = تمرير الحركة عبر { $network }
routing-spoken-connected = { $network } متصل.
routing-spoken-failed = تعذّر بدء { $network }.
routing-spoken-connecting = { $network } قيد الاتصال.
routing-visit-tor = زيارة torproject.org
routing-use = استخدام { $network }

## Tor

routing-tor-external = استخدام Tor قيد التشغيل
routing-save = حفظ
routing-find = بحث
routing-port = المنفذ
routing-found-tor-browser = عُثر على Tor Browser على المنفذ { $port }.
routing-found-tor = عُثر على Tor على المنفذ { $port }.
routing-no-tor = لم يُعثر على Tor. افتح Tor Browser أو شغّل tor.
routing-bridges = استخدام الجسور
routing-multi-circuit = دوائر متعددة
routing-bridges-none = لا توجد جسور مضبوطة.
routing-bridges-count = { $count ->
    [zero] لا جسور مضبوطة
    [one] جسر واحد مضبوط
    [two] جسران مضبوطان
    [few] { $count } جسور مضبوطة
    [many] { $count } جسرًا مضبوطًا
   *[other] { $count } جسر مضبوط
}
routing-obfs4-missing = تحتاج جسور obfs4 إلى تثبيت obfs4proxy. سيفشل الحفظ حتى يتوفر.
routing-bridges-hint = جسر واحد في كل سطر. يُنصح بـ obfs4 (يتجاوز فحص الحزم العميق DPI). كما تعمل بصمة IP:port العادية مع الجسور الخاصة.
routing-bridges-get = احصل على جسور من bridges.torproject.org.
routing-apply-reconnect = تطبيق وإعادة الاتصال
routing-circuit-new-tip = بناء دائرة جديدة
routing-circuit-new = جديدة
routing-circuits = الدوائر
routing-circuit-active = الدائرة النشطة
routing-circuits-external = ذلك Tor هو من يبني الدوائر. تمنح "جديدة" كل خادم دائرة جديدة.
routing-circuits-active = { $count ->
    [zero] لا دوائر نشطة
    [one] دائرة نشطة
    [two] دائرتان نشطتان
    [few] دوائر نشطة
    [many] دائرة نشطة
   *[other] دائرة نشطة
}
routing-circuits-across = { $hosts ->
    [zero] عبر 0 مضيف. دائرة كل منها في معلوماتها.
    [one] عبر مضيف واحد. دائرته في معلوماته.
    [two] عبر مضيفين. دائرة كل منهما في معلوماتهما.
    [few] عبر { $hosts } من المرحّلات والخوادم. دائرة كل منها في معلوماتها.
    [many] عبر { $hosts } من المرحّلات والخوادم. دائرة كل منها في معلوماتها.
   *[other] عبر { $hosts } من المرحّلات والخوادم. دائرة كل منها في معلوماتها.
}
routing-circuit-building = جارٍ بناء الدائرة…
routing-circuit-failed = فشل: { $error }
routing-circuit-none = لا توجد دائرة نشطة.
routing-hop-guard = الحارس
routing-hop-middle = الوسيط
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
routing-only-note = خوادم I2P وعناوين I2P التي أضفتها فقط.
routing-outproxies = وسطاء الخروج
routing-reset = إعادة تعيين
routing-move-up = نقل لأعلى
routing-move-down = نقل لأسفل
routing-stale = آخر حالة معروفة. I2P غير متصل.
routing-on = مفعّل
routing-off = معطّل
routing-name = الاسم
routing-add-outproxy = إضافة وسيط خروج
routing-outproxies-max = يمكنك إضافة حتى { $count } من وسطاء الخروج.
routing-foot = يعمل مع i2pd أو Java I2P عند تفعيل SAM.
routing-health-untried = لم يُجرَّب
routing-health-resting = في راحة { $minutes } د
routing-health-failing = يفشل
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
routing-notice-tor-failed = تعذّر اتصال Tor.
routing-notice-not-starting = { $network } لا يبدأ.
routing-notice-unnamed-not-starting = الشبكة لا تبدأ.
routing-notice-stranded = وضع I2P فقط مفعّل ولا يوجد أي من مرحّلاتك على I2P.
routing-notice-no-outproxy = لا يوجد وسيط خروج متاح حاليًا.

## Popups, toasts and notes

routing-new-address-toast = يُستخدم عنوان I2P جديد.
routing-port-auto = تلقائي
routing-i2p-only-ask = تفعيل I2P فقط؟
routing-i2p-only-ask-text = لا يوجد أي من مرحّلاتك على I2P. هل تريد تفعيل I2P فقط رغم ذلك؟
routing-i2p-only-ask-confirm = تفعيل
routing-outproxy-remove-ask = إزالة { $name }؟
routing-outproxy-remove-text = سيتوقف Vector عن استخدام وسيط الخروج هذا.
routing-outproxies-reset-ask = استخدام وسطاء الخروج المدمجين؟
routing-outproxies-reset-own = تُزال وسطاء الخروج الخاصة بك.
routing-outproxies-reset-order = يعود الترتيب المدمج.
routing-address-copied = تم نسخ العنوان
routing-no-router = لم يردّ أي موجّه I2P على المنفذ { $port }.
routing-switch-i2p-ask = التحويل إلى I2P؟
routing-switch-i2p-text = { $reason } هل تريد التحويل رغم ذلك؟
routing-switch = تحويل
routing-keep-realtime-ask = الاحتفاظ بجلسة التطبيق المصغّر؟
routing-keep-realtime-text = يتصل مباشرة، خارج { $network }.
routing-keep-realtime-end = أنهِه لإبقاء كل شيء على { $network }.
routing-keep = احتفاظ
routing-end = إنهاء
routing-bridges-add-apply = أضف أسطر الجسور، ثم اضغط تطبيق.
routing-bridges-add-save = أضف أسطر الجسور، ثم اضغط حفظ.
routing-bridges-enabling = جارٍ تفعيل الجسور وإعادة الاتصال…
routing-bridges-disabling = جارٍ تعطيل الجسور وإعادة الاتصال…
routing-bridges-applying = جارٍ التطبيق وإعادة الاتصال…
routing-bridges-saving = جارٍ الحفظ…
routing-bridges-enabled = فُعّلت الجسور. أُعيد اتصال Tor.
routing-bridges-disabled = عُطّلت الجسور. أُعيد اتصال Tor مباشرة.
routing-bridges-on = الجسور مفعّلة. سيتصل Tor عبرها.
routing-bridges-off = الجسور معطّلة. سيتصل Tor مباشرة.
routing-bridges-saved = حُفظت الجسور. سيستخدمها Tor.
routing-bridges-applied = طُبّقت الجسور. أُعيد اتصال Tor.
routing-port-range = أدخل منفذًا من 1 إلى 65535.

## Why a network change was refused

routing-pref-not-loaded = لم يُحمَّل تفضيل الشبكة.
routing-change-before-login = لا يمكن تغيير الشبكة هنا إلا قبل تسجيل الدخول.
routing-finish-signer = أنهِ اتصال المُوقِّع أو ألغه أولًا.
routing-end-call = أنهِ المكالمة لتغيير الشبكات.
routing-save-failed = تعذّر حفظ اختيار الشبكة. يسري حتى إعادة تشغيل Vector.
routing-alias-needs-network = استخدم Tor أو I2P للتحقق من هذا العنوان.
routing-alias-own-relays = يبحث Vector عن هذه فقط لمرحّلاتك الخاصة.
routing-tor-before-login = لا يمكن التحويل إلى Tor هنا إلا قبل تسجيل الدخول.
routing-circuit-timeout = انتهت المهلة أثناء بناء/قراءة الدائرة (20 ثانية)
