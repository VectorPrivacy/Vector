### ar: machine-drafted, awaiting review by native speakers.
voice-mute-for-me = كتم لدي
voice-unmute-for-me = إلغاء الكتم لدي
voice-volume = مستوى الصوت
voice-server-mute = كتم على الخادم
voice-server-unmute = إلغاء الكتم على الخادم
voice-server-deafen = إصمام على الخادم
voice-server-undeafen = إلغاء الإصمام على الخادم
voice-move-to = نقل إلى { $channel }
voice-disconnect = قطع الاتصال
voice-sharing-their-screen = يشارك شاشته
voice-camera-on = الكاميرا قيد التشغيل
voice-muted = مكتوم
voice-muted-by-mod = كتمه مشرف
voice-deafened = مُصَمّ
voice-deafened-by-mod = أصمّه مشرف
voice-live = مباشر
voice-you = أنت
voice-stage-compact = إظهار الوجوه فقط
voice-stage-minimise = طيّ في صف واحد
voice-stage-expand = إظهار المكالمة كاملة
voice-note-elsewhere = تطبيق آخر
voice-note-connecting = جارٍ الاتصال
voice-elsewhere-tip = في هذه المكالمة على تطبيق آخر: لا يمكنكما سماع بعضكما
voice-path-direct = { $ms } مللي ثانية، فقد { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%، مباشر
voice-path-relay = { $ms } مللي ثانية، فقد { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%، عبر مرحّل
voice-path-usual-direct = { $ms } مللي ثانية (المعتاد { $usual } مللي ثانية)، فقد { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%، مباشر
voice-path-usual-relay = { $ms } مللي ثانية (المعتاد { $usual } مللي ثانية)، فقد { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%، عبر مرحّل
voice-link-loss = فقد { $percent }%
voice-hide-their-screen = إخفاء شاشته
voice-show-their-screen = إظهار شاشته
voice-mute-key = كتم ({ $key })
voice-unmute-key = إلغاء الكتم ({ $key })
voice-deafen-key = إصمام ({ $key })
voice-undeafen-key = إلغاء الإصمام ({ $key })
voice-camera-turn-off = إيقاف الكاميرا
voice-camera-turn-on = تشغيل الكاميرا
voice-screen-stop = إيقاف مشاركة شاشتك
voice-screen-share = مشاركة شاشتك
voice-leave = مغادرة المكالمة
voice-join = الانضمام إلى الصوت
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
    [many] تشارك شاشتك · { $count } مشاهداً
   *[other] تشارك شاشتك · { $count } مشاهد
}
voice-no-mic = لا وصول إلى الميكروفون: لا يستطيع الآخرون سماعك
voice-unstable = اتصالك غير مستقر
voice-unstable-tip = معظم روابطك بطيئة أو تفقد حزماً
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
voice-here-someone = شخص ما في مكالمة صوتية
voice-restore = العودة إلى القناة (Esc)
