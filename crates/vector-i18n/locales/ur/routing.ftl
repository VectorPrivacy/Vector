### ur: machine-drafted, awaiting review by native speakers.
### ترتیبات > رازداری > روٹنگ: ہر نیٹ ورک کے لیے ایک گولی، نظر آنے والے کا کارڈ، پھر اس نیٹ ورک کی اپنی ترتیبات۔

routing-standard = معیاری
routing-in-use = استعمال میں
routing-choose = منتخب کریں کہ Vector کیسے جڑے۔
# $network is the network's name, like Tor or I2P.
routing-missing = اس بلڈ میں { $network } شامل نہیں۔
routing-direct-note = ریلے اور سرورز سے سیدھا جڑتا ہے۔
routing-connected = جڑ گیا۔
# $percent is a whole number from 0 to 100.
routing-bootstrapping-at = بوٹ اسٹریپ { $percent }%…
routing-bootstrapping = بوٹ اسٹریپ…
routing-failed = شروع نہیں ہو سکا۔
routing-starting = شروع ہو رہا ہے…
routing-connected-inside = صرف I2P کے اندر جڑا ہوا۔
routing-finding-router = آپ کا راؤٹر تلاش ہو رہا ہے…
routing-building-tunnels = ٹنلز بن رہی ہیں…
routing-not-in-use = استعمال میں نہیں۔
routing-held-call = نیٹ ورکس بدلنے کے لیے کال ختم کریں۔
routing-held-tor = Tor کے جڑنے کا انتظار کریں۔
# $seconds is a whole number of seconds.
routing-retrying-in = { $seconds } سیکنڈ میں دوبارہ کوشش۔
routing-retry-now = ابھی دوبارہ کوشش کریں
routing-retry = دوبارہ کوشش
routing-choose-title = نیٹ ورک منتخب کریں
routing-tor-title = ٹریفک Tor کے ذریعے بھیجیں
routing-direct-title = براہِ راست کنکشن
# $network is the network's name, like I2P.
routing-route-through = ٹریفک { $network } کے ذریعے بھیجیں
# Read out by screen readers. $network is the network's name, like Tor or I2P, or the word for Standard.
routing-spoken-connected = { $network } جڑ گیا۔
# Read out by screen readers. $network is the network's name, like Tor or I2P, or the word for Standard.
routing-spoken-failed = { $network } شروع نہیں ہو سکا۔
# Read out by screen readers. $network is the network's name, like Tor or I2P, or the word for Standard.
routing-spoken-connecting = { $network } جڑ رہا ہے۔
routing-visit-tor = torproject.org پر جائیں
# $network is the network's name, like Tor or I2P, or the word for Standard.
routing-use = { $network } استعمال کریں

## Tor

routing-tor-external = چلتا ہوا Tor استعمال کریں
routing-save = محفوظ کریں
routing-find = تلاش کریں
routing-port = پورٹ
# $port is a port number.
routing-found-tor-browser = پورٹ { $port } پر Tor Browser ملا۔
# $port is a port number.
routing-found-tor = پورٹ { $port } پر Tor ملا۔
routing-no-tor = کوئی Tor نہیں ملا۔ Tor Browser کھولیں یا tor شروع کریں۔
routing-bridges = برجز استعمال کریں
routing-multi-circuit = ملٹی سرکٹ
routing-bridges-none = کوئی برج ترتیب نہیں دیا گیا۔
# $count is how many bridges are saved.
routing-bridges-count = { $count ->
    [one] { $count } برج ترتیب دیا گیا
   *[other] { $count } برجز ترتیب دیے گئے
}
routing-obfs4-missing = obfs4 برجز کے لیے obfs4proxy انسٹال ہونا ضروری ہے۔ دستیاب ہونے تک محفوظ کرنا ناکام ہوگا۔
routing-bridges-hint = فی سطر ایک برج۔ obfs4 تجویز کردہ ہے (DPI سے بچاتا ہے)۔ نجی برجز کے لیے سادہ IP:port fingerprint بھی چلتا ہے۔
routing-bridges-get = برجز bridges.torproject.org سے حاصل کریں۔
routing-apply-reconnect = لاگو کریں اور دوبارہ جڑیں
routing-circuit-new-tip = نیا سرکٹ بنائیں
routing-circuit-new = نیا
routing-circuits = سرکٹس
routing-circuit-active = فعال سرکٹ
routing-circuits-external = وہ Tor سرکٹس بناتا ہے۔ نیا ہر سرور کو نیا سرکٹ دیتا ہے۔
# Under the number of open circuits, which shows larger beside it. $count is that number.
routing-circuits-active = { $count ->
    [one] فعال سرکٹ
   *[other] فعال سرکٹس
}
# $hosts is how many relays and servers the circuits serve.
routing-circuits-across = { $hosts ->
    [one] { $hosts } ہوسٹ پر۔ ہر ایک کا سرکٹ اس کی معلومات میں ہے۔
   *[other] { $hosts } ریلے اور سرورز پر۔ ہر ایک کا سرکٹ اس کی معلومات میں ہے۔
}
routing-circuit-building = سرکٹ بن رہا ہے…
# $error is the reason, as the network gave it.
routing-circuit-failed = ناکام: { $error }
routing-circuit-none = کوئی فعال سرکٹ نہیں۔
routing-hop-guard = گارڈ
routing-hop-middle = درمیانی
routing-hop-exit = ایگزٹ
routing-hop-onion = اونین
routing-hop-rendezvous = رینڈیزوو
# A circuit hop that is also a bridge. $position is the hop's name, like Guard.
routing-hop-bridge = { $position } · برج

## I2P

routing-connection = کنکشن
routing-test = ٹیسٹ
routing-router = راؤٹر
# $user is the user name the router knows Vector by.
routing-signs-in-as = { $user } کے طور پر سائن اِن کرتا ہے۔
routing-remove = ہٹائیں
routing-sam-password = SAM پاس ورڈ
routing-username = صارف نام
routing-password = پاس ورڈ
routing-add-sam-password = SAM پاس ورڈ شامل کریں
routing-address = ایڈریس
routing-address-account = آپ کے ریلے
routing-address-shared = دوسرے سرورز
routing-new-address = نیا ایڈریس
routing-renew = تجدید
routing-i2p-only = صرف I2P
routing-stranded = آپ کا کوئی ریلے I2P پر نہیں۔
routing-open-network = کھلا نیٹ ورک
routing-only-note = صرف I2P سرورز اور آپ کے شامل کردہ I2P ایڈریس۔
routing-outproxies = آؤٹ پراکسی
routing-reset = ری سیٹ
routing-move-up = اوپر لے جائیں
routing-move-down = نیچے لے جائیں
routing-stale = آخری معلوم۔ I2P جڑا ہوا نہیں۔
routing-on = آن
routing-off = آف
routing-name = نام
routing-add-outproxy = آؤٹ پراکسی شامل کریں
# $count is the most outproxies allowed.
routing-outproxies-max = آپ زیادہ سے زیادہ { $count } آؤٹ پراکسی شامل کر سکتے ہیں۔
routing-foot = i2pd یا Java I2P کے ساتھ چلتا ہے جس میں SAM آن ہو۔
routing-health-untried = آزمایا نہیں گیا
# $minutes is a whole number of minutes.
routing-health-resting = { $minutes } منٹ آرام
routing-health-failing = ناکام ہو رہا ہے
routing-health-ok = ٹھیک
# $ports is a list of port numbers, like "80, 443".
routing-health-ok-except = ٹھیک، پورٹ { $ports } کے سوا
# $ports is a list of port numbers, like "80, 443".
routing-health-refuses = پورٹ { $ports } سے انکار
routing-health-unreached = ابھی تک رسائی نہیں ہوئی

## The line over the chat list while the network holds traffic back.

routing-notice-router-unreachable = I2P راؤٹر جواب نہیں دے رہا۔
routing-notice-sam-refused = وہ پورٹ I2P راؤٹر نہیں ہے۔
routing-notice-sam-too-old = I2P راؤٹر Vector کے لیے بہت پرانا ہے۔
routing-notice-sam-auth-required = I2P راؤٹر پاس ورڈ مانگ رہا ہے۔
routing-notice-sam-auth-failed = I2P راؤٹر نے پاس ورڈ مسترد کر دیا۔
routing-notice-session-failed = I2P راؤٹر سیشن نہیں کھول سکا۔
routing-notice-session-lost = I2P سے دوبارہ جڑ رہا ہے۔
routing-notice-tor-failed = Tor نہیں جڑ سکا۔
# $network is the network's name, like Tor or I2P.
routing-notice-not-starting = { $network } شروع نہیں ہو رہا۔
routing-notice-unnamed-not-starting = نیٹ ورک شروع نہیں ہو رہا۔
routing-notice-stranded = صرف I2P آن ہے اور آپ کا کوئی ریلے I2P پر نہیں۔
routing-notice-no-outproxy = اس وقت کوئی آؤٹ پراکسی دستیاب نہیں۔

## Routing's popups, toasts and notes

routing-new-address-toast = نیا I2P ایڈریس استعمال میں۔
routing-port-auto = خودکار
routing-i2p-only-ask = صرف I2P آن کریں؟
routing-i2p-only-ask-text = آپ کا کوئی ریلے I2P پر نہیں۔ پھر بھی صرف I2P آن کریں؟
routing-i2p-only-ask-confirm = آن کریں
# $name is the outproxy's name.
routing-outproxy-remove-ask = { $name } ہٹائیں؟
routing-outproxy-remove-text = Vector اس آؤٹ پراکسی کا استعمال بند کر دے گا۔
routing-outproxies-reset-ask = بلٹ اِن آؤٹ پراکسی استعمال کریں؟
routing-outproxies-reset-own = آپ کی اپنی آؤٹ پراکسی ہٹا دی جاتی ہیں۔
routing-outproxies-reset-order = بلٹ اِن ترتیب واپس آ جاتی ہے۔
routing-address-copied = ایڈریس کاپی ہو گیا
# $port is a port number.
routing-no-router = پورٹ { $port } پر کسی I2P راؤٹر نے جواب نہیں دیا۔
routing-switch-i2p-ask = I2P پر جائیں؟
# $reason is why the router check failed, in one or more sentences.
routing-switch-i2p-text = { $reason } پھر بھی تبدیل کریں؟
routing-switch = تبدیل کریں
routing-keep-realtime-ask = اپنا منی ایپ سیشن برقرار رکھیں؟
# $network is the network's name, like Tor or I2P.
routing-keep-realtime-text = یہ { $network } سے باہر سیدھا جڑتا ہے۔
# $network is the network's name, like Tor or I2P.
routing-keep-realtime-end = سب کچھ { $network } پر رکھنے کے لیے اسے ختم کریں۔
routing-keep = برقرار رکھیں
routing-end = ختم کریں
routing-bridges-add-apply = برج لائنز شامل کریں، پھر لاگو کریں۔
routing-bridges-add-save = برج لائنز شامل کریں، پھر محفوظ کریں۔
routing-bridges-enabling = برجز فعال ہو رہے ہیں، دوبارہ جڑ رہا ہے…
routing-bridges-disabling = برجز غیر فعال ہو رہے ہیں، دوبارہ جڑ رہا ہے…
routing-bridges-applying = لاگو ہو رہا ہے اور دوبارہ جڑ رہا ہے…
routing-bridges-saving = محفوظ ہو رہا ہے…
routing-bridges-enabled = برجز فعال۔ Tor دوبارہ جڑ گیا۔
routing-bridges-disabled = برجز غیر فعال۔ Tor سیدھا دوبارہ جڑ گیا۔
routing-bridges-on = برجز آن۔ Tor ان کے ذریعے جڑے گا۔
routing-bridges-off = برجز آف۔ Tor سیدھا جڑے گا۔
routing-bridges-saved = برجز محفوظ۔ Tor انہیں استعمال کرے گا۔
routing-bridges-applied = برجز لاگو۔ Tor دوبارہ جڑ گیا۔
routing-port-range = 1 سے 65535 کے درمیان پورٹ درج کریں۔

## Why a network change was refused

routing-pref-not-loaded = نیٹ ورک کی ترجیح لوڈ نہیں ہوئی۔
routing-change-before-login = نیٹ ورک یہاں صرف سائن اِن سے پہلے بدلا جا سکتا ہے۔
routing-finish-signer = پہلے دستخط کنندہ کا کنکشن مکمل یا منسوخ کریں۔
routing-end-call = نیٹ ورکس بدلنے کے لیے کال ختم کریں۔
routing-save-failed = نیٹ ورک کا انتخاب محفوظ نہیں ہو سکا۔ یہ Vector کے دوبارہ شروع ہونے تک لاگو رہتا ہے۔
routing-alias-needs-network = اس ایڈریس کو جانچنے کے لیے Tor یا I2P استعمال کریں۔
routing-alias-own-relays = Vector انہیں صرف آپ کے اپنے ریلے کے لیے تلاش کرتا ہے۔
routing-tor-before-login = Tor یہاں صرف سائن اِن سے پہلے تبدیل ہو سکتا ہے۔
routing-circuit-timeout = سرکٹ بنانے/پڑھنے کا وقت ختم (20s)
