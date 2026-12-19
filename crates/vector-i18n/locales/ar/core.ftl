### ar: machine-drafted, awaiting review by native speakers.
core-upload-stalled-accepted-nothing-bytes = توقف الرفع: لم يقبل { $server } أي شيء لمدة { $seconds } ث (أُرسل { $sent } من { $total } بايت)
core-upload-stalled-received-all-bytes = توقف الرفع: استلم { $server } جميع البايتات ({ $total }) لكنه لم يردّ خلال { $seconds } ث
core-upload-request-failed = فشل طلب الرفع: { $error }
core-upload-no-upload-attempts-were = لم تُجرَ أي محاولات رفع
core-upload-accepted-upload-but-blob = قبل { $server } الرفع لكن لا يمكن استرجاع الكتلة
core-upload-no-media-server-configured = لم يتم إعداد أي خادم وسائط.
core-upload-accept-files = لا يقبل { $host } ملفات من نوع { $kind }.
core-upload-refused-files-before = سبق أن رفض { $host } ملفات بحجم { $size }.
core-upload-today-upload-allowance-used = استُنفدت حصة الرفع اليومية البالغة { $limit } على { $host } (تم رفع { $used } حتى الآن). تُعاد تهيئتها عند منتصف الليل بالتوقيت العالمي.
core-upload-today-s-upload-allowance-on-is = استُنفدت حصة الرفع اليومية على { $host }. تُعاد تهيئتها عند منتصف الليل بالتوقيت العالمي.
core-upload-storage-full-delete-some = مساحة التخزين لديك على { $host } ممتلئة ({ $used } من { $limit }). احذف بعض الملفات هناك أو استخدم خادمًا آخر.
core-upload-storage-full = مساحة التخزين لديك على { $host } ممتلئة.
core-upload-allows-files-up-account = يسمح { $host } بملفات حتى { $limit } لحسابك.
core-upload-accept-file-large = لن يقبل { $host } ملفًا بهذا الحجم.
core-upload-accept-kind-file = لا يقبل { $host } هذا النوع من الملفات.
core-upload-only-takes-uploads-from = لا يقبل { $host } الرفع إلا من حسابات Vector التي يتعرّف عليها. { $detail }
core-upload-rate-limiting-try-again = يحدّ { $host } من معدّل طلباتك؛ حاول مجددًا بعد { $seconds } ث.
core-upload-is-rate-limiting-you-try-again = يحدّ { $host } من معدّل طلباتك؛ حاول مجددًا بعد قليل.
core-upload-out-space = نفدت المساحة على { $host }.
core-upload-blocked-file = حظر { $host } هذا الملف.
core-upload-vector-checking-time-relays = يتحقق Vector من الوقت مع مرحّلاتك؛ حاول مجددًا بعد قليل.
core-upload-turn-decentralised-clock-settings = فعّل «الساعة اللامركزية» في الإعدادات، أو اضبط ساعة هذا الجهاز على التحديث التلقائي.
core-upload-rejected-upload-signature-timestamp = رفض { $host } الطابع الزمني لتوقيع الرفع — قد تكون ساعة هذا الجهاز غير صحيحة.
core-upload-rejected-upload-authorization = رفض { $host } تفويض الرفع ({ $detail }).
core-upload-hit-internal-error = واجه { $host } خطأً داخليًا.
core-upload-refused-vector-upload-signature = رفض { $host } توقيع الرفع من Vector ({ $detail }).
core-upload-having-trouble-http = يواجه { $host } مشكلة (HTTP { $status }).
core-upload-request-failed-short = فشل طلب الرفع
core-upload-cancelled = أُلغي الرفع
core-upload-stalled = توقف الرفع
core-upload-stopped-accepting-file-mid = توقف { $host } عن قبول الملف في منتصف الرفع.
core-upload-could-not-reached = تعذّر الوصول إلى { $host }.
core-upload-altered-file-instead-storing = عدّل { $host } الملف بدلًا من تخزينه.
core-upload-no-media-server-is-configured-add = لم يتم إعداد أي خادم وسائط. أضف واحدًا من الإعدادات ← الشبكة.
core-upload-no-media-server-accepted = لم يقبل أي خادم وسائط الملف:
core-upload-i2p-only-media-servers = وضع «I2P فقط» مفعّل، لذا خوادم الوسائط لديك متوقفة.
core-upload-take-uploads-from-account = لن يقبل { $host } عمليات الرفع من هذا الحساب.
core-upload-allows-files-up = يسمح { $host } بملفات حتى { $bytes }.
core-upload-invalid-server-url = عنوان الخادم غير صالح: { $error }
core-upload-clock-slow = يقول { $host } إن ساعة هذا الجهاز متأخرة بنحو { $span }. { $hint }
core-upload-clock-fast = يقول { $host } إن ساعة هذا الجهاز متقدمة بنحو { $span }. { $hint }
core-span-seconds = { $count ->
    [zero] { $count } ثانية
    [one] ثانية واحدة
    [two] ثانيتان
    [few] { $count } ثوانٍ
    [many] { $count } ثانية
   *[other] { $count } ثانية
}
core-span-minutes = { $count ->
    [zero] { $count } دقيقة
    [one] دقيقة واحدة
    [two] دقيقتان
    [few] { $count } دقائق
    [many] { $count } دقيقة
   *[other] { $count } دقيقة
}
core-span-hours = { $count ->
    [zero] { $count } ساعة
    [one] ساعة واحدة
    [two] ساعتان
    [few] { $count } ساعات
    [many] { $count } ساعة
   *[other] { $count } ساعة
}
core-span-days = { $count ->
    [zero] { $count } يوم
    [one] يوم واحد
    [two] يومان
    [few] { $count } أيام
    [many] { $count } يومًا
   *[other] { $count } يوم
}
core-media-server-url-cannot-empty = لا يمكن ترك العنوان فارغًا
core-media-server-url-must-use-https = يجب أن يبدأ العنوان بـ https:// أو http://
core-media-server-url-must-include-host = يجب أن يتضمن العنوان اسم مضيف
core-media-server-invalid-url = عنوان غير صالح: { $error }
core-reaction-message-reached-reaction-limit = بلغت هذه الرسالة الحد الأقصى للتفاعلات
core-reaction-used-all-new-reactions = استخدمت كل تفاعلاتك الجديدة على هذه الرسالة
core-call-calls-not-available = المكالمات غير متاحة
core-call-voice-available-platform-yet = الصوت غير متاح على هذه المنصة بعد
core-call-not-available-platform = غير متاح على هذه المنصة
core-call-not-valid-npub = npub غير صالح
core-call-leave-voice-channel-first = غادر القناة الصوتية أولًا
core-call-already-call = أنت في مكالمة بالفعل
core-call-no-incoming-call-accept = لا توجد مكالمة واردة لقبولها
core-call-no-call = لا توجد مكالمة
core-call-they-cannot-receive-video = لا يستطيع استقبال الفيديو
core-call-screen-recording-off-vector = تسجيل الشاشة متوقف لـ Vector في إعدادات النظام
core-voice-not-call = لست في هذه المكالمة
core-voice-unavailable = الصوت غير متاح: { $error }
core-voice-end-call-first = أنهِ مكالمتك أولًا
core-voice-channel = هذه ليست قناة صوتية
core-voice-channel-key-hasn-arrived = لم يصل مفتاح هذه القناة بعد
core-voice-connect-channel = لا يمكنك الاتصال بهذه القناة
core-voice-share-video-channel = لا يمكنك مشاركة الفيديو في هذه القناة
core-voice-not-in-that-call = لست في تلك المكالمة
core-voice-moderator-muted-call = كتمك مشرف في هذه المكالمة
core-voice-moderator-deafened-call = أصمّك مشرف في هذه المكالمة
core-voice-video-ready-call-yet = الفيديو غير جاهز في هذه المكالمة بعد
core-voice-they-share-video-here = لا يمكنه مشاركة الفيديو هنا
core-voice-no-such-channel = لا توجد قناة بهذا الاسم
core-preset-one-message = { $count ->
    [zero] { $count } مطابقة
    [one] مطابقة واحدة
    [two] مطابقتان
    [few] { $count } مطابقات
    [many] { $count } مطابقة
   *[other] { $count } مطابقة
} في رسالة واحدة
core-preset-window = { $count ->
    [zero] { $count } مطابقة
    [one] مطابقة واحدة
    [two] مطابقتان
    [few] { $count } مطابقات
    [many] { $count } مطابقة
   *[other] { $count } مطابقة
} في النافذة الزمنية
core-preset-trips = تُفعَّل عند { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [zero] { $count } كلمة
    [one] كلمة واحدة
    [two] كلمتان
    [few] { $count } كلمات
    [many] { $count } كلمة
   *[other] { $count } كلمة
} في القائمة، تُطابَق ككلمات كاملة ما لم تحطها بعلامة *.
core-preset-link-domains = نطاقات الروابط
core-preset-blocked-subdomains-included = { $count ->
    [zero] { $count } نطاق
    [one] نطاق واحد
    [two] نطاقان
    [few] { $count } نطاقات
    [many] { $count } نطاقًا
   *[other] { $count } نطاق
} محظورة، بما فيها النطاقات الفرعية.
core-preset-same-message-repeated = الرسالة نفسها مكررة
core-preset-one-account-posting-same = حساب واحد ينشر الشيء نفسه مرارًا خلال { $minutes ->
    [zero] { $minutes } دقيقة
    [one] دقيقة واحدة
    [two] دقيقتين
    [few] { $minutes } دقائق
    [many] { $minutes } دقيقة
   *[other] { $minutes } دقيقة
}. يُتجاهل حجم الأحرف وعلامات الترقيم والأرقام، فلا يفيد تغييرها.
core-preset-one-account-posting-the-same-thing = حساب واحد ينشر الشيء نفسه مرارًا. يُتجاهل حجم الأحرف وعلامات الترقيم والأرقام، فلا يفيد تغييرها.
core-preset-posting-too-fast = نشر سريع جدًا
core-preset-one-account-messages-counted = تُحتسب رسائل حساب واحد خلال أي فترة مدتها { $seconds ->
    [zero] { $seconds } ثانية
    [one] ثانية واحدة
    [two] ثانيتان
    [few] { $seconds } ثوانٍ
    [many] { $seconds } ثانية
   *[other] { $seconds } ثانية
}، أيًّا كان محتواها.
core-preset-mass-tagging = الإشارة الجماعية
core-preset-how-many-distinct-people = كم شخصًا مختلفًا تذكره رسالة واحدة. الإشارة إلى الشخص نفسه مرارًا تُحتسب مرة واحدة.
core-preset-many-accounts-one-line = حسابات كثيرة، سطر واحد
core-preset-more-separate-accounts-posting = { $count } حسابات منفصلة أو أكثر تنشر السطر نفسه في الوقت نفسه. هذا هو نمط الهجوم المنسّق.
core-preset-join-flood = سيل انضمام
core-preset-more-joins-within-minutes = { $count } عمليات انضمام أو أكثر خلال { $minutes ->
    [zero] { $minutes } دقيقة
    [one] دقيقة واحدة
    [two] دقيقتين
    [few] { $minutes } دقائق
    [many] { $minutes } دقيقة
   *[other] { $minutes } دقيقة
}.
core-preset-new-account = حساب جديد
core-preset-joined-less-than-hours = انضم منذ أقل من { $hours ->
    [zero] { $hours } ساعة
    [one] ساعة واحدة
    [two] ساعتين
    [few] { $hours } ساعات
    [many] { $hours } ساعة
   *[other] { $hours } ساعة
}.
core-preset-barely-posted = نشر قليل جدًا
core-preset-posted-most = نشر { $count ->
    [zero] { $count } رسالة
    [one] رسالة واحدة
    [two] رسالتين
    [few] { $count } رسائل
    [many] { $count } رسالة
   *[other] { $count } رسالة
} على الأكثر.
core-preset-someone-posts-word-from = ينشر أحدهم كلمة من قائمتك.
core-preset-words-catch = كلمات للرصد
core-preset-one-per-line-use = واحدة في كل سطر. استخدم *كلمة* للمطابقة داخل الكلمات الأطول.
core-preset-someone-posts-link-domain = ينشر أحدهم رابطًا إلى نطاق من قائمتك.
core-preset-domains-block = نطاقات للحظر
core-preset-one-per-line-matches = واحد في كل سطر. يطابق النطاق ونطاقاته الفرعية.
core-preset-one-account-posting-same-thing-over-over = حساب واحد ينشر الشيء نفسه مرارًا خلال نصف ساعة. يُتجاهل حجم الأحرف وعلامات الترقيم والأرقام، فلا يفيد تغييرها.
core-preset-one-message-naming-crowd = رسالة واحدة تذكر حشدًا من الناس. تُحتسب الأشخاص المختلفون فقط، فعشرون إشارة إلى شخص واحد تُعدّ شخصًا واحدًا — مزعج، لكنه ليس هجومًا منسّقًا.
core-preset-one-account-posting-faster = حساب واحد ينشر أسرع مما يكتب شخص عادةً، أيًّا كان ما يقوله. يرصد مرسِل الرسائل المزعجة الذي يغيّر نصه بما يكفي ليبدو مختلفًا في كل مرة.
core-preset-over-how-many-seconds = خلال كم ثانية
core-preset-span-counts-within-10 = الفترة التي يُحتسب ضمنها. القيمة 10 ترصد الدفعات السريعة، و60 ترصد السيل المستمر.
core-preset-separate-accounts-posting-same = حسابات منفصلة تنشر السطر نفسه في الوقت نفسه. هذا هو نمط الهجوم المنسّق.
core-preset-vector-defaults = إعدادات Vector الافتراضية
core-preset-raid-detection-running-here = رصد الهجمات المنسّقة يعمل هنا بالفعل. افتحه لقراءة كل قاعدة، أو احفظ نسختك الخاصة.
core-preset-swarm-fresh-accounts-posting = سرب من الحسابات الجديدة ينشر سطرًا واحدًا
core-preset-built-anti-raid-policy = سياسة مدمجة لمكافحة الهجمات المنسّقة: ترصد الهجمات استباقيًا وتنبّهك بقائمة مشتبه بهم لمعالجتها بسرعة.
core-preset-what-these-rules-do = ما تفعله هذه القواعد
core-preset-every-rule-runs-here = كل قاعدة تعمل هنا، بالترتيب.
core-preset-how-much-takes-trip = مقدار ما يلزم لتفعيل القاعدة، ومدى الثقة في النتيجة.
core-preset-scam-links = روابط الاحتيال
core-preset-blocks-link-shorteners-redirectors = تحظر مختصِرات الروابط وأدوات إعادة التوجيه التي يختبئ خلفها المحتالون.
core-preset-claim-airdrop-bit-ly = استلم هديتك المجانية عبر bit.ly/…
core-preset-only-catches-shorteners-bundled = ترصد فقط المختصِرات الواردة في القائمة المضمّنة، إضافةً إلى أي نطاق تضيفه.
core-preset-also-block-these-domains = احظر هذه النطاقات أيضًا
core-preset-one-per-line-bundled = واحد في كل سطر. قائمة المختصِرات المضمّنة مشمولة دائمًا.
core-preset-never-flag-these-domains = لا تُبلغ أبدًا عن هذه النطاقات
core-preset-own-links-docs-anything = روابطك الخاصة، ومستنداتك، وأي شيء تثق به.
core-preset-no-spam = لا للرسائل المزعجة
core-preset-same-message-over-over = الرسالة نفسها مرارًا، من حساب واحد أو من حسابات كثيرة.
core-preset-same-pitch-twelve-times = العرض نفسه، اثنتي عشرة مرة
core-preset-counts-shapes-not-words = تحتسب الأنماط لا الكلمات: تغيير حجم الأحرف أو علامات الترقيم أو الأرقام لا يفيد مرسِل الرسائل المزعجة.
core-preset-word-filter = مرشّح الكلمات
core-preset-any-list-words-choose = أي قائمة كلمات تختارها، مع استثناءات لكل قناة.
core-preset-spoilers-slurs-scam-phrase = حرق أحداث، أو شتائم، أو عبارة احتيال
core-preset-whole-words-default-filtering = كلمات كاملة افتراضيًا، فترشيح «art» لا يمسّ «start».
core-preset-allowed-these-channels = مسموح في هذه القنوات
core-preset-filter-ignores-these-channels = يتجاهل المرشّح هذه القنوات تمامًا.
core-preset-mass-tagging-name = الإشارة الجماعية
core-preset-one-message-names-crowd = رسالة واحدة تذكر حشدًا من الناس بدلًا من شخص.
core-preset-post-tagging-twelve-people = منشور يشير إلى اثني عشر شخصًا دفعة واحدة
core-preset-counts-distinct-people-per = تحتسب الأشخاص المختلفين في كل رسالة: الإشارة إلى شخص واحد عشرين مرة تُعدّ مرة واحدة، لأنه شخص واحد فعلًا.
core-preset-announcement-channels-where-tagging = قنوات الإعلانات التي يكون الغرض منها الإشارة إلى الجميع.
core-preset-rate-limit = حدّ المعدّل
core-preset-too-many-messages-too = رسائل كثيرة جدًا بسرعة كبيرة من حساب واحد، أيًّا كان محتواها.
core-preset-twelve-messages-ten-seconds = اثنتا عشرة رسالة في عشر ثوانٍ
core-preset-counts-messages-not-content = تحتسب الرسائل لا المحتوى: قد يفعّلها كاتب سريع في قناة نشطة، لذا عاين النتيجة قبل التفعيل.
core-preset-start-from-scratch = ابدأ من الصفر
core-preset-empty-policy-name-add = سياسة فارغة. سمِّها، وأضف القواعد التي تريدها، وعاين النتيجة قبل تشغيل أي شيء.
core-preset-whatever-community-actually-needs = ما يحتاجه هذا المجتمع فعلًا
core-preset-policy-no-rules-catches = سياسة بلا قواعد لا ترصد شيئًا، وستخبرك المعاينة بذلك.
core-preset-policy-name = اسم السياسة
core-preset-what-will-see-list = ما ستراه في القائمة.
core-preset-add-many-like-any = أضف ما تشاء. أي قاعدة منها تكفي وحدها لإدانة العضو.
core-preset-these-channels-ignored-entirely = تُتجاهل هذه القنوات تمامًا.
core-preset-new-policy = سياسة جديدة
core-preset-words = الكلمات
core-preset-patterns = الأنماط
core-preset-rules = القواعد
core-preset-expressions = { $count ->
    [zero] { $count } تعبير
    [one] تعبير واحد
    [two] تعبيران
    [few] { $count } تعبيرات
    [many] { $count } تعبيرًا
   *[other] { $count } تعبير
} تُطابَق مع كل رسالة.
core-preset-hits = { $count ->
    [zero] { $count } مطابقة
    [one] مطابقة واحدة
    [two] مطابقتان
    [few] { $count } مطابقات
    [many] { $count } مطابقة
   *[other] { $count } مطابقة
}
core-preset-then = { $first }، ثم { $next }
core-policy-posted-same-message-other = نشر الرسالة نفسها التي نشرها { $count ->
    [zero] { $count } عضو آخر
    [one] عضو آخر
    [two] عضوان آخران
    [few] { $count } أعضاء آخرين
    [many] { $count } عضوًا آخر
   *[other] { $count } عضو آخر
} — «{ $quoted }»
core-policy-joined-burst = انضم ضمن دفعة من { $count }
core-policy-barely-posted = نشر قليلًا جدًا
core-policy-repeated-one-message-times = كرّر رسالة واحدة { $count ->
    [zero] { $count } مرة
    [one] مرة واحدة
    [two] مرتين
    [few] { $count } مرات
    [many] { $count } مرة
   *[other] { $count } مرة
}
core-policy-posted-flagged-link = نشر { $count ->
    [zero] { $count } رابط مُبلَّغ عنه
    [one] رابطًا واحدًا مُبلَّغًا عنه
    [two] رابطين مُبلَّغًا عنهما
    [few] { $count } روابط مُبلَّغ عنها
    [many] { $count } رابطًا مُبلَّغًا عنه
   *[other] { $count } رابط مُبلَّغ عنه
}
core-policy-posted-flagged-link-s = نشر { $count ->
    [zero] { $count } رابط مُبلَّغ عنه
    [one] رابطًا واحدًا مُبلَّغًا عنه
    [two] رابطين مُبلَّغًا عنهما
    [few] { $count } روابط مُبلَّغ عنها
    [many] { $count } رابطًا مُبلَّغًا عنه
   *[other] { $count } رابط مُبلَّغ عنه
}: { $domains }
core-policy-used-time = استخدم { $name } { $count ->
    [zero] ({ $count } مرة)
    [one] (مرة واحدة)
    [two] (مرتين)
    [few] ({ $count } مرات)
    [many] ({ $count } مرة)
   *[other] ({ $count } مرة)
}
core-policy-matched-rule = طابق القاعدة { $rule }
core-policy-long-standing-member = عضو قديم
core-policy-sent-messages = أرسل { $count ->
    [zero] { $count } رسالة
    [one] رسالة واحدة
    [two] رسالتين
    [few] { $count } رسائل
    [many] { $count } رسالة
   *[other] { $count } رسالة
} في { $seconds } ث
core-raid-community-owner = مالك المجتمع
core-raid-holds-role = يحمل دورًا
core-raid-posted-same-message-other = نشر الرسالة نفسها التي نشرها { $count ->
    [zero] { $count } عضو آخر
    [one] عضو آخر
    [two] عضوان آخران
    [few] { $count } أعضاء آخرين
    [many] { $count } عضوًا آخر
   *[other] { $count } عضو آخر
}
core-raid-joined-last-24h = انضم خلال آخر 24 ساعة
core-raid-never-posted = لم ينشر قط
core-raid-only-message = لديه { $count ->
    [zero] { $count } رسالة فقط
    [one] رسالة واحدة فقط
    [two] رسالتان فقط
    [few] { $count } رسائل فقط
    [many] { $count } رسالة فقط
   *[other] { $count } رسالة فقط
}
core-raid-repeats-one-message = يكرّر رسالة واحدة
core-raid-long-standing-active-member = عضو قديم ونشط
core-raid-varied-conversation-history = سجل محادثات متنوع
core-community-svg-supported-community-icons = صيغة SVG غير مدعومة لأيقونات المجتمعات أو لافتاتها
core-community-relay-stopped-answering = توقف المرحّل عن الرد
core-community-still-connecting-wait-moment = لا يزال { $network } قيد الاتصال. انتظر قليلًا ثم حاول مجددًا.
core-community-none-community-relays-reachable = لا يمكن الوصول إلى أي من مرحّلات هذا المجتمع عبر { $network }.
core-community-no-relay-accepted-event = لم يقبل أي مرحّل الحدث
core-community-no-relay-accepted-the-event-within = لم يقبل أي مرحّل الحدث خلال { $seconds } ث
core-community-only-community-staff-hold = مفتاح الكتابة الخاص بهذا المجتمع لا يملكه إلا طاقمه؛ اطلب من مسؤول إعادة إرسال ترقيتك
core-community-already-invite-link-labeled = لديك بالفعل رابط دعوة بالتسمية «{ $label }». اختر تسمية مختلفة.
core-community-needs-permission = { $action } يتطلب الإذن «{ $permission }»
core-community-category-needs-name = الفئة تحتاج إلى اسم
core-community-holds-most-categories = يتّسع المجتمع لـ { $max } فئة كحدّ أقصى
core-community-no-room-another-category = لا توجد مساحة لفئة أخرى
core-community-no-room-between-those = لا توجد مساحة بين هاتين الفئتين
core-community-no-room-between-those-channels = لا توجد مساحة بين هاتين القناتين
core-community-category-sets-own-permissions = تحدّد هذه الفئة أذوناتها الخاصة، لذا تتطلب القناة داخلها إذن «إدارة الأدوار» للتحكم بها
core-community-duplicate-private-channel-read = لا يمكنك تكرار قناة خاصة لا يمكنك قراءتها
core-community-channel-permissions-set-above = لهذه القناة أذونات محدّدة فوق أدوارك، لذا لا يستطيع تكرارها إلا من هو أعلى منك
core-community-channel-made-but-not = أُنشئت القناة، لكن لم يُنسخ إليها كل شيء: { $error }
core-community-no-room-order-these = لا توجد مساحة لترتيب هذه العناصر
core-community-making-channel-private-needs = جعل القناة خاصة يتطلب أن يستخدم المجتمع الأدوار الجديدة
core-community-only-edit-private-channel = لا يمكنك تعديل إلا قناة خاصة يمكنك قراءتها
core-community-channel-public-every-member = القناة عامة: يقرؤها كل عضو بالفعل
core-community-channel-is-public-every-member-already = القناة عامة — يقرؤها كل عضو بالفعل
core-community-not-authorized-manage-channel = غير مخوّل بإدارة الوصول إلى هذه القناة
core-community-channel-no-permission-less = ليس لهذه القناة دور وصول بلا أذونات لمنحه
core-community-channel-public-there-no = القناة عامة — لا يوجد وصول لإلغائه
core-community-owner-supreme-cannot-removed = المالك هو الأعلى مرتبة ولا يمكن إزالته
core-community-channel-access-role-not = لم يُدمج دور الوصول لهذه القناة بعد — أعد المحاولة حين يقدّمه مستوى التحكم
core-community-we-hold-no-key = لا نملك مفتاحًا لهذه القناة، لذا لا يمكننا تدويره
core-community-roster-read-whole-no = تعذّرت قراءة قائمة الأعضاء كاملة، لذا لم تُدوَّر أي قناة بعد
core-community-the-roster-couldn-t-be-read = تعذّرت قراءة قائمة الأعضاء كاملة، لذا لم تُدوَّر أي قناة بعد؛ ستُعاد المحاولة في المتابعة التالية
core-community-too-many-invite-links = روابط الدعوة أكثر من أن تُزامَن: ألغِ بعضها أو دعها تنتهِ أولًا
core-community-private-channel-key-not = لم يصل مفتاح هذه القناة الخاصة بعد
core-community-copy-invite-list-read = تعذّرت قراءة نسخة من قائمة دعواتك، لذا لن تُستبدل: { $error }
core-community-channel-pins-sealed-under = مثبّتات هذه القناة مختومة بمفتاح لا تملكه؛ التثبيت سيمحوها
core-community-channel-already-holds-pins = تحتوي هذه القناة بالفعل على { $max } من المثبّتات؛ ألغِ تثبيت واحد أولًا
core-community-message-not-found-device = لم تُعثر على الرسالة في سجل هذا الجهاز
core-community-message-wrap-no-longer = لم تعد مرحّلات هذا المجتمع تقدّم غلاف الرسالة
core-community-message-from-key-epoch = هذه الرسالة من حقبة مفاتيح لم يعد هذا الجهاز يملكها
core-community-message-seal-form-cannot = لا يمكن تثبيت صيغة الختم لهذه الرسالة
core-community-message-proof-did-not = لم يتم التحقق من إثبات هذه الرسالة
core-community-message-from-root-epoch = هذه الرسالة من حقبة جذر لم يعد هذا الجهاز يملكها
core-community-no-invite-list-found = لم تُعثر على قائمة دعوات للإلغاء منها
core-community-control-plane-read-whole = تعذّرت قراءة مستوى التحكم كاملًا
core-community-invite-expired = انتهت صلاحية هذه الدعوة
core-community-invite-link-been-revoked = أُلغي رابط الدعوة هذا
core-community-invite-bundle-not-found = لم تُعثر على حزمة الدعوة في المرحّلات
core-community-timed-out-here-until = أنت مقيَّد مؤقتًا هنا حتى { $time }
core-community-not-authorized-kick-member = غير مخوّل بطرد هذا العضو
core-community-only-time-out-members = يمكنك فقط تقييد الأعضاء الأدنى منك مؤقتًا، بإذن «تقييد الأعضاء مؤقتًا»
core-community-nickname-hold-line-breaks = لا يمكن أن يحتوي الاسم المستعار على فواصل أسطر أو أحرف تحكم
core-community-nickname-most-characters = أقصى طول للاسم المستعار هو { $max } حرفًا
core-community-change-nickname-here = لا يمكنك تغيير اسمك المستعار هنا
core-community-only-change-nicknames-members = يمكنك فقط تغيير الاسم المستعار للأعضاء الأدنى منك، بإذن «إدارة الأسماء المستعارة»
core-community-do-not-outrank-member = لا تعلو هذا العضو مرتبةً
core-community-rescuing-stranded-members-requires = إنقاذ الأعضاء العالقين يتطلب صلاحية التدوير (المالك أو BAN)
core-community-rescue-requires-split-community = الإنقاذ يتطلب مجتمعًا مقسومًا (بلا مفتاح تحكم عام)
core-community-dissolved-accepts-no-new = حُلّ هذا المجتمع — ولا يقبل أي إجراءات إشراف جديدة
core-community-hide-message-channel = لا يمكنك إخفاء تلك الرسالة في هذه القناة
core-community-only-owner-dissolve-community = المالك وحده يستطيع حلّ المجتمع
core-community-been-dissolved-cannot-founded = حُلّ هذا المجتمع؛ ولا يمكن إعادة تأسيسه
core-community-founding-requires-ban-permission = إعادة التأسيس تتطلب إذن BAN وأن تعلو كل عضو أُزيل مرتبةً
core-community-control-plane-too-deep = مستوى التحكم في المجتمع أعمق من أن يُقرأ كاملًا الآن؛ أُوقفت إعادة التأسيس كي لا يُترك أي عضو خلفها.
core-community-do-member = لا يمكنك فعل ذلك بهذا العضو
core-community-move-them-voice-channel = انقله إلى قناة صوتية
core-community-banned-from-community = أنت محظور من هذا المجتمع
core-community-fragment-would-not-open = تعذّر فتح أحد الأجزاء وقد يكون أحدث نسخة — رُفضت الكتابة
core-community-no-relay-we-write = لم يردّ أي مرحّل نكتب إليه على طلب القراءة
core-community-hold-fragments-refusing-rewrite = نملك { $count } من { $total } جزءًا — رُفضت إعادة كتابة مجموعة لم نقرأها بالكامل
core-community-tombstone-published-but-relays = نُشرت شاهدة الحذف لكنها ليست على المرحّلات
core-community-admin-rights-synced-device = لم تُزامَن صلاحيات المسؤول لديك على هذا الجهاز بعد — أعد فتح المجتمع وحاول مجددًا
core-community-founded-mid-action-epoch = أُعيد تأسيس المجتمع أثناء الإجراء (الحقبة { $old } -> { $new })؛ أعد المحاولة
core-community-hold-community-staff-write = لا تملك مفتاح الكتابة الخاص بطاقم هذا المجتمع، لذا لا يمكنك الترقية إلى الطاقم بعد
core-community-held-staff-write-key = مفتاح الكتابة المحفوظ لطاقم هذا المجتمع تالف؛ أعد المزامنة قبل الترقية
core-community-only-community-owner-grant = مالك المجتمع وحده يستطيع منح @admin
core-community-only-community-owner-revoke = مالك المجتمع وحده يستطيع سحب @admin
core-community-managing-roles-needs-manage = إدارة الأدوار تتطلب إذن «إدارة الأدوار»
core-community-role-current-state-could = تعذّر جلب الحالة الحالية لهذا الدور؛ حاول مجددًا حين تقدّم المرحّلات مستوى التحكم
core-community-holds-most-roles = يتّسع المجتمع لـ { $max } دورًا كحدّ أقصى
core-community-there-no-room-beneath = لا توجد مساحة أسفل دورك لدور جديد؛ أعد ترتيب الأدوار أولًا
core-community-give-role-permissions-hold = لا يمكنك منح دور أذونات لا تملكها
core-community-only-edit-roles-beneath = لا يمكنك تعديل إلا الأدوار الأدنى من دورك
core-community-role-channel-changed-once = لا يمكن تغيير قناة الدور بعد إنشائه
core-community-move-permissions-hold = لا يمكنك نقل «{ $role }»: فيه أذونات لا تملكها
core-community-still-uses-legacy-roster = لا يزال هذا المجتمع يستخدم قائمة الأعضاء القديمة
core-community-roles-read-try-again = تعذّرت قراءة أدوار المجتمع؛ حاول مجددًا
core-community-no-room-left-bottom = لا توجد مساحة في الأسفل؛ أعد ترتيب الأدوار أولًا
core-community-only-move-roles-beneath = لا يمكنك نقل إلا الأدوار الأدنى من دورك، إلى موضع أدنى من دورك
core-community-no-room-between-those-roles-move = لا توجد مساحة بين هذين الدورين؛ انقل الدور المجاور أولًا
core-community-moving-there-would-take = نقل «{ $role }» إلى هناك سيسحبه من أعضاء لا يمكنك منحه لهم
core-community-only-delete-roles-beneath = لا يمكنك حذف إلا الأدوار الأدنى من دورك
core-community-give-everyone-permissions-hold = لا يمكنك منح الجميع أذونات لا تملكها
core-community-only-channel-permissions-set = لا يمكن ضبط إلا أذونات القنوات لكل قناة
core-community-no-such-channel-category = لا توجد قناة أو فئة بهذا الاسم
core-community-owner-holds-every-permission = المالك يملك كل الأذونات في كل مكان
core-community-only-set-permissions-hold = لا يمكنك ضبط إلا الأذونات التي تملكها، للأدوار والأعضاء الأدنى منك
core-community-syncing-swaps-permissions-set = تؤدي المزامنة إلى استبدال أذونات لا يمكنك ضبطها؛ اطلب ذلك ممن يستطيع
core-community-change-who-see-private = لا يمكنك تغيير من يرى هذه القناة الخاصة: ليس لديك وصول إليها بنفسك.
core-community-device-hold-channel-key = هذا الجهاز لا يملك مفتاح تلك القناة
core-community-active-signer-account = جهة التوقيع النشطة ليست هذا الحساب
core-community-roster-read-whole-no-key-delivered = تعذّرت قراءة قائمة الأعضاء كاملة؛ لم يُسلَّم أي مفتاح
core-community-only-owner-moves-community = المالك وحده ينقل المجتمع إلى الأدوار الجديدة
core-community-already-uses-new-roles = يستخدم هذا المجتمع الأدوار الجديدة بالفعل
core-community-moves-new-roles-most = ينتقل المجتمع إلى الأدوار الجديدة بحدّ أقصى { $max } قناة
core-community-too-many-roles-carry = أدوار كثيرة جدًا للنقل
core-community-the-control-plane-couldn-t-be = تعذّرت قراءة مستوى التحكم كاملًا؛ لم يتغيّر شيء
core-community-member-holds-permissions-their = يملك هذا العضو أذونات لا تملكها، لذا لا يمكن الاحتفاظ بقراراته؛ اطلب ممن يملكها
core-community-member-decided-more-than = اتخذ هذا العضو قرارات أكثر مما يتّسع له سجل واحد؛ لم يتغيّر شيء
core-community-member-earlier-record-being = سجل هذا العضو السابق غير متاح حاليًا؛ لم يتغيّر شيء، حاول مجددًا بعد قليل
core-community-only-owner-sets-owner = المالك وحده يضبط أدوار المالك
core-community-owner-holds-roles-only = المالك يحمل أدوارًا فقط في الأدوار الجديدة
core-community-only-change-roles-members = لا يمكنك تغيير أدوار إلا الأعضاء الأدنى منك
core-community-grant-beneath-own-role = لا يمكنك منح «{ $role }»: ليس أدنى من دورك
core-community-remove-beneath-own-role = لا يمكنك إزالة «{ $role }»: ليس أدنى من دورك
core-community-member-holds-most-roles = يحمل العضو { $max } أدوار كحدّ أقصى
core-community-give-opens-access-someone = لا يمكنك منح { $what }: فهو يفتح { $channels } لا تملك وصولًا إليها. يجب أن يفعل ذلك من لديه وصول، أو احصل على الوصول أولًا.
core-community-member-current-grant-could = تعذّر جلب المنحة الحالية لهذا العضو؛ حاول مجددًا حين تقدّم المرحّلات مستوى التحكم
core-community-editing-banlist-needs-ban = تعديل قائمة الحظر يتطلب إذن BAN
core-community-you-do-not-outrank-a-member = لا تعلو مرتبةً عضوًا يستهدفه هذا الحظر
core-community-private-channel-details-sealed = تفاصيل هذه القناة الخاصة مختومة بمفتاح لا يملكه هذا الجهاز
core-community-history-read-full-try = تعذّرت قراءة سجل هذا المجتمع كاملًا؛ حاول مجددًا بعد قليل
core-move-relay-address = { $address } ليس عنوان مرحّل
core-move-community-needs-least-one = يحتاج المجتمع إلى مرحّل واحد على الأقل
core-move-community-lists-most-relays = يسرد المجتمع { $max } مرحّلًا كحدّ أقصى
core-move-answer = لم يردّ { $relay }
core-move-account-changed-during-move = تغيّر الحساب أثناء النقل
core-move-accept-which-concord-community = لا يقبل { $relay } الطلب { $what } الذي يحتاجه مجتمع Concord، لذا لم يتغيّر شيء. قال: { $error }
core-move-rate-limiting-check-relay = كان يحدّ من معدّل الفحص، والمرحّل الذي يُسقط ما يقبله تحت الضغط سيفقد منشورات هذا المجتمع حين يكثر الازدحام.
core-move-said-saved-test-but = قال { $relay } إنه حفظ { $what } تجريبيًا لكنه لا يعيده عند الطلب، لذا لم يتغيّر شيء.{ $load }
core-move-only-reached-over-device = لا يمكن الوصول إلى { $relay } إلا عبر { $kind }، وهذا الجهاز لا يستخدم { $kind } حاليًا، لذا تعذّر فحصه ولم يتغيّر شيء.
core-move-checking = جارٍ فحص { $relay }
core-move-checking-relays = جارٍ فحص { $count ->
    [zero] { $count } مرحّل
    [one] مرحّل واحد
    [two] مرحّلين
    [few] { $count } مرحّلات
    [many] { $count } مرحّلًا
   *[other] { $count } مرحّل
}
core-move-copying-message-history-far = جارٍ نسخ سجل الرسائل ({ $count } حتى الآن)
core-move-refused-some-message-history = رفض { $relay } جزءًا من سجل الرسائل ({ $error })
core-move-catching-up-anything-posted = جارٍ تدارك ما نُشر في هذه الأثناء
core-move-channel-histories-read-whole = تعذّرت قراءة { $count ->
    [zero] { $count } سجل قناة
    [one] سجل قناة واحدة
    [two] سجلَّي قناتين
    [few] { $count } سجلات قنوات
    [many] { $count } سجل قناة
   *[other] { $count } سجل قناة
} كاملة من المرحّلات القديمة، لذا قد تنقص بعض المنشورات القديمة في الجديدة
core-move-reading-community-from-relays = جارٍ قراءة المجتمع من مرحّلاته
core-move-none-relays-could-read = تعذّرت القراءة من أي من مرحّلاته
core-move-read-end = تعذّرت قراءة { $relay } حتى النهاية
core-move-read-whole = تعذّرت قراءته كاملًا
core-move-community-rules-read-full = تعذّرت قراءة قواعد هذا المجتمع كاملة ({ $error })، لذا لم يتغيّر شيء.
core-move-parts-community-history-read = تعذّرت قراءة { $count ->
    [zero] { $count } جزء
    [one] جزء واحد
    [two] جزأين
    [few] { $count } أجزاء
    [many] { $count } جزءًا
   *[other] { $count } جزء
} من سجل المجتمع كاملًا من مرحّلاته القديمة
core-move-copying-community-structure = جارٍ نسخ بنية المجتمع
core-move-accept-all-community-events = لم يقبل { $relay } كل أحداث المجتمع، لذا لم يتغيّر شيء. قال: { $error }
core-move-confirming-holds = جارٍ التأكد من أن { $relay } يحتفظ به
core-move-accepted-community-events-but = قبل { $relay } أحداث المجتمع لكنه لا يعيدها كلها عند الطلب، لذا لم يتغيّر شيء.
core-move-announcing-move = جارٍ الإعلان عن النقل
core-move-community-no-longer-held = لم يعد هذا المجتمع محفوظًا لديك
core-move-community-relays-changed-while = تغيّرت مرحّلات المجتمع أثناء هذا النقل، لذا لم يُعلَن عن شيء؛ حاول مجددًا
core-move-none-current-relays-took = لم يتلقَّ أي من المرحّلات الحالية الإعلان، فلم يتمكن الأعضاء من معرفة النقل ولم يتغيّر شيء ({ $error })
core-move-take-announcement = لم يتلقَّ { $relay } الإعلان ({ $error })
core-move-updating-community-list = جارٍ تحديث قائمة مجتمعاتك
core-channel-join-calls-channel = لا يمكنك الانضمام إلى المكالمات في هذه القناة
core-channel-only-channel-writers-post = كتّاب هذه القناة وحدهم يستطيعون النشر هنا
core-crypto-account-changed-before-write = تغيّر الحساب قبل هذه الكتابة؛ لم يعد مفتاحه مفتوحًا
core-crypto-decryption-failed-wrong-key = فشل فك التشفير (مفتاح خاطئ أو بيانات تالفة)
core-crypto-account-key-derivation-from = اشتقاق مفتاح هذا الحساب من إصدار أحدث من Vector؛ حدّث التطبيق لفتحه
core-crypto-account-key-derivation-record = سجل اشتقاق مفتاح هذا الحساب تالف
core-crypto-account-encryption-changed-while = تغيّر تشفير هذا الحساب أثناء الفتح؛ أدخل رمز PIN مجددًا
core-crypto-incorrect-password = كلمة المرور غير صحيحة
core-crypto-encryption-failed = فشل التشفير: { $error }
core-crypto-file-too-large-encrypt = الملف أكبر من أن يُشفَّر كمرفق واحد (أكثر من 64 جيبي بايت)
core-crypto-refusing-download-name-outside = رُفض اسم تنزيل خارج مجلد التنزيلات
core-crypto-file-changed-while-being = تغيّر الملف أثناء إرساله. أرفِقه مجددًا لإرساله.
core-delete-account-changed-before-deletion = تغيّر الحساب قبل توقيع الحذف
core-emoji-pack-not-found-any = لم تُعثر على الحزمة في أي مرحّل
core-emoji-equip-most-packs-remove = يمكنك تفعيل { $max } حزم كحدّ أقصى. أزل واحدة لإضافة أخرى.
core-emoji-pack-hold-most-emojis = تتّسع الحزمة لـ { $max } رمزًا تعبيريًا كحدّ أقصى.
core-emoji-cannot-delete-pack-own = لا يمكنك حذف حزمة لا تملكها
core-emoji-account-swapped-during-reorder = تبدّل الحساب أثناء إعادة الترتيب — أُلغيت العملية
core-send-too-large-send-once = أكبر من أن يُرسل: { $size } بعد التشفير، والمرحّلات تقبل 64 كيلوبايت كحدّ أقصى
core-send-read-file = تعذّرت قراءة الملف: { $error }
core-send-upload-failed = فشل الرفع:
core-send-upload-failed-error = فشل الرفع: { $error }
core-send-no-relay-accepted-message = لم يقبل أي مرحّل الرسالة.
core-send-failed-send-dm-after = فشل إرسال الرسالة الخاصة بعد { $max } محاولات (لم يقبل أي مرحّل غلاف الهدية)
core-send-invalid-npub = npub غير صالح: { $error }
core-i2p-service-port-i2p-sam = الخدمة على المنفذ { $port } ليست جسر I2P SAM.
core-i2p-sam-port = SAM { $version } على المنفذ { $port }
core-i2p-not-answering = لا يستجيب
core-i2p-building = جارٍ البناء… { $seconds } ث
core-i2p-off-i2p-only = متوقف (I2P فقط)
core-i2p-no-outproxy-answering = لا يوجد وكيل خروج يستجيب
core-i2p-through = عبر { $name }
core-i2p-not-used-yet = لم يُستخدم بعد
core-i2p-reach-i2p-router-127 = تعذّر الوصول إلى موجّه I2P لديك على 127.0.0.1:{ $port }.
core-i2p-router-open-session = تعذّر على موجّهك فتح جلسة: { $error }
core-i2p-lost-i2p-session-reconnecting = فُقدت جلسة I2P. جارٍ إعادة الاتصال.
core-i2p-refused-port = رُفض المنفذ { $port } ({ $code })
core-i2p-busy = مشغول ({ $code })
core-i2p-router-closed-session = أغلق الموجّه الجلسة
core-i2p-router-closed-connection = أغلق الموجّه الاتصال
core-i2p-no-router-answered-port = لم يردّ أي موجّه على المنفذ { $port }
core-i2p-found-router-sam = عُثر على موجّه. SAM { $version }.
core-i2p-no-router-answered-on-this-port = لم يردّ أي موجّه على هذا المنفذ.
core-i2p-port-sam-bridge = هذا المنفذ ليس جسر SAM.
core-i2p-router-asks-sam-username = يطلب موجّهك اسم مستخدم وكلمة مرور لـ SAM.
core-i2p-router-turned-down-sam = رفض موجّهك اسم مستخدم SAM أو كلمة مروره.
core-i2p-router-sam-too-old = إصدار SAM في موجّهك قديم جدًا. يحتاج Vector إلى 3.2 أو أحدث.
core-i2p-router-speaks-sam-vector = موجّهك يتحدث SAM { $version }. يحتاج Vector إلى 3.2 أو أحدث.
core-i2p-looking = جارٍ البحث…
core-i2p-tunnels = الأنفاق
core-i2p-ready = جاهز
core-i2p-waiting = جارٍ الانتظار…
core-image-svg-images-supported-use = صور SVG غير مدعومة؛ استخدم PNG أو JPEG أو GIF أو WebP
core-image-not-image-vector-read = ليست صورة يستطيع Vector قراءتها (PNG أو JPEG أو GIF أو WebP)
core-image-read-strip-metadata = تعذّرت قراءة صورة { $format } هذه لإزالة بياناتها الوصفية
core-image-x-too-many-pixels = أبعاد هذه الصورة { $width }x{ $height }: عدد البكسلات أكبر من أن تُعاد ترميزها
core-image-brought-under-kb = لا يمكن تصغير هذه الصورة إلى أقل من { $size } كيلوبايت
core-image-gif-declares-x-canvas = تعلن صورة GIF هذه عن لوحة بأبعاد { $width }x{ $height }؛ الحد الأقصى 4096x4096
core-inbox-i2p-only-their-inbox = وضع «I2P فقط» مفعّل، لذا مرحّلات صندوق وارده متوقفة.
core-inbox-their-inbox-relays-only = لا يمكن الوصول إلى مرحّلات صندوق وارده إلا عبر { $network }.
core-inbox-none-their-inbox-relays = لا يمكن الوصول إلى أي من مرحّلات صندوق وارده على هذه الشبكة.
core-inbox-i2p-only-vector-find = وضع «I2P فقط» مفعّل، لذا لا يستطيع Vector العثور على مرحّلات صندوق وارده.
core-inbox-vector-find-their-inbox = لا يستطيع Vector العثور على مرحّلات صندوق وارده على هذه الشبكة.
core-app-dms-no-per-message = الرسائل الخاصة لا تدعم انتهاء الصلاحية لكل رسالة
core-app-only-own-author-withdraw = كاتب التفاعل وحده يستطيع سحبه
core-app-empty-image-file = ملف الصورة فارغ
core-app-no-blossom-servers-configured = لم يتم إعداد أي خادم Blossom
core-app-not-vector-invite-link = ليس رابط دعوة إلى Vector
core-app-community-been-dissolved-invite = حُلّ هذا المجتمع — وأُزيلت الدعوة
core-app-npub-hex-pubkey = { $bot } ليس npub ولا مفتاحًا عامًا بصيغة hex
core-app-empty-file = الملف فارغ
core-app-community-been-dissolved = حُلّ هذا المجتمع
core-app-reacted-message-not-found = لم تُعثر على الرسالة التي وقع عليها التفاعل
core-app-message-not-found-already = لم تُعثر على الرسالة (ربما حُذفت بالفعل؟)
core-app-no-such-channel-community = لا توجد قناة بهذا الاسم في هذا المجتمع
core-app-private-channel-no-key = ليس لهذه القناة الخاصة مفتاح بعد (بانتظار تسليم المفتاح الجديد)
core-app-moderation-tools-require-concord = أدوات الإشراف تتطلب مجتمع Concord v2
core-app-policies-require-concord-v2 = السياسات تتطلب مجتمع Concord v2
core-app-policy-exceeds-maximum-document = تتجاوز السياسة الحد الأقصى لحجم المستند
core-app-none-relays-answered = لم يردّ أي من مرحّلاتك
core-app-founding-requires-concord-v2 = إعادة التأسيس تتطلب مجتمع Concord v2
core-app-kicking-requires-concord-v2 = الطرد يتطلب مجتمع Concord v2
core-app-pins-only-available-concord = التثبيت متاح فقط في مجتمعات Concord v2
core-app-message-not-pinned = تلك الرسالة غير مثبّتة
core-app-pin-carries-no-attachment = هذا المثبّت لا يحمل مرفقًا
core-app-roles-need-concord-v2 = الأدوار تتطلب مجتمع Concord v2
core-app-new-roles-channel-access = في الأدوار الجديدة، يُضبط الوصول إلى القناة على القناة نفسها
core-app-needs-concord-v2-community = هذا يتطلب مجتمع Concord v2
core-app-rescuing-requires-concord-v2 = الإنقاذ يتطلب مجتمع Concord v2
core-app-community-image-url-refused = رُفض عنوان صورة المجتمع: { $error }
core-app-community-image-too-large = صورة المجتمع كبيرة جدًا
core-app-community-image-failed-integrity = فشلت صورة المجتمع في فحص السلامة
core-app-relay-address = { $relay } ليس عنوان مرحّل
core-app-voice-relay-https-address = { $relay }: مرحّل الصوت عنوان يبدأ بـ https://
core-app-most-voice-relays = { $max } مرحّلات صوت كحدّ أقصى
core-app-join-leave-messages-go = رسائل الانضمام والمغادرة تذهب إلى قناة محادثة
core-app-new-members-start-public = يبدأ الأعضاء الجدد في قناة نصية عامة أو قناة منتدى
core-app-send-uncompressed-share = { $error }؛ أرسله دون ضغط لمشاركته كما هو
core-app-invalid-nsec = nsec غير صالح: { $error }
core-media-file-changed-while-being = تغيّر الملف أثناء نقله
core-media-keep-file = تعذّر الاحتفاظ بالملف: { $error }
core-net-only-http-urls-allowed = لا يُسمح إلا بعناوين HTTP(S)
core-net-private-internal-ip-addresses = عناوين IP الخاصة/الداخلية غير مسموحة
core-net-local-hostnames-not-allowed = أسماء المضيف المحلية غير مسموحة
core-net-vector-open-local-proxy = تعذّر على Vector فتح وكيله المحلي.
core-net-network-changed = تغيّرت الشبكة.
core-embed-not-post-article-video = ليس مرجعًا لمنشور أو مقال أو فيديو
core-embed-not-found-any-relay = غير موجود في أي مرحّل
core-embed-repost-say-what-reposted = لا تحدد إعادة النشر هذه ما أُعيد نشره
core-embed-reposted-post-wasn-found = لم يُعثر على المنشور الذي أُعيد نشره
core-embed-unsupported-nostr-event-kind = حدث Nostr غير مدعوم (النوع { $kind })
core-notify-sent-message = أرسل رسالة
core-notify-sent-you-a-message = أرسل لك رسالة
core-notify-new-message = رسالة جديدة
core-notify-received-message = وصلتك رسالة
core-pins-pin-up-chats-unpin = يمكنك تثبيت { $max } محادثات كحدّ أقصى — ألغِ تثبيت واحدة أولًا
core-pins-chat-not-pinned = تلك المحادثة غير مثبّتة
core-profile-relays-one-vector-read = ملفك الشخصي على المرحّلات بصيغة لا يستطيع Vector قراءتها، لذا تُرك كما هو
core-profile-find-profile-relays = تعذّر العثور على ملفك الشخصي في مرحّلاتك
core-profile-read-profile-from-relays = تعذّرت قراءة ملفك الشخصي من مرحّلاتك
core-rail-arranged-newer-version-vector = رُتّب هذا الشريط بإصدار أحدث من Vector
core-rail-holds-most-folders = يتّسع الشريط لـ { $max } مجلدًا كحدّ أقصى
core-rail-no-such-folder = لا يوجد مجلد بهذا الاسم
core-rail-no-such-row = لا يوجد صف بهذا الاسم
core-rail-no-such-community = لا يوجد مجتمع بهذا الاسم
core-download-file-exceeds-maximum-download = يتجاوز الملف الحد الأقصى لحجم التنزيل
core-download-cancelled = أُلغي التنزيل
core-download-failed-prepare-download = فشل تحضير التنزيل
core-download-failed-save-download = فشل حفظ التنزيل
core-expiry-message-already-expired = انتهت صلاحية تلك الرسالة بالفعل
core-signer-network-changed-try-again = تغيّرت الشبكة. حاول مجددًا.
core-signer-connected-yet = جهة التوقيع لديك غير متصلة بعد.
core-signer-invalid-bunker-url = عنوان bunker غير صالح: { $error }
core-start-pinned = لا يمكن تثبيت ذلك
core-start-pins-were-arranged-newer = رُتّبت مثبّتاتك بإصدار أحدث من Vector؛ حدّث التطبيق لتغييرها
core-start-holds-up-pins = تتّسع البداية لـ { $max } مثبّتات كحدّ أقصى
core-sync-archive-full-chats = الأرشيف ممتلئ ({ $max } محادثة)
core-sync-still-syncing-settings-try = لا تزال إعداداتك قيد المزامنة، حاول مجددًا بعد قليل
core-sync-list-full-would-no = هذه القائمة ممتلئة: لن تتسع بعد الآن في حدث واحد
core-tor-exit-timed-out-reaching = انتهت مهلة عقدة خروج Tor أثناء الوصول إلى هذا الخادم.
core-tor-timed-out-building-path = انتهت مهلة Tor أثناء بناء المسار. حاول مجددًا.
core-tor-server-refused-connection-from = رفض هذا الخادم الاتصال من Tor.
core-tor-no-tor-exit-allows = لا تسمح أي عقدة خروج في Tor بهذا المنفذ.
core-tor-exit-find-server = تعذّر على عقدة خروج Tor العثور على هذا الخادم.
core-tor-exit-reach-server = تعذّر على عقدة خروج Tor الوصول إلى هذا الخادم.
core-tor-server-closed-connection = أغلق هذا الخادم الاتصال.
core-tor-relays-busy-try-again = مرحّلات Tor مشغولة. حاول مجددًا.
core-tor-onion-service-found = تعذّر العثور على خدمة onion هذه.
core-tor-onion-service-online-right = خدمة onion هذه غير متصلة حاليًا.
core-tor-reach-onion-service = تعذّر الوصول إلى خدمة onion هذه.
core-tor-onion-service-answered-incorrectly = ردّت خدمة onion هذه ردًّا غير صحيح.
core-tor-onion-service-needs-key = تحتاج خدمة onion هذه إلى مفتاح لا يملكه Vector.
core-tor-onion-address-valid = عنوان onion هذا غير صالح.
core-tor-reach-server = تعذّر على Tor الوصول إلى هذا الخادم.
core-tor-needs-data-directories = يحتاج Tor إلى مجلدات بياناته.
core-tor-timed-out-after = انتهت مهلة Tor بعد { $seconds } ث.
core-tor-closed-connection = أغلق Tor الاتصال.
core-tor-program-port-tor = البرنامج على هذا المنفذ ليس Tor.
core-tor-refused-vector-connection = رفض Tor اتصال Vector.
core-tor-answered-incorrectly = ردّ Tor ردًّا غير صحيح.
core-tor-exit-policy-refused-connection = رفضت سياسة الخروج في Tor هذا الاتصال.
core-tor-exit-reach-server-network = تعذّر على عقدة خروج Tor الوصول إلى شبكة هذا الخادم.
core-tor-onion-service-descriptor-invalid = واصف خدمة onion هذه غير صالح.
core-tor-waiting-tor-port-open = في انتظار Tor على المنفذ { $port }. افتح متصفح Tor أو شغّل tor.
core-tor-waiting-tor-open-tor = في انتظار Tor. افتح متصفح Tor أو شغّل tor.
core-tor-vector-built-without-tor = بُني Vector دون الميزة `tor`.
core-tor-install-via-brew-install = ثبّته عبر `brew install obfs4proxy`.
core-tor-install-via-apt-install = ثبّته عبر `apt install obfs4proxy` (أو مدير الحزم في توزيعتك).
core-tor-download-obfs4proxy-exe-from = نزّل `obfs4proxy.exe` من torproject.org وأضفه إلى PATH.
core-tor-obfs4-supported-android-yet = Obfs4 غير مدعوم على Android بعد.
core-tor-install-obfs4proxy-platform-add = ثبّت `obfs4proxy` لمنصتك وأضفه إلى PATH.
core-tor-obfs4-bridges-configured-but = جسور Obfs4 مُعدّة لكن لم يُعثر على `obfs4proxy` (أو `lyrebird`). { $hint }
core-tor-not-running = Tor لا يعمل
core-transfer-code-look-right-number = يبدو هذا الرمز غير صحيح. هو رقم وثلاث كلمات، مثل 7-orbit-lemon-stage.
core-transfer-one-code-words-check = «{ $word }» ليست من كلمات الرمز. تحقق من الإملاء.
core-transfer-account-no-key-device = لا يملك هذا الحساب مفتاحًا على هذا الجهاز لنقله
core-transfer-newer-transfer-replaced-one = حلّ نقل أحدث محلّ هذا النقل
core-transfer-no-transfer-running = لا يوجد نقل قيد التنفيذ
core-transfer-codes-match-check-code = الرمزان غير متطابقين. تحقق من الرمز وحاول مجددًا.
core-transfer-another-device-tried-use = حاول جهاز آخر استخدام هذا الرمز، لذا توقف النقل. ابدأ من جديد برمز جديد.
core-transfer-both-devices-signed-new = كلا الجهازين مسجّل الدخول. على الجهاز الجديد، اختر «تسجيل الدخول بجهاز آخر» في شاشة تسجيل الدخول.
core-transfer-neither-device-signed-signed = لا أحد من الجهازين مسجّل الدخول. على جهازك المسجّل الدخول، افتح الإعدادات واختر «تسجيل الدخول على جهاز آخر».
core-transfer-other-device-running-different = الجهاز الآخر يشغّل إصدارًا مختلفًا من Vector. حدّث كليهما وحاول مجددًا.
core-transfer-declined-other-device = رُفض النقل على جهازك الآخر.
core-transfer-account-arrive-intact-nothing = لم يصل الحساب سليمًا، لذا لم يُحفظ شيء. حاول مجددًا.
core-transfer-number-entered-wrong-too = أُدخل الرقم خطأً مرات كثيرة. ابدأ من جديد.
core-transfer-something-went-wrong-between = حدث خطأ بين الجهازين. حاول مجددًا.
core-transfer-both-devices-same-side = كلا الجهازين في الجانب نفسه من النقل. يجب أن يكون أحدهما مسجّل الدخول والآخر جديدًا.
core-transfer-the-number-was-entered-wrong-too = أُدخل الرقم خطأً مرات كثيرة على جهازك الآخر. ابدأ من جديد.
core-transfer-other-device-stopped-waiting = توقف جهازك الآخر عن الانتظار. ابدأ من جديد.
core-transfer-cancelled-other-device = أُلغي النقل على جهازك الآخر.
core-transfer-lost-connection-relays-check = فُقد الاتصال بالمرحّلات. تحقق من اتصالك ومن صحة ساعة الجهاز.
core-transfer-nothing-happened-while-transfer = لم يحدث شيء لفترة، لذا توقف النقل. ابدأ من جديد عندما تكون مستعدًا.
core-transfer-code-expired-start-again = انتهت صلاحية الرمز. ابدأ من جديد للحصول على رمز جديد.
core-transfer-reach-relays-check-connection = تعذّر الوصول إلى المرحّلات. تحقق من اتصالك وحاول مجددًا.
core-network-valid-server-address = هذا ليس عنوان خادم صالحًا.
core-network-enter-b32-i2p-address = أدخل عنوانًا بصيغة .b32.i2p.
core-network-enter-onion-address = أدخل عنوانًا بصيغة .onion.
core-network-addresses-supported-yet = عناوين { $kind } غير مدعومة بعد.
core-network-already-running = هناك شبكة تعمل بالفعل.
core-network-add-up-8-outproxies = يمكنك إضافة ما يصل إلى 8 وكلاء خروج.
core-network-enter-name-up-32 = أدخل اسمًا لا يتجاوز 32 حرفًا.
core-network-enter-b32-i2p-i2p = أدخل عنوانًا بصيغة .b32.i2p أو .i2p.
core-network-outproxy-already-list = وكيل الخروج هذا موجود في القائمة بالفعل.
core-network-keep-one-outproxy-turn = أبقِ وكيل خروج واحدًا مفعّلًا، أو فعّل «I2P فقط».
core-network-save-applies-until-vector = تعذّر الحفظ. يسري هذا حتى يُعاد تشغيل Vector.
core-network-i2p-address = عنوان I2P
core-network-vector-still-connecting = لا يزال Vector قيد الاتصال.
core-network-still-connecting = لا يزال { $network } قيد الاتصال.
core-network-cant-reach-tor = تعذّر الوصول إلى Tor على 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = اسم I2P هذا غير موجود في دفتر عناوين موجّهك. استخدم عنوانه بصيغة .b32.i2p.
core-network-i2p-address-online-right = عنوان I2P هذا غير متصل حاليًا.
core-network-outproxy-reach-server = تعذّر على وكيل الخروج { $name } الوصول إلى هذا الخادم.
core-network-no-outproxy-here-allows = لا يسمح أي وكيل خروج هنا بالمنفذ { $port }.
core-network-timed-out = انتهت المهلة.
core-network-use-wss-ws-i2p = استخدم wss://، أو ws:// لعنوان .i2p أو .onion.
core-network-relay-url-must-include = يجب أن يتضمن عنوان المرحّل اسم مضيف
core-network-server-only-reachable-over = لا يمكن الوصول إلى هذا الخادم إلا عبر { $network }.
core-network-vector-reach-addresses-yet = لا يستطيع Vector الوصول إلى عناوين { $network } بعد.
core-network-i2p-only-server-off = وضع «I2P فقط» مفعّل، لذا هذا الخادم متوقف.
core-network-i2p-reach-bare-ip = لا يستطيع I2P الوصول إلى عنوان IP مجرد.
core-network-local-addresses-reachable-over = العناوين المحلية لا يمكن الوصول إليها عبر I2P.
core-network-blocked = محظور: { $detail }
core-network-inside = داخل { $network }
core-network-through = عبر { $address } الخاص به
core-network-through-tor = عبر Tor
core-network-through-outproxy = عبر وكيل الخروج { $name }
core-network-through-an-outproxy = عبر وكيل خروج
core-network-build-include = هذا الإصدار لا يتضمن { $network }.
core-network-look-up-i2p-only = لا يمكن البحث عنه في وضع «I2P فقط».
core-network-relay-list = لا يسرد هذا المرحّل { $noun }.
core-network-relay-lists = يسرد هذا المرحّل { $noun }.
core-network-checked-serves = تم التحقق. يخدم { $host }.
core-network-address-serve-vector-use = هذا العنوان لا يخدم { $host }. لن يستخدمه Vector.
core-network-connect-check-address = اتصل بـ { $network } للتحقق من هذا العنوان.
core-network-server-no-yet = ليس لهذا الخادم { $address } بعد.
core-network-cancelled = أُلغيت العملية.
core-wallpaper-image-too-large-mb = الصورة كبيرة جدًا ({ $size } ميغابايت). الحد الأقصى للخلفيات { $max } ميغابايت.
core-wallpaper-wallpapers-must-image-files = يجب أن تكون الخلفيات ملفات صور.
core-wallpaper-svg-too-complex-use = صورة SVG هذه معقدة جدًا لاستخدامها خلفية.
core-wallpaper-no-wallpaper-preview-publish = لا توجد معاينة خلفية لنشرها. اختر صورة أولًا.
core-wallpaper-upload-failed = فشل رفع الخلفية: { $error }
core-wallpaper-send-wallpaper-check-relays = تعذّر إرسال الخلفية. تأكد من إمكانية الوصول إلى المرحّلات التي تشاركها مع جهة اتصالك، ثم حاول مجددًا. ({ $error })
core-wallpaper-download-failed = فشل تنزيل الخلفية: { $error }
core-wallpaper-remove-wallpaper-check-relays = تعذّرت إزالة الخلفية. تأكد من إمكانية الوصول إلى المرحّلات التي تشاركها مع جهة اتصالك، ثم حاول مجددًا. ({ $error })
core-permission-read-clipboard = قراءة الحافظة
core-permission-write-clipboard = الكتابة في الحافظة
core-permission-autoplay-media = التشغيل التلقائي للوسائط
core-permission-screen-capture = التقاط الشاشة
core-permission-midi-devices = أجهزة MIDI
core-permission-keep-screen = إبقاء الشاشة قيد التشغيل
core-permission-speaker-selection = اختيار مكبّر الصوت
core-permission-light-sensor = مستشعر الضوء
core-permission-access-microphone-voice-chat = الوصول إلى الميكروفون للمحادثة الصوتية أو التسجيل
core-permission-access-camera-video-calls = الوصول إلى الكاميرا لمكالمات الفيديو أو التصوير
core-permission-access-device-location = الوصول إلى موقع جهازك
core-permission-read-text-from-clipboard = قراءة النص من الحافظة
core-permission-copy-text-clipboard = نسخ النص إلى الحافظة
core-permission-enter-fullscreen-mode = الدخول في وضع ملء الشاشة
core-permission-automatically-play-audio-video = تشغيل الصوت والفيديو تلقائيًا
core-permission-capture-screen-window = التقاط شاشتك أو نافذتك
core-permission-connect-midi-instruments-controllers = الاتصال بآلات ووحدات تحكم MIDI
core-permission-play-video-floating-window = تشغيل الفيديو في نافذة عائمة
core-permission-prevent-screen-from-sleeping = منع شاشتك من الدخول في وضع السكون
core-permission-choose-which-speaker-use = اختيار مكبّر الصوت المستخدم للصوت
core-permission-detect-device-acceleration-movement = رصد تسارع الجهاز وحركته
core-permission-detect-device-rotation-orientation = رصد دوران الجهاز واتجاهه
core-permission-access-compass-magnetic-field = الوصول إلى بيانات البوصلة والمجال المغناطيسي
core-permission-detect-ambient-light-levels = رصد مستويات الإضاءة المحيطة
core-permission-connect-bluetooth-devices = الاتصال بأجهزة Bluetooth
core-permission-camera = الكاميرا
core-permission-location = الموقع
core-permission-fullscreen = ملء الشاشة
core-permission-accelerometer = مقياس التسارع
core-permission-gyroscope = الجيروسكوب
core-permission-magnetometer = مقياس المغناطيسية
core-permission-bluetooth = Bluetooth
core-miniapp-listing-keeps-app-id = تحتفظ القائمة بمعرّف تطبيقها
core-miniapp-only-publisher-edit-listing = ناشر هذه القائمة وحده يستطيع تعديلها
core-miniapp-realtime-unavailable = الوقت الفعلي غير متاح: { $error }
core-miniapp-not-community-channel = ليست قناة مجتمع
core-miniapp-invalid-mini-app = تطبيق مصغّر غير صالح: { $error }
core-miniapp-invalid-manifest-too-large = ملف بيان غير صالح: كبير جدًا
core-miniapp-invalid-manifest = ملف بيان غير صالح: { $error }
core-search-prepare-failed = فشل تحضير استعلام البحث: { $error }
core-search-query-failed = فشل تنفيذ استعلام البحث: { $error }
