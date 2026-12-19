### ur: machine-drafted, awaiting review by native speakers.
### کمیونٹی کی ترتیبات: اس کے صفحات اور ان کے حصے۔

## Pages

community-settings-page-overview = جائزہ
community-settings-page-relays = ریلے
community-settings-page-roles = رول
community-settings-page-bans = پابندیاں
community-settings-page-audit = آڈٹ لاگ

## Sections inside the pages.

community-settings-section-identity = آئیکن اور نام
    .keys = آئیکن اوتار لوگو تصویر نام عنوان نام بدلیں icon avatar logo picture image name title rename
community-settings-section-banner = بینر
    .keys = بینر کور ہیڈر پس منظر تصویر banner cover header art background picture image
community-settings-section-description = تفصیل
    .keys = تفصیل تعارف بارے خلاصہ description about bio summary
community-settings-section-system-messages = سسٹم پیغامات
    .keys = سسٹم پیغامات شمولیت رخصت خوش آمدید چینل system messages join leave joined left welcome channel
community-settings-section-landing-channel = ابتدائی چینل
    .keys = ابتدائی چینل پہلا نئے اراکین قواعد خوش آمدید تصدیق landing channel first start new members rules welcome verify captcha onboarding
community-settings-section-relay-list = میزبان ریلے
    .keys = ریلے سرورز میزبانی نیٹ ورک نوسٹر relays servers hosting network nostr
community-settings-section-voice-relays = صوتی ریلے
    .keys = صوتی ریلے آواز کال voice relays iroh calls audio
community-settings-section-ban-list = پابندی شدہ اراکین
    .keys = پابندی پابندیاں پابندی شدہ پابندی ہٹائیں بین بلاک خارج bans banned unban blocked removed
community-settings-section-audit-list = آڈٹ لاگ
    .keys = آڈٹ لاگ تاریخ تبدیلیاں کارروائیاں کس نے کب ریکارڈ audit log history changes actions who when record

## Checking a relay address as it's added

community-settings-relay-invalid = یہ ریلے کا ایڈریس نہیں ہے۔
community-settings-relay-scheme = wss:// استعمال کریں، یا .onion یا .i2p ایڈریس کے لیے ws://۔
community-settings-relay-listed = یہ ریلے پہلے سے فہرست میں ہے۔
community-settings-voice-relay-scheme = صوتی ریلے https:// ایڈریس ہوتا ہے۔
# $count is the most voice relays a community can list.
community-settings-voice-relays-max = { $count ->
    [one] زیادہ سے زیادہ { $count } صوتی ریلے۔
   *[other] زیادہ سے زیادہ { $count } صوتی ریلے۔
}

## Overview

# A tag on an icon or banner picked but not saved yet
community-settings-new = نیا
community-settings-add-banner = بینر شامل کریں
community-settings-no-banner = کوئی بینر نہیں
community-settings-change-icon = آئیکن بدلیں
community-settings-change-banner = بینر بدلیں
community-settings-remove = ہٹائیں
community-settings-remove-banner = بینر ہٹائیں
community-settings-name = کمیونٹی کا نام
community-settings-icon-hint = آئیکن ریل پر اور ہر دعوت کے ساتھ نظر آتا ہے۔ چوکور تصاویر سب سے بہتر کٹتی ہیں۔
community-settings-description-hint = یہ کمیونٹی کس بارے میں ہے
community-settings-system-messages = شمولیت اور رخصتی کے پیغامات
community-settings-system-messages-hint = نجی چینل میں انہیں صرف وہی اراکین دیکھتے ہیں جو اسے پڑھ سکتے ہیں۔
community-settings-landing = نئے اراکین کہاں سے شروع کریں
community-settings-landing-hint = شامل ہونے کے بعد یہ سب سے پہلے کھلتا ہے، جب تک وہ کوئی اور چینل نہ چنیں۔
community-settings-landing-first = پہلا چینل جو وہ پڑھ سکیں
community-settings-system-messages-off = بند

## Relays

community-settings-auth-tip = AUTH کا مطلب
community-settings-add = شامل کریں
community-settings-no-relays = اس کمیونٹی کے لیے کوئی ریلے درج نہیں۔
community-settings-iroh-relays = n0 کے چلائے ہوئے iroh کے عوامی ریلے استعمال ہو رہے ہیں۔
community-settings-learn-more = مزید جانیں
community-settings-relays-lede = اس کمیونٹی کا ہر پیغام، چینل اور اراکین کی فہرست انہی ریلے پر رہتی ہے، اینڈ ٹو اینڈ خفیہ۔
community-settings-relays-hint = نئے ریلے کو جانچا جاتا ہے اور کسی کے وہاں منتقل ہونے سے پہلے اسے اس کمیونٹی کی پوری تاریخ دی جاتی ہے، اور پرانے ریلے اراکین کو بتا دیتے ہیں کہ سب کہاں گئے۔
# Tag on a relay that asks members to sign in before reading. Shown in capitals.
community-settings-relay-auth = AUTH
community-settings-voice-relays-lede = صوتی چینلز ان ریلے کے ذریعے جڑتے ہیں، اینڈ ٹو اینڈ خفیہ۔ ہر ریلے دیکھتا ہے کہ کال کرنے والے کہاں سے جڑ رہے ہیں۔

## Bans

community-settings-no-matches = کوئی نتیجہ نہیں۔
community-settings-no-bans = اس کمیونٹی میں کسی پر پابندی نہیں۔
# $count is how many banned members the list shows.
community-settings-select-all = سب منتخب کریں ({ $count })
# $count is how many banned members the list shows.
community-settings-deselect-all = سب کی نشان دہی ہٹائیں ({ $count })
# $count is how many banned members match the search.
community-settings-select-matches = نتائج منتخب کریں ({ $count })
# $count is how many banned members match the search.
community-settings-deselect-matches = نتائج کی نشان دہی ہٹائیں ({ $count })
community-settings-bans-lede = پابندی شدہ رکن اس کمیونٹی میں ہر جگہ خاموش ہو جاتا ہے اور پابندی ہٹنے تک دوبارہ شامل نہیں ہو سکتا۔
# How full the ban list is. $count is how many are banned, $max the most it holds.
community-settings-bans-count = { $max } میں سے { $count }
community-settings-unban-all = سب کی پابندی ہٹائیں
# $count is how many selected members the button unbans.
community-settings-unban = { $count } کی پابندی ہٹائیں
# $count is how many members are being unbanned.
community-settings-unbanning = { $count } کی پابندی ہٹائی جا رہی ہے...
# $count is how many banned members are selected.
community-settings-selected = { $count ->
    [one] { $count } رکن منتخب
   *[other] { $count } اراکین منتخب
}
community-settings-clear = صاف کریں

## Audit Log

community-settings-audit-reading = اس کمیونٹی کی تاریخ پڑھی جا رہی ہے…
community-settings-audit-empty = یہاں ابھی تک کچھ نہیں ہوا۔
community-settings-show-more = مزید دکھائیں
community-settings-audit-compacted = کلید کی تبدیلی سے پہلے کی کچھ تاریخ، جس کی یہ ڈیوائس رکن نہیں تھی، واپس پڑھی نہیں جا سکتی۔
community-settings-sync-report = سنک رپورٹ
community-settings-refresh = تازہ کریں
community-settings-audit-lede = اس کمیونٹی میں ہونے والی ہر تبدیلی، اس کے کرنے والے کے دستخط کے ساتھ۔

## The save bar

# $percent is how much of an upload has gone.
community-settings-saving-progress = محفوظ ہو رہا ہے { $percent }%
community-settings-saving = محفوظ ہو رہا ہے...
community-settings-save-before-closing = بند کرنے سے پہلے اپنی تبدیلیاں محفوظ کریں یا ری سیٹ کریں
community-settings-unsaved = آپ کی تبدیلیاں محفوظ نہیں ہوئیں
community-settings-reset = ری سیٹ
community-settings-save = تبدیلیاں محفوظ کریں

# The title over the pages when the community has no name
community-settings-unnamed = کمیونٹی

## Sync Report, an Advanced-mode diagnostic.

community-settings-report-reading = کنٹرول پلین پڑھا جا رہا ہے…
community-settings-report-flagged = توجہ طلب
community-settings-report-full = مکمل رپورٹ
community-settings-report-lede = یہ ڈیوائس کمیونٹی کو کیسے پڑھتی ہے۔ صرف ورژنز اور مختصر IDs، شیئر کرنا محفوظ ہے۔
community-settings-report-close = بند کریں
community-settings-report-copy = رپورٹ کاپی کریں

## Leaving or deleting a community

community-settings-not-deleted = حذف نہیں ہوئی
community-settings-not-deleted-text = نام مطابقت نہیں رکھتا تھا، اس لیے کچھ نہیں بدلا۔
community-settings-delete-failed = حذف کرنے میں ناکامی
community-settings-leave-failed = چھوڑنے میں ناکامی

## Relays

community-settings-auth-title = یہ ریلے AUTH استعمال کرتا ہے
community-settings-auth-text = AUTH ریلے ہر ایپ سے اس کی Nostr کلید کے ساتھ سائن اِن کرنے کو کہتے ہیں۔ Vector آپ کے طور پر سائن اِن کرتا ہے، اس لیے ریلے ہر بار جڑنے پر آپ کے npub کو اس کمیونٹی سے جوڑ سکتا ہے۔ AUTH کے بغیر ریلے اس کمیونٹی کو صرف Concord کی گمنام کلیدوں کے ذریعے دیکھتا ہے۔

    تیز کنکشن اور زیادہ رازداری کے لیے AUTH کے بغیر ریلے استعمال کریں۔
# $max is the most relays a community can have.
community-settings-relays-max = زیادہ سے زیادہ { $max } ریلے۔
community-settings-relays-checking = نئے ریلے کی جانچ ہو رہی ہے
community-settings-relay-refused = یہ ریلے کمیونٹی کی میزبانی نہیں کر سکتا
# $relay is the relay's address.
community-settings-relay-cant-hold = { $relay } اس کمیونٹی کو نہیں رکھ سکتا۔
community-settings-move-title = کمیونٹی کے منتقل ہونے سے پہلے
# <br> is a line break. $cautions is each caution, already set out as paragraphs.
community-settings-move-text = { $cautions }<br><br>پھر بھی منتقل کریں؟
community-settings-move-anyway = پھر بھی منتقل کریں
community-settings-moving = نئے ریلے پر منتقل ہو رہی ہے
community-settings-moved = سب کمیونٹی کے پیچھے اس کے نئے ریلے پر آ جائیں گے
community-settings-moved-gaps = منتقل ہو گئی، کچھ خلا کے ساتھ
community-settings-unban-failed = پابندی ہٹانے میں ناکامی
community-settings-report-copied = سنک رپورٹ کاپی ہو گئی
community-settings-report-unread = رپورٹ پڑھی نہیں جا سکی۔
community-settings-audit-unread = آڈٹ لاگ پڑھا نہیں جا سکا۔

## What could go wrong moving to these relays.

# $relays lists the relays, in bold.
community-settings-caution-throttled = { $relays } نے ٹیسٹ ایونٹس کی ایک مختصر بوچھاڑ کو سست کر دیا۔ ریٹ محدود ریلے پر کمیونٹی مصروف ہونے پر پوسٹس کھو سکتی ہے اور سنک سے باہر ہو سکتی ہے۔
# $relays lists the relays and $count is how many.
community-settings-caution-tor = { $count ->
    [one] { $relays } صرف Tor پر قابلِ رسائی ہے۔ معیاری یا I2P پر Vector استعمال کرنے والے اراکین اس تک نہیں پہنچ سکیں گے۔
   *[other] { $relays } صرف Tor پر قابلِ رسائی ہیں۔ معیاری یا I2P پر Vector استعمال کرنے والے اراکین ان تک نہیں پہنچ سکیں گے۔
}
# $relays lists the relays and $count is how many. Every relay is Tor-only.
community-settings-caution-tor-last = { $count ->
    [one] { $relays } صرف Tor پر قابلِ رسائی ہے۔ معیاری یا I2P پر Vector استعمال کرنے والے اراکین اس تک نہیں پہنچ سکیں گے، اور کوئی اور ریلے نہ بچنے پر وہ یہ کمیونٹی کھو دیں گے۔
   *[other] { $relays } صرف Tor پر قابلِ رسائی ہیں۔ معیاری یا I2P پر Vector استعمال کرنے والے اراکین ان تک نہیں پہنچ سکیں گے، اور کوئی اور ریلے نہ بچنے پر وہ یہ کمیونٹی کھو دیں گے۔
}
# $relays lists the relays and $count is how many.
community-settings-caution-i2p = { $count ->
    [one] { $relays } صرف I2P پر قابلِ رسائی ہے۔ معیاری یا Tor پر Vector استعمال کرنے والے اراکین اس تک نہیں پہنچ سکیں گے۔
   *[other] { $relays } صرف I2P پر قابلِ رسائی ہیں۔ معیاری یا Tor پر Vector استعمال کرنے والے اراکین ان تک نہیں پہنچ سکیں گے۔
}
# $relays lists the relays and $count is how many. Every relay is I2P-only.
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } صرف I2P پر قابلِ رسائی ہے۔ معیاری یا Tor پر Vector استعمال کرنے والے اراکین اس تک نہیں پہنچ سکیں گے، اور کوئی اور ریلے نہ بچنے پر وہ یہ کمیونٹی کھو دیں گے۔
   *[other] { $relays } صرف I2P پر قابلِ رسائی ہیں۔ معیاری یا Tor پر Vector استعمال کرنے والے اراکین ان تک نہیں پہنچ سکیں گے، اور کوئی اور ریلے نہ بچنے پر وہ یہ کمیونٹی کھو دیں گے۔
}

## Changing a community's icon or banner

community-art-upload-stopped = اپ لوڈ رک گیا
community-art-icon-failed = آئیکن اپ ڈیٹ نہیں ہو سکا
community-art-pick-icon = کمیونٹی آئیکن چنیں
community-art-pick-image = تصویر چنیں
community-art-unreadable = وہ تصویر پڑھی نہیں جا سکی
