### ur: machine-drafted, awaiting review by native speakers.
### وہ نیٹ ورک جس سے اکاؤنٹ کا ٹریفک گزرتا ہے، اور اس سے باہر نکلنا۔

## Asked before calls, voice and multiplayer Mini Apps connect directly. <br> is a line break.

# $network is the network chosen in Settings, such as Tor or I2P.
outside-connect-title = { $network } سے باہر جڑیں؟
# Before the app knows which network is chosen.
outside-connect-title-unknown = استعمال میں نیٹ ورک سے باہر جڑیں؟
outside-connect-text = کالز اور ملٹی پلیئر منی ایپس سیدھی جڑتی ہیں۔<br>جن لوگوں سے آپ جڑتے ہیں اور iroh ریلے آپ کا IP ایڈریس دیکھ سکتے ہیں۔<br>Vector بند کرنے، اکاؤنٹس بدلنے یا نیٹ ورکس بدلنے تک اجازت رہتی ہے۔
outside-connect = جڑیں

## Asked before a web link opens in the browser, off Clearnet. <br> is a line break.

outside-browser-title = اپنے براؤزر میں کھولیں؟
# $network is the network chosen in Settings, such as Tor or I2P; $url is the link.
outside-browser-text = یہ { $network } سے باہر لوڈ ہوتا ہے۔<br><br>{ $url }
# Before the app knows which network is chosen. $url is the link.
outside-browser-text-unknown = یہ استعمال میں نیٹ ورک سے باہر لوڈ ہوتا ہے۔<br><br>{ $url }
outside-browser-open = کھولیں
outside-browser-copy = لنک کاپی کریں
# $count is how many relays you use.
network-relays-unreachable = { $count ->
    [one] آپ کے ریلے تک رسائی نہیں ہو سکی، نئے پیغامات غائب ہو سکتے ہیں
   *[other] آپ کے { $count } ریلے میں سے کسی تک رسائی نہیں ہو سکی، نئے پیغامات غائب ہو سکتے ہیں
}
