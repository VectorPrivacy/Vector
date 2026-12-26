### hi: machine-drafted, awaiting review by native speakers.

## Approving the transfer with your PIN or password

transfer-approve-title = ट्रांसफ़र को मंज़ूरी दें
transfer-approve-pin = इस अकाउंट को नए डिवाइस पर भेजने के लिए अपना PIN डालें।
transfer-approve-password = इस अकाउंट को नए डिवाइस पर भेजने के लिए अपना पासवर्ड डालें।

## The card's title at each step

transfer-title-match = नंबर मिलाएँ
transfer-title-approve = नए डिवाइस पर साइन इन करें?
transfer-title-finishing = साइन इन हो रहा है
transfer-title-sent = भेज दिया गया
transfer-title-done = सब तैयार है
transfer-title-stopped = ट्रांसफ़र रुक गया
transfer-title-send = दूसरे डिवाइस पर साइन इन करें
transfer-title-receive = दूसरे डिवाइस से साइन इन करें

## Scanning the other device's code

transfer-pick-lead = जिस डिवाइस पर आप साइन इन हैं, उस पर सेटिंग्स खोलें और “दूसरे डिवाइस पर साइन इन करें” चुनें। फिर वहाँ दिख रहा QR कोड स्कैन करें।
transfer-scan = QR कोड स्कैन करें
transfer-text-instead = टेक्स्ट कोड इस्तेमाल करें
transfer-scan-other-instead = दूसरे डिवाइस का कोड स्कैन करें
transfer-scan-instead = स्कैन करें

## Showing a code

transfer-unnamed = बिना नाम का अकाउंट
transfer-code-lead-send = नए डिवाइस पर “लॉगिन करें” पर टैप करें, फिर “दूसरे डिवाइस से साइन इन करें” चुनें। वहाँ यह कोड स्कैन करें या टाइप करें।
transfer-code-lead-receive = जिस डिवाइस पर आप साइन इन हैं, उस पर सेटिंग्स खोलें और “दूसरे डिवाइस पर साइन इन करें” चुनें। फिर यह कोड स्कैन करें या टाइप करें।
transfer-copy = कॉपी करें
transfer-code-copied = कोड कॉपी हो गया
transfer-expires = { $clock } में एक्सपायर होगा
transfer-expired = एक्सपायर हो गया
transfer-new-code = नया कोड लें
transfer-type-instead = दूसरे डिवाइस का कोड टाइप करें

## Typing a code

transfer-enter-lead = दूसरे डिवाइस पर दिख रहा कोड टाइप करें। उसमें एक नंबर और तीन शब्द हैं।
transfer-connect = कनेक्ट करें
transfer-connecting = कनेक्ट हो रहा है…
transfer-show-instead = इस डिवाइस पर कोड दिखाएँ

## Matching the number

transfer-match-lead = मंज़ूरी देने के लिए दूसरे डिवाइस पर यह नंबर टाइप करें।
transfer-signing-in-as = इस अकाउंट में साइन इन हो रहा है
transfer-approve-warning = आप इस अकाउंट का पूरा कंट्रोल हमेशा के लिए दूसरे डिवाइस को दे रहे हैं। <b>तभी आगे बढ़ें जब आप इस वक्त अपना ही डिवाइस सेट कर रहे हों।</b> किसी जाँच, अनलॉक या कहीं जुड़ने के लिए Vector यह कभी नहीं माँगता।
transfer-number-label = नए डिवाइस पर दिख रहा नंबर
transfer-approve = मंज़ूरी दें
transfer-deny = मना करें
transfer-wrong-number = { $count ->
    [one] नए डिवाइस पर यह नंबर नहीं है। { $count } मौका और बचा है।
   *[other] नए डिवाइस पर यह नंबर नहीं है। { $count } मौके और बचे हैं।
}

## Sending and finishing

transfer-sending = आपका अकाउंट भेज रहे हैं…
transfer-sent-unconfirmed = आपका अकाउंट पहुँच रहा है। साइन इन पूरा करने के लिए नया डिवाइस देखें।
transfer-sent = नए डिवाइस पर साइन इन हो रहा है। आपकी चैट और कम्युनिटी वहाँ अपने आप सिंक हो जाएँगी।
transfer-done = हो गया
transfer-signing-in = साइन इन हो रहा है…
transfer-try-again = फिर कोशिश करें

## When it stops

transfer-stopped-early = ट्रांसफ़र शुरू होने से पहले ही रुक गया
transfer-ended = ट्रांसफ़र खत्म हो चुका है
transfer-stopped = ट्रांसफ़र रुक गया।
transfer-arrival-expired = जो अकाउंट आया था, उसका समय निकल गया। फिर से शुरू करें।
transfer-finish-failed = साइन इन पूरा नहीं हो सका: { $error }

## Why an account transfer was refused

transfer-not-waiting = ट्रांसफ़र अब मंज़ूरी का इंतज़ार नहीं कर रहा
transfer-signer-account = इस अकाउंट की प्राइवेट की आपके साइनर ऐप में है, इसलिए यहाँ से भेजने को कुछ नहीं है। दूसरे डिवाइस पर अपने साइनर से साइन इन करें।
transfer-sign-in-first = पहले साइन इन करें
transfer-account-changed = अकाउंट बदल गया, इसलिए कुछ नहीं भेजा गया
transfer-key-mismatch = इस डिवाइस पर सेव प्राइवेट की इस अकाउंट से मेल नहीं खाती, इसलिए कुछ नहीं भेजा गया
