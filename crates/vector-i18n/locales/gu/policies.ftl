### gu: machine-drafted, awaiting review by native speakers.
policies-relaxed = હળવી
    .desc = એક મેસેજમાં બે વાર પકડાય પછી જ ધ્યાન દોરે, ઓછી ખાતરી સાથે.
policies-balanced = મધ્યમ
    .desc = એક વાર પકડાય એટલે પૂરતું, આ ટેમ્પલેટની મૂળ ખાતરી સાથે.
policies-strict = કડક
    .desc = એક વાર પકડાય એટલે પૂરતું, વધુ ખાતરી સાથે.
policies-sensitivity = સેન્સિટિવિટી
policies-sensitivity-intro = શરત લાગુ થવા માટે કેટલું જોઈએ અને પરિણામ કેટલું ખાતરીવાળું ગણાય, તે સેન્સિટિવિટી નક્કી કરે છે.
policies-sensitivity-relaxed = હળવી: એક મેસેજમાં બે વાર પકડાવું જોઈએ, ઓછી ખાતરી સાથે.
policies-sensitivity-balanced = મધ્યમ: એક વાર પકડાય એટલે પૂરતું, ટેમ્પલેટની મૂળ ખાતરી સાથે.
policies-sensitivity-strict = કડક: એક વાર પકડાય એટલે પૂરતું, વધુ ખાતરી સાથે.
policies-not-ready = આ નિયમ હજી તૈયાર નથી.
policies-no-rules = પ્રિવ્યૂ જોતા પહેલાં ઓછામાં ઓછી એક શરત ઉમેરો.
policies-no-domains = તમારી એક શરતમાં કોઈ ડોમેન નથી.
policies-no-words = તમારી એક શરતમાં કોઈ શબ્દ નથી.
policies-invalid = આ નિયમ બરાબર નથી.
policies-save-failed = નિયમ સેવ કરી ન શકાયો
policies-builtin = Vector ના ડિફૉલ્ટ નિયમ
policies-builtin-running = રેઇડ પર નજર · ચાલુ
policies-builtin-replaced = આને બદલે નીચેનું તમારું પોતાનું વર્ઝન ચાલે છે.
policies-inspect = શરતો જુઓ
policies-active = { $count ->
    [one] { $count } શરત · ચાલુ
   *[other] { $count } શરતો · ચાલુ
}
policies-paused = { $count ->
    [one] { $count } શરત · થોભાવેલો
   *[other] { $count } શરતો · થોભાવેલો
}
policies-not-running = ચાલતો નથી: { $reason }
policies-not-running-invalid = ચાલતો નથી: નિયમમાં ભૂલ છે
policies-templates = ટેમ્પલેટથી શરૂ કરો
policies-catches = આવું પકડે છે: { $example }
policies-after-another = બીજી કોઈ શરત લાગુ થાય પછી જ
policies-no-channels = આ કમ્યુનિટીમાં કોઈ ચૅનલ નથી.
policies-loading-channels = ચૅનલો લોડ થાય છે…
policies-words-placeholder = દરેક લીટીમાં એક શબ્દ
policies-spoiler-placeholder = સ્પૉઇલર ફિલ્ટર
policies-preview-failed = તૈયાર નથી: { $reason }
policies-preview-head = છેલ્લા 7 દિવસમાં આ નિયમે { $count ->
    [one] <b>{ $count }</b> સભ્ય
   *[other] <b>{ $count }</b> સભ્યો
} અને { $cited ->
    [one] <b>{ $cited }</b> મેસેજ
   *[other] <b>{ $cited }</b> મેસેજ
} પકડ્યા હોત.
policies-preview-nothing = { $count ->
    [one] { $count } મેસેજ ચકાસ્યો, પણ આ શરતમાં કંઈ પકડાયું નહીં. સામાન્ય રીતે આ સારી વાત છે, પણ શરત બરાબર કામ કરે છે કે નહીં તે આનાથી ખબર પડતી નથી. કોઈએ વાપર્યો હોય તેવો શબ્દ નાખી જુઓ.
   *[other] { $count } મેસેજ ચકાસ્યા, પણ આ શરતમાં કંઈ પકડાયું નહીં. સામાન્ય રીતે આ સારી વાત છે, પણ શરત બરાબર કામ કરે છે કે નહીં તે આનાથી ખબર પડતી નથી. કોઈએ વાપર્યો હોય તેવો શબ્દ નાખી જુઓ.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } મેસેજ)
   *[other] { $name } ({ $count } મેસેજ)
}
policies-shielded = { $count ->
    [one] { $count } વિશ્વાસુ સભ્ય પણ આ શરતમાં પકડાયા, પણ જૂના અને ભરોસાપાત્ર હોવાથી બચી ગયા: { $names }. જો આ શરત રેઇડ કરનારા માટે હોય, તો તે સામાન્ય વાતચીત પણ પકડી રહી છે.
   *[other] { $count } વિશ્વાસુ સભ્યો પણ આ શરતમાં પકડાયા, પણ જૂના અને ભરોસાપાત્ર હોવાથી બચી ગયા: { $names }. જો આ શરત રેઇડ કરનારા માટે હોય, તો તે સામાન્ય વાતચીત પણ પકડી રહી છે.
}
policies-unchecked = અહીં ચકાસ્યું નથી: { $rules }
policies-suspected = { $score } · શંકાસ્પદ
policies-provable = { $score } · સાબિત થઈ શકે
policies-checking = જૂના મેસેજ ચકાસી રહ્યા છીએ…
policies-preview = જૂના મેસેજ પર પ્રિવ્યૂ જુઓ
policies-enable = આ નિયમ ચાલુ કરો
policies-preview-first = ચાલુ કરતા પહેલાં પ્રિવ્યૂ જુઓ
