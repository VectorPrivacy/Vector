### ar: machine-drafted, awaiting review by native speakers.

command-text-arg = الرسالة المراد تلوينها
command-message-arg = ما تريد قوله قبلها
command-rainbow = أرسل رسالتك بألوان قوس قزح
command-gradient = اجعل رسالتك تتدرّج من لون إلى آخر
command-gradient-from = اللون الذي تبدأ به: اسم أو #hex
command-gradient-to = اللون الذي تنتهي به: اسم أو #hex
command-colour = أرسل رسالتك بلون واحد
command-colour-arg = اللون: اسم أو #hex
command-time = وقت يراه كل شخص بحسب منطقته الزمنية
command-time-arg = مثل «friday 8pm» أو «in 2 hours»
command-face = أضف { $face } إلى رسالتك
command-coinflip = ارمِ عملة: صورة أو كتابة
command-coinflip-heads = 🪙 رمي عملة: **صورة**
command-coinflip-tails = 🪙 رمي عملة: **كتابة**
command-translate = ترجم رسالتك، ثم عدّلها قبل الإرسال
command-translate-language = لغة أو رمزها، مثل «ja» أو «الألمانية»
command-translate-text = النص المراد ترجمته
command-translate-unknown = ‎/translate: لا يترجم Vector إلى «{ $language }»

command-arg-too-long = «{ $name }» طويل جدًا (الحد الأقصى 1024 حرفًا)
command-arg-whole-number = يجب أن يكون «{ $name }» عددًا صحيحًا
command-arg-number = يجب أن يكون «{ $name }» رقمًا
command-arg-bool = يجب أن تكون قيمة «{ $name }» true أو false
command-arg-user = يجب أن يكون «{ $name }» مستخدمًا (npub)
command-arg-choice = يجب أن يكون «{ $name }» واحدًا مما يلي: { $choices }
command-arg-colour = يجب أن يكون «{ $name }» اسم لون أو #hex
command-arg-missing = الخيار المطلوب «{ $name }» ناقص
command-unclosed-quote = علامة اقتباس غير مغلقة في /{ $command }
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [zero] جارٍ تحميل { $count } بوت…
    [one] جارٍ تحميل بوت واحد…
    [two] جارٍ تحميل بوتين…
    [few] جارٍ تحميل { $count } بوتات…
    [many] جارٍ تحميل { $count } بوتًا…
   *[other] جارٍ تحميل { $count } بوت…
}
command-finding-bots = جارٍ البحث عن بوتات…
command-recent = المستخدمة مؤخرًا
command-checking-updates = جارٍ التحقق من التحديثات
command-using = استخدام <b>{ $command }</b> مع <bot>{ $bot }</bot>
