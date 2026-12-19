### mr: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = सैल
    .desc = काही बोलण्यापूर्वी एका संदेशात दोन जुळणी, कमी खात्रीसह.
policies-balanced = संतुलित
    .desc = एक जुळणी पुरेशी, या टेम्पलेटच्या स्वतःच्या खात्रीसह.
policies-strict = कडक
    .desc = एक जुळणी पुरेशी, जास्त खात्रीसह.
policies-sensitivity = संवेदनशीलता
policies-sensitivity-intro = संवेदनशीलता ठरवते की नियम लागू होण्यासाठी किती लागते आणि निकाल किती खात्रीचा असतो.
policies-sensitivity-relaxed = सैल: एका संदेशात दोन जुळणी, कमी खात्रीसह.
policies-sensitivity-balanced = संतुलित: एक जुळणी, टेम्पलेटच्या स्वतःच्या खात्रीसह.
policies-sensitivity-strict = कडक: एक जुळणी, जास्त खात्रीसह.

## Why a policy can't be previewed yet

policies-not-ready = हे धोरण अजून तयार नाही.
policies-no-rules = पूर्वावलोकनापूर्वी किमान एक नियम जोडा.
policies-no-domains = तुमच्या एका नियमात कोणतेही डोमेन नाहीत.
policies-no-words = तुमच्या एका नियमात कोणतेही शब्द नाहीत.
policies-invalid = हे धोरण वैध नाही.
policies-save-failed = धोरण सेव्ह करता आले नाही

## The policy list

policies-builtin = Vector चे डीफॉल्ट
policies-builtin-running = रेडच्या लाटांवर लक्ष ठेवत आहे · सुरू
policies-builtin-replaced = खालील तुमच्या स्वतःच्या आवृत्तीने बदलले.
policies-inspect = नियम पाहा
policies-active = { $count ->
    [one] { $count } नियम · सक्रिय
   *[other] { $count } नियम · सक्रिय
}
policies-paused = { $count ->
    [one] { $count } नियम · थांबवलेला
   *[other] { $count } नियम · थांबवलेले
}
policies-not-running = सुरू नाही: { $reason }
policies-not-running-invalid = सुरू नाही: अवैध

## Templates and the editor

policies-templates = टेम्पलेटपासून सुरुवात करा
policies-catches = पकडते: { $example }
policies-after-another = दुसरा नियम लागू झाल्यावरच
policies-no-channels = या कम्युनिटीत कोणतीही चॅनेल नाहीत.
policies-loading-channels = चॅनेल लोड करत आहे…
policies-words-placeholder = प्रत्येक ओळीत एक शब्द
policies-spoiler-placeholder = स्पॉयलर फिल्टर

## The preview

policies-preview-failed = तयार नाही: { $reason }
policies-preview-head = गेल्या 7 दिवसांत यामुळे { $count ->
    [one] <b>{ $count }</b> सदस्य
   *[other] <b>{ $count }</b> सदस्य
} चिन्हांकित झाले असते आणि { $cited ->
    [one] <b>{ $cited }</b> संदेश
   *[other] <b>{ $cited }</b> संदेश
} उद्धृत केले असते.
policies-preview-nothing = { $count ->
    [one] { $count } संदेशाशी तपासले, आणि कोणत्याही गोष्टीने हा नियम लागू झाला नाही. सहसा ही चांगली बातमी असते, पण त्याचा अर्थ नियम काम करतो की नाही हे पूर्वावलोकन सांगू शकत नाही. कोणीतरी वापरल्याचे माहीत असलेला शब्द करून पाहा.
   *[other] { $count } संदेशांशी तपासले, आणि कोणत्याही गोष्टीने हा नियम लागू झाला नाही. सहसा ही चांगली बातमी असते, पण त्याचा अर्थ नियम काम करतो की नाही हे पूर्वावलोकन सांगू शकत नाही. कोणीतरी वापरल्याचे माहीत असलेला शब्द करून पाहा.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } संदेश)
   *[other] { $name } ({ $count } संदेश)
}
policies-shielded = { $count ->
    [one] { $count } विश्वासू सदस्यही या नियमाशी जुळला आणि फक्त त्याच्या स्थानामुळे वाचला: { $names }. हा नियम रेडर्ससाठी असेल तर तो सामान्य संभाषणही पकडत आहे.
   *[other] { $count } विश्वासू सदस्यही या नियमाशी जुळले आणि फक्त त्यांच्या स्थानामुळे वाचले: { $names }. हा नियम रेडर्ससाठी असेल तर तो सामान्य संभाषणही पकडत आहे.
}
policies-unchecked = येथे तपासले नाही: { $rules }
policies-suspected = { $score } · संशयित
policies-provable = { $score } · सिद्ध करण्याजोगे
policies-checking = खरा इतिहास तपासत आहे…
policies-preview = खऱ्या इतिहासावर पूर्वावलोकन
policies-enable = हे धोरण सुरू करा
policies-preview-first = सुरू करण्यापूर्वी पूर्वावलोकन करा
