### sw: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Orodha ya Majukumu
    .keys = majukumu jukumu orodha mpangilio cheo tengeneza ruhusa roles role list order rank create permissions
roles-section-everyone-permissions = Ruhusa
    .keys = kila mtu jukumu ruhusa piga marufuku toa simamia everyone role permissions ban kick manage
roles-section-role-display = Mwonekano
    .keys = jina la jukumu rangi ufikiaji chaneli role name colour color access channel scope
roles-section-role-permissions = Ruhusa
    .keys = jukumu ruhusa piga marufuku toa simamia role permissions ban kick manage
roles-section-role-members = Wanachama
    .keys = jukumu wanachama wenye kumpa kutoa role members holders assign give

roles-perm-manage-community = Kusimamia Jumuiya
    .desc = Kubadilisha jina, aikoni na maelezo ya jumuiya.
roles-perm-manage-channels = Kusimamia Chaneli
    .desc = Kufungua chaneli, kuzibadilisha jina na kuzifuta.
roles-perm-manage-roles = Kusimamia Majukumu
    .desc = Kutengeneza na kuhariri majukumu yaliyo chini yao, na kuwapa wanachama.
roles-perm-create-invites = Kualika Watu
    .desc = Kutengeneza viungo vya mwaliko na kualika watu moja kwa moja.
roles-perm-view-audit-log = Kuona Kumbukumbu ya Shughuli
    .desc = Kuona rekodi ya kila hatua ya usimamizi.
roles-perm-kick = Kutoa Wanachama
    .desc = Kuwatoa wanachama walio chini yao. Aliyetolewa anaweza kujiunga tena.
roles-perm-ban = Kupiga Marufuku Wanachama
    .desc = Kuwapiga marufuku wanachama walio chini yao, wasiandike wala kurudi tena.
roles-perm-manage-messages = Kusimamia Jumbe
    .desc = Kuficha jumbe za wanachama walio chini yao.
roles-perm-pin = Kubandika Jumbe
    .desc = Kubandika jumbe kwenye chaneli ili kila mtu azione.
roles-perm-manage-threads = Kusimamia Nyuzi
    .desc = Kufunga machapisho, na kuhariri kichwa na lebo za chapisho lolote.
roles-perm-timeout = Kuwazuia Wanachama kwa Muda
    .desc = Kuwazuia wanachama walio chini yao wasiandike kwa muda.
roles-perm-manage-nicknames = Kusimamia Majina ya Utani
    .desc = Kubadilisha majina ya utani ya wanachama walio chini yao.
roles-perm-view-channels = Kuona Chaneli
    .desc = Kuona chaneli na kusoma yaliyomo.
roles-perm-view-channels-locks = Ikiwa imezimwa, chaneli zinakuwa za faragha: ni majukumu na wanachama ambao chaneli inawaruhusu pekee wanaoweza kuzisoma.
roles-perm-send = Kutuma Jumbe
    .desc = Kuandika kwenye chaneli.
roles-perm-threads = Kutuma Kwenye Nyuzi
    .desc = Kujibu ndani ya nyuzi.
roles-perm-attach = Kuambatisha Faili
    .desc = Kushiriki picha, video na faili.
roles-perm-react = Kuweka Miitikio
    .desc = Kuitikia jumbe.
roles-perm-history = Kusoma Historia ya Jumbe
    .desc = Kusoma yaliyoandikwa kabla hawajaiona chaneli.
roles-perm-connect = Kuingia Kwenye Simu
    .desc = Kujiunga na simu.
roles-perm-speak = Kuongea
    .desc = Kusikika kwenye simu.
roles-perm-video = Video
    .desc = Kushiriki kamera au skrini yao kwenye simu.
roles-perm-priority = Sauti ya Kipaumbele
    .desc = Kupunguza sauti za wengine wanapoongea.
roles-perm-mute = Kuzima Maikrofoni za Wanachama
    .desc = Kuzima maikrofoni za wanachama walio chini yao kwenye simu.
roles-perm-deafen = Kuwazimia Wanachama Sauti
    .desc = Kuwazuia wanachama walio chini yao wasisikie simu.
roles-perm-move = Kuhamisha Wanachama
    .desc = Kuwahamisha wanachama walio chini yao kutoka simu moja hadi nyingine.
roles-perm-mention-everyone = Kutaja @everyone
    .desc = Kumjulisha kila mtu kwa mara moja, na kutaja jukumu lolote.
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
roles-none = Bado hakuna majukumu. Tengeneza moja uanze kuwapa wanachama ruhusa.
roles-unnamed = Jukumu lisilo na jina
roles-held = { $count ->
    [one] Mwanachama { $count }
   *[other] Wanachama { $count }
}
roles-held-everyone = wanachama wote
roles-upgrade-title = Majukumu mapya yamefika
roles-upgrade-text = @everyone, ruhusa za chaneli na sauti, na majukumu unayoweza kuyafuta. Majukumu yote yanahamia, na chaneli za faragha zinabaki na wasomaji wake.
roles-upgrade = Badilisha
roles-create = Tengeneza Jukumu
roles-lede = Mwanachama hupata ruhusa za kila jukumu alilo nalo. Jukumu husimamia yaliyo chini yake tu, kwa hiyo mpangilio ni muhimu: buruta ili upange.
roles-count = { $max ->
    [one] Jukumu { $count } kati ya { $max }
   *[other] Majukumu { $count } kati ya { $max }
}

roles-back = Majukumu Yote
roles-everyone-lede = Alichonacho kila mwanachama kabla ya jukumu lolote. Jukumu huongeza tu, halipunguzi.
roles-custom-colour = Rangi maalum
roles-preview-unnamed = jukumu jipya
roles-new = Jukumu Jipya
roles-read-only = Jukumu hili liko sawa na lako au juu yake, kwa hiyo unaweza kuliona lakini si kulibadilisha.
roles-name = Jina la Jukumu
roles-colour = Rangi ya Jukumu
roles-display-separately = Waonyeshe wanachama kivyao
    .desc = Wanachama wake wataorodheshwa chini ya jina la jukumu.
roles-mentionable = Mtu yeyote anaweza kulitaja jukumu hili
    .desc = Ukiizima, ni wanaoweza kutaja @everyone tu ambao wakilitaja arifa inafika.
roles-access = Nani Anaingia
roles-access-every-channel = Kila chaneli
roles-access-only = #{ $channel } tu
roles-access-hint = Jukumu la chaneli ya faragha ndiyo orodha ya wanaoingia: aliye nalo ndiye anayeweza kusoma humo. Hili haliwezi kubadilishwa jukumu likishatengenezwa.
roles-access-scoped = #{ $channel } tu. Aliye na jukumu hili ndiye anayeweza kusoma chaneli hiyo.
roles-access-everywhere = Kila chaneli.
roles-permissions-lede = Unaweza kuwasha tu ruhusa ulizo nazo wewe mwenyewe.
roles-all-hold = Kila mtu tayari ana jukumu hili.
roles-no-matches = Hakuna kilichopatikana.
roles-cancel = Ghairi
roles-adding = Inaongeza...
roles-add = Ongeza
roles-add-count = Ongeza { $count }
roles-nobody = Bado hakuna mwenye jukumu hili.
roles-remove = Ondoa kwenye jukumu
roles-members = Wanachama
roles-add-members = Ongeza Wanachama
roles-delete = Futa Jukumu

roles-new-name = jukumu jipya
roles-this-role = jukumu hili
roles-delete-title = Futa jukumu
roles-delete-text = { $holders ->
    [0] Ulifute { $name }? Hili haliwezi kutenduliwa.
    [one] Ulifute { $name }? Mwanachama aliye nalo atapoteza ruhusa zake. Hili haliwezi kutenduliwa.
   *[other] Ulifute { $name }? Wanachama { $holders } walio nalo watapoteza ruhusa zake. Hili haliwezi kutenduliwa.
}
roles-switch-title = Hamia majukumu mapya
roles-switch-text = Unapata @everyone, ruhusa za chaneli na uwezo wa kufuta majukumu. Majukumu yote yanahamia. Wanachama wenye Vector ya zamani watabaki na majukumu ya zamani na hawataona mabadiliko hadi wasasishe.
roles-switch = Badilisha
roles-name-required = Jukumu linahitaji jina
roles-change-failed = Majukumu hayakubadilika
roles-holders-failed = Walio na jukumu hili hawakubadilika
