### ur: machine-drafted, awaiting review by native speakers.
### ترتیبات > رازداری > روٹنگ: ہر نیٹ ورک کے لیے ایک گولی، نظر آنے والے کا کارڈ، پھر اس نیٹ ورک کی اپنی ترتیبات۔

routing-standard = عام
routing-in-use = چل رہا ہے
routing-choose = منتخب کریں کہ Vector کیسے کنیکٹ ہو۔
# $network is the network's name, like Tor or I2P.
routing-missing = Vector کے اس ورژن میں { $network } شامل نہیں۔
routing-direct-note = ریلے اور سرورز سے سیدھا کنیکٹ ہوتا ہے۔
routing-connected = کنیکٹ ہے۔
# $percent is a whole number from 0 to 100.
routing-bootstrapping-at = تیار ہو رہا ہے { $percent }%…
routing-bootstrapping = تیار ہو رہا ہے…
routing-failed = شروع نہیں ہو سکا۔
routing-starting = شروع ہو رہا ہے…
routing-connected-inside = صرف I2P کے اندر کنیکٹ ہے۔
routing-finding-router = آپ کا راؤٹر ڈھونڈا جا رہا ہے…
routing-building-tunnels = راستے بن رہے ہیں…
routing-not-in-use = بند ہے۔
routing-held-call = نیٹ ورک بدلنے کے لیے پہلے کال ختم کریں۔
routing-held-tor = Tor کو کنیکٹ ہونے دیں۔
# $seconds is a whole number of seconds.
routing-retrying-in = { $seconds } سیکنڈ بعد پھر کوشش ہوگی۔
routing-retry-now = ابھی کوشش کریں
routing-retry = پھر کوشش کریں
routing-choose-title = نیٹ ورک منتخب کریں
routing-tor-title = سب کچھ Tor سے بھیجیں
routing-direct-title = سیدھا کنکشن
# $network is the network's name, like I2P.
routing-route-through = سب کچھ { $network } سے بھیجیں
# Read out by screen readers. $network is the network's name, like Tor or I2P, or the word for Standard.
routing-spoken-connected = { $network } کنیکٹ ہے۔
# Read out by screen readers. $network is the network's name, like Tor or I2P, or the word for Standard.
routing-spoken-failed = { $network } شروع نہیں ہو سکا۔
# Read out by screen readers. $network is the network's name, like Tor or I2P, or the word for Standard.
routing-spoken-connecting = { $network } کنیکٹ ہو رہا ہے۔
routing-visit-tor = torproject.org پر جائیں
# $network is the network's name, like Tor or I2P, or the word for Standard.
routing-use = { $network } استعمال کریں

## Tor

routing-tor-external = پہلے سے چلتا Tor استعمال کریں
routing-save = محفوظ کریں
routing-find = ڈھونڈیں
routing-port = پورٹ
# $port is a port number.
routing-found-tor-browser = پورٹ { $port } پر Tor Browser ملا۔
# $port is a port number.
routing-found-tor = پورٹ { $port } پر Tor ملا۔
routing-no-tor = Tor نہیں ملا۔ Tor Browser کھولیں یا tor چلائیں۔
routing-bridges = برج استعمال کریں
routing-multi-circuit = الگ الگ سرکٹ
routing-bridges-none = کوئی برج نہیں لگا۔
# $count is how many bridges are saved.
routing-bridges-count = { $count ->
    [one] { $count } برج لگا ہے
   *[other] { $count } برج لگے ہیں
}
routing-obfs4-missing = obfs4 برج کے لیے obfs4proxy انسٹال ہونا چاہیے۔ اس کے بغیر محفوظ نہیں ہوگا۔
routing-bridges-hint = ہر سطر میں ایک برج۔ obfs4 بہتر ہے، اسے روکنا مشکل ہے۔ نجی برج کے لیے سادہ IP:port fingerprint بھی چلتا ہے۔
routing-bridges-get = برج bridges.torproject.org سے ملتے ہیں۔
routing-apply-reconnect = لاگو کر کے پھر کنیکٹ ہوں
routing-circuit-new-tip = نیا سرکٹ بنائیں
routing-circuit-new = نیا
routing-circuits = سرکٹس
routing-circuit-active = موجودہ سرکٹ
routing-circuits-external = سرکٹ وہی Tor بناتا ہے۔ ”نیا“ دبانے سے ہر سرور کو نیا سرکٹ ملتا ہے۔
# Under the number of open circuits, which shows larger beside it. $count is that number.
routing-circuits-active = { $count ->
    [one] چلتا سرکٹ
   *[other] چلتے سرکٹس
}
# $hosts is how many relays and servers the circuits serve.
routing-circuits-across = { $hosts ->
    [one] { $hosts } سرور کے لیے۔ ہر ایک کا سرکٹ اس کی تفصیل میں ہے۔
   *[other] { $hosts } ریلے اور سرورز کے لیے۔ ہر ایک کا سرکٹ اس کی تفصیل میں ہے۔
}
routing-circuit-building = سرکٹ بن رہا ہے…
# $error is the reason, as the network gave it.
routing-circuit-failed = نہیں ہو سکا: { $error }
routing-circuit-none = ابھی کوئی سرکٹ نہیں۔
routing-hop-guard = پہلا
routing-hop-middle = بیچ والا
routing-hop-exit = آخری
routing-hop-onion = Onion
routing-hop-rendezvous = ملنے کی جگہ
# A circuit hop that is also a bridge. $position is the hop's name, like Guard.
routing-hop-bridge = { $position } · برج

## I2P

routing-connection = کنکشن
routing-test = آزمائیں
routing-router = راؤٹر
# $user is the user name the router knows Vector by.
routing-signs-in-as = { $user } کے نام سے لاگ اِن ہوتا ہے۔
routing-remove = ہٹائیں
routing-sam-password = SAM پاس ورڈ
routing-username = یوزرنیم
routing-password = پاس ورڈ
routing-add-sam-password = SAM پاس ورڈ شامل کریں
routing-address = پتہ
routing-address-account = آپ کے ریلے
routing-address-shared = دوسرے سرورز
routing-new-address = نیا پتہ
routing-renew = نیا لیں
routing-i2p-only = صرف I2P
routing-stranded = آپ کا کوئی ریلے I2P پر نہیں ہے۔
routing-open-network = I2P سے باہر بھی
routing-only-note = صرف I2P سرورز اور وہ I2P پتے جو آپ نے شامل کیے۔
routing-outproxies = آؤٹ پراکسیز
routing-reset = پہلے جیسا کریں
routing-move-up = اوپر لے جائیں
routing-move-down = نیچے لے جائیں
routing-stale = آخری معلوم صورتِ حال۔ I2P کنیکٹ نہیں ہے۔
routing-on = آن
routing-off = بند
routing-name = نام
routing-add-outproxy = آؤٹ پراکسی شامل کریں
# $count is the most outproxies allowed.
routing-outproxies-max = زیادہ سے زیادہ { $count } آؤٹ پراکسیز شامل ہو سکتی ہیں۔
routing-foot = i2pd یا Java I2P کے ساتھ چلتا ہے، اگر اس میں SAM آن ہو۔
routing-health-untried = ابھی آزمائی نہیں
# $minutes is a whole number of minutes.
routing-health-resting = { $minutes } منٹ کا وقفہ
routing-health-failing = کام نہیں کر رہی
routing-health-ok = ٹھیک ہے
# $ports is a list of port numbers, like "80, 443".
routing-health-ok-except = ٹھیک ہے، پورٹ { $ports } کے سوا
# $ports is a list of port numbers, like "80, 443".
routing-health-refuses = پورٹ { $ports } پر جانے نہیں دیتی
routing-health-unreached = ابھی رابطہ نہیں ہوا

## The line over the chat list while the network holds traffic back.

routing-notice-router-unreachable = I2P راؤٹر جواب نہیں دے رہا۔
routing-notice-sam-refused = اس پورٹ پر I2P راؤٹر نہیں ہے۔
routing-notice-sam-too-old = I2P راؤٹر بہت پرانا ہے۔
routing-notice-sam-auth-required = I2P راؤٹر پاس ورڈ مانگ رہا ہے۔
routing-notice-sam-auth-failed = I2P راؤٹر نے پاس ورڈ نہیں مانا۔
routing-notice-session-failed = I2P راؤٹر کنکشن نہیں کھول سکا۔
routing-notice-session-lost = I2P سے پھر کنیکٹ ہو رہا ہے۔
routing-notice-tor-failed = Tor کنیکٹ نہیں ہو سکا۔
# $network is the network's name, like Tor or I2P.
routing-notice-not-starting = { $network } شروع نہیں ہو رہا۔
routing-notice-unnamed-not-starting = نیٹ ورک شروع نہیں ہو رہا۔
routing-notice-stranded = ”صرف I2P“ آن ہے اور آپ کا کوئی ریلے I2P پر نہیں۔
routing-notice-no-outproxy = ابھی کسی آؤٹ پراکسی سے رابطہ نہیں ہو رہا۔

## Routing's popups, toasts and notes

routing-new-address-toast = اب نیا I2P پتہ چل رہا ہے۔
routing-port-auto = خودکار
routing-i2p-only-ask = ”صرف I2P“ آن کریں؟
routing-i2p-only-ask-text = آپ کا کوئی ریلے I2P پر نہیں۔ پھر بھی ”صرف I2P“ آن کریں؟
routing-i2p-only-ask-confirm = آن کریں
# $name is the outproxy's name.
routing-outproxy-remove-ask = { $name } ہٹائیں؟
routing-outproxy-remove-text = Vector یہ آؤٹ پراکسی استعمال کرنا چھوڑ دے گا۔
routing-outproxies-reset-ask = Vector والی آؤٹ پراکسیز استعمال کریں؟
routing-outproxies-reset-own = آپ کی اپنی آؤٹ پراکسیز ہٹ جائیں گی۔
routing-outproxies-reset-order = پہلے والی ترتیب واپس آ جائے گی۔
routing-address-copied = پتہ کاپی ہو گیا
# $port is a port number.
routing-no-router = پورٹ { $port } پر کوئی I2P راؤٹر جواب نہیں دے رہا۔
routing-switch-i2p-ask = I2P پر جائیں؟
# $reason is why the router check failed, in one or more sentences.
routing-switch-i2p-text = { $reason } پھر بھی بدلیں؟
routing-switch = بدلیں
routing-keep-realtime-ask = منی ایپ چلتی رہنے دیں؟
# $network is the network's name, like Tor or I2P.
routing-keep-realtime-text = یہ سیدھی کنیکٹ ہوتی ہے، { $network } سے باہر۔
# $network is the network's name, like Tor or I2P.
routing-keep-realtime-end = سب کچھ { $network } پر رکھنا ہو تو اسے ختم کریں۔
routing-keep = چلنے دیں
routing-end = ختم کریں
routing-bridges-add-apply = پہلے برج کی سطریں ڈالیں، پھر لاگو کریں۔
routing-bridges-add-save = پہلے برج کی سطریں ڈالیں، پھر محفوظ کریں۔
routing-bridges-enabling = برج آن ہو رہے ہیں، پھر کنیکٹ ہو رہا ہے…
routing-bridges-disabling = برج بند ہو رہے ہیں، پھر کنیکٹ ہو رہا ہے…
routing-bridges-applying = لاگو کر کے پھر کنیکٹ ہو رہا ہے…
routing-bridges-saving = محفوظ ہو رہا ہے…
routing-bridges-enabled = برج آن ہیں۔ Tor پھر کنیکٹ ہو گیا۔
routing-bridges-disabled = برج بند ہیں۔ Tor سیدھا کنیکٹ ہو گیا۔
routing-bridges-on = برج آن ہیں۔ Tor انہی سے کنیکٹ ہوگا۔
routing-bridges-off = برج بند ہیں۔ Tor سیدھا کنیکٹ ہوگا۔
routing-bridges-saved = برج محفوظ ہو گئے۔ Tor انہیں استعمال کرے گا۔
routing-bridges-applied = برج لاگو ہو گئے۔ Tor پھر کنیکٹ ہو گیا۔
routing-port-range = 1 سے 65535 تک کوئی پورٹ لکھیں۔

## Why a network change was refused

routing-pref-not-loaded = نیٹ ورک کی ترتیب ابھی لوڈ نہیں ہوئی۔
routing-change-before-login = یہاں نیٹ ورک صرف لاگ اِن سے پہلے بدلا جا سکتا ہے۔
routing-finish-signer = پہلے سائنر ایپ جوڑ لیں یا منسوخ کریں۔
routing-end-call = نیٹ ورک بدلنے کے لیے پہلے کال ختم کریں۔
routing-save-failed = نیٹ ورک محفوظ نہیں ہو سکا۔ Vector دوبارہ کھلنے تک یہی چلے گا۔
routing-alias-needs-network = یہ پتہ جانچنے کے لیے Tor یا I2P استعمال کریں۔
routing-alias-own-relays = Vector یہ صرف آپ کے اپنے ریلے کے لیے ڈھونڈتا ہے۔
routing-tor-before-login = یہاں Tor صرف لاگ اِن سے پہلے آن یا بند ہو سکتا ہے۔
routing-circuit-timeout = 20 سیکنڈ میں سرکٹ نہیں بن سکا
