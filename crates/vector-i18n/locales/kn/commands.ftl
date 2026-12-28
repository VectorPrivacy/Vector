### kn: machine-drafted, awaiting review by native speakers.

command-text-arg = ಬಣ್ಣ ಹಚ್ಚಬೇಕಾದ ಸಂದೇಶ
command-message-arg = ಅದಕ್ಕೂ ಮೊದಲು ಏನು ಹೇಳಬೇಕು
command-rainbow = ನಿಮ್ಮ ಸಂದೇಶವನ್ನು ಕಾಮನಬಿಲ್ಲಿನ ಬಣ್ಣಗಳಲ್ಲಿ ಕಳುಹಿಸಿ
command-gradient = ನಿಮ್ಮ ಸಂದೇಶವನ್ನು ಒಂದು ಬಣ್ಣದಿಂದ ಮತ್ತೊಂದಕ್ಕೆ ಬದಲಾಗುವಂತೆ ಮಾಡಿ
command-gradient-from = ಆರಂಭದ ಬಣ್ಣ: ಹೆಸರು ಅಥವಾ #hex
command-gradient-to = ಅಂತ್ಯದ ಬಣ್ಣ: ಹೆಸರು ಅಥವಾ #hex
command-colour = ನಿಮ್ಮ ಸಂದೇಶವನ್ನು ಒಂದು ಬಣ್ಣದಲ್ಲಿ ಕಳುಹಿಸಿ
command-colour-arg = ಅದರ ಬಣ್ಣ: ಹೆಸರು ಅಥವಾ #hex
command-time = ಎಲ್ಲರಿಗೂ ಅವರವರ ಸಮಯ ವಲಯದಲ್ಲಿ ಕಾಣುವ ಸಮಯ
command-time-arg = “friday 8pm” ಅಥವಾ “in 2 hours” ನಂತೆ
command-face = ನಿಮ್ಮ ಸಂದೇಶಕ್ಕೆ { $face } ಸೇರಿಸಿ
command-coinflip = ನಾಣ್ಯ ಚಿಮ್ಮಿ: ತಲೆ ಅಥವಾ ಬಾಲ
command-coinflip-heads = 🪙 ನಾಣ್ಯ ಚಿಮ್ಮುವಿಕೆ: **ತಲೆ**
command-coinflip-tails = 🪙 ನಾಣ್ಯ ಚಿಮ್ಮುವಿಕೆ: **ಬಾಲ**
command-translate = ನಿಮ್ಮ ಸಂದೇಶವನ್ನು ಅನುವಾದಿಸಿ, ಕಳುಹಿಸುವ ಮೊದಲು ಸಂಪಾದಿಸಿ
command-translate-language = ಭಾಷೆ ಅಥವಾ ಅದರ ಕೋಡ್, ಉದಾ. “ja” ಅಥವಾ “German”
command-translate-text = ಏನನ್ನು ಅನುವಾದಿಸಬೇಕು
command-translate-unknown = /translate: “{ $language }” ಭಾಷೆಗೆ Vector ಅನುವಾದಿಸಲು ಸಾಧ್ಯವಿಲ್ಲ
command-arg-too-long = "{ $name }" ತುಂಬಾ ಉದ್ದವಾಗಿದೆ (ಗರಿಷ್ಠ 1024 ಅಕ್ಷರಗಳು)
command-arg-whole-number = "{ $name }" ಪೂರ್ಣ ಸಂಖ್ಯೆಯಾಗಿರಬೇಕು
command-arg-number = "{ $name }" ಸಂಖ್ಯೆಯಾಗಿರಬೇಕು
command-arg-bool = "{ $name }" true ಅಥವಾ false ಆಗಿರಬೇಕು
command-arg-user = "{ $name }" ಬಳಕೆದಾರರಾಗಿರಬೇಕು (npub)
command-arg-choice = "{ $name }" ಇವುಗಳಲ್ಲಿ ಒಂದಾಗಿರಬೇಕು: { $choices }
command-arg-colour = "{ $name }" ಬಣ್ಣದ ಹೆಸರು ಅಥವಾ #hex ಆಗಿರಬೇಕು
command-arg-missing = ಅಗತ್ಯವಾದ ಆರ್ಗ್ಯುಮೆಂಟ್ "{ $name }" ಕಾಣೆಯಾಗಿದೆ
command-unclosed-quote = /{ $command } ಕಮಾಂಡ್‌ನಲ್ಲಿ ಉದ್ಧರಣ ಚಿಹ್ನೆ ಮುಚ್ಚಿಲ್ಲ
command-error = /{ $command }: { $error }
command-loading-bots = { $count ->
    [one] { $count } ಬಾಟ್ ಲೋಡ್ ಆಗುತ್ತಿದೆ…
   *[other] { $count } ಬಾಟ್‌ಗಳು ಲೋಡ್ ಆಗುತ್ತಿವೆ…
}
command-finding-bots = ಬಾಟ್‌ಗಳನ್ನು ಹುಡುಕಲಾಗುತ್ತಿದೆ…
command-recent = ಇತ್ತೀಚೆಗೆ ಬಳಸಿದವು
command-checking-updates = ನವೀಕರಣಗಳಿಗಾಗಿ ಪರಿಶೀಲಿಸಲಾಗುತ್ತಿದೆ
command-using = <bot>{ $bot }</bot> ಜೊತೆ <b>{ $command }</b> ಬಳಸಲಾಗುತ್ತಿದೆ
