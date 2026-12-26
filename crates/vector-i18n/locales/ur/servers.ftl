### ur: machine-drafted, awaiting review by native speakers.
### میڈیا سرور کا ڈائیلاگ: اس کی حالت، اس تک اس آلے کی رفتار، وہ پلان جس پر یہ اس اکاؤنٹ کو رکھتا ہے، اور اپ لوڈز سے Vector نے کیا سیکھا کہ یہ کیا قبول کرتا ہے۔

server-notice-offline = Vector کا اس سرور سے ابھی رابطہ نہیں ہو رہا۔ جب تک یہ جواب نہ دے، فائلیں دوسرے سرورز پر جائیں گی۔
server-notice-maxed = اس سرور پر آپ کی حد پوری ہو گئی ہے۔ جگہ بننے تک فائلیں دوسرے سرورز پر جائیں گی۔
server-notice-no-access = یہ سرور آپ کے اکاؤنٹ سے فائلیں نہیں لیتا۔
server-notice-disabled = بند ہے، یہاں فائلیں نہیں بھیجی جاتیں۔
server-remove = ہٹائیں
server-add-failed = سرور شامل نہیں ہو سکا
server-disable = بند کریں
server-enable = آن کریں
server-latency = جواب کا وقت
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
server-accepts-up-to = { $size } تک کی فائلیں لیتا ہے۔
server-no-access = اجازت نہیں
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
server-resets = UTC کے حساب سے آدھی رات کو پھر شروع ہوتا ہے
server-caps-title = اب تک کیا پتہ چلا
server-caps-blurb = یہ سرور نہیں بتاتا کہ کیسی فائلیں لیتا ہے، اس لیے Vector آپ کے بھیجنے سے سیکھتا ہے: ہر قسم کی سب سے بڑی فائل جو اس نے لی، اور وہ قسمیں جن سے انکار کیا۔ فائلیں خود بخود سب سے مناسب سرور پر جاتی ہیں۔
server-caps-loading = لوڈ ہو رہا ہے…
server-caps-error = سرور کی معلومات نہیں آ سکیں۔
server-caps-none = ابھی کچھ معلوم نہیں۔ جیسے جیسے آپ فائلیں بھیجیں گے، Vector سیکھے گا کہ ہر سرور کس قسم اور سائز کی فائلیں لیتا ہے۔
server-caps-accepts = لیتا ہے
server-caps-limited = سائز کی حد ہے
server-caps-rejects = نہیں لیتا
server-cap-encrypted = انکرپٹڈ
    .tip = چیٹ کی انکرپٹڈ فائلوں سے آزمایا گیا
server-cap-public = عوامی
    .tip = عوامی فائلوں سے آزمایا گیا (پروفائل تصویر، بینر وغیرہ)
# $size is a file size, like "25 MB".
server-cap-max = زیادہ سے زیادہ { $size }
# $size is a file size, like "25 MB".
server-cap-rejects-from = { $size } یا بڑی نہیں لیتا

## Why a media server couldn't be added or changed

server-exists = یہ سرور پہلے سے موجود ہے
server-not-found = سرور نہیں ملا
server-is-default = یہ سرور Vector میں پہلے سے شامل ہے
