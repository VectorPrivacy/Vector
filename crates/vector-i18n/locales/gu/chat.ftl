### gu: machine-drafted, awaiting review by native speakers.
day-today = આજે
day-yesterday = ગઈકાલે
typing-dm = ટાઇપ કરે છે...
typing-group = { $count ->
    [1] { $first } ટાઇપ કરે છે...
    [2] { $first } અને { $second } ટાઇપ કરે છે...
    [3] { $first }, { $second } અને { $third } ટાઇપ કરે છે...
   *[other] ઘણા લોકો ટાઇપ કરે છે...
}
typing-strip = { $count ->
    [1] <b>{ $first }</b> ટાઇપ કરે છે
    [2] <b>{ $first }</b> અને <b>{ $second }</b> ટાઇપ કરે છે
    [3] <b>{ $first }</b>, <b>{ $second }</b> અને <b>{ $third }</b> ટાઇપ કરે છે
   *[other] ઘણા લોકો ટાઇપ કરે છે
}
hidden-blocked = બ્લૉક કરેલો સંદેશ
hidden-unauthorized = અનધિકૃત પોસ્ટ કરનાર
hidden-no-send = જ્યાં મોકલી ન શકે ત્યાં પોસ્ટ કર્યું
hidden-timed-out = ટાઇમઆઉટ વખતે મોકલેલો
hidden-blocked-run = { $count ->
    [one] { $count } બ્લૉક કરેલો સંદેશ
   *[other] { $count } બ્લૉક કરેલા સંદેશા
}
hidden-hide = { $what } · છુપાવો
system-left = <b>{ $name }</b> બહાર ગયા
system-joined = <b>{ $name }</b> જોડાયા
system-joined-via = <b>{ $name }</b> આ લિંકથી જોડાયા: { $link }
system-removed = <b>{ $name }</b> દૂર કરાયા
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> દ્વારા વૉલપેપર બદલાયું
   *[other] <b>{ $name }</b> દ્વારા વૉલપેપર { $count } વાર બદલાયું
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> દ્વારા વૉલપેપર દૂર કરાયું
   *[other] <b>{ $name }</b> દ્વારા વૉલપેપર { $count } વાર દૂર કરાયું
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> દ્વારા પિન બદલાયા
   *[other] <b>{ $name }</b> દ્વારા પિન { $count } વાર બદલાયા
}
system-timer-set = <b>{ $name }</b> દ્વારા સેલ્ફ-ડિસ્ટ્રક્ટ ટાઇમર ગોઠવાયું: { $duration }
system-timer-off = <b>{ $name }</b> દ્વારા સેલ્ફ-ડિસ્ટ્રક્ટ ટાઇમર બંધ કરાયું
system-via-tip = આમંત્રણ લિંક બનાવનાર: { $name }
compose-lock-blocked = સંદેશા મોકલવા અનબ્લૉક કરો
compose-lock-dissolved = આ કમ્યુનિટી વિખેરાઈ ગઈ છે.
compose-lock-no-permission = તમે આ ચેનલમાં સંદેશા મોકલી શકતા નથી
compose-lock-key-pending = અહીં પોસ્ટ કરવાની તમારી કી આવી રહી છે
compose-lock-timed-out = તમને { $until } સુધી ટાઇમઆઉટ છે
chat-end-blocked = બ્લૉક: તમને તેમના નવા સંદેશા નહીં મળે
chat-end-dissolved = માલિકે આ કમ્યુનિટી વિખેરી નાખી.
chat-end-dissolved-named = માલિકે આ કમ્યુનિટી વિખેરી નાખી: { $name }
wallpaper-remove-title = વૉલપેપર દૂર કરવું છે?
wallpaper-remove-text = આનાથી વૉલપેપર દૂર થઈ ડિફૉલ્ટ થીમ પાછી આવશે. આ ફેરફાર તમારા સંપર્ક અને તમારાં બીજાં ડિવાઇસ સાથે સિંક થાય છે.
wallpaper-uploading = અપલોડ થાય છે…
wallpaper-uploading-percent = અપલોડ થાય છે… { $percent }%
block-user-title = વપરાશકર્તાને બ્લૉક કરો
block-user-text = શું તમે ખરેખર આ વપરાશકર્તાને બ્લૉક કરવા માંગો છો? તમને તેમના તરફથી DM મળશે નહીં.
chat-notify-failed = નોટિફિકેશન સેટિંગ્સ
chat-mute-failed = મ્યૂટ
unread-jump-syncing = સિંક થાય છે…
unread-jump-syncing-percent = સિંક થાય છે… { $percent }%
unread-jump-unreachable = પહેલા ન વાંચેલા સંદેશ સુધી પહોંચી ન શકાયું.
emoji-unavailable-title = ઇમોજી ઉપલબ્ધ નથી
emoji-unavailable-text = આ ઇમોજી લોડ ન થઈ શક્યું (હોસ્ટ ઑફલાઇન હોઈ શકે, અથવા ફાઇલ દૂર કરાઈ હશે).
emoji-unavailable-why = આ ઇમોજી લોડ ન થઈ શક્યું ({ $why }).
block-user-done = વપરાશકર્તા બ્લૉક થયા
unblock-user-done = વપરાશકર્તા અનબ્લૉક થયા
unblock-user-title = વપરાશકર્તાને અનબ્લૉક કરો
unblock-user-text = શું તમે ખરેખર આ વ્યક્તિ અનબ્લૉક કરવા માંગો છો: { $name }?
request-accept-failed = સ્વીકારી ન શકાયું
wallpaper-remove-failed = વૉલપેપર દૂર ન થયું
wallpaper-processing = છબી પર પ્રક્રિયા થાય છે...
wallpaper-bad-image = તે છબી વાપરી ન શકાઈ
wallpaper-edit-mode = એડિટ મોડ ચાલુ છે.
wallpaper-static-title = ફક્ત સ્થિર વૉલપેપર
wallpaper-static-text = Vector વૉલપેપર ઍનિમેટ થતાં નથી. તેને બદલે અમે તમારી છબીની પહેલી ફ્રેમ લીધી છે.
wallpaper-hidden-title = પૃષ્ઠભૂમિ વૉલપેપર
wallpaper-hidden-text = તમારું વૉલપેપર ગોઠવાઈ ગયું છે. તે જોવું હોય તો <b>સેટિંગ્સ → ડિસ્પ્લે → પૃષ્ઠભૂમિ વૉલપેપર</b> ચાલુ કરો.
wallpaper-not-sent = વૉલપેપર મોકલાયું નથી
chat-notes = નોંધો
chat-notes-subtitle = પોતાને માટે એન્ક્રિપ્ટેડ નોંધો
chat-call = કૉલ
chat-options = ચૅટ વિકલ્પો
chat-menu-self-destruct = સેલ્ફ-ડિસ્ટ્રક્ટ ટાઇમર
chat-menu-auto-translate = ઑટો અનુવાદ
chat-menu-edit-channel = ચેનલ સંપાદિત કરો
chat-menu-wallpaper-change = વૉલપેપર બદલો
chat-menu-wallpaper-remove = વૉલપેપર દૂર કરો
self-destruct-permanent = કાયમી
self-destruct-channel = ચેનલ ટાઇમર ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } વર્ષ
   *[other] { $count } વર્ષ
}
self-destruct-weeks = { $count ->
    [one] { $count } અઠવાડિયું
   *[other] { $count } અઠવાડિયાં
}
self-destruct-days = { $count ->
    [one] { $count } દિવસ
   *[other] { $count } દિવસ
}
self-destruct-hours = { $count ->
    [one] { $count } કલાક
   *[other] { $count } કલાક
}
self-destruct-minutes = { $count ->
    [one] { $count } મિનિટ
   *[other] { $count } મિનિટ
}
self-destruct-seconds = { $count ->
    [one] { $count } સેકન્ડ
   *[other] { $count } સેકન્ડ
}
chat-timeline = સંદેશા
day-divider = <b>{ $day }</b>, { $time }
history-loading = જૂના સંદેશા લોડ થાય છે…
history-failed = જૂના સંદેશા લોડ ન થઈ શક્યા
history-retry = ફરી પ્રયાસ
chat-unread-divider = નવા
chat-start-channel-title = #{ $name } ચેનલમાં સ્વાગત છે
chat-start-channel = આ ચેનલની શરૂઆત છે.
chat-start-channel-alone = આ ચેનલની સાવ શરૂઆત છે, કેમ છો કહો! 👋
chat-start-limited = આ તમારા ઇતિહાસની શરૂઆત છે.
chat-start-notes = આ તમારી નોંધોની શરૂઆત છે.
chat-start-dm = આ તમારી વાતચીતની શરૂઆત છે.
unread-jump-lots = ઘણો ન વાંચેલો ઇતિહાસ છે: લોડ કરતા રહેવું?
unread-jump-count = { NUMBER($count) }+ નવા સંદેશા
request-title = સંદેશ વિનંતી
request-load-pictures = મીડિયા અને પ્રોફાઇલ લોડ કરવા સ્વીકારો
request-load = મીડિયા લોડ કરવા સ્વીકારો
request-block = બ્લૉક કરો
request-accept = સ્વીકારો
emoji-why-cancelled = રદ થયું
emoji-why-not-found = મળ્યું નહીં
emoji-why-invalid = અમાન્ય છબી
emoji-why-too-large = છબી ખૂબ મોટી
emoji-why-no-cache = કૅશ ડિરેક્ટરી નથી
emoji-why-bad-url = અમાન્ય ઇમોજી URL
emoji-why-integrity = છબી અખંડિતતા ચકાસણીમાં નિષ્ફળ
wallpaper-blur = ધૂંધળાશ
wallpaper-brightness = બ્રાઇટનેસ
react-by-1 = પ્રતિક્રિયા આપનાર: { $a }
react-by-2 = પ્રતિક્રિયા આપનાર: { $a } અને { $b }
react-by-3 = પ્રતિક્રિયા આપનાર: { $a }, { $b } અને { $c }
react-by-more = { $count ->
    [one] પ્રતિક્રિયા આપનાર: { $a }, { $b }, { $c } અને બીજા { $count }
   *[other] પ્રતિક્રિયા આપનાર: { $a }, { $b }, { $c } અને બીજા { $count }
}
react-details = વિગતો માટે રાઇટ-ક્લિક કરો
jump-present = હાલના સંદેશા પર જાઓ
jump-new = { $count ->
    [one] { $count } નવો સંદેશ
   *[other] { $count } નવા સંદેશા
}
jump-new-many = 99+ નવા સંદેશા
share-choose-chat = ફૉરવર્ડ કરવા ચૅટ પસંદ કરો
