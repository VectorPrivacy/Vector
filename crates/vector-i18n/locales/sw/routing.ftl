### sw: machine-drafted, awaiting review by native speakers.

routing-standard = Kawaida
routing-in-use = Inatumika
routing-choose = Chagua jinsi Vector inavyounganisha.
routing-missing = Toleo hili la Vector halina { $network }.
routing-direct-note = Huunganisha moja kwa moja na relay na seva.
routing-connected = Imeunganishwa.
routing-bootstrapping-at = Inaandaa { $percent }%…
routing-bootstrapping = Inaandaa…
routing-failed = Haikuanza.
routing-starting = Inaanza…
routing-connected-inside = Imeunganishwa ndani ya I2P tu.
routing-finding-router = Inatafuta kipanga njia chako…
routing-building-tunnels = Inajenga vichuguu…
routing-not-in-use = Haitumiki.
routing-held-call = Kata simu kwanza ili ubadilishe mtandao.
routing-held-tor = Subiri Tor imalize kuunganisha.
routing-retrying-in = Itajaribu tena baada ya sekunde { $seconds }.
routing-retry-now = Jaribu tena sasa
routing-retry = Jaribu tena
routing-choose-title = Chagua Mtandao
routing-tor-title = Pitia Tor
routing-direct-title = Muunganisho wa Moja kwa Moja
routing-route-through = Pitia { $network }
routing-spoken-connected = { $network } imeunganishwa.
routing-spoken-failed = { $network } haikuanza.
routing-spoken-connecting = { $network } inaunganisha.
routing-visit-tor = Tembelea torproject.org
routing-use = Tumia { $network }

routing-tor-external = Tumia Tor Inayoendelea
routing-save = Hifadhi
routing-find = Tafuta
routing-port = Mlango
routing-found-tor-browser = Tor Browser imepatikana kwenye mlango { $port }.
routing-found-tor = Tor imepatikana kwenye mlango { $port }.
routing-no-tor = Tor haipo. Fungua Tor Browser au uanzishe tor.
routing-bridges = Tumia Madaraja
routing-multi-circuit = Njia Nyingi
routing-bridges-none = Hujaweka madaraja.
routing-bridges-count = { $count ->
    [one] Daraja { $count } limewekwa
   *[other] Madaraja { $count } yamewekwa
}
routing-obfs4-missing = Madaraja ya obfs4 yanahitaji obfs4proxy. Bila hiyo hayatahifadhiwa.
routing-bridges-hint = Daraja moja kwa kila mstari. Tunapendekeza obfs4 (hupita ukaguzi wa mtandao). IP:port fingerprint ya kawaida inafaa pia kwa madaraja binafsi.
routing-bridges-get = Pata madaraja kwenye bridges.torproject.org.
routing-apply-reconnect = Tumia na Uunganishe Upya
routing-circuit-new-tip = Jenga njia mpya
routing-circuit-new = Mpya
routing-circuits = Njia
routing-circuit-active = Njia Inayotumika
routing-circuits-external = Tor hiyo ndiyo hujenga njia. Mpya huipa kila seva njia mpya.
routing-circuits-active = { $count ->
    [one] njia inatumika
   *[other] njia zinatumika
}
routing-circuits-across = { $hosts ->
    [one] kwa seva { $hosts }. Njia ya kila moja iko kwenye maelezo yake.
   *[other] kwa relay na seva { $hosts }. Njia ya kila moja iko kwenye maelezo yake.
}
routing-circuit-building = Inajenga njia…
routing-circuit-failed = Imeshindwa: { $error }
routing-circuit-none = Hakuna njia inayotumika.
routing-hop-guard = Ya kuingilia
routing-hop-middle = Ya kati
routing-hop-exit = Ya kutokea
routing-hop-onion = Onion
routing-hop-rendezvous = Ya kukutania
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
routing-i2p-only = I2P Tu
routing-stranded = Hakuna relay yako iliyo kwenye I2P.
routing-open-network = Mtandao Wazi
routing-only-note = Ni seva za I2P na anwani za I2P ulizoongeza tu.
routing-outproxies = outproxy
routing-reset = Rudisha
routing-move-up = Sogeza juu
routing-move-down = Sogeza chini
routing-stale = Ya mwisho iliyojulikana. I2P haijaunganishwa.
routing-on = Imewashwa
routing-off = Imezimwa
routing-name = Jina
routing-add-outproxy = Ongeza outproxy
routing-outproxies-max = Mwisho outproxy { $count }.
routing-foot = Hufanya kazi na i2pd au Java I2P yenye SAM iliyowashwa.
routing-health-untried = Haijajaribiwa
routing-health-resting = Imepumzishwa dk { $minutes }
routing-health-failing = Inashindwa
routing-health-ok = Sawa
routing-health-ok-except = Sawa, isipokuwa mlango { $ports }
routing-health-refuses = Inakataa mlango { $ports }
routing-health-unreached = Bado haijafikiwa

routing-notice-router-unreachable = Kipanga njia cha I2P hakijibu.
routing-notice-sam-refused = Mlango huo si wa kipanga njia cha I2P.
routing-notice-sam-too-old = Kipanga njia cha I2P ni cha zamani mno kwa Vector.
routing-notice-sam-auth-required = Kipanga njia cha I2P kinaomba nenosiri.
routing-notice-sam-auth-failed = Kipanga njia cha I2P kimekataa nenosiri.
routing-notice-session-failed = Kipanga njia cha I2P hakikufungua kipindi.
routing-notice-session-lost = Inaunganisha tena na I2P.
routing-notice-tor-failed = Tor haikuunganishwa.
routing-notice-not-starting = { $network } haianzi.
routing-notice-unnamed-not-starting = Mtandao hauanzi.
routing-notice-stranded = "I2P Tu" imewashwa na hakuna relay yako iliyo kwenye I2P.
routing-notice-no-outproxy = Hakuna outproxy inayopatikana kwa sasa.

routing-new-address-toast = Anwani mpya ya I2P inatumika.
routing-port-auto = Yenyewe
routing-i2p-only-ask = Uwashe I2P Tu?
routing-i2p-only-ask-text = Hakuna relay yako iliyo kwenye I2P. Uwashe I2P Tu hata hivyo?
routing-i2p-only-ask-confirm = Washa
routing-outproxy-remove-ask = Uiondoe { $name }?
routing-outproxy-remove-text = Vector itaacha kutumia outproxy hii.
routing-outproxies-reset-ask = Utumie outproxy za Vector?
routing-outproxies-reset-own = Outproxy zako zitaondolewa.
routing-outproxies-reset-order = Mpangilio wa mwanzo utarudi.
routing-address-copied = Anwani imenakiliwa
routing-no-router = Hakuna kipanga njia cha I2P kilichojibu kwenye mlango { $port }.
routing-switch-i2p-ask = Uhamie I2P?
routing-switch-i2p-text = { $reason } Uhamie hata hivyo?
routing-switch = Badilisha
routing-keep-realtime-ask = Uendelee na Programu Ndogo iliyo wazi?
routing-keep-realtime-text = Huunganisha moja kwa moja, nje ya { $network }.
routing-keep-realtime-end = Ifunge ili kila kitu kibaki ndani ya { $network }.
routing-keep = Endelea
routing-end = Funga
routing-bridges-add-apply = Weka mistari ya madaraja, kisha ubonyeze Tumia.
routing-bridges-add-save = Weka mistari ya madaraja, kisha ubonyeze Hifadhi.
routing-bridges-enabling = Inawasha madaraja, inaunganisha upya…
routing-bridges-disabling = Inazima madaraja, inaunganisha upya…
routing-bridges-applying = Inatumia na kuunganisha upya…
routing-bridges-saving = Inahifadhi…
routing-bridges-enabled = Madaraja yamewashwa. Tor imeunganisha upya.
routing-bridges-disabled = Madaraja yamezimwa. Tor imeunganisha upya moja kwa moja.
routing-bridges-on = Madaraja yamewashwa. Tor itapitia humo.
routing-bridges-off = Madaraja yamezimwa. Tor itaunganisha moja kwa moja.
routing-bridges-saved = Madaraja yamehifadhiwa. Tor itayatumia.
routing-bridges-applied = Madaraja yanatumika. Tor imeunganisha upya.
routing-port-range = Andika mlango kati ya 1 na 65535.

routing-pref-not-loaded = Mipangilio ya mtandao haijapakia.
routing-change-before-login = Hapa mtandao unaweza kubadilishwa kabla ya kuingia tu.
routing-finish-signer = Maliza au ghairi kwanza kuunganisha programu ya kutia saini.
routing-end-call = Kata simu kwanza ili ubadilishe mtandao.
routing-save-failed = Chaguo la mtandao halijahifadhiwa. Litatumika hadi Vector ianze upya.
routing-alias-needs-network = Tumia Tor au I2P ili ukague anwani hii.
routing-alias-own-relays = Vector hutafuta hizi kwa relay zako tu.
routing-tor-before-login = Hapa Tor inaweza kubadilishwa kabla ya kuingia tu.
routing-circuit-timeout = Kujenga au kusoma njia kumechelewa (sekunde 20)
