### kn: machine-drafted, awaiting review by native speakers.

moderation-title = ಮಾಡರೇಶನ್
moderation-unnamed = ಸಮುದಾಯ
moderation-epoch = ಯುಗ { $epoch }
moderation-close = ಮುಚ್ಚಿ
moderation-tab-members = ಸದಸ್ಯರು
moderation-tab-policies = ನೀತಿಗಳು
moderation-search = ಸದಸ್ಯರನ್ನು ಹುಡುಕಿ...
moderation-ago-unknown = ತಿಳಿದಿಲ್ಲ
moderation-ago-seconds = { $count } ಸೆ
moderation-ago-minutes = { $count } ನಿ
moderation-ago-hours = { $count } ಗಂ
moderation-ago-days = { $count } ದಿ
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } ವ
moderation-raid = { $count ->
    [one] ರೇಡ್: { $count } ಖಾತೆ ಗುರುತಿಸಲಾಗಿದೆ.
   *[other] ರೇಡ್: { $count } ಖಾತೆಗಳನ್ನು ಗುರುತಿಸಲಾಗಿದೆ.
}
moderation-raid-cohort = { $count } ಖಾತೆಗಳು “{ $sample }” ಪೋಸ್ಟ್ ಮಾಡಿವೆ.
moderation-raid-burst = { $count } ಜನರು ಪರಸ್ಪರ { $span } ಅಂತರದೊಳಗೆ ಸೇರಿದ್ದಾರೆ.
moderation-raid-unticked = ಅವರ ಟಿಕ್ ಮೊದಲಿಗೆ ತೆಗೆದಿರುತ್ತದೆ, ಆದ್ದರಿಂದ ತೆಗೆದುಹಾಕಲ್ಪಡುವವರು ಅವರೇ.
moderation-publishing = ಪ್ರಕಟಿಸಲಾಗುತ್ತಿದೆ. ಮುಗಿಯುವವರೆಗೆ ಇದನ್ನು ತೆರೆದೇ ಇಡಿ.
moderation-stat-members = ಸದಸ್ಯರು
moderation-stat-trusted = ವಿಶ್ವಾಸಾರ್ಹ
moderation-stat-staff = ಸಿಬ್ಬಂದಿ
moderation-stat-flagged = ಗುರುತಿಸಲಾದವರು
moderation-filter-all = ಎಲ್ಲರೂ
moderation-filter-removing = ತೆಗೆದುಹಾಕಲಾಗುವವರು
moderation-filter-staying = ಉಳಿಯುವವರು
moderation-kept-note = ಡೀಫಾಲ್ಟ್ ಆಗಿ ಎಲ್ಲರನ್ನೂ ಉಳಿಸಲಾಗುತ್ತದೆ. ಮುಂದಿನ ಕೀ ಬದಲಾವಣೆಯಲ್ಲಿ ಯಾರನ್ನಾದರೂ ಕಡಿತಗೊಳಿಸಲು ಅವರ ಟಿಕ್ ತೆಗೆಯಿರಿ.
moderation-no-match = ಯಾವುದೇ ಸದಸ್ಯರು ಹೊಂದಿಕೆಯಾಗಿಲ್ಲ.
moderation-protected = ರಕ್ಷಿತ
moderation-badge-owner = ಮಾಲೀಕರು
moderation-badge-you = ನೀವು
moderation-badge-staff = ಸಿಬ್ಬಂದಿ
moderation-badge-regular = ನಿಯಮಿತ
moderation-badge-check = ಪರಿಶೀಲಿಸಿ
moderation-meta-here = ಇಲ್ಲಿರುವ ಅವಧಿ <b>{ $age }</b>
moderation-meta-age-unknown = ಅವಧಿ ತಿಳಿದಿಲ್ಲ
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> ಸಂದೇಶ
   *[other] <b>{ $count }</b> ಸಂದೇಶಗಳು
}
moderation-meta-distinct = <b>{ $count }</b> ವಿಭಿನ್ನ
moderation-meta-via = ಮೂಲ: { $label }
moderation-staying = ಉಳಿಯುವವರು <b>{ $count }</b>
moderation-removing = ತೆಗೆದುಹಾಕಲಾಗುವವರು <b>{ $count }</b>
moderation-banlist = ನಿಷೇಧ ಪಟ್ಟಿ { $count }/{ $max }
moderation-revoke = { $count ->
    [one] { $count } ಆಹ್ವಾನ ರದ್ದುಪಡಿಸಿ
   *[other] { $count } ಆಹ್ವಾನಗಳನ್ನು ರದ್ದುಪಡಿಸಿ
}
moderation-no-invites = ಆಹ್ವಾನ ಲಿಂಕ್‌ಗಳಿಲ್ಲ
moderation-remove-rotate = { $count } ಜನರನ್ನು ತೆಗೆದು ಕೀ ಬದಲಿಸಿ
moderation-rotate = ಕೀಗಳನ್ನು ಬದಲಿಸಿ
moderation-ban-rotate-count = { $count } ಜನರನ್ನು ನಿಷೇಧಿಸಿ ಕೀ ಬದಲಿಸಿ
moderation-ban-rotate = ನಿಷೇಧಿಸಿ ಕೀ ಬದಲಿಸಿ
moderation-banlist-full = { $room ->
    [one] ನಿಷೇಧ ಪಟ್ಟಿಯ ಮಿತಿ { $max }; { $room } ಸ್ಥಾನ ಮಾತ್ರ ಖಾಲಿಯಿದೆ. ಬದಲಿಗೆ ಕೀ ಬದಲಿಸಿ: ಅದಕ್ಕೆ ಮಿತಿಯಿಲ್ಲ.
   *[other] ನಿಷೇಧ ಪಟ್ಟಿಯ ಮಿತಿ { $max }; { $room } ಸ್ಥಾನಗಳು ಮಾತ್ರ ಖಾಲಿಯಿವೆ. ಬದಲಿಗೆ ಕೀ ಬದಲಿಸಿ: ಅದಕ್ಕೆ ಮಿತಿಯಿಲ್ಲ.
}
moderation-revoke-title = ಪ್ರತಿ ಆಹ್ವಾನ ಲಿಂಕ್ ರದ್ದುಪಡಿಸಿ
moderation-revoke-text = { $count ->
    [one] ಸಾರ್ವಜನಿಕ ಆಹ್ವಾನ ಲಿಂಕ್ ನಿವೃತ್ತಗೊಳಿಸಬೇಕೇ? ಅದನ್ನು ಹೊಂದಿರುವವರು ಇನ್ನು ಸೇರಲಾಗದು. ಈಗಿರುವ ಸದಸ್ಯರ ಮೇಲೆ ಪರಿಣಾಮವಿಲ್ಲ.
   *[other] ಎಲ್ಲಾ { $count } ಸಾರ್ವಜನಿಕ ಆಹ್ವಾನ ಲಿಂಕ್‌ಗಳನ್ನು ನಿವೃತ್ತಗೊಳಿಸಬೇಕೇ? ಅವನ್ನು ಹೊಂದಿರುವವರು ಇನ್ನು ಸೇರಲಾಗದು. ಈಗಿರುವ ಸದಸ್ಯರ ಮೇಲೆ ಪರಿಣಾಮವಿಲ್ಲ.
}
moderation-remove-title = ಸದಸ್ಯರನ್ನು ತೆಗೆದು ಕೀ ಬದಲಿಸಿ
moderation-remove-text = { $count ->
    [one] ಸಮುದಾಯದಿಂದ { $count } ಸದಸ್ಯರನ್ನು ತೆಗೆದುಹಾಕಿ, ಉಳಿದ { $kept } ಜನರು ಮಾತ್ರ ಅನುಸರಿಸಬಲ್ಲ ಹೊಸ ಯುಗ ರಚಿಸಬೇಕೇ? ಅವರನ್ನು ಎಲ್ಲರ ಸದಸ್ಯರ ಪಟ್ಟಿಯಿಂದ ತೆಗೆಯಲಾಗುತ್ತದೆ ಮತ್ತು ನಿಷೇಧಿಸದೆಯೇ ಪ್ರವೇಶ ಕಳೆದುಕೊಳ್ಳುತ್ತಾರೆ.
   *[other] ಸಮುದಾಯದಿಂದ { $count } ಸದಸ್ಯರನ್ನು ತೆಗೆದುಹಾಕಿ, ಉಳಿದ { $kept } ಜನರು ಮಾತ್ರ ಅನುಸರಿಸಬಲ್ಲ ಹೊಸ ಯುಗ ರಚಿಸಬೇಕೇ? ಅವರನ್ನು ಎಲ್ಲರ ಸದಸ್ಯರ ಪಟ್ಟಿಯಿಂದ ತೆಗೆಯಲಾಗುತ್ತದೆ ಮತ್ತು ನಿಷೇಧಿಸದೆಯೇ ಪ್ರವೇಶ ಕಳೆದುಕೊಳ್ಳುತ್ತಾರೆ.
}
moderation-remove-slow = ಇದು ಪ್ರತಿ ಸದಸ್ಯರಿಗೆ ಒಂದು ತೆಗೆಯುವಿಕೆ ಪ್ರಕಟಿಸುತ್ತದೆ, ಆದ್ದರಿಂದ { $count } ಜನರಿಗೆ ಸ್ವಲ್ಪ ಸಮಯ ಹಿಡಿಯುತ್ತದೆ.
moderation-rotate-title = ಕೀಗಳನ್ನು ಬದಲಿಸಿ
moderation-rotate-text = ಸದ್ಯ ಸಮುದಾಯದಲ್ಲಿರುವ ಎಲ್ಲರಿಗೂ ಹೊಸ ಯುಗ ರಚಿಸಿ. ಆಹ್ವಾನ ಲಿಂಕ್ ಸೋರಿಕೆಯಾಗಿದ್ದರೂ ಸದಸ್ಯರೆಲ್ಲ ನಿಜವಾದವರಾಗಿದ್ದಾಗ ಇದನ್ನು ಬಳಸಿ.
moderation-links-live = { $count ->
    [one] 1 ಆಹ್ವಾನ ಲಿಂಕ್ ಇನ್ನೂ ಸಕ್ರಿಯವಾಗಿದೆ. ಅದನ್ನು ಹೊಂದಿರುವವರು ಇದರ ನಂತರ ತಕ್ಷಣ ಮತ್ತೆ ಸೇರಬಹುದು. ಮೊದಲು ಅದನ್ನು ರದ್ದುಪಡಿಸಿ.
   *[other] { $count } ಆಹ್ವಾನ ಲಿಂಕ್‌ಗಳು ಇನ್ನೂ ಸಕ್ರಿಯವಾಗಿವೆ. ಅವನ್ನು ಹೊಂದಿರುವವರು ಇದರ ನಂತರ ತಕ್ಷಣ ಮತ್ತೆ ಸೇರಬಹುದು. ಮೊದಲು ಅವನ್ನು ರದ್ದುಪಡಿಸಿ.
}
moderation-ban-title = ನಿಷೇಧಿಸಿ ಕೀ ಬದಲಿಸಿ
moderation-ban-text = { $count ->
    [one] { $count } ಸದಸ್ಯರನ್ನು ನಿಷೇಧಿಸಿ ಅವರ ಸುತ್ತ ಕೀಗಳನ್ನು ಬದಲಿಸಬೇಕೇ? ಅವರನ್ನು ನಿಷೇಧ ಪಟ್ಟಿಗೆ ಸೇರಿಸಲಾಗುತ್ತದೆ, ಎಲ್ಲಾ ಪಾತ್ರಗಳನ್ನು ತೆಗೆಯಲಾಗುತ್ತದೆ, ನಿಷೇಧ ತೆಗೆಯುವವರೆಗೆ ಮತ್ತೆ ಸೇರಲಾರರು.
   *[other] { $count } ಸದಸ್ಯರನ್ನು ನಿಷೇಧಿಸಿ ಅವರ ಸುತ್ತ ಕೀಗಳನ್ನು ಬದಲಿಸಬೇಕೇ? ಅವರನ್ನು ನಿಷೇಧ ಪಟ್ಟಿಗೆ ಸೇರಿಸಲಾಗುತ್ತದೆ, ಎಲ್ಲಾ ಪಾತ್ರಗಳನ್ನು ತೆಗೆಯಲಾಗುತ್ತದೆ, ನಿಷೇಧ ತೆಗೆಯುವವರೆಗೆ ಮತ್ತೆ ಸೇರಲಾರರು.
}
moderation-revoking = ಆಹ್ವಾನ ಲಿಂಕ್‌ಗಳನ್ನು ರದ್ದುಪಡಿಸಲಾಗುತ್ತಿದೆ…
moderation-revoked = { $count ->
    [one] { $count } ಆಹ್ವಾನ ಲಿಂಕ್ ರದ್ದುಪಡಿಸಲಾಗಿದೆ
   *[other] { $count } ಆಹ್ವಾನ ಲಿಂಕ್‌ಗಳನ್ನು ರದ್ದುಪಡಿಸಲಾಗಿದೆ
}
moderation-revoked-some = ರದ್ದುಪಡಿಸಿದವು: { $count }, ವಿಫಲ: { $failed }
moderation-revoke-failed = ರದ್ದುಪಡಿಸಲಾಗಲಿಲ್ಲ
moderation-banning = { $count } ಜನರನ್ನು ನಿಷೇಧಿಸಲಾಗುತ್ತಿದೆ…
moderation-removing-progress = ತೆಗೆದುಹಾಕಲಾಗುತ್ತಿದೆ { $done }/{ $total }
moderation-removing-percent = { $percent }% — ಮುಗಿಯುವವರೆಗೆ ಇದನ್ನು ತೆರೆದೇ ಇಡಿ.
moderation-rotating = ಕೀಗಳನ್ನು ಬದಲಿಸಲಾಗುತ್ತಿದೆ…
moderation-banned = { $count } ಜನರನ್ನು ನಿಷೇಧಿಸಿ ಕೀ ಬದಲಿಸಲಾಗಿದೆ.
moderation-removed = { $count } ಜನರನ್ನು ತೆಗೆದು ಕೀ ಬದಲಿಸಲಾಗಿದೆ.
moderation-removed-refused = { $count } ಜನರನ್ನು ತೆಗೆದು ಕೀ ಬದಲಿಸಲಾಗಿದೆ. ನಿರಾಕರಿಸಿದವರು: { $refused }.
moderation-rotated = ಕೀಗಳನ್ನು ಬದಲಿಸಲಾಗಿದೆ.
moderation-ban-failed = ನಿಷೇಧಿಸಲಾಗಲಿಲ್ಲ
moderation-ban-unrotated = ನಿಷೇಧಿಸಲಾಗಿದೆ, ಆದರೆ ಕೀಗಳು ಬದಲಾಗಿಲ್ಲ
moderation-ban-unrotated-text = { $count ->
    [one] { $count } ಖಾತೆ ನಿಷೇಧಿತವಾಗಿದೆ ಮತ್ತು ಪೋಸ್ಟ್ ಮಾಡಲಾಗದು. ಕೀ ಬದಲಾವಣೆ ಆಗುವವರೆಗೆ ಅದರಲ್ಲಿ ಪ್ರಸ್ತುತ ಕೀ ಇದ್ದು ಓದಬಹುದು. ಮುಗಿಸಲು ಕೀಗಳನ್ನು ಬದಲಿಸಿ ಬಳಸಿ.
   *[other] { $count } ಖಾತೆಗಳು ನಿಷೇಧಿತವಾಗಿವೆ ಮತ್ತು ಪೋಸ್ಟ್ ಮಾಡಲಾಗದು. ಕೀ ಬದಲಾವಣೆ ಆಗುವವರೆಗೆ ಅವುಗಳಲ್ಲಿ ಪ್ರಸ್ತುತ ಕೀ ಇದ್ದು ಓದಬಹುದು. ಮುಗಿಸಲು ಕೀಗಳನ್ನು ಬದಲಿಸಿ ಬಳಸಿ.
}
moderation-remove-failed = ತೆಗೆಯುವಿಕೆ ಪೂರ್ಣಗೊಳಿಸಲಾಗಲಿಲ್ಲ
moderation-no-data = ಮಾಡರೇಶನ್ ಡೇಟಾ ಇಲ್ಲ.
