### ur: machine-drafted, awaiting review by native speakers.
### کمیونٹی کی ترتیبات: اس کے صفحات اور ان کے حصے۔

## Pages

community-settings-page-overview = خلاصہ
community-settings-page-relays = ریلے
community-settings-page-roles = رولز
community-settings-page-bans = پابندیاں
community-settings-page-audit = سرگرمی کا ریکارڈ

## Sections inside the pages.

community-settings-section-identity = آئیکن اور نام
    .keys = آئیکن اوتار لوگو تصویر نام عنوان نام بدلیں icon avatar logo picture image name title rename
community-settings-section-banner = بینر
    .keys = بینر کور ہیڈر بیک گراؤنڈ تصویر banner cover header art background picture image
community-settings-section-description = تفصیل
    .keys = تفصیل تعارف بارے خلاصہ description about bio summary
community-settings-section-system-messages = خودکار پیغامات
    .keys = سسٹم پیغامات شمولیت رخصت خوش آمدید چینل system messages join leave joined left welcome channel
community-settings-section-landing-channel = پہلا چینل
    .keys = ابتدائی چینل پہلا نئے اراکین قواعد خوش آمدید تصدیق landing channel first start new members rules welcome verify captcha onboarding
community-settings-section-relay-list = کمیونٹی کے ریلے
    .keys = ریلے سرورز میزبانی نیٹ ورک نوسٹر relays servers hosting network nostr
community-settings-section-voice-relays = وائس ریلے
    .keys = وائس ریلے آواز کال voice relays iroh calls audio
community-settings-section-ban-list = پابندی والے اراکین
    .keys = پابندی پابندیاں پابندی شدہ پابندی ہٹائیں بین بلاک خارج bans banned unban blocked removed
community-settings-section-audit-list = سرگرمی کا ریکارڈ
    .keys = سرگرمی کا ریکارڈ آڈٹ لاگ تاریخ تبدیلیاں کارروائیاں کس نے کب audit log history changes actions who when record

## Checking a relay address as it's added

community-settings-relay-invalid = یہ ریلے کا پتہ نہیں ہے۔
community-settings-relay-scheme = پتہ wss:// سے شروع کریں، یا .onion اور .i2p کے لیے ws:// سے۔
community-settings-relay-listed = یہ ریلے پہلے سے موجود ہے۔
community-settings-voice-relay-scheme = وائس ریلے کا پتہ https:// سے شروع ہوتا ہے۔
# $count is the most voice relays a community can list.
community-settings-voice-relays-max = { $count ->
    [one] زیادہ سے زیادہ { $count } وائس ریلے۔
   *[other] زیادہ سے زیادہ { $count } وائس ریلے۔
}

## Overview

# A tag on an icon or banner picked but not saved yet
community-settings-new = نئے
community-settings-add-banner = بینر شامل کریں
community-settings-no-banner = کوئی بینر نہیں
community-settings-change-icon = آئیکن بدلیں
community-settings-change-banner = بینر بدلیں
community-settings-remove = ہٹائیں
community-settings-remove-banner = بینر ہٹائیں
community-settings-name = کمیونٹی کا نام
community-settings-icon-hint = آئیکن سائیڈ پٹی پر اور ہر دعوت کے ساتھ نظر آتا ہے۔ چوکور تصویر سب سے اچھی رہتی ہے۔
community-settings-description-hint = یہ کمیونٹی کس بارے میں ہے
community-settings-system-messages = آنے جانے والوں کے پیغامات
community-settings-system-messages-hint = نجی چینل میں یہ صرف انہی کو نظر آتے ہیں جو وہ چینل پڑھ سکتے ہیں۔
community-settings-landing = نئے اراکین کہاں آئیں
community-settings-landing-hint = شامل ہوتے ہی یہی چینل کھلتا ہے، جب تک وہ خود کوئی اور نہ کھولیں۔
community-settings-landing-first = پہلا چینل جو انہیں نظر آئے
community-settings-system-messages-off = بند

## Relays

community-settings-auth-tip = AUTH کیا ہے
community-settings-add = شامل کریں
community-settings-no-relays = اس کمیونٹی کا کوئی ریلے درج نہیں۔
community-settings-iroh-relays = iroh کے عوامی ریلے استعمال ہو رہے ہیں، جنہیں n0 چلاتا ہے۔
community-settings-learn-more = مزید جانیں
community-settings-relays-lede = اس کمیونٹی کے سب پیغامات، چینلز اور اراکین کی فہرست انہی ریلے پر رہتی ہے، اینڈ ٹو اینڈ انکرپٹڈ۔
community-settings-relays-hint = نئے ریلے کو پہلے جانچا جاتا ہے اور کمیونٹی کی پوری ہسٹری اس پر رکھی جاتی ہے، پھر سب وہاں جاتے ہیں۔ پرانے ریلے اراکین کو نیا پتہ بتا دیتے ہیں۔
# Tag on a relay that asks members to sign in before reading. Shown in capitals.
community-settings-relay-auth = AUTH
community-settings-voice-relays-lede = وائس چینلز انہی ریلے کے ذریعے چلتے ہیں، اینڈ ٹو اینڈ انکرپٹڈ۔ ہر ریلے کو پتہ چلتا ہے کہ کال کرنے والے کہاں سے کنیکٹ ہیں۔

## Bans

community-settings-no-matches = کچھ نہیں ملا۔
community-settings-no-bans = اس کمیونٹی میں کسی پر پابندی نہیں۔
# $count is how many banned members the list shows.
community-settings-select-all = سب منتخب کریں ({ $count })
# $count is how many banned members the list shows.
community-settings-deselect-all = سب ہٹائیں ({ $count })
# $count is how many banned members match the search.
community-settings-select-matches = نتائج منتخب کریں ({ $count })
# $count is how many banned members match the search.
community-settings-deselect-matches = یہ نتائج ہٹائیں ({ $count })
community-settings-bans-lede = پابندی والا رکن اس کمیونٹی میں کہیں کچھ نہیں لکھ سکتا، اور پابندی ہٹنے تک واپس بھی نہیں آ سکتا۔
# How full the ban list is. $count is how many are banned, $max the most it holds.
community-settings-bans-count = { $max } میں سے { $count }
community-settings-unban-all = سب سے پابندی ہٹائیں
# $count is how many selected members the button unbans.
community-settings-unban = { $count } سے پابندی ہٹائیں
# $count is how many members are being unbanned.
community-settings-unbanning = { $count } سے پابندی ہٹائی جا رہی ہے...
# $count is how many banned members are selected.
community-settings-selected = { $count ->
    [one] { $count } رکن منتخب
   *[other] { $count } اراکین منتخب
}
community-settings-clear = صاف کریں

## Audit Log

community-settings-audit-reading = کمیونٹی کا ریکارڈ پڑھا جا رہا ہے…
community-settings-audit-empty = یہاں ابھی تک کچھ نہیں ہوا۔
community-settings-show-more = مزید دکھائیں
community-settings-audit-compacted = جب کلیدیں بدلیں تو یہ ڈیوائس یہاں نہیں تھی، اس لیے اس سے پہلے کا کچھ ریکارڈ نہیں پڑھا جا سکتا۔
community-settings-sync-report = سنک رپورٹ
community-settings-refresh = ریفریش کریں
community-settings-audit-lede = کمیونٹی میں ہونے والی ہر تبدیلی، کرنے والے کے دستخط کے ساتھ۔

## The save bar

# $percent is how much of an upload has gone.
community-settings-saving-progress = محفوظ ہو رہا ہے { $percent }%
community-settings-saving = محفوظ ہو رہا ہے...
community-settings-save-before-closing = بند کرنے سے پہلے تبدیلیاں محفوظ کریں یا واپس کریں
community-settings-unsaved = کچھ تبدیلیاں محفوظ نہیں ہوئیں
community-settings-reset = واپس کریں
community-settings-save = تبدیلیاں محفوظ کریں

# The title over the pages when the community has no name
community-settings-unnamed = کمیونٹی

## Sync Report, an Advanced-mode diagnostic.

community-settings-report-reading = کمیونٹی کا انتظامی ڈیٹا پڑھا جا رہا ہے…
community-settings-report-flagged = دیکھ لینا بہتر ہے
community-settings-report-full = مکمل رپورٹ
community-settings-report-lede = یہ ڈیوائس کمیونٹی کو کیسے دیکھتی ہے۔ اس میں صرف ورژن اور مختصر ID ہیں، بے فکر ہو کر شیئر کریں۔
community-settings-report-close = بند کریں
community-settings-report-copy = رپورٹ کاپی کریں

## Leaving or deleting a community

community-settings-not-deleted = حذف نہیں ہوئی
community-settings-not-deleted-text = نام میل نہیں کھایا، اس لیے کچھ نہیں بدلا۔
community-settings-delete-failed = حذف نہیں ہو سکی
community-settings-leave-failed = چھوڑی نہیں جا سکی

## Relays

community-settings-auth-title = یہ ریلے AUTH استعمال کرتا ہے
community-settings-auth-text = AUTH والے ریلے ہر ایپ سے کہتے ہیں کہ اپنی Nostr کلید سے لاگ اِن کرے۔ Vector آپ کے نام سے لاگ اِن کرتا ہے، اس لیے ایسا ریلے ہر بار آپ کے npub کو اس کمیونٹی سے جوڑ سکتا ہے۔ AUTH نہ ہو تو ریلے کو صرف Concord کی گمنام کلیدیں نظر آتی ہیں۔

    تیز کنکشن اور زیادہ رازداری کے لیے AUTH کے بغیر ریلے استعمال کریں۔
# $max is the most relays a community can have.
community-settings-relays-max = زیادہ سے زیادہ { $max } ریلے رکھے جا سکتے ہیں۔
community-settings-relays-checking = نئے ریلے کی جانچ ہو رہی ہے
community-settings-relay-refused = اس ریلے پر کمیونٹی نہیں رکھی جا سکتی
# $relay is the relay's address.
community-settings-relay-cant-hold = { $relay } پر یہ کمیونٹی نہیں رکھی جا سکتی۔
community-settings-move-title = کمیونٹی کے منتقل ہونے سے پہلے
# <br> is a line break. $cautions is each caution, already set out as paragraphs.
community-settings-move-text = { $cautions }<br><br>پھر بھی منتقل کریں؟
community-settings-move-anyway = پھر بھی منتقل کریں
community-settings-moving = نئے ریلے پر جا رہے ہیں
community-settings-moved = سب کمیونٹی کے ساتھ نئے ریلے پر آ جائیں گے
community-settings-moved-gaps = منتقل ہو گئی، بس کچھ چیزیں رہ گئیں
community-settings-unban-failed = پابندی نہیں ہٹ سکی
community-settings-report-copied = سنک رپورٹ کاپی ہو گئی
community-settings-report-unread = رپورٹ پڑھی نہیں جا سکی۔
community-settings-audit-unread = آڈٹ لاگ پڑھا نہیں جا سکا۔

## What could go wrong moving to these relays.

# $relays lists the relays, in bold.
community-settings-caution-throttled = جانچ کے دوران { $relays } نے تیزی سے آنے والے پیغامات روکے۔ کمیونٹی میں رش ہو تو ایسے ریلے پر کچھ پیغامات گم ہو سکتے ہیں۔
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
community-art-icon-failed = آئیکن نہیں بدلا جا سکا
community-art-pick-icon = کمیونٹی آئیکن منتخب کریں
community-art-pick-image = تصویر منتخب کریں
community-art-unreadable = وہ تصویر نہیں کھل سکی
