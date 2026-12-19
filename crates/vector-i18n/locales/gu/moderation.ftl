### gu: machine-drafted, awaiting review by native speakers.
moderation-title = મૉડરેશન
moderation-unnamed = કમ્યુનિટી
moderation-epoch = કાળ { $epoch }
moderation-close = બંધ કરો
moderation-tab-members = સભ્યો
moderation-tab-policies = નીતિઓ
moderation-search = સભ્યો શોધો...
moderation-ago-unknown = અજાણ્યું
moderation-ago-seconds = { $count } સે
moderation-ago-minutes = { $count } મિ
moderation-ago-hours = { $count } ક
moderation-ago-days = { $count } દિ
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } વ
moderation-raid = { $count ->
    [one] રેઇડ: { $count } એકાઉન્ટ ફ્લૅગ થયું.
   *[other] રેઇડ: { $count } એકાઉન્ટ ફ્લૅગ થયાં.
}
moderation-raid-cohort = { $count } એકાઉન્ટે “{ $sample }” પોસ્ટ કર્યું.
moderation-raid-burst = { $count } લોકો ટૂંકા ગાળામાં જોડાયા (વચ્ચેનું અંતર: { $span }).
moderation-raid-unticked = તેમની ટિક હટાવેલી રહે છે, એટલે તેઓ જ દૂર થશે.
moderation-publishing = પ્રકાશિત થાય છે. પૂરું થાય ત્યાં સુધી આ ખુલ્લું રાખો.
moderation-stat-members = સભ્યો
moderation-stat-trusted = ભરોસાપાત્ર
moderation-stat-staff = સ્ટાફ
moderation-stat-flagged = ફ્લૅગ
moderation-filter-all = બધા
moderation-filter-removing = દૂર થનારા
moderation-filter-staying = રહેનારા
moderation-kept-note = ડિફૉલ્ટ રીતે બધા રહે છે. આગલા બદલાવ પર કોઈને કાપવા તેમની ટિક હટાવો.
moderation-no-match = કોઈ સભ્ય મળ્યા નહીં.
moderation-protected = સુરક્ષિત
moderation-badge-owner = માલિક
moderation-badge-you = તમે
moderation-badge-staff = સ્ટાફ
moderation-badge-regular = નિયમિત
moderation-badge-check = તપાસો
moderation-meta-here = અહીં સમય: <b>{ $age }</b>
moderation-meta-age-unknown = સમયગાળો અજાણ્યો
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> સંદેશ
   *[other] <b>{ $count }</b> સંદેશા
}
moderation-meta-distinct = <b>{ $count }</b> જુદા
moderation-meta-via = { $label } દ્વારા
moderation-staying = <b>{ $count }</b> રહેશે
moderation-removing = <b>{ $count }</b> દૂર થશે
moderation-banlist = બૅન યાદી { $count }/{ $max }
moderation-revoke = { $count ->
    [one] { $count } આમંત્રણ રદ કરો
   *[other] { $count } આમંત્રણ રદ કરો
}
moderation-no-invites = કોઈ આમંત્રણ લિંક નથી
moderation-remove-rotate = { $count } દૂર કરી કી બદલો
moderation-rotate = કી બદલો
moderation-ban-rotate-count = { $count } બૅન કરી કી બદલો
moderation-ban-rotate = બૅન કરી કી બદલો
moderation-banlist-full = { $room ->
    [one] બૅન યાદીની ક્ષમતા { $max } છે; ફક્ત { $room } જગ્યા ખાલી છે. તેને બદલે કી બદલો: તેની કોઈ મર્યાદા નથી.
   *[other] બૅન યાદીની ક્ષમતા { $max } છે; ફક્ત { $room } જગ્યા ખાલી છે. તેને બદલે કી બદલો: તેની કોઈ મર્યાદા નથી.
}
moderation-revoke-title = દરેક આમંત્રણ લિંક રદ કરો
moderation-revoke-text = { $count ->
    [one] જાહેર આમંત્રણ લિંક બંધ કરવી? તે ધરાવનાર હવે જોડાઈ શકશે નહીં. હાલના સભ્યોને અસર નહીં થાય.
   *[other] બધી { $count } જાહેર આમંત્રણ લિંક બંધ કરવી? તેમાંની કોઈ ધરાવનાર હવે જોડાઈ શકશે નહીં. હાલના સભ્યોને અસર નહીં થાય.
}
moderation-remove-title = સભ્યો દૂર કરી કી બદલો
moderation-remove-text = { $count ->
    [one] કમ્યુનિટીમાંથી { $count } સભ્ય દૂર કરો, પછી બાકીના { $kept } જ અનુસરી શકે તેવો નવો કાળ બનાવો. તે બધાની સભ્ય યાદીમાંથી હટે છે અને બૅન થયા વગર ઍક્સેસ ગુમાવે છે.
   *[other] કમ્યુનિટીમાંથી { $count } સભ્યો દૂર કરો, પછી બાકીના { $kept } જ અનુસરી શકે તેવો નવો કાળ બનાવો. તેઓ બધાની સભ્ય યાદીમાંથી હટે છે અને બૅન થયા વગર ઍક્સેસ ગુમાવે છે.
}
moderation-remove-slow = આ દરેક સભ્ય માટે એક દૂર કરવાની નોંધ પ્રકાશિત કરે છે, એટલે { $count } માટે થોડો સમય લાગશે.
moderation-rotate-title = કી બદલો
moderation-rotate-text = કમ્યુનિટીમાં હાલ છે તે બધા માટે નવો કાળ બનાવો. આમંત્રણ લિંક લીક થઈ હોય પણ સભ્યો બધા સાચા હોય ત્યારે વાપરો.
moderation-links-live = { $count ->
    [one] { $count } આમંત્રણ લિંક હજી ચાલુ છે. તે ધરાવનાર આ પછી તરત ફરી જોડાઈ શકે. પહેલાં તેને રદ કરો.
   *[other] { $count } આમંત્રણ લિંક હજી ચાલુ છે. તેમાંની કોઈ ધરાવનાર આ પછી તરત ફરી જોડાઈ શકે. પહેલાં તેમને રદ કરો.
}
moderation-ban-title = બૅન કરી કી બદલો
moderation-ban-text = { $count ->
    [one] { $count } સભ્ય બૅન કરો અને તેમના વગર કી બદલો. તે બૅન યાદીમાં ઉમેરાય છે, દરેક ભૂમિકા ગુમાવે છે અને બૅન ન હટે ત્યાં સુધી ફરી જોડાઈ શકતા નથી.
   *[other] { $count } સભ્યો બૅન કરો અને તેમના વગર કી બદલો. તેઓ બૅન યાદીમાં ઉમેરાય છે, દરેક ભૂમિકા ગુમાવે છે અને બૅન ન હટે ત્યાં સુધી ફરી જોડાઈ શકતા નથી.
}
moderation-revoking = આમંત્રણ લિંક રદ થાય છે…
moderation-revoked = { $count ->
    [one] { $count } આમંત્રણ લિંક રદ કરી
   *[other] { $count } આમંત્રણ લિંક રદ કરી
}
moderation-revoked-some = રદ થઈ: { $count }, નિષ્ફળ: { $failed }
moderation-revoke-failed = રદ ન થઈ શક્યું
moderation-banning = બૅન કરાય છે: { $count }…
moderation-removing-progress = દૂર કરાય છે: { $done }/{ $total }
moderation-removing-percent = { $percent }% — પૂરું થાય ત્યાં સુધી આ ખુલ્લું રાખો.
moderation-rotating = કી બદલાય છે…
moderation-banned = બૅન કર્યા: { $count }, અને કી બદલી.
moderation-removed = દૂર કર્યા: { $count }, અને કી બદલી.
moderation-removed-refused = દૂર કર્યા: { $count }, અને કી બદલી. નકાર્યા: { $refused }.
moderation-rotated = કી બદલાઈ ગઈ.
moderation-ban-failed = બૅન ન થઈ શક્યું
moderation-ban-unrotated = બૅન થયા, પણ કી બદલાઈ નથી
moderation-ban-unrotated-text = { $count ->
    [one] { $count } એકાઉન્ટ બૅન છે અને પોસ્ટ કરી શકતું નથી. તેની પાસે હજી હાલની કી છે અને કી બદલાય ત્યાં સુધી તે વાંચી શકે છે. પૂરું કરવા કી બદલો વાપરો.
   *[other] { $count } એકાઉન્ટ બૅન છે અને પોસ્ટ કરી શકતાં નથી. તેમની પાસે હજી હાલની કી છે અને કી બદલાય ત્યાં સુધી તે વાંચી શકે છે. પૂરું કરવા કી બદલો વાપરો.
}
moderation-remove-failed = દૂર કરવું પૂરું ન થઈ શક્યું
moderation-no-data = કોઈ મૉડરેશન ડેટા નથી.
