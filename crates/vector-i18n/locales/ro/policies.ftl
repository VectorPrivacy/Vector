### ro: machine-drafted, awaiting review by native speakers.

policies-relaxed = Relaxat
    .desc = Două potriviri într-un mesaj înainte de a reacționa, cu încredere mai mică.

policies-balanced = Echilibrat
    .desc = O potrivire este suficientă, la încrederea proprie a șablonului.

policies-strict = Strict
    .desc = O potrivire este suficientă, cu încredere mai mare.

policies-sensitivity = Sensibilitate

policies-sensitivity-intro = Sensibilitatea stabilește cât este necesar pentru a declanșa o regulă și cât de sigur este rezultatul.

policies-sensitivity-relaxed = Relaxat: două potriviri într-un mesaj, cu încredere mai mică.

policies-sensitivity-balanced = Echilibrat: o potrivire, la încrederea proprie a șablonului.

policies-sensitivity-strict = Strict: o potrivire, cu încredere mai mare.

policies-not-ready = Această politică nu este încă gata.

policies-no-rules = Adaugă cel puțin o regulă înainte de previzualizare.

policies-no-domains = Una dintre regulile tale nu are domenii.

policies-no-words = Una dintre regulile tale nu are cuvinte.

policies-invalid = Această politică nu este validă.

policies-save-failed = Politica nu a putut fi salvată

policies-builtin = Setările implicite Vector

policies-builtin-running = Urmărește valurile de raiduri · activ

policies-builtin-replaced = Înlocuită de propria ta versiune de mai jos.

policies-inspect = Vezi regulile

policies-active = { $count ->
    [one] { $count } regulă · activă
    [few] { $count } reguli · active
   *[other] { $count } de reguli · active
}

policies-paused = { $count ->
    [one] { $count } regulă · în pauză
    [few] { $count } reguli · în pauză
   *[other] { $count } de reguli · în pauză
}

policies-not-running = Inactivă: { $reason }

policies-not-running-invalid = Inactivă: nevalidă

policies-templates = Pornește de la un șablon

policies-catches = Prinde: { $example }

policies-after-another = doar după ce se declanșează altă regulă

policies-no-channels = Această comunitate nu are canale.

policies-loading-channels = Se încarcă canalele…

policies-words-placeholder = un cuvânt pe linie

policies-spoiler-placeholder = Filtru de spoilere

policies-preview-failed = Nu este gata: { $reason }

policies-preview-head = În ultimele 7 zile, aceasta ar fi marcat { $count ->
    [one] <b>{ $count }</b> membru
    [few] <b>{ $count }</b> membri
   *[other] <b>{ $count }</b> de membri
} și ar fi citat { $cited ->
    [one] <b>{ $cited }</b> mesaj
    [few] <b>{ $cited }</b> mesaje
   *[other] <b>{ $cited }</b> de mesaje
}.

policies-preview-nothing = { $count ->
    [one] Verificat pe { $count } mesaj și nimic nu a declanșat această regulă. De obicei e o veste bună, dar înseamnă și că previzualizarea nu poate spune dacă regula funcționează. Încearcă un cuvânt despre care știi că a fost folosit.
    [few] Verificat pe { $count } mesaje și nimic nu a declanșat această regulă. De obicei e o veste bună, dar înseamnă și că previzualizarea nu poate spune dacă regula funcționează. Încearcă un cuvânt despre care știi că a fost folosit.
   *[other] Verificat pe { $count } de mesaje și nimic nu a declanșat această regulă. De obicei e o veste bună, dar înseamnă și că previzualizarea nu poate spune dacă regula funcționează. Încearcă un cuvânt despre care știi că a fost folosit.
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } msg)
    [few] { $name } ({ $count } msg)
   *[other] { $name } ({ $count } msg)
}

policies-shielded = { $count ->
    [one] { $count } membru de încredere s-a potrivit și el cu această regulă și a fost scutit doar de reputația sa: { $names }. Dacă regula este pentru raideri, ea prinde conversații obișnuite.
    [few] { $count } membri de încredere s-au potrivit și ei cu această regulă și au fost scutiți doar de reputația lor: { $names }. Dacă regula este pentru raideri, ea prinde conversații obișnuite.
   *[other] { $count } de membri de încredere s-au potrivit și ei cu această regulă și au fost scutiți doar de reputația lor: { $names }. Dacă regula este pentru raideri, ea prinde conversații obișnuite.
}

policies-unchecked = Neverificat aici: { $rules }

policies-suspected = { $score } · suspectat

policies-provable = { $score } · dovedibil

policies-checking = Se verifică istoricul real…

policies-preview = Previzualizează pe istoricul real

policies-enable = Activează această politică

policies-preview-first = Previzualizează înainte de activare
