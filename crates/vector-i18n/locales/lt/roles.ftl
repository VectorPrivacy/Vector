### lt: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Rolių sąrašas
    .keys = rolės rolė sąrašas tvarka eilė kurti leidimai roles

roles-section-everyone-permissions = Leidimai
    .keys = everyone visi rolė leidimai blokuoti išmesti tvarkyti

roles-section-role-display = Išvaizda
    .keys = rolė pavadinimas spalva prieiga kanalas apimtis

roles-section-role-permissions = Leidimai
    .keys = rolė leidimai blokuoti išmesti tvarkyti

roles-section-role-members = Nariai
    .keys = rolė nariai turi priskirti suteikti

roles-perm-manage-community = Tvarkyti bendruomenę
    .desc = Keisti bendruomenės pavadinimą, piktogramą ir aprašymą.

roles-perm-manage-channels = Tvarkyti kanalus
    .desc = Kurti, pervadinti ir trinti kanalus.

roles-perm-manage-roles = Tvarkyti roles
    .desc = Kurti ir redaguoti žemesnes už savąją roles bei suteikti jas nariams.

roles-perm-create-invites = Kurti kvietimus
    .desc = Kurti kvietimo nuorodas ir kviesti žmones tiesiogiai.

roles-perm-view-audit-log = Peržiūrėti veiksmų žurnalą
    .desc = Matyti moderavimo ir tvarkymo veiksmų įrašus.

roles-perm-kick = Išmesti narius
    .desc = Pašalinti žemesnes roles turinčius narius. Išmestas narys gali prisijungti iš naujo.

roles-perm-ban = Blokuoti narius
    .desc = Blokuoti žemesnes roles turinčius narius: jie nebegali rašyti ir visam laikui praranda prieigą.

roles-perm-manage-messages = Tvarkyti žinutes
    .desc = Slėpti žemesnes roles turinčių narių žinutes.

roles-perm-pin = Prisegti žinutes
    .desc = Prisegti žinutes kanale, kad jas matytų visi.

roles-perm-manage-threads = Tvarkyti gijas
    .desc = Užrakinti įrašus, keisti bet kurio įrašo pavadinimą ir žymas.

roles-perm-timeout = Laikinai nutildyti narius
    .desc = Kuriam laikui nutildyti žemesnes roles turinčius narius.

roles-perm-manage-nicknames = Tvarkyti slapyvardžius
    .desc = Keisti žemesnes roles turinčių narių slapyvardžius.

roles-perm-view-channels = Matyti kanalus
    .desc = Matyti kanalus ir skaityti, kas juose rašoma.
roles-perm-view-channels-locks = Kol išjungta, kanalai tampa privatūs: juos gali skaityti tik rolės ir nariai, kuriems leidžia kanalas.

roles-perm-send = Siųsti žinutes
    .desc = Rašyti kanaluose.

roles-perm-threads = Rašyti gijose
    .desc = Atsakyti gijose.

roles-perm-attach = Prisegti failus
    .desc = Siųsti nuotraukas, vaizdo įrašus ir failus.

roles-perm-react = Pridėti reakcijas
    .desc = Reaguoti į žinutes.

roles-perm-history = Skaityti žinučių istoriją
    .desc = Skaityti, kas kanale parašyta iki gaunant prieigą prie jo.

roles-perm-connect = Prisijungti
    .desc = Prisijungti prie skambučių.

roles-perm-speak = Kalbėti
    .desc = Kalbėti skambučiuose.

roles-perm-video = Vaizdas
    .desc = Skambučiuose įjungti kamerą arba bendrinti ekraną.

roles-perm-priority = Kalbėti pirmumo teise
    .desc = Kalbant kiti girdimi tyliau.

roles-perm-mute = Išjungti narių mikrofonus
    .desc = Skambučiuose išjungti mikrofoną žemesnes roles turintiems nariams.

roles-perm-deafen = Išjungti nariams garsą
    .desc = Skambučiuose išjungti garsą žemesnes roles turintiems nariams.

roles-perm-move = Perkelti narius
    .desc = Perkelti žemesnes roles turinčius narius iš vieno skambučio į kitą.

roles-perm-mention-everyone = Minėti @everyone
    .desc = Pranešti visiems iš karto ir minėti bet kurią rolę.

roles-perm-change-nickname = Keisti slapyvardį
    .desc = Pasirinkti, kaip vadintis šioje bendruomenėje.

roles-group-community = Bendruomenė

roles-group-moderation = Moderavimas

roles-group-channels = Kanalai

roles-group-voice = Balsas

roles-group-chat = Pokalbiai

roles-title = Rolės

roles-loading = Įkeliama…

roles-private-channel = privatus kanalas

roles-owner = Savininkas

roles-none = Rolių dar nėra. Sukurk pirmąją ir per ją suteik nariams leidimus.

roles-unnamed = Rolė be pavadinimo

roles-held = { $count ->
    [one] { $count } narys
    [few] { $count } nariai
    [many] { $count } nario
   *[other] { $count } narių
}

roles-held-everyone = visi nariai

roles-upgrade-title = Atsirado naujos rolės

roles-upgrade-text = Atsirado @everyone, kanalų ir balso leidimai, o roles dabar galima ištrinti. Visos esamos rolės išliks, o privačius kanalus skaitys tie patys žmonės.

roles-upgrade = Pereiti

roles-create = Kurti rolę

roles-lede = Narys gauna visų turimų rolių leidimus. Rolė gali tvarkyti tik žemesnes už save, todėl svarbi jų eilės tvarka: keisk ją tempdami.

roles-count = { $max ->
    [one] { $count } iš { $max } rolės
    [few] { $count } iš { $max } rolių
    [many] { $count } iš { $max } rolės
   *[other] { $count } iš { $max } rolių
}

roles-back = Visos rolės

roles-everyone-lede = Leidimai, kuriuos turi kiekvienas narys, dar be jokios rolės. Rolė gali jų pridėti, bet ne atimti.

roles-custom-colour = Sava spalva

roles-preview-unnamed = nauja rolė

roles-new = Nauja rolė

roles-read-only = Ši rolė lygi tavajai arba aukštesnė, todėl gali ją peržiūrėti, bet ne keisti.

roles-name = Rolės pavadinimas

roles-colour = Rolės spalva

roles-display-separately = Rodyti narius atskirai
    .desc = Narių sąraše šios rolės nariai rodomi po jos pavadinimu.

roles-mentionable = Leisti visiems minėti šią rolę
    .desc = Kitu atveju pranešimą jai išsiųs tik nariai, galintys minėti @everyone.

roles-access = Prieiga

roles-access-every-channel = Visi kanalai

roles-access-only = Tik #{ $channel }

roles-access-hint = Privačiam kanalui skirta rolė ir yra jo prieigos sąrašas: kanalą gali skaityti tik ją turintys nariai. Sukūrus rolę, to pakeisti nebegalima.

roles-access-scoped = Tik #{ $channel }. Šį kanalą gali skaityti ją turintys nariai.

roles-access-everywhere = Visi kanalai.

roles-permissions-lede = Įjungti gali tik tuos leidimus, kuriuos turi ir tu.

roles-all-hold = Šią rolę jau turi visi.

roles-no-matches = Nieko nerasta.

roles-cancel = Atšaukti

roles-adding = Pridedama…

roles-add = Pridėti

roles-add-count = Pridėti ({ $count })

roles-nobody = Šios rolės dar niekas neturi.

roles-remove = Atimti rolę

roles-members = Nariai

roles-add-members = Pridėti narių

roles-delete = Ištrinti rolę

roles-new-name = nauja rolė

roles-this-role = be pavadinimo

roles-delete-title = Ištrinti rolę

roles-delete-text = { $holders ->
    [0] Ištrinti rolę „{ $name }“? Šio veiksmo atšaukti nebegalėsi.
    [one] Ištrinti rolę „{ $name }“? Jos leidimų neteks { $holders } narys. Šio veiksmo atšaukti nebegalėsi.
    [few] Ištrinti rolę „{ $name }“? Jos leidimų neteks { $holders } nariai. Šio veiksmo atšaukti nebegalėsi.
    [many] Ištrinti rolę „{ $name }“? Jos leidimų neteks { $holders } nario. Šio veiksmo atšaukti nebegalėsi.
   *[other] Ištrinti rolę „{ $name }“? Jos leidimų neteks { $holders } narių. Šio veiksmo atšaukti nebegalėsi.
}

roles-switch-title = Pereiti prie naujų rolių

roles-switch-text = Atsiras @everyone, kanalų leidimai ir galimybė ištrinti roles. Visos esamos rolės išliks. Nariai, naudojantys senesnę Vector versiją, matys roles, kurios buvo iki perėjimo, o vėlesnius pakeitimus – tik atnaujinę programėlę.

roles-switch = Pereiti

roles-name-required = Rolei reikia pavadinimo

roles-change-failed = Nepavyko pakeisti rolių

roles-holders-failed = Nepavyko pakeisti, kas turi šią rolę
