### ar: machine-drafted, awaiting review by native speakers.

invite-label-title = سمِّ هذا الرابط
invite-label-text = اختياري. تتيح لك التسمية معرفة الرابط الذي ينضم الناس عبره (مثل "Reddit" أو "Twitter"). اتركه فارغًا للتخطي.
invite-label-create = إنشاء الرابط
invite-label-placeholder = التسمية (اختياري)

invite-creating = جارٍ إنشاء الرابط...
invite-revoking = جارٍ الإلغاء…
invite-privatizing = جارٍ جعل المجتمع خاصًا
invite-privatized = أصبح المجتمع خاصًا
invite-privatize-failed = تعذّر جعله خاصًا

invite-public-title = جعل المجتمع عامًا؟
invite-public-text = إنشاء رابط دعوة يجعل هذا المجتمع <b>عامًا</b>: يستطيع أي شخص لديه الرابط الانضمام. يمكنك جعله خاصًا من جديد لاحقًا بإلغاء كل الروابط.
invite-public-confirm = جعله عامًا
invite-private-title = جعل المجتمع خاصًا؟
invite-private-text = إلغاء آخر رابط دعوة يجعل هذا المجتمع <b>خاصًا</b> من جديد. قد يستغرق ذلك بضع ثوانٍ.
invite-private-confirm = جعله خاصًا

invite-sending = { $count ->
    [zero] لا أحد لدعوته…
    [one] جارٍ دعوة شخص واحد…
    [two] جارٍ دعوة شخصين…
    [few] جارٍ دعوة { $count } أشخاص…
    [many] جارٍ دعوة { $count } شخصًا…
   *[other] جارٍ دعوة { $count } شخص…
}
invite-sent = { $count ->
    [zero] لم تُرسل أي دعوة!
    [one] تمت دعوة شخص واحد!
    [two] تمت دعوة شخصين!
    [few] تمت دعوة { $count } أشخاص!
    [many] تمت دعوة { $count } شخصًا!
   *[other] تمت دعوة { $count } شخص!
}
invite-partial = تمت دعوة { $ok }، وفشلت { $failed }.

invite-public = عام
invite-private = خاص

invite-public-tip = يستطيع أي شخص لديه رابط الانضمام
invite-private-tip = بالدعوة فقط — لا روابط عامة
invite-view-others = { $count ->
    [zero] عرض الدعوات الأخرى
    [one] عرض دعوة أخرى واحدة
    [two] عرض دعوتين أخريين
    [few] عرض { $count } دعوات أخرى
    [many] عرض { $count } دعوة أخرى
   *[other] عرض { $count } دعوة أخرى
}
invite-member-links = { $count ->
    [zero] لا روابط دعوة نشطة لدى { $name }
    [one] لدى { $name } رابط دعوة نشط واحد
    [two] لدى { $name } رابطا دعوة نشطان
    [few] لدى { $name } { $count } روابط دعوة نشطة
    [many] لدى { $name } { $count } رابط دعوة نشطًا
   *[other] لدى { $name } { $count } رابط دعوة نشط
}
invite-none-yet = لا روابط نشطة بعد. أنشئ رابطًا لتبدأ بالدعوة.
invite-none-own = ليس لديك روابط خاصة بك بعد. أنشئ رابطًا لتبدأ بالدعوة.
invite-links-title = روابط الدعوة
invite-links-text = يستطيع أي شخص لديه رابط الانضمام. ألغِ كل الروابط لتعود خاصًا.
invite-link-unlabelled = دعوة · { $tail }
invite-link-joins = { $count ->
    [zero] لم ينضم أي عضو عبر هذا الرابط
    [one] انضم عضو واحد عبر هذا الرابط
    [two] انضم عضوان عبر هذا الرابط
    [few] انضم { $count } أعضاء عبر هذا الرابط
    [many] انضم { $count } عضوًا عبر هذا الرابط
   *[other] انضم { $count } عضو عبر هذا الرابط
}
invite-copy-link = نسخ الرابط
invite-revoke-link = إلغاء الرابط
invite-creating-short = جارٍ الإنشاء…
invite-create-link = إنشاء رابط دعوة
invite-title = دعوة إلى { $name }
invite-lead = اجلب الناس إلى مجتمعك.
invite-direct-title = دعوات مباشرة
invite-direct-text = اختر جهات اتصال لدعوتها، أو الصق npub لإضافة شخص جديد.
invite-send = دعوة { $count }
invite-done = تم
