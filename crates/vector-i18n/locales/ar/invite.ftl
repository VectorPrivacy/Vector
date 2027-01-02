### ar: machine-drafted, awaiting review by native speakers.

invite-label-title = سمِّ هذا الرابط
invite-label-text = اختياري. تعرف من التسمية أي رابط انضم الناس عبره (مثل «Reddit» أو «Twitter»). اتركها فارغة إن لم تحتج إليها.
invite-label-create = إنشاء الرابط
invite-label-placeholder = التسمية (اختياري)

invite-creating = جارٍ إنشاء الرابط...
invite-revoking = جارٍ الإلغاء…
invite-privatizing = جارٍ جعل المجتمع خاصًا
invite-privatized = أصبح المجتمع خاصًا
invite-privatize-failed = تعذّر جعله خاصًا

invite-public-title = جعل المجتمع عامًا؟
invite-public-text = إنشاء رابط دعوة يجعل هذا المجتمع <b>عامًا</b>: يستطيع الانضمام كل من لديه الرابط. يمكنك إعادته خاصًا لاحقًا بإلغاء كل الروابط.
invite-public-confirm = جعله عامًا
invite-private-title = جعل المجتمع خاصًا؟
invite-private-text = إلغاء آخر رابط دعوة يعيد هذا المجتمع <b>خاصًا</b>. قد يستغرق ذلك بضع ثوانٍ.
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
invite-partial = أُرسلت { $ok }، وتعذّر إرسال { $failed }.

invite-public = عام
invite-private = خاص

invite-public-tip = يستطيع الانضمام كل من لديه رابط
invite-private-tip = بالدعوة فقط، بلا روابط عامة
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
invite-none-yet = لا توجد روابط نشطة بعد. أنشئ رابطًا وابدأ الدعوة.
invite-none-own = لم تنشئ روابط بعد. أنشئ رابطًا وابدأ الدعوة.
invite-links-title = روابط الدعوة
invite-links-text = يستطيع الانضمام كل من لديه رابط. ألغِ كل الروابط ليعود المجتمع خاصًا.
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
invite-lead = أحضر أصدقاءك إلى مجتمعك.
invite-direct-title = دعوات مباشرة
invite-direct-text = اختر من تريد دعوته، أو الصق npub لدعوة شخص جديد.
invite-send = دعوة { $count }
invite-done = تم
