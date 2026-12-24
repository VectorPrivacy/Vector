### ar: machine-drafted, awaiting review by native speakers.
voice-mute-for-me = كتم عندي
voice-unmute-for-me = إلغاء الكتم عندي
voice-volume = مستوى الصوت
voice-server-mute = كتم الميكروفون للجميع
voice-server-unmute = إلغاء كتم الميكروفون للجميع
voice-server-deafen = كتم سماعته
voice-server-undeafen = إلغاء كتم سماعته
voice-move-to = نقل إلى { $channel }
voice-disconnect = إخراج من المكالمة
voice-sharing-their-screen = يشارك شاشته
voice-camera-on = الكاميرا قيد التشغيل
voice-muted = مكتوم
voice-muted-by-mod = كتمه مشرف
voice-deafened = سماعته مكتومة
voice-deafened-by-mod = كتم مشرف سماعته
voice-live = مباشر
voice-you = أنت
voice-stage-compact = عرض الوجوه فقط
voice-stage-minimise = تصغير إلى صف واحد
voice-stage-expand = إظهار المكالمة كاملة
voice-note-elsewhere = تطبيق آخر
voice-note-connecting = جارٍ الاتصال
voice-elsewhere-tip = يشارك في هذه المكالمة من تطبيق آخر: لا يسمع أحدكما الآخر
voice-path-direct = { $ms } مللي ثانية، المفقود { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%، مباشر
voice-path-relay = { $ms } مللي ثانية، المفقود { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%، عبر مرحّل
voice-path-usual-direct = { $ms } مللي ثانية (المعتاد { $usual } مللي ثانية)، المفقود { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%، مباشر
voice-path-usual-relay = { $ms } مللي ثانية (المعتاد { $usual } مللي ثانية)، المفقود { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%، عبر مرحّل
voice-link-loss = المفقود { $percent }%
voice-hide-their-screen = إخفاء شاشته
voice-show-their-screen = إظهار شاشته
voice-mute-key = كتم ({ $key })
voice-unmute-key = إلغاء الكتم ({ $key })
voice-deafen-key = كتم السماعة ({ $key })
voice-undeafen-key = إلغاء كتم السماعة ({ $key })
voice-camera-turn-off = إيقاف الكاميرا
voice-camera-turn-on = تشغيل الكاميرا
voice-screen-stop = إيقاف مشاركة شاشتك
voice-screen-share = مشاركة شاشتك
voice-leave = مغادرة المكالمة
voice-join = انضمام إلى المكالمة
voice-joining = جارٍ الانضمام…
voice-your-screen = شاشتك
voice-their-screen = شاشة { $name }
voice-smaller = أصغر
voice-bigger = أكبر
voice-hide = إخفاء
voice-nobody = لا أحد هنا بعد
voice-in-call = { $count ->
    [zero] لا أحد في المكالمة
    [one] واحد في المكالمة
    [two] اثنان في المكالمة
    [few] { $count } في المكالمة
    [many] { $count } في المكالمة
   *[other] { $count } في المكالمة
}
voice-sharing = تشارك شاشتك
voice-sharing-watched = { $count ->
    [zero] تشارك شاشتك · لا مشاهدين
    [one] تشارك شاشتك · مشاهد واحد
    [two] تشارك شاشتك · مشاهدان
    [few] تشارك شاشتك · { $count } مشاهدين
    [many] تشارك شاشتك · { $count } مشاهدًا
   *[other] تشارك شاشتك · { $count } مشاهد
}
voice-no-mic = لا وصول إلى الميكروفون: لا أحد يسمعك
voice-unstable = اتصالك غير مستقر
voice-unstable-tip = معظم اتصالاتك بطيئة أو تفقد بعض البيانات
voice-no-audio = بدون صوت
voice-waiting = بانتظار الآخرين · { $time }
voice-in-call-time = { $count ->
    [zero] لا أحد في المكالمة · { $time }
    [one] واحد في المكالمة · { $time }
    [two] اثنان في المكالمة · { $time }
    [few] { $count } في المكالمة · { $time }
    [many] { $count } في المكالمة · { $time }
   *[other] { $count } في المكالمة · { $time }
}
voice-fallback-name = صوت
voice-here-you = أنت في مكالمة صوتية هنا
voice-here-someone = هناك من يتحدث في مكالمة صوتية
voice-restore = العودة إلى القناة (Esc)
