### ar: machine-drafted, awaiting review by native speakers.

policies-relaxed = متساهلة
    .desc = لا تتحرك إلا عند مطابقتين في الرسالة الواحدة، وبثقة أقل.
policies-balanced = متوازنة
    .desc = تكفي مطابقة واحدة، بالثقة المحددة في القالب.
policies-strict = صارمة
    .desc = تكفي مطابقة واحدة، بثقة أعلى.
policies-sensitivity = الحساسية
policies-sensitivity-intro = تحدد الحساسية متى تُفعَّل القاعدة، وما مدى الثقة في نتيجتها.
policies-sensitivity-relaxed = متساهلة: مطابقتان في الرسالة الواحدة، بثقة أقل.
policies-sensitivity-balanced = متوازنة: مطابقة واحدة، بالثقة المحددة في القالب.
policies-sensitivity-strict = صارمة: مطابقة واحدة، بثقة أعلى.

policies-not-ready = هذه السياسة ليست جاهزة بعد.
policies-no-rules = أضف قاعدة واحدة على الأقل قبل المعاينة.
policies-no-domains = إحدى قواعدك لا تحتوي على نطاقات.
policies-no-words = إحدى قواعدك لا تحتوي على كلمات.
policies-invalid = هذه السياسة غير صالحة.
policies-save-failed = تعذّر حفظ السياسة

policies-builtin = إعدادات Vector الافتراضية
policies-builtin-running = ترصد الهجمات المنسّقة · تعمل الآن
policies-builtin-replaced = حلّت محلها نسختك الخاصة أدناه.
policies-inspect = عرض القواعد
policies-active = { $count ->
    [zero] لا قواعد · نشطة
    [one] قاعدة واحدة · نشطة
    [two] قاعدتان · نشطتان
    [few] { $count } قواعد · نشطة
    [many] { $count } قاعدة · نشطة
   *[other] { $count } قاعدة · نشطة
}
policies-paused = { $count ->
    [zero] لا قواعد · متوقفة مؤقتًا
    [one] قاعدة واحدة · متوقفة مؤقتًا
    [two] قاعدتان · متوقفتان مؤقتًا
    [few] { $count } قواعد · متوقفة مؤقتًا
    [many] { $count } قاعدة · متوقفة مؤقتًا
   *[other] { $count } قاعدة · متوقفة مؤقتًا
}
policies-not-running = لا تعمل: { $reason }
policies-not-running-invalid = لا تعمل: غير صالحة

policies-templates = ابدأ من قالب
policies-catches = ترصد: { $example }
policies-after-another = بعد تفعيل قاعدة أخرى فقط
policies-no-channels = لا توجد قنوات في هذا المجتمع.
policies-loading-channels = جارٍ تحميل القنوات…
policies-words-placeholder = كلمة واحدة في كل سطر
policies-spoiler-placeholder = مرشّح الحرق

policies-preview-failed = غير جاهزة: { $reason }
policies-preview-head = خلال آخر 7 أيام كانت هذه السياسة سترصد { $count ->
    [zero] <b>{ $count }</b> عضو
    [one] <b>عضو واحد</b>
    [two] <b>عضوين</b>
    [few] <b>{ $count }</b> أعضاء
    [many] <b>{ $count }</b> عضوًا
   *[other] <b>{ $count }</b> عضو
} بناءً على { $cited ->
    [zero] <b>{ $cited }</b> رسالة
    [one] <b>رسالة واحدة</b>
    [two] <b>رسالتين</b>
    [few] <b>{ $cited }</b> رسائل
    [many] <b>{ $cited }</b> رسالة
   *[other] <b>{ $cited }</b> رسالة
}.
policies-preview-nothing = { $count ->
    [zero] لا توجد رسائل لفحصها، لذا لا يمكن معرفة ما إذا كانت القاعدة تعمل. جرّب كلمة تعرف أن أحدًا كتبها.
    [one] فُحصت رسالة واحدة ولم تخالف هذه القاعدة. هذا خبر جيد غالبًا، لكنه لا يؤكد أن القاعدة تعمل. جرّب كلمة تعرف أن أحدًا كتبها.
    [two] فُحصت رسالتان ولم تخالف أي منهما هذه القاعدة. هذا خبر جيد غالبًا، لكنه لا يؤكد أن القاعدة تعمل. جرّب كلمة تعرف أن أحدًا كتبها.
    [few] فُحصت { $count } رسائل ولم تخالف أي منها هذه القاعدة. هذا خبر جيد غالبًا، لكنه لا يؤكد أن القاعدة تعمل. جرّب كلمة تعرف أن أحدًا كتبها.
    [many] فُحصت { $count } رسالة ولم تخالف أي منها هذه القاعدة. هذا خبر جيد غالبًا، لكنه لا يؤكد أن القاعدة تعمل. جرّب كلمة تعرف أن أحدًا كتبها.
   *[other] فُحصت { $count } رسالة ولم تخالف أي منها هذه القاعدة. هذا خبر جيد غالبًا، لكنه لا يؤكد أن القاعدة تعمل. جرّب كلمة تعرف أن أحدًا كتبها.
}
policies-shielded-name = { $count ->
    [zero] { $name } (بلا رسائل)
    [one] { $name } (رسالة واحدة)
    [two] { $name } (رسالتان)
    [few] { $name } ({ $count } رسائل)
    [many] { $name } ({ $count } رسالة)
   *[other] { $name } ({ $count } رسالة)
}
policies-shielded = { $count ->
    [zero] لم يخالف أي عضو موثوق هذه القاعدة: { $names }.
    [one] خالف هذه القاعدة أيضًا عضو موثوق واحد، ولم يُرصد لأنه موثوق: { $names }. إذا كانت القاعدة موجّهة ضد الهجمات، فهي ترصد كلامًا عاديًا.
    [two] خالف هذه القاعدة أيضًا عضوان موثوقان، ولم يُرصدا لأنهما موثوقان: { $names }. إذا كانت القاعدة موجّهة ضد الهجمات، فهي ترصد كلامًا عاديًا.
    [few] خالف هذه القاعدة أيضًا { $count } أعضاء موثوقين، ولم يُرصدوا لأنهم موثوقون: { $names }. إذا كانت القاعدة موجّهة ضد الهجمات، فهي ترصد كلامًا عاديًا.
    [many] خالف هذه القاعدة أيضًا { $count } عضوًا موثوقًا، ولم يُرصدوا لأنهم موثوقون: { $names }. إذا كانت القاعدة موجّهة ضد الهجمات، فهي ترصد كلامًا عاديًا.
   *[other] خالف هذه القاعدة أيضًا { $count } عضو موثوق، ولم يُرصدوا لأنهم موثوقون: { $names }. إذا كانت القاعدة موجّهة ضد الهجمات، فهي ترصد كلامًا عاديًا.
}
policies-unchecked = لم تُفحص هنا: { $rules }
policies-suspected = { $score } · مشتبه به
policies-provable = { $score } · مؤكد
policies-checking = جارٍ فحص السجل…
policies-preview = المعاينة على السجل الفعلي
policies-enable = تفعيل هذه السياسة
policies-preview-first = عاين قبل التفعيل
