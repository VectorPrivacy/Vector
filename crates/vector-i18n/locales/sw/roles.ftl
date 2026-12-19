### sw: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Orodha ya Majukumu
    .keys = majukumu jukumu orodha mpangilio cheo unda ruhusa roles role list order rank create permissions
roles-section-everyone-permissions = Ruhusa
    .keys = kila mtu jukumu ruhusa piga marufuku ondoa simamia everyone role permissions ban kick manage
roles-section-role-display = Mwonekano
    .keys = jina la jukumu rangi ufikiaji chaneli wigo role name colour color access channel scope
roles-section-role-permissions = Ruhusa
    .keys = jukumu ruhusa piga marufuku ondoa simamia role permissions ban kick manage
roles-section-role-members = Wanachama
    .keys = jukumu wanachama wenye kukabidhi toa role members holders assign give

roles-perm-manage-community = Simamia Jumuiya
    .desc = Kubadilisha jina, aikoni na maelezo ya jumuiya.
roles-perm-manage-channels = Simamia Chaneli
    .desc = Kuunda, kubadilisha jina na kufuta chaneli.
roles-perm-manage-roles = Simamia Majukumu
    .desc = Kuunda na kuhariri majukumu yaliyo chini ya yao, na kuwapa wanachama.
roles-perm-create-invites = Unda Mialiko
    .desc = Kutengeneza viungo vya mwaliko na kualika watu moja kwa moja.
roles-perm-view-audit-log = Tazama Rekodi ya Ukaguzi
    .desc = Kuona rekodi ya hatua za usimamizi na uongozi.
roles-perm-kick = Ondoa Wanachama
    .desc = Kuondoa wanachama walio chini yao. Mwanachama aliyeondolewa anaweza kujiunga tena.
roles-perm-ban = Piga Marufuku Wanachama
    .desc = Kupiga marufuku wanachama walio chini yao, kuwanyamazisha na kuwatenga kabisa.
roles-perm-manage-messages = Simamia Jumbe
    .desc = Kuficha jumbe za wanachama walio chini yao.
roles-perm-pin = Bandika Jumbe
    .desc = Kubandika jumbe kwenye chaneli ili kila mtu aone.
roles-perm-timeout = Zuio la Muda kwa Wanachama
    .desc = Kuwanyamazisha wanachama walio chini yao kwa muda.
roles-perm-manage-nicknames = Simamia Majina ya Utani
    .desc = Kubadilisha majina ya utani ya wanachama walio chini yao.
roles-perm-view-channels = Tazama Chaneli
    .desc = Kuona chaneli na kusoma kinachowekwa ndani yake.
roles-perm-send = Tuma Jumbe
    .desc = Kuchapisha kwenye chaneli.
roles-perm-threads = Tuma kwenye Mijadala
    .desc = Kujibu kwenye mijadala.
roles-perm-attach = Ambatisha Faili
    .desc = Kushiriki picha, video na faili.
roles-perm-react = Ongeza Mwitikio
    .desc = Kuitikia jumbe.
roles-perm-history = Soma Historia ya Jumbe
    .desc = Kusoma kilichochapishwa kabla hawajaweza kuona chaneli.
roles-perm-connect = Unganisha
    .desc = Kujiunga na simu.
roles-perm-speak = Ongea
    .desc = Kuzungumza kwenye simu.
roles-perm-video = Video
    .desc = Kushiriki kamera au skrini yao kwenye simu.
roles-perm-priority = Mzungumzaji wa Kipaumbele
    .desc = Kusikika juu ya wengine wanapozungumza.
roles-perm-mute = Nyamazisha Wanachama
    .desc = Kunyamazisha wanachama walio chini yao kwenye simu.
roles-perm-deafen = Zima Usikilizaji wa Wanachama
    .desc = Kuzima usikilizaji wa wanachama walio chini yao kwenye simu.
roles-perm-move = Hamisha Wanachama
    .desc = Kuwahamisha wanachama walio chini yao kati ya simu.
roles-perm-mention-everyone = Taja @everyone
    .desc = Kumjulisha kila mtu kwa wakati mmoja, na kutaja jukumu lolote.
roles-perm-change-nickname = Badilisha Jina la Utani
    .desc = Kuchagua jina wanalotumia kwenye jumuiya hii.

roles-group-community = Jumuiya
roles-group-moderation = Usimamizi
roles-group-channels = Chaneli
roles-group-voice = Sauti
roles-group-chat = Gumzo

roles-title = Majukumu
roles-loading = Inapakia...
roles-private-channel = chaneli ya faragha
roles-owner = Mmiliki
roles-none = Hakuna majukumu bado. Unda moja ili kuanza kuwapa wanachama ruhusa.
roles-unnamed = Jukumu lisilo na jina
roles-held = { $count ->
    [one] Mwanachama { $count }
   *[other] Wanachama { $count }
}
roles-held-everyone = wanachama wote
roles-upgrade-title = Majukumu mapya yanapatikana
roles-upgrade-text = @everyone, ruhusa za chaneli na sauti, na majukumu unayoweza kufuta. Kila jukumu linahamishwa, na chaneli za faragha zinabaki na wanaoweza kuzisoma.
roles-upgrade = Badilisha
roles-create = Unda Jukumu
roles-lede = Wanachama hupata ruhusa za kila jukumu wanalolishikilia. Jukumu linaweza kusimamia majukumu yaliyo chini yake tu, kwa hiyo mpangilio ni muhimu: buruta ili kupanga.
roles-count = Majukumu: { $count } kati ya { $max }

roles-back = Majukumu Yote
roles-everyone-lede = Kile ambacho kila mwanachama anacho kabla ya jukumu lolote. Jukumu linaweza kuongeza kwake, kamwe kuondoa.
roles-custom-colour = Rangi maalum
roles-preview-unnamed = jukumu jipya
roles-new = Jukumu Jipya
roles-read-only = Jukumu hili liko sawa au juu ya lako, kwa hiyo unaweza kuliona lakini si kulibadilisha.
roles-name = Jina la Jukumu
roles-colour = Rangi ya Jukumu
roles-display-separately = Onyesha wanachama kando
    .desc = Orodhesha wanachama wake chini ya jina la jukumu kwenye orodha ya wanachama.
roles-mentionable = Ruhusu yeyote ataje jukumu hili
    .desc = Vinginevyo ni wanachama wanaoweza kutaja @everyone pekee wanaoliarifu.
roles-access = Ufikiaji
roles-access-every-channel = Kila chaneli
roles-access-only = #{ $channel } pekee
roles-access-hint = Jukumu lililowekwa kwa chaneli ya faragha ni orodha ya ufikiaji ya chaneli hiyo: kulishikilia ndiko kunakomruhusu mtu kusoma hapo. Hili haliwezi kubadilishwa jukumu likishaundwa.
roles-access-scoped = #{ $channel } pekee. Kulishikilia jukumu hili ndiko kunakomruhusu mtu kusoma chaneli hiyo.
roles-access-everywhere = Kila chaneli.
roles-permissions-lede = Unaweza kuwasha ruhusa ulizo nazo wewe mwenyewe pekee.
roles-all-hold = Kila mtu tayari ana jukumu hili.
roles-no-matches = Hakuna zinazolingana.
roles-cancel = Ghairi
roles-adding = Inaongeza...
roles-add = Ongeza
roles-add-count = Ongeza { $count }
roles-nobody = Hakuna mwenye jukumu hili bado.
roles-remove = Ondoa kwenye jukumu
roles-members = Wanachama
roles-add-members = Ongeza Wanachama
roles-delete = Futa Jukumu

roles-new-name = jukumu jipya
roles-this-role = jukumu hili
roles-delete-title = Futa jukumu
roles-delete-text = { $holders ->
    [0] Futa { $name }? Hili haliwezi kutenduliwa.
    [one] Futa { $name }? Mwanachama mwenye jukumu hili anapoteza ruhusa zake. Hili haliwezi kutenduliwa.
   *[other] Futa { $name }? Wanachama { $holders } wenye jukumu hili wanapoteza ruhusa zake. Hili haliwezi kutenduliwa.
}
roles-switch-title = Badilisha kwenda majukumu mapya
roles-switch-text = Huongeza @everyone, ruhusa za chaneli na kufuta jukumu. Kila jukumu linahamishwa. Wanachama wenye Vector ya zamani hubaki na majukumu ya kabla ya mabadiliko na hawataona mabadiliko ya baadaye hadi wasasishe.
roles-switch = Badilisha
roles-name-required = Jukumu linahitaji jina
roles-change-failed = Majukumu hayakuweza kubadilishwa
roles-holders-failed = Haikuweza kubadilisha nani ana jukumu hili
