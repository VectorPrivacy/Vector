### mr: machine-drafted, awaiting review by native speakers.

## Naming a new invite link

invite-label-title = या लिंकला लेबल द्या
invite-label-text = ऐच्छिक. लेबलमुळे लोक कोणत्या लिंकने सामील होतात ते दिसते (उदा. "Reddit", "Twitter"). वगळण्यासाठी रिकामे ठेवा.
invite-label-create = लिंक तयार करा
invite-label-placeholder = लेबल (ऐच्छिक)

## Progress

invite-creating = लिंक तयार करत आहे...
invite-revoking = रद्द करत आहे…
invite-privatizing = कम्युनिटी खाजगी करत आहे
invite-privatized = कम्युनिटी आता खाजगी आहे
invite-privatize-failed = खाजगी करता आले नाही

## Making a community public or private through its links

invite-public-title = कम्युनिटी सार्वजनिक करायची?
invite-public-text = आमंत्रण लिंक तयार केल्याने ही कम्युनिटी <b>सार्वजनिक</b> होते: लिंक असलेला कोणीही सामील होऊ शकतो. प्रत्येक लिंक रद्द करून ती नंतर पुन्हा खाजगी करता येते.
invite-public-confirm = सार्वजनिक करा
invite-private-title = कम्युनिटी खाजगी करायची?
invite-private-text = शेवटची आमंत्रण लिंक रद्द केल्याने ही कम्युनिटी पुन्हा <b>खाजगी</b> होते. यास काही सेकंद लागू शकतात.
invite-private-confirm = खाजगी करा

## Inviting people directly

invite-sending = { $count ->
    [one] { $count } व्यक्तीला आमंत्रित करत आहे…
   *[other] { $count } व्यक्तींना आमंत्रित करत आहे…
}
invite-sent = { $count ->
    [one] { $count } व्यक्तीला आमंत्रित केले!
   *[other] { $count } व्यक्तींना आमंत्रित केले!
}
invite-partial = { $ok } ना आमंत्रित केले, { $failed } अयशस्वी.

## A community link's visibility tag

invite-public = सार्वजनिक
invite-private = खाजगी

## The invite screen

invite-public-tip = लिंक असलेला कोणीही सामील होऊ शकतो
invite-private-tip = फक्त आमंत्रणाने — सार्वजनिक लिंक नाहीत
invite-view-others = { $count ->
    [one] इतर { $count } आमंत्रण पाहा
   *[other] इतर { $count } आमंत्रणे पाहा
}
invite-member-links = { $count ->
    [one] { $name } कडे { $count } सक्रिय आमंत्रण लिंक आहे
   *[other] { $name } कडे { $count } सक्रिय आमंत्रण लिंक आहेत
}
invite-none-yet = अजून कोणत्याही सक्रिय लिंक नाहीत. आमंत्रित करणे सुरू करण्यासाठी एक तयार करा.
invite-none-own = तुमच्या स्वतःच्या अजून कोणत्याही लिंक नाहीत. आमंत्रित करणे सुरू करण्यासाठी एक तयार करा.
invite-links-title = आमंत्रण लिंक
invite-links-text = लिंक असलेला कोणीही सामील होऊ शकतो. पुन्हा खाजगी होण्यासाठी प्रत्येक लिंक रद्द करा.
invite-link-unlabelled = आमंत्रण · { $tail }
invite-link-joins = { $count ->
    [one] या लिंकने { $count } सदस्य सामील झाला
   *[other] या लिंकने { $count } सदस्य सामील झाले
}
invite-copy-link = लिंक कॉपी करा
invite-revoke-link = लिंक रद्द करा
invite-creating-short = तयार करत आहे…
invite-create-link = आमंत्रण लिंक तयार करा
invite-title = { $name } मध्ये आमंत्रित करा
invite-lead = लोकांना तुमच्या कम्युनिटीत आणा.
invite-direct-title = थेट आमंत्रणे
invite-direct-text = आमंत्रित करण्यासाठी संपर्क निवडा, किंवा नवीन कोणाला जोडण्यासाठी npub पेस्ट करा.
invite-send = { $count } ना आमंत्रित करा
invite-done = पूर्ण
