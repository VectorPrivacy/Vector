### hi: machine-drafted, awaiting review by native speakers.

## The two ways to protect local data.

security-pin = PIN
security-password = पासवर्ड
security-pin-desc = 6 अंकों का कोड। तेज़ और आसान।
security-password-desc = टेक्स्ट पासवर्ड। ज़्यादा सुरक्षित, पर डालने में धीमा।
security-continue = जारी रखें

## Checking the PIN or password you entered.

security-checking-pin = आपका PIN जाँचा जा रहा है…
security-checking-password = आपका पासवर्ड जाँचा जा रहा है…
security-incorrect-pin = गलत PIN, दोबारा कोशिश करें।
security-incorrect-password = गलत पासवर्ड, दोबारा कोशिश करें।
security-locked-minutes = बहुत ज़्यादा गलत कोशिशें। { $count } मिनट बाद दोबारा कोशिश करें।
security-locked-seconds = बहुत ज़्यादा गलत कोशिशें। { $count } सेकंड बाद दोबारा कोशिश करें।
security-verify-failed = पुष्टि नहीं हो सकी

## Choosing a new PIN or password

security-pin-rules = 6 अंकों का PIN डालें।
security-password-rules = पासवर्ड डालें (4+ अक्षर)।
security-password-short = बहुत छोटा है। कम से कम 4 अक्षर रखें।
security-create-pin = PIN बनाएँ
security-create-password = पासवर्ड बनाएँ
security-confirm-pin = PIN की पुष्टि करें
security-confirm-password = पासवर्ड की पुष्टि करें
security-reenter-pin = अपना PIN दोबारा डालें।
security-reenter-password = अपना पासवर्ड दोबारा डालें।
security-mismatch-pin = PIN मेल नहीं खाए। दोबारा कोशिश करें।
security-mismatch-password = पासवर्ड मेल नहीं खाए। दोबारा कोशिश करें।

## Turning encryption on

security-enable-title = एन्क्रिप्शन सेट करें
security-enable-text = चुनें कि अपने लोकल डेटा को कैसे सुरक्षित रखना है। भूल जाने पर रिकवरी का कोई तरीका नहीं है!
security-enabling = एन्क्रिप्शन चालू हो रहा है
security-enabled = एन्क्रिप्शन चालू हो गया
security-enable-failed = एन्क्रिप्शन विफल
security-enable-failed-text = एन्क्रिप्शन चालू करने में विफल: { $error }

## Turning encryption off

security-disable-title = एन्क्रिप्शन बंद करें?
security-disable-text = इससे आपका पूरा लोकल डेटा डिक्रिप्ट हो जाएगा और PIN सुरक्षा हट जाएगी।<br><br><b>आपके मैसेज और कुंजियाँ सादे टेक्स्ट में सेव होंगी।</b><br><br>यह निजी डिवाइस पर ऐप को तेज़ शुरू करने के लिए काम का है, पर डिवाइस खोने या चोरी होने पर सुरक्षा घट जाती है।
security-disable-enter-pin = PIN डालें
security-disable-enter-password = पासवर्ड डालें
security-disable-lead-pin = लोकल एन्क्रिप्शन बंद करने के लिए अपना PIN डालें।
security-disable-lead-password = लोकल एन्क्रिप्शन बंद करने के लिए अपना पासवर्ड डालें।
security-disabling = एन्क्रिप्शन बंद हो रहा है
security-disabled = एन्क्रिप्शन बंद हो गया
security-disable-failed = डिक्रिप्शन विफल
security-disable-failed-text = एन्क्रिप्शन बंद करने में विफल: { $error }

## Changing the PIN or password

security-current-pin = मौजूदा PIN डालें
security-current-password = मौजूदा पासवर्ड डालें
security-current-lead-pin = जारी रखने के लिए कृपया अपना मौजूदा PIN डालें।
security-current-lead-password = जारी रखने के लिए कृपया अपना मौजूदा पासवर्ड डालें।
security-change-pin = PIN बदलें
security-change-password = पासवर्ड बदलें
security-change-text = नया सिक्योरिटी टाइप और क्रेडेंशियल चुनें।
security-changing = क्रेडेंशियल बदला जा रहा है
security-changed = अनलॉक का तरीका अपडेट हो गया
security-change-failed = री-कीइंग विफल
security-change-failed-text = क्रेडेंशियल बदलने में विफल: { $error }

## While data is being encrypted or decrypted

security-preparing = तैयारी हो रही है...
security-phase-decrypting = मैसेज डिक्रिप्ट हो रहे हैं... { $done } / { $total }
security-phase-encrypting = मैसेज एन्क्रिप्ट हो रहे हैं... { $done } / { $total }
security-phase-rekeying = मैसेज दोबारा एन्क्रिप्ट हो रहे हैं... { $done } / { $total }
security-phase-finalizing = पूरा किया जा रहा है...
security-dont-close = इस प्रक्रिया के दौरान ऐप बंद न करें

## Showing your private keys

security-keys-ask = प्राइवेट कुंजियाँ दिखाएँ?
security-keys-title = आपकी कुंजियाँ
security-keys-enter = प्राइवेट कुंजियाँ दिखाएँ
security-keys-lead-pin = अपनी कुंजियाँ दिखाने के लिए अपना PIN डालें।
security-keys-lead-password = अपनी कुंजियाँ दिखाने के लिए अपना पासवर्ड डालें।
security-keys-transfer = दूसरे डिवाइस पर साइन इन करें
security-keys-transfer-hint = किसी दूसरे डिवाइस पर Vector चलाने के लिए इसके बजाय <b>{ $button }</b> इस्तेमाल करें। यह तेज़ है, और आपकी कुंजियाँ इस डिवाइस से ऐसे रूप में बाहर नहीं जातीं जिसे कोई और पढ़ सके।
security-keys-warning = अपनी कुंजियाँ सिर्फ़ ऑफ़लाइन बैकअप के लिए या किसी दूसरे Nostr ऐप में इस्तेमाल करने के लिए दिखाएँ। जो भी इन्हें देख लेगा वह आपके मैसेज पढ़ सकता है और आपकी तरह काम कर सकता है।
security-keys-proceed = फिर भी कुंजियाँ दिखाएँ
security-keys-lead = आपकी कुंजियाँ ही आपका अकाउंट हैं। जिसके पास ये हैं वह आपके मैसेज पढ़ सकता है और आपकी तरह बोल सकता है। <b>इन्हें ऑफ़लाइन लिखकर रखें और कभी शेयर न करें।</b>
security-keys-seed = सीड फ़्रेज़
security-keys-nsec = प्राइवेट कुंजी
security-keys-copy = कॉपी करें
security-keys-reveal = दिखाने के लिए टैप करें
security-keys-done = हो गया
security-keys-moving = दूसरे डिवाइस पर जा रहे हैं? वहाँ कोड से साइन इन करें
security-export-failed = एक्सपोर्ट विफल

## Why an encryption change or key export was refused

security-migration-running = माइग्रेशन पहले से चल रहा है
security-wait-for-change = एन्क्रिप्शन बदलाव पूरा होने तक रुकें
security-not-enabled = लोकल एन्क्रिप्शन चालू नहीं है
security-already-enabled = एन्क्रिप्शन पहले से चालू है
security-account-changed = अकाउंट बदल गया, कुछ भी नहीं बदला गया
security-export-external = यह बाहरी साइनर वाला अकाउंट है। आपकी आइडेंटिटी कुंजी आपके साइनर ऐप में रहती है, इस डिवाइस पर कभी नहीं, इसलिए यहाँ एक्सपोर्ट करने को कुछ नहीं है।
security-export-account-changed = अकाउंट बदल गया, इसलिए कुछ भी एक्सपोर्ट नहीं हुआ

## Changing how the account is encrypted

security-rekey-starting = शुरू हो रहा है...
security-rekey-keep-open = इस प्रक्रिया के दौरान ऐप बंद न करें

## The phone's fingerprint or screen lock as the only credential

security-biometric-offer-title = बायोमेट्रिक से सुरक्षित करें?
security-biometric-offer-text = अपने फ़िंगरप्रिंट, चेहरे या डिवाइस PIN से Vector अनलॉक करें। Vector का अलग PIN याद रखने की ज़रूरत नहीं।<br><br>इसके बजाय PIN या पासवर्ड सेट करने के लिए रद्द करें चुनें।
security-use-biometrics = बायोमेट्रिक इस्तेमाल करें
security-biometric-warning-title = जारी रखने से पहले
security-biometric-warning-text = Vector आपके डिवाइस के स्क्रीन लॉक से सुरक्षित रहेगा: फ़िंगरप्रिंट, चेहरा या डिवाइस PIN।<br><br><b>Vector में लोकल एन्क्रिप्शन बंद किए बिना अपने फ़ोन का स्क्रीन लॉक न हटाएँ</b>, वरना यह डिवाइस अपने एन्क्रिप्टेड डेटा तक पहुँच खो देगा और आपको अपनी कुंजियों से दोबारा साइन इन करना पड़ेगा।<br><br>PIN बदलना या फ़िंगरप्रिंट जोड़ना हमेशा सुरक्षित है।
security-biometric-rejected = बायोमेट्रिक हार्डवेयर ने कुंजी अस्वीकार कर दी, दोबारा कोशिश करें
security-biometric-failed = बायोमेट्रिक चालू नहीं हो सका
security-switch-credential-title = PIN या पासवर्ड पर जाएँ
security-switch-credential-text = वह क्रेडेंशियल चुनें जो अब से Vector को अनलॉक करेगा। भूल जाने पर रिकवरी का कोई तरीका नहीं है!
security-switch-biometric-lead-pin = बायोमेट्रिक अनलॉक पर जाने के लिए अपना मौजूदा PIN डालें।
security-switch-biometric-lead-password = बायोमेट्रिक अनलॉक पर जाने के लिए अपना मौजूदा पासवर्ड डालें।
security-now-biometric = अब बायोमेट्रिक से अनलॉक होगा
security-switch-failed = बदला नहीं जा सका
