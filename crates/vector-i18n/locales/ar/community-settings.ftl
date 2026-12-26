### ar: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = نظرة عامة
community-settings-page-relays = المرحّلات
community-settings-page-roles = الأدوار
community-settings-page-bans = المحظورون
community-settings-page-audit = سجل التدقيق

## Sections

community-settings-section-identity = الأيقونة والاسم
    .keys = أيقونة رمز شعار صورة اسم عنوان تسمية إعادة تسمية icon avatar logo name rename
community-settings-section-banner = الغلاف
    .keys = غلاف لافتة بانر صورة خلفية banner cover header
community-settings-section-description = الوصف
    .keys = وصف نبذة حول تعريف ملخص description about bio
community-settings-section-system-messages = رسائل النظام
    .keys = رسائل النظام انضمام مغادرة ترحيب قناة system join leave welcome
community-settings-section-landing-channel = قناة البداية
    .keys = قناة البداية أول أعضاء جدد قواعد ترحيب تحقق كابتشا landing channel start new members rules onboarding
community-settings-section-relay-list = مرحّلات الاستضافة
    .keys = مرحّلات خوادم استضافة شبكة nostr relays servers hosting
community-settings-section-voice-relays = مرحّلات الصوت
    .keys = مرحّلات صوت مكالمات iroh voice relays calls audio
community-settings-section-ban-list = الأعضاء المحظورون
    .keys = حظر محظور رفع الحظر إلغاء الحظر محظورين إزالة bans banned unban blocked removed
community-settings-section-audit-list = سجل التدقيق
    .keys = تدقيق سجل تاريخ تغييرات إجراءات من متى audit log history changes actions

## Checking a relay address

community-settings-relay-invalid = هذا ليس عنوان مرحّل.
community-settings-relay-scheme = استخدم wss://، أو ws:// لعنوان .onion أو .i2p.
community-settings-relay-listed = هذا المرحّل مدرج بالفعل.
community-settings-voice-relay-scheme = مرحّل الصوت عنوان يبدأ بـ https://.
community-settings-voice-relays-max = { $count ->
    [zero] لا يمكن إضافة مرحّلات صوت.
    [one] مرحّل صوت واحد على الأكثر.
    [two] مرحّلا صوت على الأكثر.
    [few] { $count } مرحّلات صوت على الأكثر.
    [many] { $count } مرحّل صوت على الأكثر.
   *[other] { $count } مرحّل صوت على الأكثر.
}

## Overview

community-settings-new = جديد
community-settings-add-banner = إضافة غلاف
community-settings-no-banner = بلا غلاف
community-settings-change-icon = تغيير الأيقونة
community-settings-change-banner = تغيير الغلاف
community-settings-remove = إزالة
community-settings-remove-banner = إزالة الغلاف
community-settings-name = اسم المجتمع
community-settings-icon-hint = تظهر الأيقونة في الشريط الجانبي وبجانب كل دعوة. الصور المربعة هي الأنسب.
community-settings-description-hint = عمّ يدور هذا المجتمع
community-settings-system-messages = رسائل الانضمام والمغادرة
community-settings-system-messages-hint = في القناة الخاصة، يراها الأعضاء الذين يستطيعون قراءتها فقط.
community-settings-landing = أين يبدأ الأعضاء الجدد
community-settings-landing-hint = تُفتح أولًا بعد الانضمام، إلى أن يختاروا قناة أخرى.
community-settings-landing-first = أول قناة يستطيعون قراءتها
community-settings-system-messages-off = معطّلة

## Relays

community-settings-auth-tip = ما معنى AUTH
community-settings-add = إضافة
community-settings-no-relays = لا توجد مرحّلات مسجّلة لهذا المجتمع.
community-settings-iroh-relays = يستخدم مرحّلات iroh العامة التي تديرها n0.
community-settings-learn-more = اعرف المزيد
community-settings-relays-lede = كل رسائل هذا المجتمع وقنواته وقوائم أعضائه محفوظة على هذه المرحّلات، مشفّرة من طرف إلى طرف.
community-settings-relays-hint = يُفحص المرحّل الجديد ويُنسخ إليه سجل المجتمع كاملًا قبل أن ينتقل إليه أحد، ثم تدلّ المرحّلات القديمة الأعضاء على المكان الجديد.
community-settings-relay-auth = AUTH
community-settings-voice-relays-lede = تمرّ مكالمات القنوات الصوتية عبر هذه المرحّلات، مشفّرة من طرف إلى طرف. يعرف كل مرحّل من أين يتصل المشاركون.

## Bans

community-settings-no-matches = لا نتائج مطابقة.
community-settings-no-bans = لا أحد محظور من هذا المجتمع.
community-settings-select-all = تحديد الكل ({ $count })
community-settings-deselect-all = إلغاء تحديد الكل ({ $count })
community-settings-select-matches = تحديد النتائج ({ $count })
community-settings-deselect-matches = إلغاء تحديد النتائج ({ $count })
community-settings-bans-lede = العضو المحظور لا يستطيع الكتابة في أي مكان من هذا المجتمع ولا الانضمام إليه من جديد حتى يُرفع عنه الحظر.
community-settings-bans-count = { $count } من { $max }
community-settings-unban-all = رفع الحظر عن الكل
community-settings-unban = رفع الحظر عن { $count }
community-settings-unbanning = جارٍ رفع الحظر عن { $count }...
community-settings-selected = { $count ->
    [zero] لم يُحدَّد أي عضو
    [one] تم تحديد عضو واحد
    [two] تم تحديد عضوين
    [few] تم تحديد { $count } أعضاء
    [many] تم تحديد { $count } عضوًا
   *[other] تم تحديد { $count } عضو
}
community-settings-clear = مسح

## Audit Log

community-settings-audit-reading = جارٍ قراءة سجل هذا المجتمع…
community-settings-audit-empty = لم يحدث شيء هنا بعد.
community-settings-show-more = عرض المزيد
community-settings-audit-compacted = يعود جزء من السجل إلى ما قبل تجديد المفاتيح، ولا يملك هذا الجهاز المفتاح القديم لقراءته.
community-settings-sync-report = تقرير المزامنة
community-settings-refresh = تحديث
community-settings-audit-lede = كل تغيير في هذا المجتمع، موقّعًا باسم من أجراه.

## The save bar

community-settings-saving-progress = جارٍ الحفظ { $percent }%
community-settings-saving = جارٍ الحفظ...
community-settings-save-before-closing = احفظ تغييراتك أو تراجع عنها قبل الإغلاق
community-settings-unsaved = لديك تغييرات غير محفوظة
community-settings-reset = إعادة تعيين
community-settings-save = حفظ التغييرات

community-settings-unnamed = المجتمع

## Sync Report

community-settings-report-reading = جارٍ قراءة بيانات إدارة المجتمع…
community-settings-report-flagged = يستحق النظر
community-settings-report-full = التقرير الكامل
community-settings-report-lede = كيف يرى هذا الجهاز المجتمع. أرقام إصدارات ومعرّفات قصيرة فقط، ومشاركتها آمنة.
community-settings-report-close = إغلاق
community-settings-report-copy = نسخ التقرير

## Leaving or deleting a community

community-settings-not-deleted = لم يُحذف
community-settings-not-deleted-text = الاسم غير مطابق، لذا لم يتغير شيء.
community-settings-delete-failed = فشل الحذف
community-settings-leave-failed = فشلت المغادرة

## Relays

community-settings-auth-title = يستخدم هذا المرحّل AUTH
community-settings-auth-text = تطلب مرحّلات AUTH من كل تطبيق أن يعرّف بنفسه بمفتاح Nostr. يعرّف Vector بك أنت، فيستطيع المرحّل ربط npub الخاص بك بهذا المجتمع في كل مرة تتصل. أما من دون AUTH فلا يرى المرحّل من هذا المجتمع سوى مفاتيح Concord المجهولة.

    لاتصالات أسرع وخصوصية أكبر، استخدم مرحّلات بدون AUTH.
community-settings-relays-max = الحد الأقصى للمرحّلات: { $max }.
community-settings-relays-checking = جارٍ فحص المرحّلات الجديدة
community-settings-relay-refused = لا يستطيع هذا المرحّل استضافة المجتمع
community-settings-relay-cant-hold = لا يصلح { $relay } لاستضافة هذا المجتمع.
community-settings-move-title = قبل انتقال هذا المجتمع
community-settings-move-text = { $cautions }<br><br>هل تريد الانتقال رغم ذلك؟
community-settings-move-anyway = الانتقال رغم ذلك
community-settings-moving = جارٍ الانتقال إلى مرحّلات جديدة
community-settings-moved = سيتبع الجميع المجتمع إلى مرحّلاته الجديدة
community-settings-moved-gaps = تم الانتقال، مع بعض النواقص
community-settings-unban-failed = فشل رفع الحظر
community-settings-report-copied = تم نسخ تقرير المزامنة
community-settings-report-unread = تعذّرت قراءة التقرير.
community-settings-audit-unread = تعذّرت قراءة سجل التدقيق.

## Cautions

community-settings-caution-throttled = أبطأ { $relays } استقبال بعض الرسائل التجريبية. إذا كان المرحّل يحدّ من السرعة، فقد تضيع رسائل من المجتمع ويختلّ تزامنه وقت الازدحام.
community-settings-caution-tor = { $count ->
    [zero] { $relays } لا يمكن الوصول إليها إلا عبر Tor. لن يصل إليها الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو I2P.
    [one] { $relays } لا يمكن الوصول إليه إلا عبر Tor. لن يصل إليه الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو I2P.
    [two] { $relays } لا يمكن الوصول إليهما إلا عبر Tor. لن يصل إليهما الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو I2P.
    [few] { $relays } لا يمكن الوصول إليها إلا عبر Tor. لن يصل إليها الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو I2P.
    [many] { $relays } لا يمكن الوصول إليها إلا عبر Tor. لن يصل إليها الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو I2P.
   *[other] { $relays } لا يمكن الوصول إليها إلا عبر Tor. لن يصل إليها الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو I2P.
}
community-settings-caution-tor-last = { $count ->
    [zero] { $relays } لا يمكن الوصول إليها إلا عبر Tor. لن يصل إليها الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو I2P، وإن لم يبقَ مرحّل آخر فسيفقدون الوصول إلى المجتمع.
    [one] { $relays } لا يمكن الوصول إليه إلا عبر Tor. لن يصل إليه الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو I2P، وإن لم يبقَ مرحّل آخر فسيفقدون الوصول إلى المجتمع.
    [two] { $relays } لا يمكن الوصول إليهما إلا عبر Tor. لن يصل إليهما الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو I2P، وإن لم يبقَ مرحّل آخر فسيفقدون الوصول إلى المجتمع.
    [few] { $relays } لا يمكن الوصول إليها إلا عبر Tor. لن يصل إليها الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو I2P، وإن لم يبقَ مرحّل آخر فسيفقدون الوصول إلى المجتمع.
    [many] { $relays } لا يمكن الوصول إليها إلا عبر Tor. لن يصل إليها الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو I2P، وإن لم يبقَ مرحّل آخر فسيفقدون الوصول إلى المجتمع.
   *[other] { $relays } لا يمكن الوصول إليها إلا عبر Tor. لن يصل إليها الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو I2P، وإن لم يبقَ مرحّل آخر فسيفقدون الوصول إلى المجتمع.
}
community-settings-caution-i2p = { $count ->
    [zero] { $relays } لا يمكن الوصول إليها إلا عبر I2P. لن يصل إليها الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو Tor.
    [one] { $relays } لا يمكن الوصول إليه إلا عبر I2P. لن يصل إليه الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو Tor.
    [two] { $relays } لا يمكن الوصول إليهما إلا عبر I2P. لن يصل إليهما الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو Tor.
    [few] { $relays } لا يمكن الوصول إليها إلا عبر I2P. لن يصل إليها الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو Tor.
    [many] { $relays } لا يمكن الوصول إليها إلا عبر I2P. لن يصل إليها الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو Tor.
   *[other] { $relays } لا يمكن الوصول إليها إلا عبر I2P. لن يصل إليها الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو Tor.
}
community-settings-caution-i2p-last = { $count ->
    [zero] { $relays } لا يمكن الوصول إليها إلا عبر I2P. لن يصل إليها الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو Tor، وإن لم يبقَ مرحّل آخر فسيفقدون الوصول إلى المجتمع.
    [one] { $relays } لا يمكن الوصول إليه إلا عبر I2P. لن يصل إليه الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو Tor، وإن لم يبقَ مرحّل آخر فسيفقدون الوصول إلى المجتمع.
    [two] { $relays } لا يمكن الوصول إليهما إلا عبر I2P. لن يصل إليهما الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو Tor، وإن لم يبقَ مرحّل آخر فسيفقدون الوصول إلى المجتمع.
    [few] { $relays } لا يمكن الوصول إليها إلا عبر I2P. لن يصل إليها الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو Tor، وإن لم يبقَ مرحّل آخر فسيفقدون الوصول إلى المجتمع.
    [many] { $relays } لا يمكن الوصول إليها إلا عبر I2P. لن يصل إليها الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو Tor، وإن لم يبقَ مرحّل آخر فسيفقدون الوصول إلى المجتمع.
   *[other] { $relays } لا يمكن الوصول إليها إلا عبر I2P. لن يصل إليها الأعضاء الذين يستخدمون Vector عبر الاتصال العادي أو Tor، وإن لم يبقَ مرحّل آخر فسيفقدون الوصول إلى المجتمع.
}

## Icon or banner

community-art-upload-stopped = توقّف الرفع
community-art-icon-failed = تعذّر تحديث الأيقونة
community-art-pick-icon = اختر أيقونة المجتمع
community-art-pick-image = اختر صورة
community-art-unreadable = تعذّرت قراءة هذه الصورة
