### ur: machine-drafted, awaiting review by native speakers.
### میڈیا سرور کا ڈائیلاگ: اس کی حالت، اس تک اس آلے کی رفتار، وہ پلان جس پر یہ اس اکاؤنٹ کو رکھتا ہے، اور اپ لوڈز سے Vector نے کیا سیکھا کہ یہ کیا قبول کرتا ہے۔

server-notice-offline = Vector حال ہی میں اس سرور تک نہیں پہنچ سکا۔ جواب آنے تک اپ لوڈز کہیں اور بھیجے جاتے ہیں۔
server-notice-maxed = اس سرور پر ایک الاؤنس ختم ہو گیا ہے۔ خالی ہونے تک اپ لوڈز کہیں اور بھیجے جاتے ہیں۔
server-notice-no-access = یہ سرور آپ کے اکاؤنٹ سے اپ لوڈز قبول نہیں کرے گا۔
server-notice-disabled = غیر فعال — اپ لوڈز یہاں نہیں بھیجے جاتے۔
server-remove = ہٹائیں
server-add-failed = سرور شامل نہیں ہو سکا
server-disable = غیر فعال کریں
server-enable = فعال کریں
server-latency = تاخیر
server-upload = اپ لوڈ
server-best = بہترین
server-unit-ms = ms
server-unit-mbits = Mbit/s
# $speed is a number of megabits a second.
server-mbits = { $speed } Mbit/s
# $count is how many files this device has uploaded there.
server-uploads = { $count ->
    [one] { $count } اپ لوڈ
   *[other] { $count } اپ لوڈز
}
# $count is how many of the latest uploads the chart shows.
server-speed-of-last = { $count ->
    [one] آپ کے آخری اپ لوڈ کی رفتار
   *[other] آپ کے آخری { $count } اپ لوڈز کی رفتار
}
# A meter's limit. $size is an amount of data, like "4.2 GB".
server-meter-of = { $size } میں سے
# $size is a file size, like "100 MB".
server-accepts-up-to = { $size } تک کی فائلیں قبول کرتا ہے۔
server-no-access = رسائی نہیں
server-member = رکن
server-your-plan = آپ کا پلان
server-per-file = فی فائل
server-storage = اسٹوریج
# $count is how many files are stored there.
server-files = { $count ->
    [one] { $count } فائل
   *[other] { $count } فائلیں
}
server-today = آج
server-resets = 00:00 UTC پر ری سیٹ ہوتا ہے
server-caps-title = ہم نے کیا سیکھا
server-caps-blurb = یہ سرور نہیں بتاتا کہ وہ کیا قبول کرتا ہے، اس لیے Vector آپ کے بھیجتے وقت سیکھتا ہے: ہر قسم کی سب سے بڑی فائل جو اس نے لی، اور وہ اقسام جو اس نے رد کیں۔ اپ لوڈز خودکار طور پر سب سے موزوں سرور کو بھیجے جاتے ہیں۔
server-caps-loading = لوڈ ہو رہا ہے…
server-caps-error = صلاحیت کا ڈیٹا لوڈ نہیں ہو سکا۔
server-caps-none = ابھی صلاحیت کا کوئی ڈیٹا نہیں۔ فائلیں بھیجتے وقت Vector ہر سرور کی فائل کی اقسام اور سائز کی حدیں سیکھتا ہے۔
server-caps-accepts = قبول کرتا ہے
server-caps-limited = سائز محدود
server-caps-rejects = رد کرتا ہے
server-cap-encrypted = خفیہ
    .tip = خفیہ چیٹ ڈیٹا کے ساتھ آزمایا گیا
server-cap-public = عوامی
    .tip = عوامی اپ لوڈز (اوتار، بینر وغیرہ) کے ساتھ آزمایا گیا
# $size is a file size, like "25 MB".
server-cap-max = زیادہ سے زیادہ { $size }
# $size is a file size, like "25 MB".
server-cap-rejects-from = ≥ { $size } رد

## Why a media server couldn't be added or changed

server-exists = سرور پہلے سے موجود ہے
server-not-found = سرور نہیں ملا
server-is-default = ڈیفالٹ سرور کو حسبِ ضرورت کے طور پر شامل نہیں کیا جا سکتا
