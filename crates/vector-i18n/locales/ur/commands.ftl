### ur: machine-drafted, awaiting review by native speakers.

command-text-arg = وہ پیغام جسے { $colour } کرنا ہے
command-message-arg = اس سے پہلے کیا کہنا ہے
command-rainbow = اپنا پیغام قوسِ قزح کے رنگوں میں بھیجیں
command-gradient = اپنے پیغام کو ایک رنگ سے دوسرے رنگ میں ڈھالیں
command-gradient-from = شروع کا رنگ: نام یا #hex
command-gradient-to = آخر کا رنگ: نام یا #hex
command-colour = اپنا پیغام ایک رنگ میں بھیجیں
command-colour-arg = اس کا رنگ: نام یا #hex
command-time = ایسا وقت جو ہر کسی کو اس کے اپنے ٹائم زون میں نظر آئے
command-time-arg = جیسے “friday 8pm” یا “in 2 hours”
command-face = اپنے پیغام میں { $face } شامل کریں
command-coinflip = سکہ اچھالیں: ہیڈ یا ٹیل
command-coinflip-heads = 🪙 سکہ اچھالا: **ہیڈ**
command-coinflip-tails = 🪙 سکہ اچھالا: **ٹیل**

command-arg-too-long = "{ $name }" بہت لمبا ہے (زیادہ سے زیادہ 1024 حروف)
command-arg-whole-number = "{ $name }" پورا عدد ہونا چاہیے
command-arg-number = "{ $name }" عدد ہونا چاہیے
command-arg-bool = "{ $name }" true یا false ہونا چاہیے
command-arg-user = "{ $name }" صارف (npub) ہونا چاہیے
command-arg-choice = "{ $name }" ان میں سے ایک ہونا چاہیے: { $choices }
command-arg-colour = "{ $name }" رنگ کا نام یا #hex ہونا چاہیے
command-arg-missing = مطلوبہ آرگومنٹ "{ $name }" موجود نہیں
command-unclosed-quote = /{ $command } میں اقتباسی نشان بند نہیں ہوا
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] { $count } بوٹ لوڈ ہو رہا ہے…
   *[other] { $count } بوٹس لوڈ ہو رہے ہیں…
}
command-finding-bots = بوٹس تلاش کیے جا رہے ہیں…
command-recent = حال ہی میں استعمال شدہ
command-checking-updates = اپ ڈیٹس کی جانچ ہو رہی ہے
command-using = <bot>{ $bot }</bot> کے ساتھ <b>{ $command }</b> استعمال ہو رہا ہے
