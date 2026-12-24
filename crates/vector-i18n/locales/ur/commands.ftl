### ur: machine-drafted, awaiting review by native speakers.

command-text-arg = وہ پیغام جسے رنگنا ہے
command-message-arg = اس سے پہلے کیا لکھنا ہے
command-rainbow = پیغام قوسِ قزح کے رنگوں میں بھیجیں
command-gradient = پیغام ایک رنگ سے دوسرے رنگ میں بدلتا ہوا بھیجیں
command-gradient-from = شروع کا رنگ: نام یا #hex
command-gradient-to = آخر کا رنگ: نام یا #hex
command-colour = پیغام ایک رنگ میں بھیجیں
command-colour-arg = اس کا رنگ: نام یا #hex
command-time = ایسا وقت جو ہر کسی کو اپنے ٹائم زون میں نظر آئے
command-time-arg = جیسے ”friday 8pm“ یا ”in 2 hours“
command-face = اپنے پیغام میں { $face } شامل کریں
command-coinflip = ٹاس کریں: ہیڈ یا ٹیل
command-coinflip-heads = 🪙 ٹاس: **ہیڈ**
command-coinflip-tails = 🪙 ٹاس: **ٹیل**
command-translate = پیغام کا ترجمہ کریں، پھر بھیجنے سے پہلے دیکھ لیں
command-translate-language = زبان کا نام یا کوڈ، جیسے ”ja” یا “German“
command-translate-text = کس بات کا ترجمہ کرنا ہے
command-translate-unknown = /translate: Vector ”{ $language }“ میں ترجمہ نہیں کر سکتا

command-arg-too-long = ”{ $name }“ بہت لمبا ہے (زیادہ سے زیادہ 1024 حروف)
command-arg-whole-number = ”{ $name }“ میں پورا عدد لکھیں
command-arg-number = ”{ $name }“ میں عدد لکھیں
command-arg-bool = ”{ $name }“ میں true یا false لکھیں
command-arg-user = ”{ $name }“ میں کوئی صارف (npub) لکھیں
command-arg-choice = ”{ $name }“ میں ان میں سے ایک لکھیں: { $choices }
command-arg-colour = ”{ $name }“ میں رنگ کا نام یا #hex لکھیں
command-arg-missing = ”{ $name }“ لکھنا باقی ہے
command-unclosed-quote = /{ $command } میں کوٹیشن کا نشان بند نہیں ہوا
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] { $count } بوٹ لوڈ ہو رہا ہے…
   *[other] { $count } بوٹس لوڈ ہو رہے ہیں…
}
command-finding-bots = بوٹس تلاش کیے جا رہے ہیں…
command-recent = حال ہی میں استعمال شدہ
command-checking-updates = اپ ڈیٹ دیکھی جا رہی ہے
command-using = <bot>{ $bot }</bot> کا <b>{ $command }</b>
