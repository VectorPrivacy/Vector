### ur: machine-drafted, awaiting review by native speakers.
### ماڈریشن کنسول کا پالیسیاں ٹیب: خودکار قواعد، ان کے سانچے، اور پیش نظارہ۔

## Sensitivity, how much it takes to trip a rule

policies-relaxed = نرم
    .desc = ایک پیغام میں دو بار ملے تب پکڑے گا، اور نتیجے پر بھروسا کم ہوگا۔
policies-balanced = درمیانی
    .desc = ایک بار ملنا کافی ہے، بھروسا اتنا ہی جتنا ٹیمپلیٹ میں ہے۔
policies-strict = سخت
    .desc = ایک بار ملنا کافی ہے، اور نتیجے پر بھروسا زیادہ ہوگا۔
policies-sensitivity = سختی
policies-sensitivity-intro = سختی سے طے ہوتا ہے کہ اصول کتنی آسانی سے حرکت میں آئے اور نتیجے پر کتنا بھروسا ہو۔
policies-sensitivity-relaxed = نرم: ایک پیغام میں دو بار ملے، بھروسا کم۔
policies-sensitivity-balanced = درمیانی: ایک بار ملے، بھروسا ٹیمپلیٹ والا۔
policies-sensitivity-strict = سخت: ایک بار ملے، بھروسا زیادہ۔

## Why a policy can't be previewed yet

policies-not-ready = یہ پالیسی ابھی تیار نہیں۔
policies-no-rules = آزمانے سے پہلے کم از کم ایک اصول شامل کریں۔
policies-no-domains = آپ کے ایک اصول میں کوئی ڈومین نہیں لکھا۔
policies-no-words = آپ کے ایک اصول میں کوئی لفظ نہیں لکھا۔
policies-invalid = اس پالیسی میں کوئی غلطی ہے۔
policies-save-failed = پالیسی محفوظ نہیں ہو سکی

## The policy list

policies-builtin = Vector کے اپنے اصول
policies-builtin-running = یلغار پر نظر رکھی جا رہی ہے · چل رہی ہے
policies-builtin-replaced = اس کی جگہ نیچے آپ کا اپنا ورژن چل رہا ہے۔
policies-inspect = اصول دیکھیں
# $count is how many rules the policy has.
policies-active = { $count ->
    [one] { $count } اصول · چل رہی ہے
   *[other] { $count } اصول · چل رہی ہے
}
# $count is how many rules the policy has.
policies-paused = { $count ->
    [one] { $count } اصول · رکی ہوئی
   *[other] { $count } اصول · رکی ہوئی
}
# $reason is why the engine refused it, from the engine in English.
policies-not-running = نہیں چل رہی: { $reason }
policies-not-running-invalid = نہیں چل رہی: اس میں غلطی ہے

## Templates and the editor

# Shown in capitals
policies-templates = ٹیمپلیٹ سے شروع کریں
# $example is a message the template would catch.
policies-catches = پکڑتا ہے: { $example }
policies-after-another = صرف تب جب کوئی اور اصول بھی حرکت میں آئے
policies-no-channels = اس کمیونٹی میں کوئی چینل نہیں۔
policies-loading-channels = چینلز لوڈ ہو رہے ہیں…
policies-words-placeholder = ہر سطر میں ایک لفظ
policies-spoiler-placeholder = اسپائلر فلٹر

## The preview

# $reason is why the preview couldn't run.
policies-preview-failed = تیار نہیں: { $reason }
# $count is how many members it would have flagged, $cited how many messages it cited. The <b> parts are emphasised.
policies-preview-head = پچھلے 7 دنوں میں یہ { $count ->
    [one] <b>{ $count }</b> رکن
   *[other] <b>{ $count }</b> اراکین
} کو پکڑتی، { $cited ->
    [one] <b>{ $cited }</b> پیغام
   *[other] <b>{ $cited }</b> پیغامات
} کی وجہ سے۔
# $count is how many messages were checked.
policies-preview-nothing = { $count ->
    [one] { $count } پیغام دیکھا گیا اور اصول نے کچھ نہیں پکڑا۔
   *[other] { $count } پیغامات دیکھے گئے اور اصول نے کچھ نہیں پکڑا۔
} یہ عموماً اچھی بات ہے، مگر اس سے یہ پتہ نہیں چلتا کہ اصول کام کرتا بھی ہے یا نہیں۔ کوئی ایسا لفظ آزمائیں جو یہاں کسی نے لکھا ہو۔
# A trusted member the rule also caught. $name is who, $count how many of their messages.
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } پیغام)
   *[other] { $name } ({ $count } پیغامات)
}
# $count is how many trusted members matched, $names who, separated by commas.
policies-shielded = { $count ->
    [one] { $count } بھروسے والا رکن بھی اس اصول میں آ گیا، بس پرانا ہونے کی وجہ سے بچا: { $names }۔
   *[other] { $count } بھروسے والے اراکین بھی اس اصول میں آ گئے، بس پرانے ہونے کی وجہ سے بچے: { $names }۔
} اگر یہ اصول یلغار کے لیے ہے تو یہ عام گفتگو بھی پکڑ رہا ہے۔
# $rules names the rules the preview couldn't check, separated by commas.
policies-unchecked = یہاں نہیں دیکھے گئے: { $rules }
# $score is how strongly the member was flagged.
policies-suspected = { $score } · شک ہے
# $score is how strongly the member was flagged.
policies-provable = { $score } · ثبوت ہے
policies-checking = پرانے پیغامات پر آزمایا جا رہا ہے…
policies-preview = پرانے پیغامات پر آزمائیں
policies-enable = یہ پالیسی آن کریں
policies-preview-first = آن کرنے سے پہلے آزمائیں
