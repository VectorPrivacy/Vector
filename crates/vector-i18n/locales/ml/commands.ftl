### ml: machine-drafted, awaiting review by native speakers.

command-text-arg = നിറം നൽകേണ്ട സന്ദേശം
command-message-arg = അതിന് മുമ്പ് പറയേണ്ടത്
command-rainbow = മഴവിൽ നിറങ്ങളിൽ സന്ദേശം അയയ്‌ക്കുക
command-gradient = സന്ദേശം ഒരു നിറത്തിൽനിന്ന് മറ്റൊന്നിലേക്ക് ഇഴുകിച്ചേർക്കുക
command-gradient-from = തുടങ്ങുന്ന നിറം: ഒരു പേരോ #hex-ഓ
command-gradient-to = അവസാനിക്കുന്ന നിറം: ഒരു പേരോ #hex-ഓ
command-colour = സന്ദേശം ഒരു നിറത്തിൽ അയയ്‌ക്കുക
command-colour-arg = അതിന്റെ നിറം: ഒരു പേരോ #hex-ഓ
command-time = ഓരോരുത്തരും സ്വന്തം സമയമേഖലയിൽ കാണുന്ന സമയം
command-time-arg = “friday 8pm” അല്ലെങ്കിൽ “in 2 hours” പോലെ
command-face = സന്ദേശത്തിൽ { $face } ചേർക്കുക
command-coinflip = നാണയം എറിയുക: ഹെഡ്‌സ് അല്ലെങ്കിൽ ടെയിൽസ്
command-coinflip-heads = 🪙 നാണയ ടോസ്: **ഹെഡ്‌സ്**
command-coinflip-tails = 🪙 നാണയ ടോസ്: **ടെയിൽസ്**
command-translate = നിങ്ങളുടെ സന്ദേശം വിവർത്തനം ചെയ്യുക, അയയ്‌ക്കും മുമ്പ് തിരുത്തുക
command-translate-language = ഒരു ഭാഷ അല്ലെങ്കിൽ അതിന്റെ കോഡ്, ഉദാ. “ja” അല്ലെങ്കിൽ “German”
command-translate-text = വിവർത്തനം ചെയ്യേണ്ടത്
command-translate-unknown = /translate: “{ $language }” എന്ന ഭാഷയിലേക്ക് Vector-ന് വിവർത്തനം ചെയ്യാനാകില്ല

command-arg-too-long = "{ $name }" വളരെ നീണ്ടതാണ് (പരമാവധി 1024 അക്ഷരങ്ങൾ)
command-arg-whole-number = "{ $name }" ഒരു പൂർണ്ണസംഖ്യയായിരിക്കണം
command-arg-number = "{ $name }" ഒരു സംഖ്യയായിരിക്കണം
command-arg-bool = "{ $name }" true അല്ലെങ്കിൽ false ആയിരിക്കണം
command-arg-user = "{ $name }" ഒരു ഉപയോക്താവായിരിക്കണം (npub)
command-arg-choice = "{ $name }" ഇവയിലൊന്നായിരിക്കണം: { $choices }
command-arg-colour = "{ $name }" ഒരു നിറത്തിന്റെ പേരോ #hex-ഓ ആയിരിക്കണം
command-arg-missing = ആവശ്യമായ ആർഗ്യുമെന്റ് "{ $name }" കാണുന്നില്ല
command-unclosed-quote = /{ $command } കമാൻഡിൽ അടയ്‌ക്കാത്ത ഉദ്ധരണി ചിഹ്നം
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] { $count } ബോട്ട് ലോഡ് ചെയ്യുന്നു…
   *[other] { $count } ബോട്ടുകൾ ലോഡ് ചെയ്യുന്നു…
}
command-finding-bots = ബോട്ടുകൾ തിരയുന്നു…
command-recent = അടുത്തിടെ ഉപയോഗിച്ചവ
command-checking-updates = അപ്‌ഡേറ്റുകൾ പരിശോധിക്കുന്നു
command-using = <bot>{ $bot }</bot> ഉപയോഗിച്ച് <b>{ $command }</b> പ്രവർത്തിപ്പിക്കുന്നു
