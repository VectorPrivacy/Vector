### hi: machine-drafted, awaiting review by native speakers.

## The two ways to protect local data.

security-pin = PIN
security-password = पासवर्ड
security-pin-desc = 6 अंकों का कोड। तेज़ और आसान।
security-password-desc = अक्षरों वाला पासवर्ड। ज़्यादा सुरक्षित, पर डालने में ज़्यादा समय लगता है।
security-continue = जारी रखें

## Checking the PIN or password you entered.

security-checking-pin = आपका PIN जाँच रहे हैं…
security-checking-password = आपका पासवर्ड जाँच रहे हैं…
security-incorrect-pin = PIN गलत है, फिर कोशिश करें।
security-incorrect-password = पासवर्ड गलत है, फिर कोशिश करें।
security-locked-minutes = कई बार गलत डाला गया। { $count } मिनट बाद फिर कोशिश करें।
security-locked-seconds = कई बार गलत डाला गया। { $count } सेकंड बाद फिर कोशिश करें।
security-verify-failed = जाँच नहीं हो सकी

## Choosing a new PIN or password

security-pin-rules = 6 अंकों का PIN डालें।
security-password-rules = पासवर्ड डालें (कम से कम 4 अक्षर)।
security-password-short = बहुत छोटा है। कम से कम 4 अक्षर रखें।
security-create-pin = PIN बनाएँ
security-create-password = पासवर्ड बनाएँ
security-confirm-pin = PIN दोबारा डालें
security-confirm-password = पासवर्ड दोबारा डालें
security-reenter-pin = वही PIN एक बार और डालें।
security-reenter-password = वही पासवर्ड एक बार और डालें।
security-mismatch-pin = दोनों PIN अलग हैं। फिर कोशिश करें।
security-mismatch-password = दोनों पासवर्ड अलग हैं। फिर कोशिश करें।

## Turning encryption on

security-enable-title = एन्क्रिप्शन सेट करें
security-enable-text = चुनें कि इस डिवाइस का डेटा कैसे सुरक्षित रहे। भूल गए तो इसे वापस पाने का कोई तरीका नहीं है!
security-enabling = एन्क्रिप्शन चालू हो रहा है
security-enabled = एन्क्रिप्शन चालू हो गया
security-enable-failed = एन्क्रिप्शन नहीं हो सका
security-enable-failed-text = एन्क्रिप्शन चालू नहीं हो सका: { $error }

## Turning encryption off

security-disable-title = एन्क्रिप्शन बंद करें?
security-disable-text = इससे इस डिवाइस का सारा डेटा डिक्रिप्ट हो जाएगा और PIN की सुरक्षा हट जाएगी।<br><br><b>आपके मैसेज और कीज़ बिना एन्क्रिप्शन के, सादे टेक्स्ट में सेव रहेंगी।</b><br><br>इससे ऐप जल्दी खुलता है, जो निजी डिवाइस पर काम आता है, पर डिवाइस खो जाए या चोरी हो जाए तो सुरक्षा कम रहती है।
security-disable-enter-pin = PIN डालें
security-disable-enter-password = पासवर्ड डालें
security-disable-lead-pin = लोकल एन्क्रिप्शन बंद करने के लिए अपना PIN डालें।
security-disable-lead-password = लोकल एन्क्रिप्शन बंद करने के लिए अपना पासवर्ड डालें।
security-disabling = एन्क्रिप्शन बंद हो रहा है
security-disabled = एन्क्रिप्शन बंद हो गया
security-disable-failed = डिक्रिप्शन नहीं हो सका
security-disable-failed-text = एन्क्रिप्शन बंद नहीं हो सका: { $error }

## Changing the PIN or password

security-current-pin = मौजूदा PIN डालें
security-current-password = मौजूदा पासवर्ड डालें
security-current-lead-pin = आगे बढ़ने के लिए अपना मौजूदा PIN डालें।
security-current-lead-password = आगे बढ़ने के लिए अपना मौजूदा पासवर्ड डालें।
security-change-pin = PIN बदलें
security-change-password = पासवर्ड बदलें
security-change-text = लॉक का नया तरीका चुनें, फिर नया PIN या पासवर्ड डालें।
security-changing = PIN या पासवर्ड बदल रहे हैं
security-changed = अनलॉक का तरीका अपडेट हो गया
security-change-failed = बदला नहीं जा सका
security-change-failed-text = PIN या पासवर्ड नहीं बदला जा सका: { $error }

## While data is being encrypted or decrypted

security-preparing = तैयारी हो रही है...
security-phase-decrypting = मैसेज डिक्रिप्ट हो रहे हैं: { $done } / { $total }
security-phase-encrypting = मैसेज एन्क्रिप्ट हो रहे हैं: { $done } / { $total }
security-phase-rekeying = मैसेज दोबारा एन्क्रिप्ट हो रहे हैं: { $done } / { $total }
security-phase-finalizing = बस पूरा हो रहा है...
security-dont-close = यह पूरा होने तक ऐप बंद न करें

## Showing your private keys

security-keys-ask = प्राइवेट की दिखाएँ?
security-keys-title = आपकी कीज़
security-keys-enter = प्राइवेट की दिखाएँ
security-keys-lead-pin = अपनी कीज़ देखने के लिए PIN डालें।
security-keys-lead-password = अपनी कीज़ देखने के लिए पासवर्ड डालें।
security-keys-transfer = दूसरे डिवाइस पर साइन इन करें
security-keys-transfer-hint = दूसरे डिवाइस पर Vector चलाना है, तो इसकी जगह <b>{ $button }</b> इस्तेमाल करें। यह जल्दी हो जाता है, और आपकी कीज़ इस डिवाइस से ऐसे कभी बाहर नहीं जातीं कि कोई और पढ़ सके।
security-keys-warning = अपनी कीज़ सिर्फ़ ऑफ़लाइन बैकअप के लिए या किसी दूसरे Nostr ऐप में इस्तेमाल करने के लिए देखें। जो भी इन्हें देख लेगा, वह आपके मैसेज पढ़ सकता है और आपके नाम से कुछ भी कर सकता है।
security-keys-proceed = फिर भी कीज़ दिखाएँ
security-keys-lead = आपकी कीज़ ही आपका अकाउंट हैं। जिसके पास ये हैं, वह आपके मैसेज पढ़ सकता है और आपके नाम से मैसेज भेज सकता है। <b>इन्हें कागज़ पर लिखकर रखें और कभी किसी से शेयर न करें।</b>
security-keys-seed = सीड फ़्रेज़
security-keys-nsec = प्राइवेट की
security-keys-copy = कॉपी करें
security-keys-reveal = दिखाने के लिए टैप करें
security-keys-done = हो गया
security-keys-moving = दूसरे डिवाइस पर जाना है? वहाँ कोड से साइन इन करें
security-export-failed = एक्सपोर्ट नहीं हो सका

## Why an encryption change or key export was refused

security-migration-running = डेटा पहले से ही बदला जा रहा है
security-wait-for-change = एन्क्रिप्शन का बदलाव पूरा होने तक रुकें
security-not-enabled = लोकल एन्क्रिप्शन चालू नहीं है
security-already-enabled = एन्क्रिप्शन पहले से चालू है
security-account-changed = अकाउंट बदल गया, इसलिए कुछ नहीं बदला गया
security-export-external = यह साइनर ऐप वाला अकाउंट है। आपकी प्राइवेट की साइनर ऐप में ही रहती है, इस डिवाइस पर कभी नहीं आती, इसलिए यहाँ एक्सपोर्ट करने को कुछ नहीं है।
security-export-account-changed = अकाउंट बदल गया, इसलिए कुछ भी एक्सपोर्ट नहीं हुआ

## Changing how the account is encrypted

security-rekey-starting = शुरू हो रहा है...
security-rekey-keep-open = यह पूरा होने तक ऐप बंद न करें

## The phone's fingerprint or screen lock as the only credential

security-biometric-offer-title = बायोमेट्रिक से लॉक करें?
security-biometric-offer-text = अपने फ़िंगरप्रिंट, चेहरे या डिवाइस के PIN से Vector अनलॉक करें। Vector का अलग PIN याद नहीं रखना पड़ेगा।<br><br>PIN या पासवर्ड सेट करना हो, तो “रद्द करें” चुनें।
security-use-biometrics = बायोमेट्रिक इस्तेमाल करें
security-biometric-warning-title = आगे बढ़ने से पहले
security-biometric-warning-text = Vector आपके डिवाइस के स्क्रीन लॉक से सुरक्षित रहेगा: फ़िंगरप्रिंट, चेहरा या डिवाइस का PIN।<br><br><b>फ़ोन का स्क्रीन लॉक हटाने से पहले Vector में लोकल एन्क्रिप्शन ज़रूर बंद करें।</b> वरना यह डिवाइस अपना एन्क्रिप्टेड डेटा नहीं खोल पाएगा और आपको अपनी कीज़ से दोबारा साइन इन करना पड़ेगा।<br><br>PIN बदलने या फ़िंगरप्रिंट जोड़ने से कोई दिक्कत नहीं होगी।
security-biometric-rejected = बायोमेट्रिक से लॉक सेट नहीं हो सका, फिर कोशिश करें
security-biometric-failed = बायोमेट्रिक चालू नहीं हो सका
security-switch-credential-title = PIN या पासवर्ड पर जाएँ
security-switch-credential-text = वह PIN या पासवर्ड चुनें जिससे अब Vector अनलॉक होगा। भूल गए तो इसे वापस पाने का कोई तरीका नहीं है!
security-switch-biometric-lead-pin = बायोमेट्रिक अनलॉक पर जाने के लिए अपना मौजूदा PIN डालें।
security-switch-biometric-lead-password = बायोमेट्रिक अनलॉक पर जाने के लिए अपना मौजूदा पासवर्ड डालें।
security-now-biometric = अब Vector बायोमेट्रिक से अनलॉक होगा
security-switch-failed = बदला नहीं जा सका
