### ar: machine-drafted, awaiting review by native speakers.

policies-relaxed = متساهلة
    .desc = إصابتان في الرسالة الواحدة قبل أن تتحرك، بثقة أقل.
policies-balanced = متوازنة
    .desc = تكفي إصابة واحدة، بثقة القالب نفسه.
policies-strict = صارمة
    .desc = تكفي إصابة واحدة، بثقة أعلى.
policies-sensitivity = الحساسية
policies-sensitivity-intro = تحدد الحساسية مقدار ما يلزم لتفعيل قاعدة، ومدى الثقة في النتيجة.
policies-sensitivity-relaxed = متساهلة: إصابتان في الرسالة الواحدة، بثقة أقل.
policies-sensitivity-balanced = متوازنة: إصابة واحدة، بثقة القالب نفسه.
policies-sensitivity-strict = صارمة: إصابة واحدة، بثقة أعلى.

policies-not-ready = هذه السياسة ليست جاهزة بعد.
policies-no-rules = أضف قاعدة واحدة على الأقل قبل المعاينة.
policies-no-domains = إحدى قواعدك لا تحتوي على نطاقات.
policies-no-words = إحدى قواعدك لا تحتوي على كلمات.
policies-invalid = هذه السياسة غير صالحة.
policies-save-failed = تعذّر حفظ السياسة

policies-builtin = الإعدادات الافتراضية لـ Vector
policies-builtin-running = ترصد موجات الهجمات المنسّقة · تعمل
policies-builtin-replaced = استُبدلت بنسختك الخاصة أدناه.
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
policies-catches = تلتقط: { $example }
policies-after-another = فقط بعد تفعيل قاعدة أخرى
policies-no-channels = لا توجد قنوات في هذا المجتمع.
policies-loading-channels = جارٍ تحميل القنوات…
policies-words-placeholder = كلمة واحدة في كل سطر
policies-spoiler-placeholder = مرشّح الحرق

policies-preview-failed = غير جاهزة: { $reason }
policies-preview-head = خلال آخر 7 أيام كانت ستُبلِّغ عن { $count ->
    [zero] <b>{ $count }</b> عضو
    [one] <b>عضو واحد</b>
    [two] <b>عضوين</b>
    [few] <b>{ $count }</b> أعضاء
    [many] <b>{ $count }</b> عضوًا
   *[other] <b>{ $count }</b> عضو
} وتستشهد بـ { $cited ->
    [zero] <b>{ $cited }</b> رسالة
    [one] <b>رسالة واحدة</b>
    [two] <b>رسالتين</b>
    [few] <b>{ $cited }</b> رسائل
    [many] <b>{ $cited }</b> رسالة
   *[other] <b>{ $cited }</b> رسالة
}.
policies-preview-nothing = { $count ->
    [zero] لم تُفحص أي رسالة، ولم يُفعّل شيء هذه القاعدة. غالبًا خبر جيد، لكنه يعني أيضًا أن المعاينة لا تستطيع إخبارك إن كانت القاعدة تعمل. جرّب كلمة تعرف أن أحدًا استخدمها.
    [one] فُحصت مقابل رسالة واحدة، ولم يُفعّل شيء هذه القاعدة. غالبًا خبر جيد، لكنه يعني أيضًا أن المعاينة لا تستطيع إخبارك إن كانت القاعدة تعمل. جرّب كلمة تعرف أن أحدًا استخدمها.
    [two] فُحصت مقابل رسالتين، ولم يُفعّل شيء هذه القاعدة. غالبًا خبر جيد، لكنه يعني أيضًا أن المعاينة لا تستطيع إخبارك إن كانت القاعدة تعمل. جرّب كلمة تعرف أن أحدًا استخدمها.
    [few] فُحصت مقابل { $count } رسائل، ولم يُفعّل شيء هذه القاعدة. غالبًا خبر جيد، لكنه يعني أيضًا أن المعاينة لا تستطيع إخبارك إن كانت القاعدة تعمل. جرّب كلمة تعرف أن أحدًا استخدمها.
    [many] فُحصت مقابل { $count } رسالة، ولم يُفعّل شيء هذه القاعدة. غالبًا خبر جيد، لكنه يعني أيضًا أن المعاينة لا تستطيع إخبارك إن كانت القاعدة تعمل. جرّب كلمة تعرف أن أحدًا استخدمها.
   *[other] فُحصت مقابل { $count } رسالة، ولم يُفعّل شيء هذه القاعدة. غالبًا خبر جيد، لكنه يعني أيضًا أن المعاينة لا تستطيع إخبارك إن كانت القاعدة تعمل. جرّب كلمة تعرف أن أحدًا استخدمها.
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
    [zero] لم يطابق أي عضو موثوق هذه القاعدة: { $names }.
    [one] طابق عضو موثوق واحد هذه القاعدة أيضًا ونجا بفضل مكانته فقط: { $names }. إذا كانت القاعدة موجّهة للمهاجمين، فهي تلتقط محادثة عادية.
    [two] طابق عضوان موثوقان هذه القاعدة أيضًا ونجيا بفضل مكانتهما فقط: { $names }. إذا كانت القاعدة موجّهة للمهاجمين، فهي تلتقط محادثة عادية.
    [few] طابق { $count } أعضاء موثوقين هذه القاعدة أيضًا ونجوا بفضل مكانتهم فقط: { $names }. إذا كانت القاعدة موجّهة للمهاجمين، فهي تلتقط محادثة عادية.
    [many] طابق { $count } عضوًا موثوقًا هذه القاعدة أيضًا ونجوا بفضل مكانتهم فقط: { $names }. إذا كانت القاعدة موجّهة للمهاجمين، فهي تلتقط محادثة عادية.
   *[other] طابق { $count } عضو موثوق هذه القاعدة أيضًا ونجوا بفضل مكانتهم فقط: { $names }. إذا كانت القاعدة موجّهة للمهاجمين، فهي تلتقط محادثة عادية.
}
policies-unchecked = لم تُفحص هنا: { $rules }
policies-suspected = { $score } · مشتبه به
policies-provable = { $score } · مثبت
policies-checking = جارٍ فحص السجل الحقيقي…
policies-preview = معاينة على السجل الحقيقي
policies-enable = تفعيل هذه السياسة
policies-preview-first = عاين قبل التفعيل
