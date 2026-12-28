### et: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Rollide loend
    .keys = rollid roll loend järjekord tase loo loomine õigused roles

roles-section-everyone-permissions = Õigused
    .keys = kõik everyone roll õigused bänn bänni väljaviskamine haldamine

roles-section-role-display = Välimus
    .keys = roll nimi värv ligipääs juurdepääs kanal ulatus

roles-section-role-permissions = Õigused
    .keys = roll õigused bänn bänni väljaviskamine haldamine

roles-section-role-members = Liikmed
    .keys = roll liikmed omanikud määra anna lisa

roles-perm-manage-community = Halda kogukonda
    .desc = Lubab muuta kogukonna nime, ikooni ja kirjeldust.

roles-perm-manage-channels = Halda kanaleid
    .desc = Lubab kanaleid luua, ümber nimetada ja kustutada.

roles-perm-manage-roles = Halda rolle
    .desc = Lubab luua ja muuta endast allpool olevaid rolle ning anda neid liikmetele.

roles-perm-create-invites = Loo kutseid
    .desc = Lubab luua kutselinke ja inimesi otse kutsuda.

roles-perm-view-audit-log = Vaata tegevuslogi
    .desc = Lubab näha, mida on modereerimisel ja haldamisel tehtud.

roles-perm-kick = Viska liikmeid välja
    .desc = Lubab eemaldada endast allpool olevaid liikmeid. Väljavisatud liige võib uuesti liituda.

roles-perm-ban = Bänni liikmeid
    .desc = Lubab bännida endast allpool olevaid liikmeid: nad ei saa enam kirjutada ja kaotavad ligipääsu jäädavalt.

roles-perm-manage-messages = Halda sõnumeid
    .desc = Lubab peita endast allpool olevate liikmete sõnumeid.

roles-perm-pin = Kinnita sõnumeid
    .desc = Lubab kinnitada kanalis sõnumeid, et kõik neid näeksid.

roles-perm-manage-threads = Halda lõimi
    .desc = Lubab postitusi lukustada ning muuta kõigi postituste pealkirju ja silte.

roles-perm-timeout = Vaigista liikmeid ajutiselt
    .desc = Lubab endast allpool olevaid liikmeid mõneks ajaks vaigistada.

roles-perm-manage-nicknames = Halda hüüdnimesid
    .desc = Lubab muuta endast allpool olevate liikmete hüüdnimesid.

roles-perm-view-channels = Vaata kanaleid
    .desc = Lubab näha kanaleid ja lugeda, mida sinna postitatakse.
roles-perm-view-channels-locks = Väljalülitatuna muutuvad kanalid privaatseks: neid saavad lugeda ainult rollid ja liikmed, keda kanal lubab.

roles-perm-send = Saada sõnumeid
    .desc = Lubab kanalitesse postitada.

roles-perm-threads = Kirjuta lõimedes
    .desc = Lubab lõimedes vastata.

roles-perm-attach = Lisa manuseid
    .desc = Lubab jagada pilte, videoid ja faile.

roles-perm-react = Lisa reaktsioone
    .desc = Lubab sõnumitele reageerida.

roles-perm-history = Loe sõnumite ajalugu
    .desc = Lubab lugeda ka seda, mis postitati enne, kui kanal nähtavaks sai.

roles-perm-connect = Ühendu
    .desc = Lubab kõnedega liituda.

roles-perm-speak = Räägi
    .desc = Lubab kõnedes rääkida.

roles-perm-video = Video
    .desc = Lubab kõnedes näidata kaamerapilti või jagada ekraani.

roles-perm-priority = Räägi eelisõigusega
    .desc = Kui see liige räägib, on teda teistest paremini kuulda.

roles-perm-mute = Vaigista liikmeid
    .desc = Lubab kõnedes endast allpool olevaid liikmeid vaigistada.

roles-perm-deafen = Lülita liikmetel heli välja
    .desc = Lubab kõnedes endast allpool olevatel liikmetel heli välja lülitada.

roles-perm-move = Tõsta liikmeid ümber
    .desc = Lubab endast allpool olevaid liikmeid ühest kõnest teise tõsta.

roles-perm-mention-everyone = Maini @everyone
    .desc = Lubab teavitada kõiki korraga ja mainida mis tahes rolli.

roles-perm-change-nickname = Muuda hüüdnime
    .desc = Lubab valida, mis nime all selles kogukonnas esineda.

roles-group-community = Kogukond

roles-group-moderation = Modereerimine

roles-group-channels = Kanalid

roles-group-voice = Hääl

roles-group-chat = Vestlus

roles-title = Rollid

roles-loading = Laadimine...

roles-private-channel = privaatne kanal

roles-owner = Omanik

roles-none = Rolle veel pole. Loo esimene, et liikmetele õigusi anda.

roles-unnamed = Nimetu roll

roles-held = { $count ->
    [one] { $count } liige
   *[other] { $count } liiget
}

roles-held-everyone = kõik liikmed

roles-upgrade-title = Saadaval on uued rollid

roles-upgrade-text = @everyone, kanalite ja häälkanalite õigused ning rollid, mida saab kustutada. Kõik rollid jäävad alles ja privaatseid kanaleid näevad samad inimesed mis enne.

roles-upgrade = Võta kasutusele

roles-create = Loo roll

roles-lede = Liikmel on kõigi oma rollide õigused. Roll saab hallata ainult endast allpool olevaid rolle, seega on järjekord tähtis: muuda seda lohistades.

roles-count = { $count }/{ $max } rolli

roles-back = Kõik rollid

roles-everyone-lede = Need õigused on igal liikmel ka ilma ühegi rollita. Roll saab õigusi lisada, aga mitte ära võtta.

roles-custom-colour = Oma värv

roles-preview-unnamed = uus roll

roles-new = Uus roll

roles-read-only = See roll on sinu omaga samal tasemel või sellest kõrgemal, seega saad seda vaadata, aga mitte muuta.

roles-name = Rolli nimi

roles-colour = Rolli värv

roles-display-separately = Näita liikmeid eraldi
    .desc = Liikmete loendis on selle rolli liikmed rolli nime all.

roles-mentionable = Luba kõigil seda rolli mainida
    .desc = Muidu saavad rolli teavitada ainult need liikmed, kes tohivad mainida @everyone.

roles-access = Ligipääs

roles-access-every-channel = Kõik kanalid

roles-access-only = Ainult #{ $channel }

roles-access-hint = Privaatse kanaliga seotud roll määrab, kes sellele kanalile ligi pääseb: seal saab lugeda ainult see, kellel on see roll. Pärast rolli loomist ei saa seda enam muuta.

roles-access-scoped = Ainult #{ $channel }. Seda kanalit saab lugeda ainult see, kellel on see roll.

roles-access-everywhere = Kõik kanalid.

roles-permissions-lede = Sisse saad lülitada ainult neid õigusi, mis sul endal on.

roles-all-hold = See roll on juba kõigil.

roles-no-matches = Vasteid pole.

roles-cancel = Loobu

roles-adding = Lisamine...

roles-add = Lisa

roles-add-count = Lisa { $count }

roles-nobody = Seda rolli pole veel kellelgi.

roles-remove = Võta roll ära

roles-members = Liikmed

roles-add-members = Lisa liikmeid

roles-delete = Kustuta roll

roles-new-name = uus roll

roles-this-role = see roll

roles-delete-title = Kustuta roll

roles-delete-text = { $holders ->
    [0] Kas kustutada { $name }? Seda ei saa tagasi võtta.
    [one] Kas kustutada { $name }? Liige, kellel see roll on, kaotab selle õigused. Seda ei saa tagasi võtta.
   *[other] Kas kustutada { $name }? { $holders } liiget, kellel see roll on, kaotavad selle õigused. Seda ei saa tagasi võtta.
}

roles-switch-title = Uute rollide kasutuselevõtt

roles-switch-text = Lisanduvad @everyone, kanalite õigused ja rollide kustutamine. Kõik rollid jäävad alles. Vanema Vectoriga liikmetel jäävad kehtima senised rollid ja hilisemaid muudatusi näevad nad alles siis, kui on rakendust uuendanud.

roles-switch = Võta kasutusele

roles-name-required = Rollil peab olema nimi

roles-change-failed = Rolle ei õnnestunud muuta

roles-holders-failed = Rolli liikmeid ei õnnestunud muuta
