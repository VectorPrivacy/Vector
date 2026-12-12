### ur: machine-drafted, awaiting review by native speakers.
### ماڈریشن کنسول کا پالیسیاں ٹیب: خودکار قواعد، ان کے سانچے، اور پیش نظارہ۔

## Sensitivity, how much it takes to trip a rule

policies-relaxed = نرم
    .desc = کچھ کہنے سے پہلے ایک پیغام میں دو مطابقتیں، کم اعتماد کے ساتھ۔
policies-balanced = متوازن
    .desc = ایک مطابقت کافی ہے، اس سانچے کے اپنے اعتماد پر۔
policies-strict = سخت
    .desc = ایک مطابقت کافی ہے، زیادہ اعتماد کے ساتھ۔
policies-sensitivity = حساسیت
policies-sensitivity-intro = حساسیت طے کرتی ہے کہ کسی اصول کو متحرک کرنے کے لیے کتنا کافی ہے، اور نتیجہ کتنا قابلِ اعتماد ہو۔
policies-sensitivity-relaxed = نرم: ایک پیغام میں دو مطابقتیں، کم اعتماد کے ساتھ۔
policies-sensitivity-balanced = متوازن: ایک مطابقت، سانچے کے اپنے اعتماد پر۔
policies-sensitivity-strict = سخت: ایک مطابقت، زیادہ اعتماد کے ساتھ۔

## Why a policy can't be previewed yet

policies-not-ready = یہ پالیسی ابھی تیار نہیں۔
policies-no-rules = پیش نظارے سے پہلے کم از کم ایک اصول شامل کریں۔
policies-no-domains = آپ کے ایک اصول میں کوئی ڈومین نہیں۔
policies-no-words = آپ کے ایک اصول میں کوئی لفظ نہیں۔
policies-invalid = یہ پالیسی درست نہیں۔
policies-save-failed = پالیسی محفوظ نہیں ہو سکی

## The policy list

policies-builtin = Vector کے ڈیفالٹس
policies-builtin-running = یلغار کی لہروں پر نظر · چل رہا ہے
policies-builtin-replaced = نیچے آپ کے اپنے ورژن سے بدل دیا گیا۔
policies-inspect = اصول دیکھیں
# $count is how many rules the policy has.
policies-active = { $count ->
    [one] { $count } اصول · فعال
   *[other] { $count } اصول · فعال
}
# $count is how many rules the policy has.
policies-paused = { $count ->
    [one] { $count } اصول · رکا ہوا
   *[other] { $count } اصول · رکے ہوئے
}
# $reason is why the engine refused it, from the engine in English.
policies-not-running = نہیں چل رہی: { $reason }
policies-not-running-invalid = نہیں چل رہی: غیر درست

## Templates and the editor

# Shown in capitals
policies-templates = سانچے سے شروع کریں
# $example is a message the template would catch.
policies-catches = پکڑتا ہے: { $example }
policies-after-another = صرف دوسرے اصول کے متحرک ہونے کے بعد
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
} کو نشان زد کرتا اور { $cited ->
    [one] <b>{ $cited }</b> پیغام
   *[other] <b>{ $cited }</b> پیغامات
} کا حوالہ دیتا۔
# $count is how many messages were checked.
policies-preview-nothing = { $count ->
    [one] { $count } پیغام پر جانچا گیا، اور کچھ بھی اس اصول کو متحرک نہیں کر سکا۔ عموماً اچھی خبر ہے، لیکن اس کا مطلب یہ بھی ہے کہ پیش نظارہ نہیں بتا سکتا کہ اصول کام کرتا ہے یا نہیں۔ کوئی ایسا لفظ آزمائیں جو آپ جانتے ہوں کہ کسی نے استعمال کیا ہے۔
   *[other] { $count } پیغامات پر جانچا گیا، اور کچھ بھی اس اصول کو متحرک نہیں کر سکا۔ عموماً اچھی خبر ہے، لیکن اس کا مطلب یہ بھی ہے کہ پیش نظارہ نہیں بتا سکتا کہ اصول کام کرتا ہے یا نہیں۔ کوئی ایسا لفظ آزمائیں جو آپ جانتے ہوں کہ کسی نے استعمال کیا ہے۔
}
# A trusted member the rule also caught. $name is who, $count how many of their messages.
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } پیغام)
   *[other] { $name } ({ $count } پیغامات)
}
# $count is how many trusted members matched, $names who, separated by commas.
policies-shielded = { $count ->
    [one] { $count } قابلِ اعتماد رکن بھی اس اصول سے مطابقت رکھتا تھا اور صرف اپنی حیثیت کی وجہ سے بچا: { $names }۔ اگر یہ اصول حملہ آوروں کے لیے ہے تو یہ عام گفتگو کو پکڑ رہا ہے۔
   *[other] { $count } قابلِ اعتماد اراکین بھی اس اصول سے مطابقت رکھتے تھے اور صرف اپنی حیثیت کی وجہ سے بچے: { $names }۔ اگر یہ اصول حملہ آوروں کے لیے ہے تو یہ عام گفتگو کو پکڑ رہا ہے۔
}
# $rules names the rules the preview couldn't check, separated by commas.
policies-unchecked = یہاں جانچا نہیں گیا: { $rules }
# $score is how strongly the member was flagged.
policies-suspected = { $score } · مشتبہ
# $score is how strongly the member was flagged.
policies-provable = { $score } · ثابت شدہ
policies-checking = اصل تاریخ جانچی جا رہی ہے…
policies-preview = اصل تاریخ پر پیش نظارہ
policies-enable = یہ پالیسی فعال کریں
policies-preview-first = فعال کرنے سے پہلے پیش نظارہ کریں
