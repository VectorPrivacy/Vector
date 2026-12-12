### fa: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = آسان‌گیر
    .desc = دو مورد در یک پیام پیش از آنکه واکنشی نشان دهد، با اطمینان کمتر.
policies-balanced = متعادل
    .desc = یک مورد کافی است، با اطمینان خود این الگو.
policies-strict = سخت‌گیر
    .desc = یک مورد کافی است، با اطمینان بیشتر.
policies-sensitivity = حساسیت
policies-sensitivity-intro = حساسیت تعیین می‌کند فعال شدن یک قانون چقدر می‌خواهد و نتیجه چقدر قطعی است.
policies-sensitivity-relaxed = آسان‌گیر: دو مورد در یک پیام، با اطمینان کمتر.
policies-sensitivity-balanced = متعادل: یک مورد، با اطمینان خود الگو.
policies-sensitivity-strict = سخت‌گیر: یک مورد، با اطمینان بیشتر.

## Why a policy can't be previewed yet

policies-not-ready = این خط‌مشی هنوز آماده نیست.
policies-no-rules = پیش از پیش‌نمایش دست‌کم یک قانون اضافه کنید.
policies-no-domains = یکی از قانون‌های شما هیچ دامنه‌ای ندارد.
policies-no-words = یکی از قانون‌های شما هیچ کلمه‌ای ندارد.
policies-invalid = این خط‌مشی معتبر نیست.
policies-save-failed = ذخیره خط‌مشی ممکن نشد

## The policy list

policies-builtin = پیش‌فرض‌های Vector
policies-builtin-running = در حال پایش موج‌های هجوم · فعال
policies-builtin-replaced = با نسخه خودتان در پایین جایگزین شده است.
policies-inspect = دیدن قانون‌ها
policies-active = { $count ->
    [one] { $count } قانون · فعال
   *[other] { $count } قانون · فعال
}
policies-paused = { $count ->
    [one] { $count } قانون · متوقف
   *[other] { $count } قانون · متوقف
}
policies-not-running = اجرا نمی‌شود: { $reason }
policies-not-running-invalid = اجرا نمی‌شود: نامعتبر

## Templates and the editor

policies-templates = شروع از یک الگو
policies-catches = تشخیص می‌دهد: { $example }
policies-after-another = فقط پس از فعال شدن قانون دیگر
policies-no-channels = این انجمن کانالی ندارد.
policies-loading-channels = در حال بارگیری کانال‌ها…
policies-words-placeholder = هر خط یک کلمه
policies-spoiler-placeholder = فیلتر لو رفتن داستان

## The preview

policies-preview-failed = آماده نیست: { $reason }
policies-preview-head = در ۷ روز گذشته این قانون { $count ->
    [one] <b>{ $count }</b> عضو
   *[other] <b>{ $count }</b> عضو
} را علامت‌گذاری می‌کرد و { $cited ->
    [one] <b>{ $cited }</b> پیام
   *[other] <b>{ $cited }</b> پیام
} را ذکر می‌کرد.
policies-preview-nothing = { $count ->
    [one] با { $count } پیام بررسی شد و چیزی این قانون را فعال نکرد. معمولاً خبر خوبی است، هرچند یعنی پیش‌نمایش نمی‌تواند بگوید قانون کار می‌کند یا نه. کلمه‌ای را امتحان کنید که می‌دانید کسی به کار برده است.
   *[other] با { $count } پیام بررسی شد و چیزی این قانون را فعال نکرد. معمولاً خبر خوبی است، هرچند یعنی پیش‌نمایش نمی‌تواند بگوید قانون کار می‌کند یا نه. کلمه‌ای را امتحان کنید که می‌دانید کسی به کار برده است.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } پیام)
   *[other] { $name } ({ $count } پیام)
}
policies-shielded = { $count ->
    [one] { $count } عضو مورد اعتماد هم با این قانون مطابقت داشت و فقط به‌خاطر جایگاهش در امان ماند: { $names }. اگر این قانون برای هجوم‌گران است، گفتگوی عادی را هم می‌گیرد.
   *[other] { $count } عضو مورد اعتماد هم با این قانون مطابقت داشتند و فقط به‌خاطر جایگاهشان در امان ماندند: { $names }. اگر این قانون برای هجوم‌گران است، گفتگوی عادی را هم می‌گیرد.
}
policies-unchecked = اینجا بررسی نشد: { $rules }
policies-suspected = { $score } · مشکوک
policies-provable = { $score } · اثبات‌پذیر
policies-checking = در حال بررسی تاریخچه واقعی…
policies-preview = پیش‌نمایش روی تاریخچه واقعی
policies-enable = فعال کردن این خط‌مشی
policies-preview-first = پیش از فعال‌سازی پیش‌نمایش کنید
