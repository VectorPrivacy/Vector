command-text-arg = Správa, ktorá sa zafarbí
command-message-arg = Čo povedať pred ňou
command-rainbow = Pošli správu vo farbách dúhy
command-gradient = Prelínaj správu z jednej farby do druhej
command-gradient-from = Farba, ktorou začína: názov alebo #hex
command-gradient-to = Farba, ktorou končí: názov alebo #hex
command-colour = Pošli správu jednou farbou
command-colour-arg = Jej farba: názov alebo #hex
command-time = Čas, ktorý každý uvidí vo svojom pásme
command-time-arg = Napríklad „friday 8pm“ alebo „in 2 hours“
command-face = Pridaj { $face } do svojej správy
command-coinflip = Hoď mincou: hlava alebo orol
command-coinflip-heads = 🪙 Hod mincou: **Hlava**
command-coinflip-tails = 🪙 Hod mincou: **Orol**
command-translate = Preloží tvoju správu a pred odoslaním ju môžeš upraviť
command-translate-language = Jazyk alebo jeho kód, napríklad „ja“ alebo „German“
command-translate-text = Čo preložiť
command-translate-unknown = /translate: „{ $language }“ nie je jazyk, do ktorého Vector vie prekladať

command-arg-too-long = „{ $name }“ je príliš dlhé (max. 1024 znakov)
command-arg-whole-number = „{ $name }“ musí byť celé číslo
command-arg-number = „{ $name }“ musí byť číslo
command-arg-bool = „{ $name }“ musí byť true alebo false
command-arg-user = „{ $name }“ musí byť používateľ (npub)
command-arg-choice = „{ $name }“ musí byť jedno z: { $choices }
command-arg-colour = „{ $name }“ musí byť názov farby alebo #hex
command-arg-missing = Chýba povinný argument „{ $name }“
command-unclosed-quote = Neuzavreté úvodzovky v /{ $command }
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] Načítava sa { $count } bot…
    [few] Načítavajú sa { $count } boty…
    [many] Načítava sa { $count } bota…
   *[other] Načítava sa { $count } botov…
}
command-finding-bots = Hľadám botov…
command-recent = Naposledy použité
command-checking-updates = Kontrolujem aktualizácie
command-using = Používaš <b>{ $command }</b> s botom <bot>{ $bot }</bot>
