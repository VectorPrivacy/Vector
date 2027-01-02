### gu: machine-drafted, awaiting review by native speakers.
moderation-title = મૉડરેશન
moderation-unnamed = કમ્યુનિટી
moderation-epoch = કી વર્ઝન { $epoch }
moderation-close = બંધ કરો
moderation-tab-members = સભ્યો
moderation-tab-policies = નિયમો
moderation-search = સભ્યો શોધો...
moderation-ago-unknown = ખબર નથી
moderation-ago-seconds = { $count } સે
moderation-ago-minutes = { $count } મિ
moderation-ago-hours = { $count } ક
moderation-ago-days = { $count } દિ
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } વ
moderation-raid = { $count ->
    [one] રેઇડ: { $count } શંકાસ્પદ એકાઉન્ટ.
   *[other] રેઇડ: { $count } શંકાસ્પદ એકાઉન્ટ.
}
moderation-raid-cohort = { $count } એકાઉન્ટે “{ $sample }” પોસ્ટ કર્યું.
moderation-raid-burst = { $span } ની અંદર { $count } લોકો જોડાયા.
moderation-raid-unticked = શરૂઆતમાં તેમના પર ટિક હોતી નથી, એટલે તેઓ દૂર થશે.
moderation-publishing = મોકલાય છે. પૂરું થાય ત્યાં સુધી આ ખુલ્લું રાખો.
moderation-stat-members = સભ્યો
moderation-stat-trusted = વિશ્વાસુ
moderation-stat-staff = સ્ટાફ
moderation-stat-flagged = શંકાસ્પદ
moderation-filter-all = બધા
moderation-filter-removing = દૂર થનાર
moderation-filter-staying = રહેનાર
moderation-kept-note = ડિફૉલ્ટ રીતે બધા સભ્યો રહે છે. જેમની ટિક કાઢી નાખો તે આગલી વાર કી બદલાય ત્યારે બહાર થઈ જશે.
moderation-no-match = કોઈ સભ્ય મળ્યા નહીં.
moderation-protected = સુરક્ષિત
moderation-badge-owner = માલિક
moderation-badge-you = તમે
moderation-badge-staff = સ્ટાફ
moderation-badge-regular = નિયમિત સભ્ય
moderation-badge-check = ચકાસો
moderation-meta-here = <b>{ $age }</b> થી અહીં
moderation-meta-age-unknown = ક્યારથી છે તે ખબર નથી
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> મેસેજ
   *[other] <b>{ $count }</b> મેસેજ
}
moderation-meta-distinct = <b>{ $count }</b> અલગ
moderation-meta-via = { $label } દ્વારા
moderation-staying = <b>{ $count }</b> રહેશે
moderation-removing = <b>{ $count }</b> દૂર થશે
moderation-banlist = બૅન યાદી { $count }/{ $max }
moderation-revoke = { $count ->
    [one] { $count } આમંત્રણ રદ કરો
   *[other] { $count } આમંત્રણ રદ કરો
}
moderation-no-invites = કોઈ આમંત્રણ લિંક નથી
moderation-remove-rotate = { $count } દૂર કરો અને કી બદલો
moderation-rotate = કી બદલો
moderation-ban-rotate-count = { $count } બૅન કરો અને કી બદલો
moderation-ban-rotate = બૅન કરો અને કી બદલો
moderation-banlist-full = { $room ->
    [one] બૅન યાદીમાં વધુમાં વધુ { $max } લોકો સમાય છે; હવે ફક્ત { $room } જગ્યા ખાલી છે. તેને બદલે કી બદલો: તેમાં કોઈ મર્યાદા નથી.
   *[other] બૅન યાદીમાં વધુમાં વધુ { $max } લોકો સમાય છે; હવે ફક્ત { $room } જગ્યા ખાલી છે. તેને બદલે કી બદલો: તેમાં કોઈ મર્યાદા નથી.
}
moderation-revoke-title = બધી આમંત્રણ લિંક રદ કરો
moderation-revoke-text = { $count ->
    [one] જાહેર આમંત્રણ લિંક બંધ કરવી છે? પછી તે લિંકથી કોઈ જોડાઈ નહીં શકે. હાલના સભ્યોને કોઈ અસર નહીં થાય.
   *[other] બધી { $count } જાહેર આમંત્રણ લિંક બંધ કરવી છે? પછી તે લિંકોથી કોઈ જોડાઈ નહીં શકે. હાલના સભ્યોને કોઈ અસર નહીં થાય.
}
moderation-remove-title = સભ્યોને દૂર કરો અને કી બદલો
moderation-remove-text = { $count ->
    [one] કમ્યુનિટીમાંથી { $count } સભ્ય દૂર થશે, પછી નવી કી બનશે જે ફક્ત બાકીના { $kept } સભ્યોને જ મળશે. દૂર થનાર સભ્ય બધાની સભ્ય યાદીમાંથી નીકળી જશે અને ઍક્સેસ ગુમાવશે, પણ બૅન નહીં થાય.
   *[other] કમ્યુનિટીમાંથી { $count } સભ્યો દૂર થશે, પછી નવી કી બનશે જે ફક્ત બાકીના { $kept } સભ્યોને જ મળશે. દૂર થનાર સભ્યો બધાની સભ્ય યાદીમાંથી નીકળી જશે અને ઍક્સેસ ગુમાવશે, પણ બૅન નહીં થાય.
}
moderation-remove-slow = દરેક સભ્યને એક પછી એક દૂર કરાય છે, એટલે { $count } માટે થોડો સમય લાગશે.
moderation-rotate-title = કી બદલો
moderation-rotate-text = કમ્યુનિટીમાં અત્યારે જેટલા સભ્યો છે તે બધા માટે નવી કી બનાવો. બધા સભ્યો સાચા હોય પણ આમંત્રણ લિંક ખોટા હાથમાં ગઈ હોય ત્યારે આ વાપરો.
moderation-links-live = { $count ->
    [one] { $count } આમંત્રણ લિંક હજી ચાલુ છે. જેની પાસે તે હોય તે આના પછી તરત ફરી જોડાઈ શકે. પહેલાં તેને રદ કરો.
   *[other] { $count } આમંત્રણ લિંક હજી ચાલુ છે. જેની પાસે તેમાંની કોઈ હોય તે આના પછી તરત ફરી જોડાઈ શકે. પહેલાં તેમને રદ કરો.
}
moderation-ban-title = બૅન કરો અને કી બદલો
moderation-ban-text = { $count ->
    [one] { $count } સભ્ય બૅન થશે અને બાકીના બધા માટે કી બદલાશે. તે બૅન યાદીમાં ઉમેરાશે, તેમના બધા રોલ જતા રહેશે અને બૅન ન હટે ત્યાં સુધી ફરી જોડાઈ નહીં શકે.
   *[other] { $count } સભ્યો બૅન થશે અને બાકીના બધા માટે કી બદલાશે. તેઓ બૅન યાદીમાં ઉમેરાશે, તેમના બધા રોલ જતા રહેશે અને બૅન ન હટે ત્યાં સુધી ફરી જોડાઈ નહીં શકે.
}
moderation-revoking = આમંત્રણ લિંક રદ થાય છે…
moderation-revoked = { $count ->
    [one] { $count } આમંત્રણ લિંક રદ કરી
   *[other] { $count } આમંત્રણ લિંક રદ કરી
}
moderation-revoked-some = રદ થઈ: { $count }, રદ ન થઈ: { $failed }
moderation-revoke-failed = રદ કરી ન શકાઈ
moderation-banning = બૅન કરાય છે: { $count }…
moderation-removing-progress = દૂર કરાય છે: { $done }/{ $total }
moderation-removing-percent = { $percent }% — પૂરું થાય ત્યાં સુધી આ ખુલ્લું રાખો.
moderation-rotating = કી બદલાય છે…
moderation-banned = { $count } બૅન કર્યા અને કી બદલી.
moderation-removed = { $count } દૂર કર્યા અને કી બદલી.
moderation-removed-refused = { $count } દૂર કર્યા અને કી બદલી. દૂર ન થઈ શક્યા: { $refused }.
moderation-rotated = કી બદલાઈ ગઈ.
moderation-ban-failed = બૅન કરી ન શકાયા
moderation-ban-unrotated = બૅન થયા, પણ કી બદલાઈ નથી
moderation-ban-unrotated-text = { $count ->
    [one] { $count } એકાઉન્ટ બૅન થયું છે અને પોસ્ટ કરી શકતું નથી. પણ તેની પાસે હજી હાલની કી છે, એટલે કી ન બદલાય ત્યાં સુધી તે બધું વાંચી શકે છે. કામ પૂરું કરવા “કી બદલો” વાપરો.
   *[other] { $count } એકાઉન્ટ બૅન થયાં છે અને પોસ્ટ કરી શકતાં નથી. પણ તેમની પાસે હજી હાલની કી છે, એટલે કી ન બદલાય ત્યાં સુધી તેઓ બધું વાંચી શકે છે. કામ પૂરું કરવા “કી બદલો” વાપરો.
}
moderation-remove-failed = દૂર કરવાનું કામ પૂરું ન થઈ શક્યું
moderation-no-data = મૉડરેશનની કોઈ માહિતી નથી.
