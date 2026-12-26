### fa: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = آسان‌گیر
    .desc = باید در یک پیام دو مورد باشد تا چیزی بگوید، با اطمینان کمتر.
policies-balanced = متعادل
    .desc = یک مورد کافی است، با اطمینان همین الگو.
policies-strict = سخت‌گیر
    .desc = یک مورد کافی است، با اطمینان بیشتر.
policies-sensitivity = حساسیت
policies-sensitivity-intro = حساسیت می‌گوید قانون با چه چیزی فعال شود و چقدر می‌شود به نتیجه اطمینان کرد.
policies-sensitivity-relaxed = آسان‌گیر: دو مورد در یک پیام، با اطمینان کمتر.
policies-sensitivity-balanced = متعادل: یک مورد، با اطمینان خود الگو.
policies-sensitivity-strict = سخت‌گیر: یک مورد، با اطمینان بیشتر.

## Why a policy can't be previewed yet

policies-not-ready = این سیاست هنوز آماده نیست.
policies-no-rules = قبل از پیش‌نمایش حداقل یک قانون اضافه کنید.
policies-no-domains = یکی از قانون‌ها دامنه‌ای ندارد.
policies-no-words = یکی از قانون‌ها کلمه‌ای ندارد.
policies-invalid = این سیاست درست نیست.
policies-save-failed = سیاست ذخیره نشد

## The policy list

policies-builtin = قانون‌های خود Vector
policies-builtin-running = حواسش به موج‌های هجوم هست · روشن
policies-builtin-replaced = نسخه خودتان در پایین جایش را گرفته.
policies-inspect = دیدن قانون‌ها
policies-active = { $count ->
    [one] { $count } قانون · فعال
   *[other] { $count } قانون · فعال
}
policies-paused = { $count ->
    [one] { $count } قانون · متوقف
   *[other] { $count } قانون · متوقف
}
policies-not-running = کار نمی‌کند: { $reason }
policies-not-running-invalid = کار نمی‌کند: درست نیست

## Templates and the editor

policies-templates = شروع از یک الگو
policies-catches = می‌گیرد: { $example }
policies-after-another = فقط بعد از فعال شدن یک قانون دیگر
policies-no-channels = این انجمن کانالی ندارد.
policies-loading-channels = در حال بار کردن کانال‌ها…
policies-words-placeholder = هر خط یک کلمه
policies-spoiler-placeholder = فیلتر اسپویل

## The preview

policies-preview-failed = آماده نیست: { $reason }
policies-preview-head = در ۷ روز گذشته { $count ->
    [one] <b>{ $count }</b> عضو
   *[other] <b>{ $count }</b> عضو
} و { $cited ->
    [one] <b>{ $cited }</b> پیام
   *[other] <b>{ $cited }</b> پیام
} را مشکوک حساب می‌کرد.
policies-preview-nothing = { $count ->
    [one] { $count } پیام بررسی شد و چیزی به این قانون نخورد. معمولاً خبر خوبی است، ولی یعنی پیش‌نمایش نمی‌تواند بگوید قانون کار می‌کند یا نه. کلمه‌ای را امتحان کنید که می‌دانید کسی نوشته است.
   *[other] { $count } پیام بررسی شد و چیزی به این قانون نخورد. معمولاً خبر خوبی است، ولی یعنی پیش‌نمایش نمی‌تواند بگوید قانون کار می‌کند یا نه. کلمه‌ای را امتحان کنید که می‌دانید کسی نوشته است.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } پیام)
   *[other] { $name } ({ $count } پیام)
}
policies-shielded = { $count ->
    [one] { $count } عضو مورد اعتماد هم به این قانون خورد و فقط به‌خاطر سابقه‌اش کنار گذاشته شد: { $names }. اگر این قانون برای مهاجم‌هاست، دارد گفتگوی عادی را هم می‌گیرد.
   *[other] { $count } عضو مورد اعتماد هم به این قانون خوردند و فقط به‌خاطر سابقه‌شان کنار گذاشته شدند: { $names }. اگر این قانون برای مهاجم‌هاست، دارد گفتگوی عادی را هم می‌گیرد.
}
policies-unchecked = اینجا بررسی نشد: { $rules }
policies-suspected = { $score } · مشکوک
policies-provable = { $score } · قابل اثبات
policies-checking = در حال بررسی پیام‌های واقعی…
policies-preview = پیش‌نمایش روی پیام‌های واقعی
policies-enable = روشن کردن این سیاست
policies-preview-first = اول پیش‌نمایش را ببینید
