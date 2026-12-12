### hi: machine-drafted, awaiting review by native speakers.

## Approving the transfer with your PIN or password

transfer-approve-title = ट्रांसफ़र को मंज़ूरी दें
transfer-approve-pin = इस अकाउंट को नए डिवाइस पर भेजने के लिए अपना PIN डालें।
transfer-approve-password = इस अकाउंट को नए डिवाइस पर भेजने के लिए अपना पासवर्ड डालें।

## The card's title at each step

transfer-title-match = नंबर जाँचें
transfer-title-approve = नए डिवाइस पर साइन इन करें?
transfer-title-finishing = साइन इन हो रहा है
transfer-title-sent = भेज दिया गया
transfer-title-done = सब तैयार
transfer-title-stopped = ट्रांसफ़र रुक गया
transfer-title-send = दूसरे डिवाइस पर साइन इन करें
transfer-title-receive = दूसरे डिवाइस से साइन इन करें

## Scanning the other device's code

transfer-pick-lead = अपने साइन-इन डिवाइस पर सेटिंग्स खोलें और दूसरे डिवाइस पर साइन इन चुनें। फिर वहाँ दिखने वाला QR कोड स्कैन करें।
transfer-scan = QR कोड स्कैन करें
transfer-text-instead = इसके बजाय टेक्स्ट कोड इस्तेमाल करें
transfer-scan-other-instead = इसके बजाय दूसरा डिवाइस स्कैन करें
transfer-scan-instead = इसके बजाय स्कैन करें

## Showing a code

transfer-unnamed = बिना नाम का अकाउंट
transfer-code-lead-send = नए डिवाइस पर लॉगिन पर टैप करें, फिर दूसरे डिवाइस से साइन इन करें चुनें, और इसे स्कैन करें या कोड टाइप करें।
transfer-code-lead-receive = अपने साइन-इन डिवाइस पर सेटिंग्स खोलें और दूसरे डिवाइस पर साइन इन चुनें, फिर इसे स्कैन करें या कोड टाइप करें।
transfer-copy = कॉपी करें
transfer-code-copied = कोड कॉपी हो गया
transfer-expires = { $clock } में एक्सपायर होगा
transfer-expired = एक्सपायर हो गया
transfer-new-code = नया कोड लें
transfer-type-instead = इसके बजाय दूसरे डिवाइस का कोड टाइप करें

## Typing a code

transfer-enter-lead = अपने दूसरे डिवाइस पर दिख रहा कोड टाइप करें। यह एक नंबर और तीन शब्द हैं।
transfer-connect = कनेक्ट करें
transfer-connecting = कनेक्ट हो रहा है…
transfer-show-instead = इसके बजाय इस डिवाइस पर कोड दिखाएँ

## Matching the number

transfer-match-lead = मंज़ूरी के लिए अपने दूसरे डिवाइस पर यह नंबर टाइप करें।
transfer-signing-in-as = इस रूप में साइन इन हो रहा है
transfer-approve-warning = आप इस अकाउंट का पूरा और स्थायी नियंत्रण दूसरे डिवाइस को दे रहे हैं। <b>तभी आगे बढ़ें जब आप अभी अपना ही डिवाइस सेट कर रहे हों।</b> Vector कभी भी किसी की पुष्टि, अनलॉक या जुड़ने के लिए यह नहीं माँगता।
transfer-number-label = नए डिवाइस पर दिखा नंबर
transfer-approve = मंज़ूर करें
transfer-deny = अस्वीकार करें
transfer-wrong-number = { $count ->
    [one] यह नए डिवाइस वाला नंबर नहीं है। { $count } कोशिश बची है।
   *[other] यह नए डिवाइस वाला नंबर नहीं है। { $count } कोशिशें बची हैं।
}

## Sending and finishing

transfer-sending = आपका अकाउंट भेजा जा रहा है…
transfer-sent-unconfirmed = आपका अकाउंट रास्ते में है। साइन इन पूरा करने के लिए नया डिवाइस देखें।
transfer-sent = आपका नया डिवाइस साइन इन हो रहा है। आपकी चैट और कम्युनिटी वहाँ अपने आप सिंक हो जाएँगी।
transfer-done = हो गया
transfer-signing-in = साइन इन हो रहा है…
transfer-try-again = दोबारा कोशिश करें

## When it stops

transfer-stopped-early = ट्रांसफ़र शुरू होने से पहले ही रुक गया
transfer-ended = ट्रांसफ़र ख़त्म हो गया है
transfer-stopped = ट्रांसफ़र रुक गया।
transfer-arrival-expired = जो अकाउंट आया था वह एक्सपायर हो गया है। फिर से शुरू करें।
transfer-finish-failed = साइन इन पूरा नहीं हो सका: { $error }

## Why an account transfer was refused

transfer-not-waiting = ट्रांसफ़र अब मंज़ूरी का इंतज़ार नहीं कर रहा
transfer-signer-account = इस अकाउंट की कुंजी आपके साइनर ऐप में है, इसलिए यहाँ से भेजने को कुछ नहीं है। दूसरे डिवाइस पर अपने साइनर से साइन इन करें।
transfer-sign-in-first = पहले साइन इन करें
transfer-account-changed = अकाउंट बदल गया, इसलिए कुछ नहीं भेजा गया
transfer-key-mismatch = इस डिवाइस की सेव की गई कुंजी अकाउंट से मेल नहीं खाती, इसलिए कुछ नहीं भेजा गया
