### fa: machine-drafted, awaiting review by native speakers.

command-text-arg = پیامی که رنگی می‌شود
command-message-arg = متنی که قبلش می‌آید
command-rainbow = پیامتان را با رنگین‌کمان { $colours } بفرستید
command-gradient = پیامتان را از یک رنگ به رنگ دیگر محو کنید
command-gradient-from = رنگ شروع: یک اسم یا #hex
command-gradient-to = رنگ پایان: یک اسم یا #hex
command-colour = پیامتان را با یک رنگ بفرستید
command-colour-arg = رنگش: یک اسم یا #hex
command-time = زمانی که هر کس به وقت خودش می‌بیند
command-time-arg = به انگلیسی، مثل «friday 8pm» یا «in 2 hours»
command-face = اضافه کردن { $face } به پیام
command-coinflip = شیر یا خط
command-coinflip-heads = 🪙 شیر یا خط: **شیر**
command-coinflip-tails = 🪙 شیر یا خط: **خط**
command-translate = پیامتان را ترجمه کنید و قبل از فرستادن ویرایشش کنید
command-translate-language = اسم زبان یا کدش، مثل «ja» یا «German»
command-translate-text = متنی که ترجمه شود
command-translate-unknown = ‏/translate: ‏Vector نمی‌تواند به «{ $language }» ترجمه کند

command-arg-too-long = «{ $name }» خیلی بلند است (حداکثر ۱۰۲۴ کاراکتر)
command-arg-whole-number = «{ $name }» باید عدد کامل باشد
command-arg-number = «{ $name }» باید عدد باشد
command-arg-bool = «{ $name }» باید true یا false باشد
command-arg-user = «{ $name }» باید یک کاربر (npub) باشد
command-arg-choice = «{ $name }» باید یکی از این‌ها باشد: { $choices }
command-arg-colour = «{ $name }» باید اسم رنگ یا #hex باشد
command-arg-missing = «{ $name }» را ننوشته‌اید
command-unclosed-quote = گیومه در /{ $command } بسته نشده است
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] در حال بارگذاری { $count } ربات…
   *[other] در حال بارگذاری { $count } ربات…
}
command-finding-bots = دنبال ربات‌ها…
command-recent = تازه استفاده‌شده
command-checking-updates = در حال بررسی به‌روزرسانی
command-using = <b>{ $command }</b> با <bot>{ $bot }</bot>
