### ar: machine-drafted, awaiting review by native speakers.

moderation-title = الإشراف
moderation-unnamed = المجتمع
moderation-epoch = الحقبة { $epoch }
moderation-close = إغلاق
moderation-tab-members = الأعضاء
moderation-tab-policies = السياسات
moderation-search = ابحث في الأعضاء...

moderation-ago-unknown = غير معروف
moderation-ago-seconds = { $count } ث
moderation-ago-minutes = { $count } د
moderation-ago-hours = { $count } س
moderation-ago-days = { $count } ي
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } سنة

moderation-raid = { $count ->
    [zero] هجوم منسّق: لا حسابات مُبلَّغ عنها.
    [one] هجوم منسّق: حساب واحد مُبلَّغ عنه.
    [two] هجوم منسّق: حسابان مُبلَّغ عنهما.
    [few] هجوم منسّق: { $count } حسابات مُبلَّغ عنها.
    [many] هجوم منسّق: { $count } حسابًا مُبلَّغًا عنها.
   *[other] هجوم منسّق: { $count } حساب مُبلَّغ عنها.
}
moderation-raid-cohort = نشر { $count } “{ $sample }”.
moderation-raid-burst = انضم { $count } ضمن فترة { $span } فيما بينهم.
moderation-raid-unticked = يبدأون غير محدَّدين، فهم من ستتم إزالتهم.
moderation-publishing = جارٍ النشر. أبقِ هذه النافذة مفتوحة حتى ينتهي.

moderation-stat-members = الأعضاء
moderation-stat-trusted = الموثوقون
moderation-stat-staff = الطاقم
moderation-stat-flagged = المُبلَّغ عنهم

moderation-filter-all = الجميع
moderation-filter-removing = المُزالون
moderation-filter-staying = الباقون
moderation-kept-note = يبقى الجميع افتراضيًا. ألغِ تحديد شخص لقطعه عند التدوير التالي.
moderation-no-match = لا أعضاء مطابقون.
moderation-protected = محمي
moderation-badge-owner = المالك
moderation-badge-you = أنت
moderation-badge-staff = الطاقم
moderation-badge-regular = معتاد
moderation-badge-check = فحص
moderation-meta-here = هنا منذ <b>{ $age }</b>
moderation-meta-age-unknown = المدة غير معروفة
moderation-meta-messages = { $count ->
    [zero] <b>{ $count }</b> رسالة
    [one] <b>{ $count }</b> رسالة
    [two] <b>{ $count }</b> رسالتان
    [few] <b>{ $count }</b> رسائل
    [many] <b>{ $count }</b> رسالة
   *[other] <b>{ $count }</b> رسالة
}
moderation-meta-distinct = <b>{ $count }</b> مختلفة
moderation-meta-via = عبر { $label }

moderation-staying = <b>{ $count }</b> باقون
moderation-removing = <b>{ $count }</b> مُزالون
moderation-banlist = قائمة الحظر { $count }/{ $max }
moderation-revoke = { $count ->
    [zero] إلغاء { $count } دعوة
    [one] إلغاء دعوة واحدة
    [two] إلغاء دعوتين
    [few] إلغاء { $count } دعوات
    [many] إلغاء { $count } دعوة
   *[other] إلغاء { $count } دعوة
}
moderation-no-invites = لا روابط دعوة
moderation-remove-rotate = إزالة { $count } وتدوير
moderation-rotate = تدوير المفاتيح
moderation-ban-rotate-count = حظر { $count } وتدوير
moderation-ban-rotate = حظر وتدوير
moderation-banlist-full = { $room ->
    [zero] تتسع قائمة الحظر لـ { $max }؛ ولا خانات فارغة. دوّر بدلًا من ذلك: لا سقف له.
    [one] تتسع قائمة الحظر لـ { $max }؛ وبقيت خانة واحدة فقط. دوّر بدلًا من ذلك: لا سقف له.
    [two] تتسع قائمة الحظر لـ { $max }؛ وبقيت خانتان فقط. دوّر بدلًا من ذلك: لا سقف له.
    [few] تتسع قائمة الحظر لـ { $max }؛ وبقيت { $room } خانات فقط. دوّر بدلًا من ذلك: لا سقف له.
    [many] تتسع قائمة الحظر لـ { $max }؛ وبقيت { $room } خانة فقط. دوّر بدلًا من ذلك: لا سقف له.
   *[other] تتسع قائمة الحظر لـ { $max }؛ وبقيت { $room } خانة فقط. دوّر بدلًا من ذلك: لا سقف له.
}

moderation-revoke-title = إلغاء كل روابط الدعوة
moderation-revoke-text = { $count ->
    [zero] إلغاء روابط الدعوة العامة؟ لن يستطيع أي حامل لها الانضمام. لا يتأثر الأعضاء الحاليون.
    [one] إلغاء رابط الدعوة العام؟ لن يستطيع من يحمله الانضمام بعد الآن. لا يتأثر الأعضاء الحاليون.
    [two] إلغاء رابطي الدعوة العامين؟ لن يستطيع من يحمل أيًّا منهما الانضمام بعد الآن. لا يتأثر الأعضاء الحاليون.
    [few] إلغاء كل روابط الدعوة العامة الـ { $count }؟ لن يستطيع من يحمل أيًّا منها الانضمام بعد الآن. لا يتأثر الأعضاء الحاليون.
    [many] إلغاء كل روابط الدعوة العامة الـ { $count }؟ لن يستطيع من يحمل أيًّا منها الانضمام بعد الآن. لا يتأثر الأعضاء الحاليون.
   *[other] إلغاء كل روابط الدعوة العامة الـ { $count }؟ لن يستطيع من يحمل أيًّا منها الانضمام بعد الآن. لا يتأثر الأعضاء الحاليون.
}
moderation-remove-title = إزالة الأعضاء والتدوير
moderation-remove-text = { $count ->
    [zero] لن يُزال أحد من المجتمع، ثم تُنشأ حقبة جديدة لا يستطيع اتباعها سوى { $kept } الباقين.
    [one] إزالة عضو واحد من المجتمع، ثم إنشاء حقبة جديدة لا يستطيع اتباعها سوى { $kept } الباقين. يُحذف من قائمة الأعضاء لدى الجميع ويفقد الوصول، دون أن يُحظر.
    [two] إزالة عضوين من المجتمع، ثم إنشاء حقبة جديدة لا يستطيع اتباعها سوى { $kept } الباقين. يُحذفان من قائمة الأعضاء لدى الجميع ويفقدان الوصول، دون أن يُحظرا.
    [few] إزالة { $count } أعضاء من المجتمع، ثم إنشاء حقبة جديدة لا يستطيع اتباعها سوى { $kept } الباقين. يُحذفون من قائمة الأعضاء لدى الجميع ويفقدون الوصول، دون أن يُحظروا.
    [many] إزالة { $count } عضوًا من المجتمع، ثم إنشاء حقبة جديدة لا يستطيع اتباعها سوى { $kept } الباقين. يُحذفون من قائمة الأعضاء لدى الجميع ويفقدون الوصول، دون أن يُحظروا.
   *[other] إزالة { $count } عضو من المجتمع، ثم إنشاء حقبة جديدة لا يستطيع اتباعها سوى { $kept } الباقين. يُحذفون من قائمة الأعضاء لدى الجميع ويفقدون الوصول، دون أن يُحظروا.
}
moderation-remove-slow = ينشر هذا إزالة واحدة لكل عضو، لذا سيستغرق { $count } بعض الوقت.
moderation-rotate-title = تدوير المفاتيح
moderation-rotate-text = إنشاء حقبة جديدة لكل من في المجتمع حاليًا. استخدمه عندما يتسرب رابط دعوة لكن الأعضاء كلهم حقيقيون.
moderation-links-live = { $count ->
    [zero] لا روابط دعوة فعّالة.
    [one] رابط دعوة واحد ما زال فعّالًا. يستطيع من يحمله الانضمام فور ذلك. ألغِه أولًا.
    [two] رابطا دعوة ما زالا فعّالين. يستطيع من يحمل أيًّا منهما الانضمام فور ذلك. ألغِهما أولًا.
    [few] { $count } روابط دعوة ما زالت فعّالة. يستطيع من يحمل أيًّا منها الانضمام فور ذلك. ألغِها أولًا.
    [many] { $count } رابط دعوة ما زال فعّالًا. يستطيع من يحمل أيًّا منها الانضمام فور ذلك. ألغِها أولًا.
   *[other] { $count } رابط دعوة ما زال فعّالًا. يستطيع من يحمل أيًّا منها الانضمام فور ذلك. ألغِها أولًا.
}
moderation-ban-title = الحظر والتدوير
moderation-ban-text = { $count ->
    [zero] لن يُحظر أحد.
    [one] حظر عضو واحد وتدوير المفاتيح من حوله. يُضاف إلى قائمة الحظر ويُجرَّد من أي دور ولا يستطيع الانضمام من جديد حتى يُرفع عنه الحظر.
    [two] حظر عضوين وتدوير المفاتيح من حولهما. يُضافان إلى قائمة الحظر ويُجرَّدان من أي دور ولا يستطيعان الانضمام من جديد حتى يُرفع عنهما الحظر.
    [few] حظر { $count } أعضاء وتدوير المفاتيح من حولهم. يُضافون إلى قائمة الحظر ويُجرَّدون من أي دور ولا يستطيعون الانضمام من جديد حتى يُرفع عنهم الحظر.
    [many] حظر { $count } عضوًا وتدوير المفاتيح من حولهم. يُضافون إلى قائمة الحظر ويُجرَّدون من أي دور ولا يستطيعون الانضمام من جديد حتى يُرفع عنهم الحظر.
   *[other] حظر { $count } عضو وتدوير المفاتيح من حولهم. يُضافون إلى قائمة الحظر ويُجرَّدون من أي دور ولا يستطيعون الانضمام من جديد حتى يُرفع عنهم الحظر.
}

moderation-revoking = جارٍ إلغاء روابط الدعوة…
moderation-revoked = { $count ->
    [zero] لم يُلغَ أي رابط دعوة
    [one] أُلغي رابط دعوة واحد
    [two] أُلغي رابطا دعوة
    [few] أُلغيت { $count } روابط دعوة
    [many] أُلغي { $count } رابط دعوة
   *[other] أُلغي { $count } رابط دعوة
}
moderation-revoked-some = أُلغي { $count }، وفشل { $failed }
moderation-revoke-failed = تعذّر الإلغاء
moderation-banning = جارٍ حظر { $count }…
moderation-removing-progress = جارٍ إزالة { $done }/{ $total }
moderation-removing-percent = { $percent }% — أبقِ هذه النافذة مفتوحة حتى ينتهي.
moderation-rotating = جارٍ تدوير المفاتيح…
moderation-banned = تم حظر { $count } والتدوير.
moderation-removed = تمت إزالة { $count } والتدوير.
moderation-removed-refused = تمت إزالة { $count } والتدوير. رفض { $refused }.
moderation-rotated = دُوّرت المفاتيح.
moderation-ban-failed = تعذّر الحظر
moderation-ban-unrotated = تم الحظر، لكن المفاتيح لم تُدوَّر
moderation-ban-unrotated-text = { $count ->
    [zero] لا حسابات محظورة.
    [one] الحساب المحظور لا يستطيع النشر. لكنه ما زال يملك المفتاح الحالي ويستطيع القراءة إلى أن يتم تدوير المفاتيح. استخدم تدوير المفاتيح للإنهاء.
    [two] الحسابان المحظوران لا يستطيعان النشر. لكنهما ما زالا يملكان المفتاح الحالي ويستطيعان القراءة إلى أن يتم تدوير المفاتيح. استخدم تدوير المفاتيح للإنهاء.
    [few] الحسابات الـ { $count } المحظورة لا تستطيع النشر. لكنها ما زالت تملك المفتاح الحالي وتستطيع القراءة إلى أن يتم تدوير المفاتيح. استخدم تدوير المفاتيح للإنهاء.
    [many] الحسابات الـ { $count } المحظورة لا تستطيع النشر. لكنها ما زالت تملك المفتاح الحالي وتستطيع القراءة إلى أن يتم تدوير المفاتيح. استخدم تدوير المفاتيح للإنهاء.
   *[other] الحسابات الـ { $count } المحظورة لا تستطيع النشر. لكنها ما زالت تملك المفتاح الحالي وتستطيع القراءة إلى أن يتم تدوير المفاتيح. استخدم تدوير المفاتيح للإنهاء.
}
moderation-remove-failed = تعذّر إكمال الإزالة
moderation-no-data = لا بيانات إشراف.
