### sw: machine-drafted, awaiting review by native speakers.

command-text-arg = Ujumbe wa kupaka rangi
command-message-arg = Utakachosema kabla yake
command-rainbow = Tuma ujumbe wako kwa rangi za upinde wa mvua
command-gradient = Ujumbe wako ubadilike taratibu kutoka rangi moja hadi nyingine
command-gradient-from = Rangi inayoanzia: jina au #hex
command-gradient-to = Rangi inayoishia: jina au #hex
command-colour = Tuma ujumbe wako kwa rangi moja
command-colour-arg = Rangi yake: jina au #hex
command-time = Wakati ambao kila mtu anauona kwa saa za kwake
command-time-arg = Kwa Kiingereza, kama “friday 8pm” au “in 2 hours”
command-face = Ongeza { $face } kwenye ujumbe wako
command-coinflip = Rusha sarafu: kichwa au mwenge
command-coinflip-heads = 🪙 Kurusha sarafu: **Kichwa**
command-coinflip-tails = 🪙 Kurusha sarafu: **Mwenge**
command-translate = Tafsiri ujumbe wako, uuhariri kabla ya kuutuma
command-translate-language = Lugha au msimbo wake, kama “ja” au “German”
command-translate-text = Unachotaka kutafsiri
command-translate-unknown = /translate: Vector haiwezi kutafsiri kwa “{ $language }”

## When a command's arguments don't fit

command-arg-too-long = "{ $name }" ni ndefu mno (herufi 1024 kwa upeo)
command-arg-whole-number = "{ $name }" lazima iwe namba kamili
command-arg-number = "{ $name }" lazima iwe namba
command-arg-bool = "{ $name }" lazima iwe true au false
command-arg-user = "{ $name }" lazima iwe mtumiaji (npub)
command-arg-choice = "{ $name }" lazima iwe mojawapo ya: { $choices }
command-arg-colour = "{ $name }" lazima iwe jina la rangi au #hex
command-arg-missing = Hujaandika "{ $name }"
command-unclosed-quote = Hujafunga alama ya nukuu kwenye /{ $command }
command-error = /{ $command }: { $error }

## The picker

command-loading-bots = { $count ->
    [one] Inapakia bot { $count }…
   *[other] Inapakia bot { $count }…
}
command-finding-bots = Inatafuta bot…
command-recent = Zilizotumika Hivi Karibuni
command-checking-updates = Inatafuta Toleo Jipya
command-using = Inatumia <b>{ $command }</b> na <bot>{ $bot }</bot>
