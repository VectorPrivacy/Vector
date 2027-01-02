### hi: machine-drafted, awaiting review by native speakers.

voice-mute-for-me = मेरे लिए म्यूट करें
voice-unmute-for-me = मेरे लिए अनम्यूट करें
voice-volume = वॉल्यूम

## A moderator's rows

voice-server-mute = सबके लिए म्यूट करें
voice-server-unmute = सबके लिए अनम्यूट करें
voice-server-deafen = इनका साउंड बंद करें
voice-server-undeafen = इनका साउंड चालू करें
voice-move-to = इस चैनल में ले जाएँ: { $channel }
voice-disconnect = कॉल से हटाएँ

## A participant's state, as a small icon's tooltip

voice-sharing-their-screen = स्क्रीन शेयर हो रही है
voice-camera-on = कैमरा चालू है
voice-muted = म्यूट
voice-muted-by-mod = मॉडरेटर ने म्यूट किया
voice-deafened = साउंड बंद है
voice-deafened-by-mod = मॉडरेटर ने साउंड बंद किया
voice-live = लाइव
voice-you = आप
voice-stage-compact = सिर्फ़ चेहरे दिखाएँ
voice-stage-minimise = एक लाइन में समेटें
voice-stage-expand = पूरी कॉल दिखाएँ
voice-note-elsewhere = दूसरा ऐप
voice-note-connecting = कनेक्ट हो रहा है
voice-elsewhere-tip = यह व्यक्ति दूसरे ऐप से इस कॉल में है: आप दोनों एक-दूसरे को सुन नहीं सकते
voice-path-direct = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% पैकेट लॉस, सीधा
voice-path-relay = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% पैकेट लॉस, रिले के ज़रिए
voice-path-usual-direct = { $ms } ms (आम तौर पर { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% पैकेट लॉस, सीधा
voice-path-usual-relay = { $ms } ms (आम तौर पर { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% पैकेट लॉस, रिले के ज़रिए
voice-link-loss = { $percent }% पैकेट लॉस
voice-hide-their-screen = इनकी स्क्रीन छिपाएँ
voice-show-their-screen = इनकी स्क्रीन दिखाएँ

## Your controls.

voice-mute-key = म्यूट करें ({ $key })
voice-unmute-key = अनम्यूट करें ({ $key })
voice-deafen-key = साउंड बंद करें ({ $key })
voice-undeafen-key = साउंड चालू करें ({ $key })
voice-camera-turn-off = कैमरा बंद करें
voice-camera-turn-on = कैमरा चालू करें
voice-screen-stop = स्क्रीन शेयर करना बंद करें
voice-screen-share = स्क्रीन शेयर करें
voice-leave = कॉल छोड़ें
voice-join = वॉइस से जुड़ें
voice-joining = जुड़ रहे हैं…

## A shared screen

voice-your-screen = आपकी स्क्रीन
voice-their-screen = { $name } की स्क्रीन
voice-smaller = छोटा करें
voice-bigger = बड़ा करें
voice-hide = छिपाएँ

## The channel's status line, and the pill while you're elsewhere

voice-nobody = अभी यहाँ कोई नहीं है
voice-in-call = { $count ->
    [one] कॉल में { $count } व्यक्ति
   *[other] कॉल में { $count } लोग
}
voice-sharing = आपकी स्क्रीन शेयर हो रही है
voice-sharing-watched = { $count ->
    [one] आपकी स्क्रीन शेयर हो रही है · देखने वाले: { $count }
   *[other] आपकी स्क्रीन शेयर हो रही है · देखने वाले: { $count }
}
voice-no-mic = माइक का एक्सेस नहीं है: बाकी लोग आपको सुन नहीं सकते
voice-unstable = आपका कनेक्शन ठीक से नहीं चल रहा
voice-unstable-tip = ज़्यादातर लोगों से आपका कनेक्शन धीमा है या बीच-बीच में टूट रहा है
voice-no-audio = बिना आवाज़ के
voice-waiting = बाकी लोगों का इंतज़ार · { $time }
voice-in-call-time = { $count ->
    [one] कॉल में { $count } व्यक्ति · { $time }
   *[other] कॉल में { $count } लोग · { $time }
}
voice-fallback-name = वॉइस
voice-here-you = आप यहाँ वॉइस कॉल में हैं
voice-here-someone = कोई वॉइस कॉल में है
voice-restore = चैनल पर वापस जाएँ (Esc)
