### hu: machine-drafted, awaiting review by native speakers.

command-text-arg = A színezendő üzenet

command-message-arg = Mit írjunk elé

command-rainbow = Üzenet küldése a szivárvány színeiben

command-gradient = Színátmenetes üzenet küldése

command-gradient-from = A kezdő szín: név vagy #hex

command-gradient-to = A záró szín: név vagy #hex

command-colour = Üzenet küldése egy színnel

command-colour-arg = A színe: név vagy #hex

command-time = Időpont, amelyet mindenki a saját időzónájában lát

command-time-arg = Például „friday 8pm” vagy „in 2 hours”

command-face = Hozzáteszi az üzenetedhez: { $face }

command-coinflip = Pénzfeldobás: fej vagy írás

command-coinflip-heads = 🪙 Pénzfeldobás: **Fej**

command-coinflip-tails = 🪙 Pénzfeldobás: **Írás**
command-translate = Lefordítja az üzenetedet, és küldés előtt még szerkesztheted
command-translate-language = Egy nyelv neve vagy kódja, például „ja” vagy „German”
command-translate-text = A lefordítandó szöveg
command-translate-unknown = /translate: a Vector erre a nyelvre nem tud fordítani: „{ $language }”

command-arg-too-long = „{ $name }”: túl hosszú (legfeljebb 1024 karakter)

command-arg-whole-number = „{ $name }”: egész számot adj meg

command-arg-number = „{ $name }”: számot adj meg

command-arg-bool = „{ $name }”: true vagy false értéket adj meg

command-arg-user = „{ $name }”: felhasználót (npubot) adj meg

command-arg-choice = „{ $name }”: ezek közül válassz: { $choices }

command-arg-colour = „{ $name }”: színnevet vagy #hex kódot adj meg

command-arg-missing = Hiányzik egy kötelező adat: „{ $name }”

command-unclosed-quote = Lezáratlan idézőjel ebben: /{ $command }

command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] { $count } bot betöltése…
   *[other] { $count } bot betöltése…
}

command-finding-bots = Botok keresése…

command-recent = Nemrég használt

command-checking-updates = Frissítések keresése

command-using = Parancs: <b>{ $command }</b> · Bot: <bot>{ $bot }</bot>
