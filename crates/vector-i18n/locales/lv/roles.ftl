### lv: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Lomu saraksts
    .keys = lomas loma saraksts secība izveidot atļaujas

roles-section-everyone-permissions = Atļaujas
    .keys = everyone visi loma atļaujas bloķēt izmest pārvaldīt ban kick

roles-section-role-display = Izskats
    .keys = loma nosaukums krāsa piekļuve kanāls

roles-section-role-permissions = Atļaujas
    .keys = loma atļaujas bloķēt izmest pārvaldīt ban kick

roles-section-role-members = Dalībnieki
    .keys = loma dalībnieki piešķirt pievienot

roles-perm-manage-community = Pārvaldīt kopienu
    .desc = Mainīt kopienas nosaukumu, ikonu un aprakstu.

roles-perm-manage-channels = Pārvaldīt kanālus
    .desc = Veidot, pārdēvēt un dzēst kanālus.

roles-perm-manage-roles = Pārvaldīt lomas
    .desc = Veidot un rediģēt lomas, kas ir zemākas par savējo, un piešķirt tās dalībniekiem.

roles-perm-create-invites = Veidot ielūgumus
    .desc = Veidot ielūguma saites un uzaicināt cilvēkus tieši.

roles-perm-view-audit-log = Skatīt darbību žurnālu
    .desc = Redzēt moderēšanas un pārvaldības darbību vēsturi.

roles-perm-kick = Izmest dalībniekus
    .desc = Izmest no kopienas dalībniekus ar zemāku lomu. Izmestie dalībnieki var pievienoties atkal.

roles-perm-ban = Bloķēt dalībniekus
    .desc = Bloķēt dalībniekus ar zemāku lomu: apklusināt un uz visiem laikiem atņemt piekļuvi.

roles-perm-manage-messages = Pārvaldīt ziņas
    .desc = Paslēpt ziņas, ko rakstījuši dalībnieki ar zemāku lomu.

roles-perm-pin = Piespraust ziņas
    .desc = Piespraust kanālā ziņas, lai tās redzētu visi.

roles-perm-manage-threads = Pārvaldīt pavedienus
    .desc = Aizslēgt ierakstus, rediģēt jebkura ieraksta virsrakstu un birkas.

roles-perm-timeout = Apklusināt dalībniekus uz laiku
    .desc = Uz kādu laiku liegt rakstīt dalībniekiem ar zemāku lomu.

roles-perm-manage-nicknames = Pārvaldīt segvārdus
    .desc = Mainīt segvārdus dalībniekiem ar zemāku lomu.

roles-perm-view-channels = Skatīt kanālus
    .desc = Redzēt kanālus un lasīt, kas tajos rakstīts.
roles-perm-view-channels-locks = Kamēr izslēgts, kanāli kļūst privāti: tos var lasīt tikai lomas un dalībnieki, kam kanāls to atļauj.

roles-perm-send = Sūtīt ziņas
    .desc = Rakstīt kanālos.

roles-perm-threads = Rakstīt pavedienos
    .desc = Atbildēt pavedienos.

roles-perm-attach = Pievienot failus
    .desc = Kopīgot attēlus, video un failus.

roles-perm-react = Pievienot reakcijas
    .desc = Reaģēt uz ziņām.

roles-perm-history = Lasīt ziņu vēsturi
    .desc = Lasīt, kas kanālā rakstīts, pirms tas kļuva redzams.

roles-perm-connect = Pievienoties
    .desc = Pievienoties zvaniem.

roles-perm-speak = Runāt
    .desc = Runāt zvanos.

roles-perm-video = Video
    .desc = Zvanos rādīt savu kameru vai ekrānu.

roles-perm-priority = Prioritārais runātājs
    .desc = Runājot skanēt skaļāk par pārējiem.

roles-perm-mute = Izslēgt dalībniekiem mikrofonu
    .desc = Zvanos izslēgt mikrofonu dalībniekiem ar zemāku lomu.

roles-perm-deafen = Izslēgt dalībniekiem skaņu
    .desc = Zvanos izslēgt skaņu dalībniekiem ar zemāku lomu.

roles-perm-move = Pārvietot dalībniekus
    .desc = Pārvietot dalībniekus ar zemāku lomu no viena zvana uz citu.

roles-perm-mention-everyone = Pieminēt @everyone
    .desc = Paziņot visiem uzreiz un pieminēt jebkuru lomu.

roles-perm-change-nickname = Mainīt segvārdu
    .desc = Izvēlēties, kā saukties šajā kopienā.

roles-group-community = Kopiena

roles-group-moderation = Moderēšana

roles-group-channels = Kanāli

roles-group-voice = Balss

roles-group-chat = Čats

roles-title = Lomas

roles-loading = Ielādē…

roles-private-channel = privāts kanāls

roles-owner = Īpašnieks

roles-none = Lomu vēl nav. Izveido pirmo, lai dalībniekiem varētu piešķirt atļaujas.

roles-unnamed = Loma bez nosaukuma

roles-held = { $count ->
    [zero] { $count } dalībnieku
    [one] { $count } dalībnieks
   *[other] { $count } dalībnieki
}

roles-held-everyone = visi dalībnieki

roles-upgrade-title = Pieejamas jaunās lomas

roles-upgrade-text = @everyone, kanālu un balss atļaujas, kā arī lomas, ko var dzēst. Visas lomas saglabājas, un privātos kanālus joprojām varēs lasīt tie paši cilvēki.

roles-upgrade = Pāriet

roles-create = Izveidot lomu

roles-lede = Dalībnieki saņem visu savu lomu atļaujas. Loma var pārvaldīt tikai zemākas lomas, tāpēc secībai ir nozīme: velc, lai to mainītu.

roles-count = { $max ->
    [zero] { $count } no { $max } lomām
    [one] { $count } no { $max } lomas
   *[other] { $count } no { $max } lomām
}

roles-back = Visas lomas

roles-everyone-lede = Tas, ko drīkst katrs dalībnieks arī bez lomas. Loma var atļaujas pievienot, bet ne atņemt.

roles-custom-colour = Pielāgota krāsa

roles-preview-unnamed = jauna loma

roles-new = Jauna loma

roles-read-only = Šī loma ir tikpat augsta kā tavējā vai augstāka, tāpēc to var skatīt, bet ne mainīt.

roles-name = Lomas nosaukums

roles-colour = Lomas krāsa

roles-display-separately = Rādīt dalībniekus atsevišķi
    .desc = Dalībnieku sarakstā rādīt tos zem lomas nosaukuma.

roles-mentionable = Ļaut ikvienam pieminēt šo lomu
    .desc = Citādi tai paziņot var tikai tie, kas drīkst pieminēt @everyone.

roles-access = Piekļuve

roles-access-every-channel = Visi kanāli

roles-access-only = Tikai #{ $channel }

roles-access-hint = Privātam kanālam piesaistīta loma nosaka, kas tajā var lasīt: piekļuve ir tikai tiem, kam ir šī loma. Pēc lomas izveides to vairs nevar mainīt.

roles-access-scoped = Tikai #{ $channel }. Šo kanālu var lasīt tie, kam ir šī loma.

roles-access-everywhere = Visi kanāli.

roles-permissions-lede = Var ieslēgt tikai tās atļaujas, kas ir arī tev.

roles-all-hold = Šī loma jau ir visiem.

roles-no-matches = Nekas netika atrasts.

roles-cancel = Atcelt

roles-adding = Pievieno…

roles-add = Pievienot

roles-add-count = Pievienot ({ $count })

roles-nobody = Šīs lomas vēl nav nevienam.

roles-remove = Noņemt lomu

roles-members = Dalībnieki

roles-add-members = Pievienot dalībniekus

roles-delete = Dzēst lomu

roles-new-name = jauna loma

roles-this-role = bez nosaukuma

roles-delete-title = Dzēst lomu

roles-delete-text = { $holders ->
    [0] Vai dzēst lomu „{ $name }”? To nevarēs atsaukt.
    [zero] Vai dzēst lomu „{ $name }”? { $holders } dalībnieku, kuriem tā ir, zaudēs tās atļaujas. To nevarēs atsaukt.
    [one] Vai dzēst lomu „{ $name }”? { $holders } dalībnieks, kuram tā ir, zaudēs tās atļaujas. To nevarēs atsaukt.
   *[other] Vai dzēst lomu „{ $name }”? { $holders } dalībnieki, kuriem tā ir, zaudēs tās atļaujas. To nevarēs atsaukt.
}

roles-switch-title = Pāriet uz jaunajām lomām

roles-switch-text = Pievieno @everyone, kanālu atļaujas un lomu dzēšanu. Visas lomas saglabājas. Dalībniekiem ar vecāku Vector versiju paliks līdzšinējās lomas, un vēlākās izmaiņas viņi redzēs tikai pēc atjaunināšanas.

roles-switch = Pāriet

roles-name-required = Lomai vajag nosaukumu

roles-change-failed = Neizdevās mainīt lomas

roles-holders-failed = Neizdevās mainīt, kam ir šī loma
