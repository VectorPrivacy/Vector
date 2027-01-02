### mr: machine-drafted, awaiting review by native speakers.

voice-mute-for-me = माझ्यासाठी म्यूट करा
voice-unmute-for-me = माझ्यासाठी म्यूट काढा
voice-volume = आवाज

voice-server-mute = सर्वांसाठी म्यूट करा
voice-server-unmute = सर्वांसाठी म्यूट काढा
voice-server-deafen = त्यांच्यासाठी आवाज बंद करा
voice-server-undeafen = त्यांच्यासाठी आवाज सुरू करा
voice-move-to = { $channel } मध्ये हलवा
voice-disconnect = डिस्कनेक्ट करा

voice-sharing-their-screen = स्क्रीन शेअर करत आहेत
voice-camera-on = कॅमेरा सुरू आहे
voice-muted = म्यूट आहे
voice-muted-by-mod = मॉडरेटरने म्यूट केले आहे
voice-deafened = आवाज बंद आहे
voice-deafened-by-mod = मॉडरेटरने आवाज बंद केला आहे
voice-live = लाइव्ह
voice-you = तुम्ही
voice-stage-compact = फक्त चेहरे दाखवा
voice-stage-minimise = एका ओळीत लहान करा
voice-stage-expand = पूर्ण कॉल दाखवा
voice-note-elsewhere = दुसरे अ‍ॅप
voice-note-connecting = कनेक्ट होत आहे
voice-elsewhere-tip = या कॉलमध्ये दुसऱ्या अ‍ॅपवरून आहेत: तुम्हाला एकमेकांचा आवाज ऐकू येणार नाही
voice-path-direct = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% पॅकेट लॉस, थेट
voice-path-relay = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% पॅकेट लॉस, रिलेमार्फत
voice-path-usual-direct = { $ms } ms (एरवी { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% पॅकेट लॉस, थेट
voice-path-usual-relay = { $ms } ms (एरवी { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% पॅकेट लॉस, रिलेमार्फत
voice-link-loss = { $percent }% पॅकेट लॉस
voice-hide-their-screen = त्यांची स्क्रीन लपवा
voice-show-their-screen = त्यांची स्क्रीन दाखवा

voice-mute-key = म्यूट करा ({ $key })
voice-unmute-key = म्यूट काढा ({ $key })
voice-deafen-key = आवाज बंद करा ({ $key })
voice-undeafen-key = आवाज सुरू करा ({ $key })
voice-camera-turn-off = कॅमेरा बंद करा
voice-camera-turn-on = कॅमेरा सुरू करा
voice-screen-stop = स्क्रीन शेअर करणे थांबवा
voice-screen-share = स्क्रीन शेअर करा
voice-leave = कॉलमधून बाहेर पडा
voice-join = व्हॉइसमध्ये सामील व्हा
voice-joining = सामील होत आहे…

voice-your-screen = तुमची स्क्रीन
voice-their-screen = { $name } यांची स्क्रीन
voice-smaller = लहान
voice-bigger = मोठी
voice-hide = लपवा

voice-nobody = अजून कोणीही आलेले नाही
voice-in-call = { $count ->
    [one] कॉलमध्ये { $count } जण
   *[other] कॉलमध्ये { $count } जण
}
voice-sharing = तुमची स्क्रीन शेअर होत आहे
voice-sharing-watched = { $count ->
    [one] तुमची स्क्रीन शेअर होत आहे · { $count } जण पाहत आहे
   *[other] तुमची स्क्रीन शेअर होत आहे · { $count } जण पाहत आहेत
}
voice-no-mic = मायक्रोफोनची परवानगी नाही: इतरांना तुमचा आवाज येत नाही
voice-unstable = तुमचे कनेक्शन नीट चालत नाही
voice-unstable-tip = तुमची बहुतेक कनेक्शन स्लो आहेत किंवा त्यातला डेटा हरवत आहे
voice-no-audio = आवाजाशिवाय
voice-waiting = इतरांची वाट पाहत आहे · { $time }
voice-in-call-time = { $count ->
    [one] कॉलमध्ये { $count } जण · { $time }
   *[other] कॉलमध्ये { $count } जण · { $time }
}
voice-fallback-name = व्हॉइस
voice-here-you = तुम्ही इथे व्हॉइस कॉलमध्ये आहात
voice-here-someone = कोणीतरी व्हॉइस कॉलमध्ये आहे
voice-restore = चॅनलवर परत जा (Esc)
