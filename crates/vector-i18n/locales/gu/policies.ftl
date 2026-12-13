### gu: machine-drafted, awaiting review by native speakers.
policies-relaxed = હળવું
    .desc = કંઈ કહેતાં પહેલાં એક સંદેશમાં બે મેળ, ઓછા વિશ્વાસ સાથે.
policies-balanced = સંતુલિત
    .desc = એક મેળ પૂરતો, આ ટેમ્પલેટના પોતાના વિશ્વાસ સાથે.
policies-strict = કડક
    .desc = એક મેળ પૂરતો, વધુ વિશ્વાસ સાથે.
policies-sensitivity = સંવેદનશીલતા
policies-sensitivity-intro = નિયમ લાગુ થવા કેટલું જોઈએ અને પરિણામ કેટલું ચોક્કસ છે તે સંવેદનશીલતા નક્કી કરે છે.
policies-sensitivity-relaxed = હળવું: એક સંદેશમાં બે મેળ, ઓછા વિશ્વાસ સાથે.
policies-sensitivity-balanced = સંતુલિત: એક મેળ, ટેમ્પલેટના પોતાના વિશ્વાસ સાથે.
policies-sensitivity-strict = કડક: એક મેળ, વધુ વિશ્વાસ સાથે.
policies-not-ready = આ નીતિ હજી તૈયાર નથી.
policies-no-rules = પ્રિવ્યૂ પહેલાં ઓછામાં ઓછો એક નિયમ ઉમેરો.
policies-no-domains = તમારા એક નિયમમાં કોઈ ડોમેન નથી.
policies-no-words = તમારા એક નિયમમાં કોઈ શબ્દ નથી.
policies-invalid = આ નીતિ માન્ય નથી.
policies-save-failed = નીતિ સાચવી ન શકાઈ
policies-builtin = Vector ના ડિફૉલ્ટ
policies-builtin-running = રેઇડની લહેરો પર નજર · ચાલુ છે
policies-builtin-replaced = નીચે તમારા પોતાના વર્ઝને તેનું સ્થાન લીધું છે.
policies-inspect = નિયમો જુઓ
policies-active = { $count ->
    [one] { $count } નિયમ · સક્રિય
   *[other] { $count } નિયમો · સક્રિય
}
policies-paused = { $count ->
    [one] { $count } નિયમ · થોભાવેલો
   *[other] { $count } નિયમો · થોભાવેલા
}
policies-not-running = ચાલતી નથી: { $reason }
policies-not-running-invalid = ચાલતી નથી: અમાન્ય
policies-templates = ટેમ્પલેટથી શરૂ કરો
policies-catches = પકડે છે: { $example }
policies-after-another = બીજો નિયમ લાગુ થાય પછી જ
policies-no-channels = આ કમ્યુનિટીમાં કોઈ ચેનલ નથી.
policies-loading-channels = ચેનલો લોડ થાય છે…
policies-words-placeholder = દરેક લીટીમાં એક શબ્દ
policies-spoiler-placeholder = સ્પૉઇલર ફિલ્ટર
policies-preview-failed = તૈયાર નથી: { $reason }
policies-preview-head = છેલ્લા 7 દિવસમાં આનાથી ફ્લૅગ થયા હોત: { $count ->
    [one] <b>{ $count }</b> સભ્ય
   *[other] <b>{ $count }</b> સભ્યો
}, અને પુરાવા તરીકે ટંકાયા હોત: { $cited ->
    [one] <b>{ $cited }</b> સંદેશ
   *[other] <b>{ $cited }</b> સંદેશા
}.
policies-preview-nothing = { $count ->
    [one] { $count } સંદેશ ચકાસ્યો, અને કોઈએ આ નિયમ લાગુ ન કર્યો. સામાન્ય રીતે સારા સમાચાર, પણ તેનો અર્થ એ પણ છે કે પ્રિવ્યૂ કહી શકતો નથી કે નિયમ કામ કરે છે કે નહીં. કોઈએ વાપર્યો હોય તેવો શબ્દ અજમાવો.
   *[other] { $count } સંદેશા ચકાસ્યા, અને કોઈએ આ નિયમ લાગુ ન કર્યો. સામાન્ય રીતે સારા સમાચાર, પણ તેનો અર્થ એ પણ છે કે પ્રિવ્યૂ કહી શકતો નથી કે નિયમ કામ કરે છે કે નહીં. કોઈએ વાપર્યો હોય તેવો શબ્દ અજમાવો.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } સંદેશ)
   *[other] { $name } ({ $count } સંદેશા)
}
policies-shielded = { $count ->
    [one] { $count } ભરોસાપાત્ર સભ્ય પણ આ નિયમ સાથે મેળ ખાતા હતા અને ફક્ત તેમના દરજ્જાને કારણે બચ્યા: { $names }. જો આ નિયમ રેઇડ કરનારા માટે હોય, તો તે સામાન્ય વાતચીત પકડે છે.
   *[other] { $count } ભરોસાપાત્ર સભ્યો પણ આ નિયમ સાથે મેળ ખાતા હતા અને ફક્ત તેમના દરજ્જાને કારણે બચ્યા: { $names }. જો આ નિયમ રેઇડ કરનારા માટે હોય, તો તે સામાન્ય વાતચીત પકડે છે.
}
policies-unchecked = અહીં ચકાસ્યા નથી: { $rules }
policies-suspected = { $score } · શંકાસ્પદ
policies-provable = { $score } · સાબિત કરી શકાય
policies-checking = સાચો ઇતિહાસ ચકાસી રહ્યા છીએ…
policies-preview = સાચા ઇતિહાસ પર પ્રિવ્યૂ કરો
policies-enable = આ નીતિ ચાલુ કરો
policies-preview-first = ચાલુ કરતા પહેલાં પ્રિવ્યૂ કરો
