### sw: machine-drafted, awaiting review by native speakers.

routing-standard = Kawaida
routing-in-use = Inatumika
routing-choose = Chagua jinsi Vector inavyounganisha.
routing-missing = Toleo hili halijumuishi { $network }.
routing-direct-note = Huunganisha moja kwa moja na relay na seva.
routing-connected = Imeunganishwa.
routing-bootstrapping-at = Inaanza { $percent }%…
routing-bootstrapping = Inaanza…
routing-failed = Imeshindwa kuanza.
routing-starting = Inaanza…
routing-connected-inside = Imeunganishwa ndani ya I2P pekee.
routing-finding-router = Inatafuta kipanga njia chako…
routing-building-tunnels = Inajenga vichuguu…
routing-not-in-use = Haitumiki.
routing-held-call = Maliza simu ili kubadilisha mitandao.
routing-held-tor = Subiri Tor imalize kuunganisha.
routing-retrying-in = Inajaribu tena baada ya sekunde { $seconds }.
routing-retry-now = Jaribu tena sasa
routing-retry = Jaribu tena
routing-choose-title = Chagua Mtandao
routing-tor-title = Pitisha trafiki kupitia Tor
routing-direct-title = Muunganisho wa Moja kwa Moja
routing-route-through = Pitisha trafiki kupitia { $network }
routing-spoken-connected = { $network } imeunganishwa.
routing-spoken-failed = { $network } imeshindwa kuanza.
routing-spoken-connecting = { $network } inaunganisha.
routing-visit-tor = Tembelea torproject.org
routing-use = Tumia { $network }

routing-tor-external = Tumia Tor Inayoendesha
routing-save = Hifadhi
routing-find = Tafuta
routing-port = Mlango
routing-found-tor-browser = Tor Browser imepatikana kwenye mlango { $port }.
routing-found-tor = Tor imepatikana kwenye mlango { $port }.
routing-no-tor = Tor haijapatikana. Fungua Tor Browser au anzisha tor.
routing-bridges = Tumia Madaraja
routing-multi-circuit = Saketi Nyingi
routing-bridges-none = Hakuna madaraja yaliyosanidiwa.
routing-bridges-count = { $count ->
    [one] Daraja { $count } limesanidiwa
   *[other] Madaraja { $count } yamesanidiwa
}
routing-obfs4-missing = Madaraja ya obfs4 yanahitaji obfs4proxy iliyosakinishwa. Kuhifadhi kutashindwa hadi ipatikane.
routing-bridges-hint = Daraja moja kwa kila mstari. obfs4 inapendekezwa (hupita DPI). Vanilla IP:port fingerprint pia inafanya kazi kwa madaraja ya faragha.
routing-bridges-get = Pata madaraja kwenye bridges.torproject.org.
routing-apply-reconnect = Tumia na Unganisha Upya
routing-circuit-new-tip = Jenga saketi mpya
routing-circuit-new = Mpya
routing-circuits = Saketi
routing-circuit-active = Saketi Inayotumika
routing-circuits-external = Tor hiyo ndiyo inayojenga saketi. Mpya huipa kila seva saketi mpya.
routing-circuits-active = { $count ->
    [one] saketi inayotumika
   *[other] saketi zinazotumika
}
routing-circuits-across = { $hosts ->
    [one] kwenye mwenyeji { $hosts }. Saketi ya kila mmoja iko kwenye taarifa zake.
   *[other] kwenye relay na seva { $hosts }. Saketi ya kila moja iko kwenye taarifa zake.
}
routing-circuit-building = Inajenga saketi…
routing-circuit-failed = Imeshindwa: { $error }
routing-circuit-none = Hakuna saketi inayotumika.
routing-hop-guard = Mlinzi
routing-hop-middle = Kati
routing-hop-exit = Kutoka
routing-hop-onion = Onion
routing-hop-rendezvous = Mkutano
routing-hop-bridge = { $position } · Daraja

routing-connection = Muunganisho
routing-test = Jaribu
routing-router = Kipanga njia
routing-signs-in-as = Huingia kama { $user }.
routing-remove = Ondoa
routing-sam-password = Nenosiri la SAM
routing-username = Jina la mtumiaji
routing-password = Nenosiri
routing-add-sam-password = Ongeza Nenosiri la SAM
routing-address = Anwani
routing-address-account = relay zako
routing-address-shared = seva nyingine
routing-new-address = Anwani Mpya
routing-renew = Fanya Upya
routing-i2p-only = I2P Pekee
routing-stranded = Hakuna relay zako zilizo kwenye I2P.
routing-open-network = Mtandao Huria
routing-only-note = Seva za I2P na anwani za I2P ulizoongeza pekee.
routing-outproxies = Proksi za Kutoka
routing-reset = Weka Upya
routing-move-up = Sogeza juu
routing-move-down = Sogeza chini
routing-stale = Ya mwisho inayojulikana. I2P haijaunganishwa.
routing-on = Imewashwa
routing-off = Imezimwa
routing-name = Jina
routing-add-outproxy = Ongeza Proksi ya Kutoka
routing-outproxies-max = Unaweza kuongeza hadi proksi za kutoka { $count }.
routing-foot = Inafanya kazi na i2pd au Java I2P ikiwa SAM imewashwa.
routing-health-untried = Haijajaribiwa
routing-health-resting = Inapumzika dakika { $minutes }
routing-health-failing = Inashindwa
routing-health-ok = Sawa
routing-health-ok-except = Sawa, isipokuwa mlango { $ports }
routing-health-refuses = Inakataa mlango { $ports }
routing-health-unreached = Haijafikiwa bado

routing-notice-router-unreachable = Kipanga njia cha I2P hakijibu.
routing-notice-sam-refused = Mlango huo si kipanga njia cha I2P.
routing-notice-sam-too-old = Kipanga njia cha I2P ni cha zamani mno kwa Vector.
routing-notice-sam-auth-required = Kipanga njia cha I2P kinaomba nenosiri.
routing-notice-sam-auth-failed = Kipanga njia cha I2P kimekataa nenosiri.
routing-notice-session-failed = Kipanga njia cha I2P hakikuweza kufungua kipindi.
routing-notice-session-lost = Inaunganisha tena na I2P.
routing-notice-tor-failed = Tor haikuweza kuunganisha.
routing-notice-not-starting = { $network } haianzi.
routing-notice-unnamed-not-starting = Mtandao haujaanza.
routing-notice-stranded = I2P Pekee imewashwa na hakuna relay zako zilizo kwenye I2P.
routing-notice-no-outproxy = Hakuna proksi ya kutoka inayofikika kwa sasa.

routing-new-address-toast = Anwani mpya ya I2P inatumika.
routing-port-auto = Otomatiki
routing-i2p-only-ask = Washa I2P Pekee?
routing-i2p-only-ask-text = Hakuna relay zako zilizo kwenye I2P. Washa I2P Pekee hata hivyo?
routing-i2p-only-ask-confirm = Washa
routing-outproxy-remove-ask = Ondoa { $name }?
routing-outproxy-remove-text = Vector huacha kutumia proksi hii ya kutoka.
routing-outproxies-reset-ask = Tumia proksi za kutoka zilizojengewa ndani?
routing-outproxies-reset-own = Proksi zako za kutoka zinaondolewa.
routing-outproxies-reset-order = Mpangilio uliojengewa ndani unarudi.
routing-address-copied = Anwani imenakiliwa
routing-no-router = Hakuna kipanga njia cha I2P kilichojibu kwenye mlango { $port }.
routing-switch-i2p-ask = Badilisha kwenda I2P?
routing-switch-i2p-text = { $reason } Badilisha hata hivyo?
routing-switch = Badilisha
routing-keep-realtime-ask = Weka kipindi chako cha Programu ndogo?
routing-keep-realtime-text = Huunganisha moja kwa moja, nje ya { $network }.
routing-keep-realtime-end = Kimalize ili kuweka kila kitu kwenye { $network }.
routing-keep = Weka
routing-end = Maliza
routing-bridges-add-apply = Ongeza mistari ya madaraja, kisha Tumia.
routing-bridges-add-save = Ongeza mistari ya madaraja, kisha Hifadhi.
routing-bridges-enabling = Inawasha madaraja, inaunganisha upya…
routing-bridges-disabling = Inazima madaraja, inaunganisha upya…
routing-bridges-applying = Inatumia na kuunganisha upya…
routing-bridges-saving = Inahifadhi…
routing-bridges-enabled = Madaraja yamewashwa. Tor imeunganisha upya.
routing-bridges-disabled = Madaraja yamezimwa. Tor imeunganisha upya moja kwa moja.
routing-bridges-on = Madaraja yamewashwa. Tor itaunganisha kupitia hayo.
routing-bridges-off = Madaraja yamezimwa. Tor itaunganisha moja kwa moja.
routing-bridges-saved = Madaraja yamehifadhiwa. Tor itayatumia.
routing-bridges-applied = Madaraja yametumika. Tor imeunganisha upya.
routing-port-range = Weka mlango kutoka 1 hadi 65535.

routing-pref-not-loaded = Mapendeleo ya mtandao hayajapakiwa.
routing-change-before-login = Mtandao unaweza kubadilishwa hapa kabla ya kuingia pekee.
routing-finish-signer = Maliza au ghairi muunganisho wa mtia saini kwanza.
routing-end-call = Maliza simu ili kubadilisha mitandao.
routing-save-failed = Haikuweza kuhifadhi chaguo la mtandao. Linatumika hadi Vector ianze upya.
routing-alias-needs-network = Tumia Tor au I2P kukagua anwani hii.
routing-alias-own-relays = Vector hutafuta hizi kwa relay zako mwenyewe pekee.
routing-tor-before-login = Tor inaweza kubadilishwa hapa kabla ya kuingia pekee.
routing-circuit-timeout = Muda umeisha wakati wa kujenga/kusoma saketi (sekunde 20)
