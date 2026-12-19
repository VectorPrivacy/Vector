### fa: machine-drafted, awaiting review by native speakers.

command-text-arg = پیامی که باید رنگی شود
command-message-arg = متنی که پیش از آن گفته می‌شود
command-rainbow = ارسال پیام با رنگ‌های رنگین‌کمانی
command-gradient = محو شدن پیام از یک رنگ به رنگ دیگر
command-gradient-from = رنگ آغاز: یک نام یا #hex
command-gradient-to = رنگ پایان: یک نام یا #hex
command-colour = ارسال پیام در یک رنگ
command-colour-arg = رنگ آن: یک نام یا #hex
command-time = زمانی که هر کس در منطقه زمانی خودش می‌بیند
command-time-arg = مثل “friday 8pm” یا “in 2 hours”
command-face = افزودن { $face } به پیام شما
command-coinflip = انداختن سکه: شیر یا خط
command-coinflip-heads = 🪙 انداختن سکه: **شیر**
command-coinflip-tails = 🪙 انداختن سکه: **خط**

command-arg-too-long = «{ $name }» بیش از حد طولانی است (حداکثر ۱۰۲۴ نویسه)
command-arg-whole-number = «{ $name }» باید عدد صحیح باشد
command-arg-number = «{ $name }» باید عدد باشد
command-arg-bool = «{ $name }» باید true یا false باشد
command-arg-user = «{ $name }» باید یک کاربر (npub) باشد
command-arg-choice = «{ $name }» باید یکی از این‌ها باشد: { $choices }
command-arg-colour = «{ $name }» باید نام رنگ یا #hex باشد
command-arg-missing = آرگومان لازم «{ $name }» وارد نشده است
command-unclosed-quote = گیومه در /{ $command } بسته نشده است
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] در حال بارگذاری { $count } ربات…
   *[other] در حال بارگذاری { $count } ربات…
}
command-finding-bots = در حال جستجوی ربات‌ها…
command-recent = اخیراً استفاده‌شده
command-checking-updates = در حال بررسی به‌روزرسانی‌ها
command-using = استفاده از <b>{ $command }</b> با <bot>{ $bot }</bot>
