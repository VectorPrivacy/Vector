### ne: machine-drafted, awaiting review by native speakers.

policies-relaxed = खुकुलो
    .desc = कम निश्चित भए पनि चल्छ, तर एउटै सन्देशमा दुई पटक मिलेपछि मात्र बोल्छ।

policies-balanced = सन्तुलित
    .desc = एक पटक मिले पुग्छ, निश्चितता टेम्प्लेटमा जति छ त्यति नै।

policies-strict = कडा
    .desc = एक पटक मिले पुग्छ, निश्चितता बढी राखिन्छ।

policies-sensitivity = संवेदनशीलता

policies-sensitivity-intro = कति कुरा मिलेपछि सर्त लाग्ने र नतिजालाई कति निश्चित मान्ने, त्यो संवेदनशीलताले तय गर्छ।

policies-sensitivity-relaxed = खुकुलो: एउटै सन्देशमा दुई पटक मिल्नुपर्छ, निश्चितता कम।

policies-sensitivity-balanced = सन्तुलित: एक पटक मिले पुग्छ, निश्चितता टेम्प्लेटमा जति छ त्यति नै।

policies-sensitivity-strict = कडा: एक पटक मिले पुग्छ, निश्चितता बढी।

policies-not-ready = यो नियम अझै तयार भएको छैन।

policies-no-rules = प्रिभ्यु हेर्नुअघि कम्तीमा एउटा सर्त थप्नुहोस्।

policies-no-domains = एउटा सर्तमा कुनै डोमेन राखिएको छैन।

policies-no-words = एउटा सर्तमा कुनै शब्द राखिएको छैन।

policies-invalid = यो नियम मिलेको छैन।

policies-save-failed = नियम सेभ गर्न सकिएन

policies-builtin = Vector का आफ्नै नियम

policies-builtin-running = सामूहिक हमलामाथि नजर राख्दै · चालु

policies-builtin-replaced = यसको सट्टा तल तपाईंले बनाएको नियम चलिरहेको छ।

policies-inspect = सर्तहरू हेर्नुहोस्

policies-active = { $count ->
    [one] { $count } वटा सर्त · चालु
   *[other] { $count } वटा सर्त · चालु
}

policies-paused = { $count ->
    [one] { $count } वटा सर्त · रोकिएको
   *[other] { $count } वटा सर्त · रोकिएको
}

policies-not-running = चलेको छैन: { $reason }

policies-not-running-invalid = चलेको छैन: नियम मिलेको छैन

policies-templates = टेम्प्लेटबाट सुरु गर्नुहोस्

policies-catches = यस्तो सन्देश समात्छ: { $example }

policies-after-another = अर्को सर्त लागेपछि मात्र

policies-no-channels = यो समुदायमा कुनै च्यानल छैन।

policies-loading-channels = च्यानलहरू लोड हुँदै छन्…

policies-words-placeholder = एक लाइनमा एउटा शब्द

policies-spoiler-placeholder = स्पोइलर फिल्टर

policies-preview-failed = तयार छैन: { $reason }

policies-preview-head = यो नियम भएको भए पछिल्लो ७ दिनमा { $count ->
    [one] <b>{ $count }</b> जना सदस्य
   *[other] <b>{ $count }</b> जना सदस्य
} शङ्काको घेरामा पर्थे र { $cited ->
    [one] <b>{ $cited }</b> वटा सन्देश
   *[other] <b>{ $cited }</b> वटा सन्देश
} प्रमाणमा देखाइन्थ्यो।

policies-preview-nothing = { $count ->
    [one] { $count } वटा सन्देश जाँचियो, यो सर्त कुनैमा पनि लागेन। प्रायः यो राम्रै कुरा हो, तर यसबाट सर्तले काम गर्छ कि गर्दैन भन्ने थाहा हुँदैन। कसैले पक्कै लेखेको कुनै शब्द राखेर हेर्नुहोस्।
   *[other] { $count } वटा सन्देश जाँचिए, यो सर्त कुनैमा पनि लागेन। प्रायः यो राम्रै कुरा हो, तर यसबाट सर्तले काम गर्छ कि गर्दैन भन्ने थाहा हुँदैन। कसैले पक्कै लेखेको कुनै शब्द राखेर हेर्नुहोस्।
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } सन्देश)
   *[other] { $name } ({ $count } सन्देश)
}

policies-shielded = { $count ->
    [one] { $count } जना विश्वासिलो सदस्य पनि यो सर्तमा पर्नुभयो, विश्वासिलो भएकाले मात्र जोगिनुभयो: { $names }। यो सर्त सामूहिक हमला गर्नेहरूका लागि हो भने यसले सामान्य कुराकानी पनि समातिरहेको छ।
   *[other] { $count } जना विश्वासिलो सदस्य पनि यो सर्तमा पर्नुभयो, विश्वासिलो भएकाले मात्र जोगिनुभयो: { $names }। यो सर्त सामूहिक हमला गर्नेहरूका लागि हो भने यसले सामान्य कुराकानी पनि समातिरहेको छ।
}

policies-unchecked = यहाँ नजाँचिएका: { $rules }

policies-suspected = { $score } · शङ्का मात्र

policies-provable = { $score } · प्रमाण छ

policies-checking = पुराना सन्देश जाँचिँदै छन्…

policies-preview = पुराना सन्देशमा जाँचेर हेर्नुहोस्

policies-enable = यो नियम चालु गर्नुहोस्

policies-preview-first = चालु गर्नुअघि जाँचेर हेर्नुहोस्
