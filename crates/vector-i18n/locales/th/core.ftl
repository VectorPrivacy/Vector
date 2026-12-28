### th: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = การอัปโหลดค้าง: { $server } ไม่รับข้อมูลเลยนาน { $seconds } วินาที (ส่งแล้ว { $sent } จาก { $total } ไบต์)
core-upload-stalled-received-all-bytes = การอัปโหลดค้าง: { $server } ได้รับครบทั้ง { $total } ไบต์ แต่ไม่ตอบกลับภายใน { $seconds } วินาที
core-upload-request-failed = คำขออัปโหลดล้มเหลว: { $error }
core-upload-no-upload-attempts-were = ไม่ได้พยายามอัปโหลด
core-upload-accepted-upload-but-blob = { $server } รับการอัปโหลดแล้ว แต่ดึงไฟล์กลับมาไม่ได้
core-upload-no-media-server-configured = ยังไม่ได้ตั้งค่าเซิร์ฟเวอร์สื่อ
core-upload-accept-files = { $host } ไม่รับไฟล์ประเภท { $kind }
core-upload-refused-files-before = { $host } เคยปฏิเสธไฟล์ขนาด { $size } มาก่อน
core-upload-today-upload-allowance-used = โควตาอัปโหลดวันนี้ { $limit } บน { $host } ใช้หมดแล้ว (อัปโหลดไปแล้ว { $used }) โควตาจะรีเซ็ตเที่ยงคืน UTC
core-upload-today-s-upload-allowance-on-is = โควตาอัปโหลดวันนี้บน { $host } ใช้หมดแล้ว โควตาจะรีเซ็ตเที่ยงคืน UTC
core-upload-storage-full-delete-some = พื้นที่เก็บข้อมูลของคุณบน { $host } เต็มแล้ว ({ $used } จาก { $limit }) ลบไฟล์บางส่วนที่นั่น หรือใช้เซิร์ฟเวอร์อื่น
core-upload-storage-full = พื้นที่เก็บข้อมูลของคุณบน { $host } เต็มแล้ว
core-upload-allows-files-up-account = { $host } อนุญาตไฟล์ขนาดไม่เกิน { $limit } สำหรับบัญชีของคุณ
core-upload-accept-file-large = { $host } ไม่รับไฟล์ขนาดใหญ่เท่านี้
core-upload-accept-kind-file = { $host } ไม่รับไฟล์ประเภทนี้
core-upload-only-takes-uploads-from = { $host } รับอัปโหลดจากบัญชี Vector ที่รู้จักเท่านั้น { $detail }
core-upload-rate-limiting-try-again = { $host } จำกัดอัตราคำขอของคุณ ลองอีกครั้งใน { $seconds } วินาที
core-upload-is-rate-limiting-you-try-again = { $host } จำกัดอัตราคำขอของคุณ ลองอีกครั้งในอีกสักครู่
core-upload-out-space = { $host } พื้นที่เต็มแล้ว
core-upload-blocked-file = { $host } บล็อกไฟล์นี้
core-upload-vector-checking-time-relays = Vector กำลังตรวจสอบเวลากับรีเลย์ของคุณ ลองอีกครั้งในอีกสักครู่
core-upload-turn-decentralised-clock-settings = เปิดนาฬิกาแบบกระจายศูนย์ในการตั้งค่า หรือตั้งนาฬิกาของอุปกรณ์นี้ให้อัปเดตอัตโนมัติ
core-upload-rejected-upload-signature-timestamp = { $host } ปฏิเสธเวลาในลายเซ็นการอัปโหลด — นาฬิกาของอุปกรณ์นี้อาจไม่ตรง
core-upload-rejected-upload-authorization = { $host } ปฏิเสธการอนุญาตอัปโหลด ({ $detail })
core-upload-hit-internal-error = { $host } เกิดข้อผิดพลาดภายใน
core-upload-refused-vector-upload-signature = { $host } ปฏิเสธลายเซ็นอัปโหลดของ Vector ({ $detail })
core-upload-having-trouble-http = { $host } มีปัญหา (HTTP { $status })
core-upload-request-failed-short = คำขออัปโหลดล้มเหลว
core-upload-cancelled = ยกเลิกการอัปโหลดแล้ว
core-upload-stalled = การอัปโหลดค้าง
core-upload-stopped-accepting-file-mid = { $host } หยุดรับไฟล์กลางคัน
core-upload-could-not-reached = เชื่อมต่อ { $host } ไม่ได้
core-upload-altered-file-instead-storing = { $host } แก้ไขไฟล์แทนที่จะเก็บไฟล์ตามเดิม
core-upload-no-media-server-is-configured-add = ยังไม่ได้ตั้งค่าเซิร์ฟเวอร์สื่อ เพิ่มได้ที่ การตั้งค่า → เครือข่าย
core-upload-no-media-server-accepted = ไม่มีเซิร์ฟเวอร์สื่อใดรับไฟล์นี้:
core-upload-i2p-only-media-servers = I2P-Only เปิดอยู่ เซิร์ฟเวอร์สื่อของคุณจึงถูกปิด
core-upload-take-uploads-from-account = { $host } ไม่รับอัปโหลดจากบัญชีนี้
core-upload-allows-files-up = { $host } อนุญาตไฟล์ขนาดไม่เกิน { $bytes }
core-upload-invalid-server-url = URL เซิร์ฟเวอร์ไม่ถูกต้อง: { $error }
core-upload-clock-slow = { $host } แจ้งว่านาฬิกาของอุปกรณ์นี้ช้าไปประมาณ { $span } { $hint }
core-upload-clock-fast = { $host } แจ้งว่านาฬิกาของอุปกรณ์นี้เร็วไปประมาณ { $span } { $hint }
core-span-seconds = { $count ->
   *[other] { $count } วินาที
}
core-span-minutes = { $count ->
   *[other] { $count } นาที
}
core-span-hours = { $count ->
   *[other] { $count } ชั่วโมง
}
core-span-days = { $count ->
   *[other] { $count } วัน
}

core-media-server-url-cannot-empty = URL ต้องไม่ว่าง
core-media-server-url-must-use-https = URL ต้องขึ้นต้นด้วย https:// หรือ http://
core-media-server-url-must-include-host = URL ต้องมีโฮสต์
core-media-server-invalid-url = URL ไม่ถูกต้อง: { $error }

core-reaction-message-reached-reaction-limit = ข้อความนี้มีรีแอคชันครบจำนวนสูงสุดแล้ว
core-reaction-used-all-new-reactions = คุณใช้รีแอคชันใหม่กับข้อความนี้ครบแล้ว

core-call-calls-not-available = ใช้การโทรไม่ได้
core-call-voice-available-platform-yet = แพลตฟอร์มนี้ยังไม่รองรับเสียง
core-call-not-available-platform = แพลตฟอร์มนี้ไม่รองรับ
core-call-not-valid-npub = npub ไม่ถูกต้อง
core-call-leave-voice-channel-first = ออกจากช่องเสียงก่อน
core-call-already-call = อยู่ในสายอยู่แล้ว
core-call-no-incoming-call-accept = ไม่มีสายเรียกเข้าให้รับ
core-call-no-call = ไม่มีสาย
core-call-they-cannot-receive-video = อีกฝ่ายรับวิดีโอไม่ได้
core-call-their-vector-cannot-play = Vector ของอีกฝ่ายเล่นวิดีโอของคุณไม่ได้ เวอร์ชันใหม่กว่าเล่นได้
core-call-screen-recording-off-vector = การบันทึกหน้าจอปิดอยู่สำหรับ Vector ในการตั้งค่าระบบ

core-voice-not-call = ไม่ได้อยู่ในสายนี้
core-voice-unavailable = ใช้เสียงไม่ได้: { $error }
core-voice-end-call-first = วางสายก่อน
core-voice-channel = นี่ไม่ใช่ช่องเสียง
core-voice-channel-key-hasn-arrived = คีย์ของช่องนี้ยังมาไม่ถึง
core-voice-connect-channel = คุณเชื่อมต่อช่องนี้ไม่ได้
core-voice-share-video-channel = คุณแชร์วิดีโอในช่องนี้ไม่ได้
core-voice-not-in-that-call = ไม่ได้อยู่ในสายนั้น
core-voice-moderator-muted-call = ผู้ดูแลปิดเสียงคุณในสายนี้
core-voice-moderator-deafened-call = ผู้ดูแลปิดการได้ยินของคุณในสายนี้
core-voice-video-ready-call-yet = วิดีโอในสายนี้ยังไม่พร้อม
core-voice-they-share-video-here = อีกฝ่ายแชร์วิดีโอที่นี่ไม่ได้
core-voice-no-such-channel = ไม่มีช่องนี้

core-preset-one-message = { $count ->
   *[other] { $count } ครั้ง
} ในข้อความเดียว
core-preset-window = { $count ->
   *[other] { $count } ครั้ง
} ในช่วงเวลาที่กำหนด
core-preset-trips = ทริกเกอร์เมื่อถึง { $thresholds }
core-preset-list-matched-whole-words = { $count ->
   *[other] { $count } คำ
}ในรายการ จับคู่เฉพาะคำที่ตรงทั้งคำ เว้นแต่ครอบด้วย *
core-preset-link-domains = โดเมนของลิงก์
core-preset-blocked-subdomains-included = บล็อก { $count ->
   *[other] { $count } โดเมน
} รวมโดเมนย่อย
core-preset-same-message-repeated = ข้อความเดิมซ้ำ
core-preset-one-account-posting-same = บัญชีเดียวโพสต์เรื่องเดิมซ้ำแล้วซ้ำอีกภายใน { $minutes ->
   *[other] { $minutes } นาที
} ตัวพิมพ์ใหญ่เล็ก เครื่องหมายวรรคตอน และตัวเลขจะไม่นับ จึงแก้เพื่อเลี่ยงไม่ได้
core-preset-one-account-posting-the-same-thing = บัญชีเดียวโพสต์เรื่องเดิมซ้ำแล้วซ้ำอีก ตัวพิมพ์ใหญ่เล็ก เครื่องหมายวรรคตอน และตัวเลขจะไม่นับ จึงแก้เพื่อเลี่ยงไม่ได้
core-preset-posting-too-fast = โพสต์เร็วเกินไป
core-preset-one-account-messages-counted = นับข้อความของบัญชีเดียวในช่วง { $seconds ->
   *[other] { $seconds } วินาที
} ไม่ว่าจะพิมพ์อะไร
core-preset-mass-tagging = แท็กจำนวนมาก
core-preset-how-many-distinct-people = จำนวนคน "ที่ไม่ซ้ำกัน" ที่ข้อความเดียวกล่าวถึง การแท็กคนเดิมซ้ำนับเป็นหนึ่งครั้ง
core-preset-many-accounts-one-line = หลายบัญชี ข้อความเดียวกัน
core-preset-more-separate-accounts-posting = มี { $count } บัญชีขึ้นไปที่แยกกันโพสต์ข้อความเดียวกันพร้อมกัน นี่คือรูปแบบของเรด
core-preset-join-flood = เข้าร่วมพร้อมกันจำนวนมาก
core-preset-more-joins-within-minutes = เข้าร่วม { $count } ครั้งขึ้นไปภายใน { $minutes ->
   *[other] { $minutes } นาที
}
core-preset-new-account = บัญชีใหม่
core-preset-joined-less-than-hours = เข้าร่วมมาไม่ถึง { $hours ->
   *[other] { $hours } ชั่วโมง
}
core-preset-barely-posted = แทบไม่เคยโพสต์
core-preset-posted-most = โพสต์ไม่เกิน { $count ->
   *[other] { $count } ข้อความ
}
core-preset-someone-posts-word-from = มีคนโพสต์คำที่อยู่ในรายการของคุณ
core-preset-words-catch = คำที่ต้องการจับ
core-preset-one-per-line-use = หนึ่งคำต่อหนึ่งบรรทัด ใช้ *คำ* เพื่อจับคู่ภายในคำที่ยาวกว่า
core-preset-someone-posts-link-domain = มีคนโพสต์ลิงก์ไปยังโดเมนที่อยู่ในรายการของคุณ
core-preset-domains-block = โดเมนที่ต้องการบล็อก
core-preset-one-per-line-matches = หนึ่งโดเมนต่อหนึ่งบรรทัด จับคู่ทั้งโดเมนและโดเมนย่อย
core-preset-one-account-posting-same-thing-over-over = บัญชีเดียวโพสต์เรื่องเดิมซ้ำแล้วซ้ำอีกภายในครึ่งชั่วโมง ตัวพิมพ์ใหญ่เล็ก เครื่องหมายวรรคตอน และตัวเลขจะไม่นับ จึงแก้เพื่อเลี่ยงไม่ได้
core-preset-one-message-naming-crowd = ข้อความเดียวที่กล่าวถึงคนจำนวนมาก นับเฉพาะคนที่ไม่ซ้ำกัน การแท็กคนเดียวยี่สิบครั้งจึงนับเป็นหนึ่งคน — น่ารำคาญ แต่ไม่ใช่เรด
core-preset-one-account-posting-faster = บัญชีเดียวโพสต์เร็วกว่าที่คนทั่วไปพิมพ์ได้ ไม่ว่าจะพูดอะไร จับสแปมเมอร์ที่เปลี่ยนข้อความเพียงเล็กน้อยให้ดูต่างกันทุกครั้ง
core-preset-over-how-many-seconds = ภายในกี่วินาที
core-preset-span-counts-within-10 = ช่วงเวลาที่ใช้นับ 10 จับการพุ่งขึ้นอย่างฉับพลัน 60 จับการทะลักต่อเนื่อง
core-preset-separate-accounts-posting-same = หลายบัญชีที่แยกกันโพสต์ข้อความเดียวกันพร้อมกัน นี่คือรูปแบบของเรด
core-preset-vector-defaults = ค่าเริ่มต้นของ Vector
core-preset-raid-detection-running-here = การตรวจจับเรดทำงานอยู่ที่นี่แล้ว เปิดเพื่ออ่านทุกกฎ หรือบันทึกเวอร์ชันของคุณเอง
core-preset-swarm-fresh-accounts-posting = บัญชีใหม่จำนวนมากโพสต์ข้อความเดียวกัน
core-preset-built-anti-raid-policy = นโยบายป้องกันเรดในตัว: ตรวจจับเรดล่วงหน้าและแจ้งเตือนพร้อมรายชื่อผู้ต้องสงสัยให้จัดการได้ทันที
core-preset-what-these-rules-do = กฎเหล่านี้ทำอะไร
core-preset-every-rule-runs-here = ทุกกฎที่ทำงานที่นี่ ตามลำดับ
core-preset-how-much-takes-trip = ต้องถึงระดับใดกฎจึงทริกเกอร์ และผลลัพธ์มั่นใจแค่ไหน
core-preset-scam-links = ลิงก์หลอกลวง
core-preset-blocks-link-shorteners-redirectors = บล็อกตัวย่อลิงก์และตัวเปลี่ยนเส้นทางที่ใช้ซ่อนลิงก์หลอกลวง
core-preset-claim-airdrop-bit-ly = รับแอร์ดรอปของคุณที่ bit.ly/…
core-preset-only-catches-shorteners-bundled = จับเฉพาะตัวย่อลิงก์ในรายการที่มากับระบบ รวมถึงโดเมนที่คุณเพิ่ม
core-preset-also-block-these-domains = บล็อกโดเมนเหล่านี้ด้วย
core-preset-one-per-line-bundled = หนึ่งโดเมนต่อหนึ่งบรรทัด รายการตัวย่อลิงก์ที่มากับระบบรวมอยู่เสมอ
core-preset-never-flag-these-domains = ไม่ติดธงโดเมนเหล่านี้
core-preset-own-links-docs-anything = ลิงก์ของคุณเอง เอกสาร และสิ่งอื่นที่คุณไว้ใจ
core-preset-no-spam = ห้ามสแปม
core-preset-same-message-over-over = ข้อความเดิมซ้ำแล้วซ้ำอีก จากบัญชีเดียวหรือหลายบัญชี
core-preset-same-pitch-twelve-times = คำโฆษณาเดิมสิบสองครั้ง
core-preset-counts-shapes-not-words = นับรูปแบบ ไม่ใช่คำ: การเปลี่ยนตัวพิมพ์ใหญ่เล็ก เครื่องหมายวรรคตอน หรือตัวเลข ช่วยสแปมเมอร์ไม่ได้
core-preset-word-filter = ตัวกรองคำ
core-preset-any-list-words-choose = รายการคำใดก็ได้ที่คุณเลือก พร้อมข้อยกเว้นรายช่อง
core-preset-spoilers-slurs-scam-phrase = สปอยเลอร์ คำหยาบคาย หรือวลีหลอกลวง
core-preset-whole-words-default-filtering = ค่าเริ่มต้นจับเฉพาะทั้งคำ การกรองคำว่า "art" จึงไม่กระทบ "start"
core-preset-allowed-these-channels = อนุญาตในช่องเหล่านี้
core-preset-filter-ignores-these-channels = ตัวกรองจะข้ามช่องเหล่านี้ทั้งหมด
core-preset-mass-tagging-name = แท็กจำนวนมาก
core-preset-one-message-names-crowd = ข้อความเดียวที่กล่าวถึงคนจำนวนมาก ไม่ใช่คนใดคนหนึ่ง
core-preset-post-tagging-twelve-people = โพสต์ที่แท็กสิบสองคนพร้อมกัน
core-preset-counts-distinct-people-per = นับคนที่ไม่ซ้ำกันต่อข้อความ: การแท็กคนเดียวยี่สิบครั้งนับเป็นหนึ่ง เพราะก็คือหนึ่งคนจริง ๆ
core-preset-announcement-channels-where-tagging = ช่องประกาศที่การแท็กทุกคนคือจุดประสงค์
core-preset-rate-limit = จำกัดอัตรา
core-preset-too-many-messages-too = ข้อความจากบัญชีเดียวมากเกินไปในเวลาสั้น ๆ ไม่ว่าจะพูดอะไร
core-preset-twelve-messages-ten-seconds = สิบสองข้อความในสิบวินาที
core-preset-counts-messages-not-content = นับจำนวนข้อความ ไม่ดูเนื้อหา: คนพิมพ์เร็วในช่องที่คึกคักอาจโดนทริกเกอร์ จึงควรดูตัวอย่างก่อนเปิดใช้
core-preset-start-from-scratch = เริ่มจากศูนย์
core-preset-empty-policy-name-add = นโยบายเปล่า ตั้งชื่อ เพิ่มกฎที่ต้องการ และดูตัวอย่างก่อนเริ่มทำงานจริง
core-preset-whatever-community-actually-needs = สิ่งที่คอมมูนิตี้นี้ต้องการจริง ๆ
core-preset-policy-no-rules-catches = นโยบายที่ไม่มีกฎจะไม่จับอะไรเลย และตัวอย่างจะบอกคุณเช่นนั้น
core-preset-policy-name = ชื่อนโยบาย
core-preset-what-will-see-list = สิ่งที่คุณจะเห็นในรายการ
core-preset-add-many-like-any = เพิ่มได้ตามต้องการ กฎข้อใดข้อหนึ่งก็ตัดสินได้ด้วยตัวเอง
core-preset-these-channels-ignored-entirely = ช่องเหล่านี้จะถูกข้ามทั้งหมด
core-preset-new-policy = นโยบายใหม่
core-preset-words = คำ
core-preset-patterns = รูปแบบ
core-preset-rules = กฎ
core-preset-expressions = { $count ->
   *[other] { $count } นิพจน์
} ที่ใช้จับคู่กับแต่ละข้อความ
core-preset-hits = { $count ->
   *[other] { $count } ครั้ง
}
core-preset-then = { $first } จากนั้น { $next }

core-policy-posted-same-message-other = โพสต์ข้อความเดียวกับสมาชิกอื่นอีก { $count ->
   *[other] { $count } คน
} — “{ $quoted }”
core-policy-joined-burst = เข้าร่วมพร้อมกัน { $count } คน
core-policy-barely-posted = แทบไม่เคยโพสต์
core-policy-repeated-one-message-times = ส่งข้อความเดิมซ้ำ { $count ->
   *[other] { $count } ครั้ง
}
core-policy-posted-flagged-link = โพสต์ลิงก์ที่ติดธง { $count ->
   *[other] { $count } ลิงก์
}
core-policy-posted-flagged-link-s = โพสต์ลิงก์ที่ติดธง { $count ->
   *[other] { $count } ลิงก์
}: { $domains }
core-policy-used-time = ใช้ { $name } { $count ->
   *[other] ({ $count } ครั้ง)
}
core-policy-matched-rule = ตรงกับกฎ { $rule }
core-policy-long-standing-member = สมาชิกที่อยู่มานาน
core-policy-sent-messages = ส่ง { $count ->
   *[other] { $count } ข้อความ
} ภายใน { $seconds } วินาที

core-raid-community-owner = เจ้าของคอมมูนิตี้
core-raid-holds-role = มีบทบาท
core-raid-posted-same-message-other = โพสต์ข้อความเดียวกับสมาชิกอื่นอีก { $count ->
   *[other] { $count } คน
}
core-raid-joined-last-24h = เข้าร่วมภายใน 24 ชั่วโมงที่ผ่านมา
core-raid-never-posted = ไม่เคยโพสต์
core-raid-only-message = มีเพียง { $count ->
   *[other] { $count } ข้อความ
}
core-raid-repeats-one-message = ส่งข้อความเดิมซ้ำ
core-raid-long-standing-active-member = สมาชิกที่อยู่มานานและยังใช้งานอยู่
core-raid-varied-conversation-history = มีประวัติการสนทนาหลากหลาย

core-community-svg-supported-community-icons = ไม่รองรับ SVG สำหรับไอคอนหรือแบนเนอร์ของคอมมูนิตี้
core-community-relay-stopped-answering = รีเลย์หยุดตอบสนอง
core-community-still-connecting-wait-moment = { $network } ยังเชื่อมต่อไม่เสร็จ รอสักครู่แล้วลองอีกครั้ง
core-community-none-community-relays-reachable = ไม่มีรีเลย์ใดของคอมมูนิตี้นี้ที่เข้าถึงได้ผ่าน { $network }
core-community-no-relay-accepted-event = ไม่มีรีเลย์ใดรับอีเวนต์นี้
core-community-no-relay-accepted-the-event-within = ไม่มีรีเลย์ใดรับอีเวนต์ภายใน { $seconds } วินาที
core-community-only-community-staff-hold = มีเพียงทีมงานคอมมูนิตี้เท่านั้นที่ถือคีย์เขียนของคอมมูนิตี้นี้ ขอให้ผู้ดูแลระบบส่งการเลื่อนตำแหน่งของคุณใหม่
core-community-already-invite-link-labeled = คุณมีลิงก์เชิญที่ติดป้าย “{ $label }” อยู่แล้ว โปรดเลือกป้ายอื่น
core-community-needs-permission = { $action } ต้องมีสิทธิ์ { $permission }
core-community-category-needs-name = หมวดหมู่ต้องมีชื่อ
core-community-holds-most-categories = คอมมูนิตี้มีหมวดหมู่ได้ไม่เกิน { $max } หมวด
core-community-no-room-another-category = ไม่มีที่ว่างสำหรับหมวดหมู่เพิ่ม
core-community-no-room-between-those = ไม่มีที่ว่างระหว่างหมวดหมู่เหล่านั้น
core-community-no-room-between-those-channels = ไม่มีที่ว่างระหว่างช่องเหล่านั้น
core-community-category-sets-own-permissions = หมวดหมู่นี้ตั้งสิทธิ์ของตัวเอง ช่องในหมวดนี้จึงต้องใช้สิทธิ์จัดการบทบาทเพื่อแก้สิทธิ์เหล่านั้น
core-community-duplicate-private-channel-read = คุณทำสำเนาช่องส่วนตัวที่คุณอ่านไม่ได้
core-community-channel-permissions-set-above = ช่องนี้ตั้งสิทธิ์ไว้สูงกว่าบทบาทของคุณ มีเพียงผู้ที่อยู่เหนือคุณเท่านั้นที่ทำสำเนาได้
core-community-channel-made-but-not = สร้างช่องแล้ว แต่คัดลอกข้อมูลไปไม่ครบทุกอย่าง: { $error }
core-community-no-room-order-these = ไม่มีที่ว่างสำหรับจัดลำดับสิ่งเหล่านี้
core-community-making-channel-private-needs = การทำให้ช่องเป็นส่วนตัวต้องให้คอมมูนิตี้ใช้บทบาทระบบใหม่
core-community-only-edit-private-channel = คุณแก้ไขได้เฉพาะช่องส่วนตัวที่คุณอ่านได้
core-community-turn-view-channel-back = เปิด “ดูช่อง” ให้ทุกคนอีกครั้งก่อนทำให้ช่องนี้เป็นสาธารณะ
core-community-channel-public-every-member = ช่องนี้เป็นสาธารณะ: สมาชิกทุกคนอ่านได้อยู่แล้ว
core-community-channel-is-public-every-member-already = ช่องนี้เป็นสาธารณะ — สมาชิกทุกคนอ่านได้อยู่แล้ว
core-community-not-authorized-manage-channel = ไม่มีสิทธิ์จัดการการเข้าถึงช่องนี้
core-community-channel-no-permission-less = ช่องนี้ไม่มีบทบาทเข้าถึงที่ไม่ต้องใช้สิทธิ์ให้มอบ
core-community-channel-public-there-no = ช่องนี้เป็นสาธารณะ — ไม่มีสิทธิ์เข้าถึงให้เพิกถอน
core-community-owner-supreme-cannot-removed = เจ้าของมีอำนาจสูงสุดและถูกถอดออกไม่ได้
core-community-channel-access-role-not = บทบาทเข้าถึงของช่องนี้ยังไม่ถูกประมวลผล — ลองใหม่เมื่อ control plane พร้อมให้บริการ
core-community-we-hold-no-key = เราไม่มีคีย์ของช่องนี้ จึงหมุนคีย์ไม่ได้
core-community-roster-read-whole-no = อ่านรายชื่อได้ไม่ครบ จึงยังไม่ได้หมุนคีย์ช่องใดเลย
core-community-the-roster-couldn-t-be-read = อ่านรายชื่อได้ไม่ครบ จึงยังไม่ได้หมุนคีย์ช่องใดเลย จะลองใหม่ในรอบถัดไป
core-community-too-many-invite-links = ลิงก์เชิญมากเกินกว่าจะซิงค์ได้: เพิกถอนบางลิงก์หรือรอให้หมดอายุก่อน
core-community-private-channel-key-not = คีย์ของช่องส่วนตัวนี้ยังมาไม่ถึง
core-community-copy-invite-list-read = อ่านสำเนารายการลิงก์เชิญของคุณไม่ได้ จึงไม่เขียนทับ: { $error }
core-community-channel-pins-sealed-under = หมุดของช่องนี้ถูกปิดผนึกด้วยคีย์ที่คุณไม่มี การปักหมุดจะลบหมุดเหล่านั้น
core-community-channel-already-holds-pins = ช่องนี้มีหมุดครบ { $max } อันแล้ว เลิกปักหมุดอันหนึ่งก่อน
core-dm-already-holds-pins = แชทนี้ปักหมุดครบ { $max } รายการแล้ว เลิกปักหมุดหนึ่งรายการก่อน
core-community-message-not-found-device = ไม่พบข้อความในประวัติของอุปกรณ์นี้
core-community-message-wrap-no-longer = รีเลย์ของคอมมูนิตี้นี้ไม่ให้บริการ wrap ของข้อความนี้แล้ว
core-community-message-from-key-epoch = ข้อความนั้นมาจากยุคของคีย์ที่อุปกรณ์นี้ไม่มีแล้ว
core-community-message-seal-form-cannot = ปักหมุดข้อความที่อยู่ในรูปแบบ seal นี้ไม่ได้
core-community-message-proof-did-not = หลักฐานยืนยันของข้อความนี้ไม่ผ่านการตรวจสอบ
core-community-message-from-root-epoch = ข้อความนั้นมาจากยุครากที่อุปกรณ์นี้ไม่มีแล้ว
core-community-no-invite-list-found = ไม่พบรายการลิงก์เชิญให้เพิกถอน
core-community-control-plane-read-whole = อ่าน Control Plane ได้ไม่ครบ
core-community-invite-expired = คำเชิญนี้หมดอายุแล้ว
core-community-invite-link-been-revoked = ลิงก์เชิญนี้ถูกเพิกถอนแล้ว
core-community-invite-bundle-not-found = ไม่พบชุดคำเชิญบนรีเลย์
core-community-timed-out-here-until = คุณถูกจำกัดชั่วคราวที่นี่จนถึง { $time }
core-community-not-authorized-kick-member = ไม่มีสิทธิ์เตะสมาชิกคนนี้ออก
core-community-only-time-out-members = คุณจำกัดชั่วคราวได้เฉพาะสมาชิกที่อยู่ต่ำกว่าคุณ โดยใช้สิทธิ์จำกัดชั่วคราวสมาชิก
core-community-nickname-hold-line-breaks = ชื่อเล่นต้องไม่มีการขึ้นบรรทัดใหม่หรืออักขระควบคุม
core-community-nickname-most-characters = ชื่อเล่นยาวได้ไม่เกิน { $max } ตัวอักษร
core-community-change-nickname-here = คุณเปลี่ยนชื่อเล่นที่นี่ไม่ได้
core-community-only-change-nicknames-members = คุณเปลี่ยนชื่อเล่นได้เฉพาะสมาชิกที่อยู่ต่ำกว่าคุณ โดยใช้สิทธิ์จัดการชื่อเล่น
core-community-do-not-outrank-member = คุณมีตำแหน่งไม่สูงกว่าสมาชิกคนนี้
core-community-rescuing-stranded-members-requires = การกู้สมาชิกที่ตกค้างต้องมีสิทธิ์หมุนคีย์ (เจ้าของหรือสิทธิ์แบนสมาชิก)
core-community-rescue-requires-split-community = การกู้ต้องใช้กับคอมมูนิตี้แบบแยก (ไม่มี control pk)
core-community-dissolved-accepts-no-new = คอมมูนิตี้นี้ถูกยุบแล้ว — ไม่รับการดำเนินการดูแลใหม่
core-community-hide-message-channel = คุณซ่อนข้อความนั้นในช่องนี้ไม่ได้
core-community-hide-system-channel = คุณซ่อนข้อความระบบในช่องนี้ไม่ได้
core-community-only-owner-dissolve-community = มีเพียงเจ้าของเท่านั้นที่ยุบคอมมูนิตี้ได้
core-community-been-dissolved-cannot-founded = คอมมูนิตี้นี้ถูกยุบแล้ว ก่อตั้งใหม่ไม่ได้
core-community-founding-requires-ban-permission = การก่อตั้งใหม่ต้องมีสิทธิ์แบนสมาชิก และมีตำแหน่งสูงกว่าสมาชิกที่ถูกถอดทุกคน
core-community-control-plane-too-deep = control plane ของคอมมูนิตี้ลึกเกินกว่าจะอ่านได้ครบในตอนนี้ จึงหยุดการก่อตั้งใหม่เพื่อไม่ให้สมาชิกคนใดถูกทิ้งไว้
core-community-do-member = คุณทำเช่นนั้นกับสมาชิกคนนี้ไม่ได้
core-community-move-them-voice-channel = ย้ายพวกเขาไปยังช่องเสียง
core-community-banned-from-community = คุณถูกแบนจากคอมมูนิตี้นี้
core-community-fragment-would-not-open = เปิดชิ้นส่วนหนึ่งไม่ได้ และอาจเป็นสำเนาล่าสุด — ปฏิเสธการเขียน
core-community-no-relay-we-write = ไม่มีรีเลย์ที่เราเขียนถึงตอบการอ่าน
core-community-hold-fragments-refusing-rewrite = มี { $count } จาก { $total } ชิ้นส่วน — ปฏิเสธการเขียนทับชุดที่เรายังอ่านไม่ครบ
core-community-tombstone-published-but-relays = เผยแพร่ tombstone แล้ว แต่ไม่พบบนรีเลย์
core-community-admin-rights-synced-device = สิทธิ์ผู้ดูแลระบบของคุณยังไม่ซิงค์บนอุปกรณ์นี้ — เปิดคอมมูนิตี้ใหม่แล้วลองอีกครั้ง
core-community-founded-mid-action-epoch = คอมมูนิตี้ก่อตั้งใหม่ระหว่างดำเนินการ (ยุค { $old } -> { $new }) โปรดลองอีกครั้ง
core-community-hold-community-staff-write = คุณไม่มีคีย์เขียนของทีมงานคอมมูนิตี้นี้ จึงเลื่อนตำแหน่งเป็นทีมงานยังไม่ได้
core-community-held-staff-write-key = คีย์เขียนของทีมงานคอมมูนิตี้นี้เสียหาย ซิงค์ใหม่ก่อนเลื่อนตำแหน่ง
core-community-only-community-owner-grant = มีเพียงเจ้าของคอมมูนิตี้เท่านั้นที่มอบ @admin ได้
core-community-only-community-owner-revoke = มีเพียงเจ้าของคอมมูนิตี้เท่านั้นที่เพิกถอน @admin ได้
core-community-managing-roles-needs-manage = การจัดการบทบาทต้องมีสิทธิ์จัดการบทบาท
core-community-role-current-state-could = ดึงสถานะปัจจุบันของบทบาทนี้ไม่ได้ ลองอีกครั้งเมื่อรีเลย์พร้อมให้บริการ control plane
core-community-holds-most-roles = คอมมูนิตี้มีบทบาทได้ไม่เกิน { $max } บทบาท
core-community-there-no-room-beneath = ไม่มีที่ว่างใต้บทบาทของคุณสำหรับบทบาทใหม่ จัดลำดับบทบาทก่อน
core-community-give-role-permissions-hold = คุณมอบสิทธิ์ที่คุณไม่มีให้บทบาทไม่ได้
core-community-only-edit-roles-beneath = คุณแก้ไขได้เฉพาะบทบาทที่อยู่ต่ำกว่าบทบาทของคุณ
core-community-role-channel-changed-once = เปลี่ยนช่องของบทบาทไม่ได้หลังจากสร้างแล้ว
core-community-move-permissions-hold = คุณย้าย "{ $role }" ไม่ได้: บทบาทนี้มีสิทธิ์ที่คุณไม่มี
core-community-still-uses-legacy-roster = คอมมูนิตี้นี้ยังใช้รายชื่อแบบเดิม
core-community-roles-read-try-again = อ่านบทบาทของคอมมูนิตี้ไม่ได้ โปรดลองอีกครั้ง
core-community-no-room-left-bottom = ไม่มีที่ว่างเหลือที่ด้านล่าง จัดลำดับบทบาทก่อน
core-community-only-move-roles-beneath = คุณย้ายได้เฉพาะบทบาทที่อยู่ต่ำกว่าบทบาทของคุณ ไปยังตำแหน่งที่ต่ำกว่าบทบาทของคุณ
core-community-no-room-between-those-roles-move = ไม่มีที่ว่างระหว่างบทบาทเหล่านั้น ย้ายบทบาทข้างเคียงก่อน
core-community-moving-there-would-take = การย้าย "{ $role }" ไปที่นั่นจะริบบทบาทจากสมาชิกที่คุณมอบให้ไม่ได้
core-community-only-delete-roles-beneath = คุณลบได้เฉพาะบทบาทที่อยู่ต่ำกว่าบทบาทของคุณ
core-community-give-everyone-permissions-hold = คุณมอบสิทธิ์ที่คุณไม่มีให้ทุกคนไม่ได้
core-community-only-channel-permissions-set = ตั้งได้เฉพาะสิทธิ์ระดับช่องในแต่ละช่อง
core-community-no-such-channel-category = ไม่มีช่องหรือหมวดหมู่นี้
core-community-owner-holds-every-permission = เจ้าของมีทุกสิทธิ์ในทุกที่
core-community-only-set-permissions-hold = คุณตั้งได้เฉพาะสิทธิ์ที่คุณมี สำหรับบทบาทและสมาชิกที่อยู่ต่ำกว่าคุณ
core-community-syncing-swaps-permissions-set = การซิงค์จะสลับสิทธิ์ที่คุณตั้งไม่ได้ ขอให้ผู้ที่ตั้งได้ทำให้
core-community-change-who-see-private = คุณเปลี่ยนว่าใครเห็นช่องส่วนตัวนี้ไม่ได้ เพราะคุณเองก็เข้าถึงไม่ได้
core-community-device-hold-channel-key = อุปกรณ์นี้ไม่มีคีย์ของช่องนั้น
core-community-active-signer-account = ผู้ลงนามที่ใช้อยู่ไม่ใช่บัญชีนี้
core-community-roster-read-whole-no-key-delivered = อ่านรายชื่อได้ไม่ครบ จึงไม่มีการส่งคีย์
core-community-only-owner-moves-community = มีเพียงเจ้าของเท่านั้นที่ย้ายคอมมูนิตี้ไปใช้บทบาทระบบใหม่ได้
core-community-already-uses-new-roles = คอมมูนิตี้นี้ใช้บทบาทระบบใหม่อยู่แล้ว
core-community-moves-new-roles-most = คอมมูนิตี้ย้ายไปใช้บทบาทระบบใหม่ได้เมื่อมีช่องไม่เกิน { $max } ช่อง
core-community-too-many-roles-carry = บทบาทมากเกินกว่าจะย้ายข้ามได้
core-community-the-control-plane-couldn-t-be = อ่าน control plane ได้ไม่ครบ ไม่มีการเปลี่ยนแปลงใดๆ
core-community-member-holds-permissions-their = สมาชิกคนนี้มีสิทธิ์ที่คุณไม่มี จึงเก็บการตัดสินใจของพวกเขาไว้ไม่ได้ ขอให้ผู้ที่มีสิทธิ์เหล่านั้นทำให้
core-community-member-decided-more-than = สมาชิกคนนี้ตัดสินใจมากกว่าที่หนึ่งบันทึกจะเก็บได้ ไม่มีการเปลี่ยนแปลงใดๆ
core-community-member-earlier-record-being = บันทึกก่อนหน้าของสมาชิกคนนี้ไม่ถูกให้บริการ ไม่มีการเปลี่ยนแปลงใดๆ ลองอีกครั้งในอีกสักครู่
core-community-only-owner-sets-owner = มีเพียงเจ้าของเท่านั้นที่ตั้งบทบาทของเจ้าของได้
core-community-owner-holds-roles-only = เจ้าของมีบทบาทได้เฉพาะในระบบบทบาทใหม่
core-community-only-change-roles-members = คุณเปลี่ยนบทบาทได้เฉพาะสมาชิกที่อยู่ต่ำกว่าคุณ
core-community-grant-beneath-own-role = คุณมอบ "{ $role }" ไม่ได้: บทบาทนี้ไม่ได้อยู่ต่ำกว่าบทบาทของคุณ
core-community-remove-beneath-own-role = คุณถอด "{ $role }" ไม่ได้: บทบาทนี้ไม่ได้อยู่ต่ำกว่าบทบาทของคุณ
core-community-member-holds-most-roles = สมาชิกมีบทบาทได้ไม่เกิน { $max } บทบาท
core-community-give-opens-access-someone = คุณมอบ { $what } ไม่ได้: จะเปิดสิทธิ์เข้าถึง { $channels } ที่คุณเองเข้าไม่ได้ ต้องให้ผู้ที่เข้าถึงได้ทำ หรือรับสิทธิ์เข้าถึงก่อน
core-community-member-current-grant-could = ดึงสิทธิ์ที่มอบให้สมาชิกคนนี้ในปัจจุบันไม่ได้ ลองอีกครั้งเมื่อรีเลย์พร้อมให้บริการ control plane
core-community-editing-banlist-needs-ban = การแก้ไขรายชื่อที่ถูกแบนต้องมีสิทธิ์แบนสมาชิก
core-community-you-do-not-outrank-a-member = คุณมีตำแหน่งไม่สูงกว่าสมาชิกที่การแบนนี้ระบุ
core-community-private-channel-details-sealed = รายละเอียดของช่องส่วนตัวนี้ถูกปิดผนึกด้วยคีย์ที่อุปกรณ์นี้ไม่มี
core-community-history-read-full-try = อ่านประวัติของคอมมูนิตี้นี้ได้ไม่ครบ ลองอีกครั้งในอีกสักครู่

core-move-relay-address = { $address } ไม่ใช่ที่อยู่รีเลย์
core-move-community-needs-least-one = คอมมูนิตี้ต้องมีรีเลย์อย่างน้อยหนึ่งตัว
core-move-community-lists-most-relays = คอมมูนิตี้ระบุรีเลย์ได้ไม่เกิน { $max } ตัว
core-move-answer = { $relay } ไม่ตอบสนอง
core-move-account-changed-during-move = บัญชีเปลี่ยนไประหว่างการย้าย
core-move-accept-which-concord-community = { $relay } ไม่รับ { $what } ซึ่งคอมมูนิตี้ Concord ต้องใช้ จึงไม่มีการเปลี่ยนแปลงใดๆ ข้อความที่ได้รับ: { $error }
core-move-rate-limiting-check-relay = รีเลย์จำกัดอัตราการตรวจสอบ และรีเลย์ที่ทิ้งสิ่งที่รับไว้ขณะโหลดหนักจะทำให้โพสต์ของคอมมูนิตี้นี้สูญหายเมื่อมีผู้ใช้หนาแน่น
core-move-said-saved-test-but = { $relay } แจ้งว่าบันทึก { $what } ทดสอบแล้ว แต่ไม่ส่งกลับมาให้ จึงไม่มีการเปลี่ยนแปลงใดๆ{ $load }
core-move-only-reached-over-device = เข้าถึง { $relay } ได้ผ่าน { $kind } เท่านั้น และอุปกรณ์นี้ไม่ได้ใช้ { $kind } อยู่ในขณะนี้ จึงตรวจสอบไม่ได้และไม่มีการเปลี่ยนแปลงใดๆ
core-move-checking = กำลังตรวจสอบ { $relay }
core-move-checking-relays = กำลังตรวจสอบรีเลย์ { $count ->
   *[other] { $count } ตัว
}
core-move-copying-message-history-far = กำลังคัดลอกประวัติข้อความ (แล้ว { $count } รายการ)
core-move-refused-some-message-history = { $relay } ปฏิเสธประวัติข้อความบางส่วน ({ $error })
core-move-catching-up-anything-posted = กำลังตามให้ทันสิ่งที่โพสต์ระหว่างนี้
core-move-channel-histories-read-whole = อ่านประวัติช่อง { $count ->
   *[other] { $count } ช่อง
}จากรีเลย์เดิมได้ไม่ครบ โพสต์เก่าบางส่วนอาจหายไปบนรีเลย์ใหม่
core-move-reading-community-from-relays = กำลังอ่านคอมมูนิตี้จากรีเลย์
core-move-none-relays-could-read = อ่านจากรีเลย์ใดของคอมมูนิตี้ไม่ได้เลย
core-move-read-end = อ่าน { $relay } จนจบไม่ได้
core-move-read-whole = อ่านได้ไม่ครบ
core-move-community-rules-read-full = อ่านกฎของคอมมูนิตี้นี้ได้ไม่ครบ ({ $error }) จึงไม่มีการเปลี่ยนแปลงใดๆ
core-move-parts-community-history-read = อ่านประวัติของคอมมูนิตี้ { $count ->
   *[other] { $count } ส่วน
}จากรีเลย์เดิมได้ไม่ครบ
core-move-copying-community-structure = กำลังคัดลอกโครงสร้างของคอมมูนิตี้
core-move-accept-all-community-events = { $relay } ไม่รับอีเวนต์ทั้งหมดของคอมมูนิตี้ จึงไม่มีการเปลี่ยนแปลงใดๆ ข้อความที่ได้รับ: { $error }
core-move-confirming-holds = กำลังยืนยันว่า { $relay } เก็บไว้ครบ
core-move-accepted-community-events-but = { $relay } รับอีเวนต์ของคอมมูนิตี้แล้ว แต่ส่งกลับมาให้ไม่ครบ จึงไม่มีการเปลี่ยนแปลงใดๆ
core-move-announcing-move = กำลังประกาศการย้าย
core-move-community-no-longer-held = ไม่มีคอมมูนิตี้นี้อีกต่อไป
core-move-community-relays-changed-while = รีเลย์ของคอมมูนิตี้เปลี่ยนไประหว่างการย้าย จึงไม่ได้ประกาศ โปรดลองอีกครั้ง
core-move-none-current-relays-took = ไม่มีรีเลย์ปัจจุบันใดรับประกาศ สมาชิกจึงไม่ทราบเรื่องการย้าย และไม่มีการเปลี่ยนแปลงใดๆ ({ $error })
core-move-take-announcement = { $relay } ไม่รับประกาศ ({ $error })
core-move-updating-community-list = กำลังอัปเดตรายการคอมมูนิตี้ของคุณ

core-channel-join-calls-channel = คุณเข้าร่วมการโทรในช่องนี้ไม่ได้
core-channel-only-channel-writers-post = เฉพาะผู้เขียนของช่องนี้เท่านั้นที่โพสต์ที่นี่ได้

core-crypto-account-changed-before-write = บัญชีเปลี่ยนไปก่อนการเขียนนี้ คีย์ของบัญชีไม่ได้ปลดล็อกอยู่แล้ว
core-crypto-decryption-failed-wrong-key = ถอดรหัสไม่สำเร็จ (คีย์ไม่ถูกต้องหรือข้อมูลเสียหาย)
core-crypto-account-key-derivation-from = การสร้างคีย์ของบัญชีนี้มาจาก Vector เวอร์ชันใหม่กว่า อัปเดตเพื่อปลดล็อก
core-crypto-account-key-derivation-record = ระเบียนการสร้างคีย์ของบัญชีนี้เสียหาย
core-crypto-account-encryption-changed-while = การเข้ารหัสของบัญชีนี้เปลี่ยนไประหว่างปลดล็อก กรอก PIN อีกครั้ง
core-crypto-incorrect-password = รหัสผ่านไม่ถูกต้อง
core-crypto-encryption-failed = เข้ารหัสไม่สำเร็จ: { $error }
core-crypto-file-too-large-encrypt = ไฟล์ใหญ่เกินกว่าจะเข้ารหัสเป็นไฟล์แนบเดียว (เกิน 64 GiB)
core-crypto-refusing-download-name-outside = ปฏิเสธชื่อไฟล์ดาวน์โหลดที่อยู่นอกโฟลเดอร์ดาวน์โหลด
core-crypto-file-changed-while-being = ไฟล์เปลี่ยนไประหว่างการส่ง แนบไฟล์ใหม่อีกครั้งเพื่อส่ง

core-delete-account-changed-before-deletion = บัญชีเปลี่ยนไปก่อนลงนามการลบ

core-emoji-pack-not-found-any = ไม่พบแพ็กบนรีเลย์ใดเลย
core-emoji-equip-most-packs-remove = คุณใช้แพ็กได้ไม่เกิน { $max } แพ็ก ลบหนึ่งแพ็กก่อนจึงจะเพิ่มอีกแพ็กได้
core-emoji-pack-hold-most-emojis = แพ็กหนึ่งมีอีโมจิได้ไม่เกิน { $max } ตัว
core-emoji-cannot-delete-pack-own = ลบแพ็กที่คุณไม่ได้เป็นเจ้าของไม่ได้
core-emoji-account-swapped-during-reorder = บัญชีสลับระหว่างจัดลำดับ — ยกเลิกแล้ว

core-send-too-large-send-once = ใหญ่เกินกว่าจะส่ง: { $size } หลังเข้ารหัส รีเลย์รับได้ไม่เกิน 64 KB
core-send-read-file = อ่านไฟล์ไม่ได้: { $error }
core-send-upload-failed = อัปโหลดไม่สำเร็จ:
core-send-upload-failed-error = อัปโหลดไม่สำเร็จ: { $error }
core-send-no-relay-accepted-message = ไม่มีรีเลย์ใดรับข้อความ
core-send-failed-send-dm-after = ส่งข้อความส่วนตัวไม่สำเร็จหลังพยายาม { $max } ครั้ง (ไม่มีรีเลย์ใดรับ gift-wrap)
core-send-invalid-npub = npub ไม่ถูกต้อง: { $error }

core-i2p-service-port-i2p-sam = บริการที่พอร์ต { $port } ไม่ใช่บริดจ์ I2P SAM
core-i2p-sam-port = SAM { $version } ที่พอร์ต { $port }
core-i2p-not-answering = ไม่ตอบสนอง
core-i2p-building = กำลังสร้าง… { $seconds } วิ
core-i2p-off-i2p-only = ปิด (I2P-Only)
core-i2p-no-outproxy-answering = ไม่มี outproxy ที่ตอบสนอง
core-i2p-through = ผ่าน { $name }
core-i2p-not-used-yet = ยังไม่ได้ใช้
core-i2p-reach-i2p-router-127 = เชื่อมต่อเราเตอร์ I2P ของคุณที่ 127.0.0.1:{ $port } ไม่ได้
core-i2p-router-open-session = เราเตอร์ของคุณเปิดเซสชันไม่ได้: { $error }
core-i2p-lost-i2p-session-reconnecting = เซสชัน I2P หลุด กำลังเชื่อมต่อใหม่
core-i2p-refused-port = พอร์ต { $port } ถูกปฏิเสธ ({ $code })
core-i2p-busy = ไม่ว่าง ({ $code })
core-i2p-router-closed-session = เราเตอร์ปิดเซสชัน
core-i2p-router-closed-connection = เราเตอร์ปิดการเชื่อมต่อ
core-i2p-no-router-answered-port = ไม่มีเราเตอร์ตอบที่พอร์ต { $port }
core-i2p-found-router-sam = พบเราเตอร์ SAM { $version }
core-i2p-no-router-answered-on-this-port = ไม่มีเราเตอร์ตอบที่พอร์ตนี้
core-i2p-port-sam-bridge = พอร์ตนี้ไม่ใช่บริดจ์ SAM
core-i2p-router-asks-sam-username = เราเตอร์ของคุณต้องการชื่อผู้ใช้และรหัสผ่าน SAM
core-i2p-router-turned-down-sam = เราเตอร์ของคุณปฏิเสธชื่อผู้ใช้หรือรหัสผ่าน SAM
core-i2p-router-sam-too-old = SAM ของเราเตอร์เก่าเกินไป Vector ต้องการเวอร์ชัน 3.2 ขึ้นไป
core-i2p-router-speaks-sam-vector = เราเตอร์ของคุณใช้ SAM { $version } Vector ต้องการเวอร์ชัน 3.2 ขึ้นไป
core-i2p-looking = กำลังค้นหา…
core-i2p-tunnels = อุโมงค์
core-i2p-ready = พร้อม
core-i2p-waiting = กำลังรอ…

core-image-svg-images-supported-use = ไม่รองรับรูปภาพ SVG ใช้ PNG, JPEG, GIF หรือ WebP
core-image-not-image-vector-read = ไม่ใช่รูปภาพที่ Vector อ่านได้ (PNG, JPEG, GIF หรือ WebP)
core-image-read-strip-metadata = อ่าน { $format } นี้เพื่อลบข้อมูลเมตาไม่ได้
core-image-x-too-many-pixels = รูปภาพนี้ขนาด { $width }x{ $height }: พิกเซลมากเกินกว่าจะเข้ารหัสใหม่
core-image-brought-under-kb = ลดขนาดรูปภาพนี้ให้ต่ำกว่า { $size } KB ไม่ได้
core-image-gif-declares-x-canvas = GIF นี้ระบุแคนวาสขนาด { $width }x{ $height } รองรับสูงสุด 4096x4096

core-inbox-i2p-only-their-inbox = I2P-Only เปิดอยู่ รีเลย์กล่องจดหมายของพวกเขาจึงถูกปิด
core-inbox-their-inbox-relays-only = รีเลย์กล่องจดหมายของพวกเขาเข้าถึงได้ผ่าน { $network } เท่านั้น
core-inbox-none-their-inbox-relays = ไม่มีรีเลย์กล่องจดหมายของพวกเขาที่เข้าถึงได้บนเครือข่ายนี้
core-inbox-i2p-only-vector-find = I2P-Only เปิดอยู่ Vector จึงหารีเลย์กล่องจดหมายของพวกเขาไม่พบ
core-inbox-vector-find-their-inbox = Vector หารีเลย์กล่องจดหมายของพวกเขาบนเครือข่ายนี้ไม่พบ

core-app-dms-no-per-message = ข้อความส่วนตัวไม่มีการหมดอายุรายข้อความ
core-app-only-own-author-withdraw = มีเพียงผู้ส่งรีแอคชันเองเท่านั้นที่ถอนได้
core-app-empty-image-file = ไฟล์รูปภาพว่างเปล่า
core-app-no-blossom-servers-configured = ยังไม่ได้ตั้งค่าเซิร์ฟเวอร์ Blossom
core-app-not-vector-invite-link = ไม่ใช่ลิงก์เชิญของ Vector
core-app-community-been-dissolved-invite = คอมมูนิตี้นี้ถูกยุบแล้ว — คำเชิญถูกลบ
core-app-npub-hex-pubkey = { $bot } ไม่ใช่ npub หรือ pubkey แบบเลขฐานสิบหก
core-app-empty-file = ไฟล์ว่างเปล่า
core-app-community-been-dissolved = คอมมูนิตี้นี้ถูกยุบแล้ว
core-app-reacted-message-not-found = ไม่พบข้อความที่ถูกรีแอคชัน
core-app-message-not-found-already = ไม่พบข้อความ (ถูกลบไปแล้วหรือไม่?)
core-app-no-such-channel-community = ไม่มีช่องนี้ในคอมมูนิตี้นี้
core-app-private-channel-no-key = ช่องส่วนตัวนี้ยังไม่มีคีย์ (รอการส่งคีย์ใหม่)
core-app-moderation-tools-require-concord = เครื่องมือดูแลต้องใช้คอมมูนิตี้ Concord v2
core-app-policies-require-concord-v2 = นโยบายต้องใช้คอมมูนิตี้ Concord v2
core-app-policy-exceeds-maximum-document = นโยบายมีขนาดเกินเอกสารสูงสุด
core-app-none-relays-answered = ไม่มีรีเลย์ของคุณตอบสนอง
core-app-founding-requires-concord-v2 = การก่อตั้งใหม่ต้องใช้คอมมูนิตี้ Concord v2
core-app-kicking-requires-concord-v2 = การเตะออกต้องใช้คอมมูนิตี้ Concord v2
core-app-pins-only-available-concord = การปักหมุดมีเฉพาะในคอมมูนิตี้ Concord v2
core-app-message-not-pinned = ข้อความนั้นไม่ได้ปักหมุดไว้
core-app-pin-carries-no-attachment = หมุดนี้ไม่มีไฟล์แนบ
core-app-roles-need-concord-v2 = บทบาทต้องใช้คอมมูนิตี้ Concord v2
core-app-new-roles-channel-access = ในระบบบทบาทใหม่ การเข้าถึงช่องตั้งค่าที่ตัวช่อง
core-app-needs-concord-v2-community = ต้องใช้คอมมูนิตี้ Concord v2
core-app-rescuing-requires-concord-v2 = การกู้ต้องใช้คอมมูนิตี้ Concord v2
core-app-community-image-url-refused = URL รูปภาพของคอมมูนิตี้ถูกปฏิเสธ: { $error }
core-app-community-image-too-large = รูปภาพของคอมมูนิตี้ใหญ่เกินไป
core-app-community-image-failed-integrity = รูปภาพของคอมมูนิตี้ไม่ผ่านการตรวจสอบความสมบูรณ์
core-app-relay-address = { $relay } ไม่ใช่ที่อยู่รีเลย์
core-app-voice-relay-https-address = { $relay }: รีเลย์เสียงต้องเป็นที่อยู่แบบ https://
core-app-most-voice-relays = รีเลย์เสียงได้ไม่เกิน { $max } ตัว
core-app-join-leave-messages-go = ข้อความเข้าร่วมและออกจะส่งไปยังช่องแชท
core-app-new-members-start-public = สมาชิกใหม่เริ่มต้นในช่องข้อความหรือช่องฟอรัมสาธารณะ
core-app-send-uncompressed-share = { $error } ส่งแบบไม่บีบอัดเพื่อแชร์ตามต้นฉบับ
core-app-invalid-nsec = nsec ไม่ถูกต้อง: { $error }

core-media-file-changed-while-being = ไฟล์เปลี่ยนไประหว่างการย้ายเข้ามา
core-media-keep-file = เก็บไฟล์ไว้ไม่ได้: { $error }

core-net-only-http-urls-allowed = อนุญาตเฉพาะ URL แบบ HTTP(S)
core-net-private-internal-ip-addresses = ไม่อนุญาตที่อยู่ IP ส่วนตัว/ภายใน
core-net-local-hostnames-not-allowed = ไม่อนุญาตชื่อโฮสต์ภายในเครื่อง
core-net-vector-open-local-proxy = Vector เปิดพร็อกซีภายในเครื่องไม่ได้
core-net-network-changed = เครือข่ายมีการเปลี่ยนแปลง

core-embed-not-post-article-video = ไม่ใช่การอ้างอิงถึงโพสต์ บทความ หรือวิดีโอ
core-embed-not-found-any-relay = ไม่พบบนรีเลย์ใดเลย
core-embed-repost-say-what-reposted = การรีโพสต์นี้ไม่ได้ระบุว่ารีโพสต์อะไร
core-embed-reposted-post-wasn-found = ไม่พบโพสต์ที่ถูกรีโพสต์
core-embed-unsupported-nostr-event-kind = ไม่รองรับอีเวนต์ Nostr (kind { $kind })

core-notify-sent-message = ส่งข้อความ
core-notify-sent-you-a-message = ส่งข้อความถึงคุณ
core-notify-new-message = ข้อความใหม่
core-notify-received-message = คุณได้รับข้อความ

core-pins-pin-up-chats-unpin = คุณปักหมุดแชทได้สูงสุด { $max } แชท — เลิกปักหมุดแชทหนึ่งก่อน
core-pins-chat-not-pinned = แชทนั้นไม่ได้ปักหมุดไว้

core-profile-relays-one-vector-read = โปรไฟล์ของคุณบนรีเลย์อยู่ในรูปแบบที่ Vector อ่านไม่ได้ จึงปล่อยไว้ตามเดิม
core-profile-find-profile-relays = หาโปรไฟล์ของคุณบนรีเลย์ไม่พบ
core-profile-read-profile-from-relays = อ่านโปรไฟล์ของคุณจากรีเลย์ไม่ได้

core-rail-arranged-newer-version-vector = แถบนี้ถูกจัดเรียงโดย Vector เวอร์ชันใหม่กว่า
core-rail-holds-most-folders = แถบมีโฟลเดอร์ได้ไม่เกิน { $max } โฟลเดอร์
core-rail-no-such-folder = ไม่มีโฟลเดอร์นี้
core-rail-no-such-row = ไม่มีแถวนี้
core-rail-no-such-community = ไม่มีคอมมูนิตี้นี้

core-download-file-exceeds-maximum-download = ไฟล์เกินขนาดดาวน์โหลดสูงสุด
core-download-cancelled = ยกเลิกการดาวน์โหลดแล้ว
core-download-failed-prepare-download = เตรียมการดาวน์โหลดไม่สำเร็จ
core-download-failed-save-download = บันทึกไฟล์ดาวน์โหลดไม่สำเร็จ

core-expiry-message-already-expired = ข้อความนั้นหมดอายุแล้ว

core-signer-network-changed-try-again = เครือข่ายมีการเปลี่ยนแปลง โปรดลองอีกครั้ง
core-signer-connected-yet = ผู้ลงนามของคุณยังไม่ได้เชื่อมต่อ
core-signer-invalid-bunker-url = URL bunker ไม่ถูกต้อง: { $error }

core-start-pinned = ปักหมุดสิ่งนั้นไม่ได้
core-start-pins-were-arranged-newer = หมุดของคุณถูกจัดเรียงโดย Vector เวอร์ชันใหม่กว่า อัปเดตเพื่อเปลี่ยนแปลง
core-start-holds-up-pins = เริ่มต้นเก็บหมุดได้สูงสุด { $max } อัน

core-sync-archive-full-chats = คลังเก็บเต็มแล้ว ({ $max } แชท)
core-sync-still-syncing-settings-try = ยังซิงค์การตั้งค่าของคุณอยู่ ลองอีกครั้งในอีกสักครู่
core-sync-list-full-would-no = รายการนี้เต็มแล้ว: จะไม่พอดีกับหนึ่งอีเวนต์อีกต่อไป

core-tor-exit-timed-out-reaching = Tor exit หมดเวลาระหว่างเชื่อมต่อเซิร์ฟเวอร์นี้
core-tor-timed-out-building-path = Tor หมดเวลาระหว่างสร้างเส้นทาง โปรดลองอีกครั้ง
core-tor-server-refused-connection-from = เซิร์ฟเวอร์นี้ปฏิเสธการเชื่อมต่อจาก Tor
core-tor-no-tor-exit-allows = ไม่มี Tor exit ใดอนุญาตพอร์ตนี้
core-tor-exit-find-server = Tor exit หาเซิร์ฟเวอร์นี้ไม่พบ
core-tor-exit-reach-server = Tor exit เชื่อมต่อเซิร์ฟเวอร์นี้ไม่ได้
core-tor-server-closed-connection = เซิร์ฟเวอร์นี้ปิดการเชื่อมต่อ
core-tor-relays-busy-try-again = รีเลย์ Tor ไม่ว่าง โปรดลองอีกครั้ง
core-tor-onion-service-found = ไม่พบบริการ onion นี้
core-tor-onion-service-online-right = บริการ onion นี้ไม่ได้ออนไลน์อยู่ในขณะนี้
core-tor-reach-onion-service = เชื่อมต่อบริการ onion นี้ไม่ได้
core-tor-onion-service-answered-incorrectly = บริการ onion นี้ตอบไม่ถูกต้อง
core-tor-onion-service-needs-key = บริการ onion นี้ต้องใช้คีย์ที่ Vector ไม่มี
core-tor-onion-address-valid = ที่อยู่ onion นั้นไม่ถูกต้อง
core-tor-reach-server = Tor เชื่อมต่อเซิร์ฟเวอร์นี้ไม่ได้
core-tor-needs-data-directories = Tor ต้องการโฟลเดอร์ข้อมูลของตัวเอง
core-tor-timed-out-after = Tor หมดเวลาหลัง { $seconds } วินาที
core-tor-closed-connection = Tor ปิดการเชื่อมต่อ
core-tor-program-port-tor = โปรแกรมที่พอร์ตนี้ไม่ใช่ Tor
core-tor-refused-vector-connection = Tor ปฏิเสธการเชื่อมต่อของ Vector
core-tor-answered-incorrectly = Tor ตอบไม่ถูกต้อง
core-tor-exit-policy-refused-connection = นโยบาย exit ของ Tor ปฏิเสธการเชื่อมต่อนี้
core-tor-exit-reach-server-network = Tor exit เชื่อมต่อเครือข่ายของเซิร์ฟเวอร์นี้ไม่ได้
core-tor-onion-service-descriptor-invalid = descriptor ของบริการ onion นี้ไม่ถูกต้อง
core-tor-waiting-tor-port-open = กำลังรอ Tor ที่พอร์ต { $port } เปิด Tor Browser หรือเริ่ม tor
core-tor-waiting-tor-open-tor = กำลังรอ Tor เปิด Tor Browser หรือเริ่ม tor
core-tor-vector-built-without-tor = Vector ถูกสร้างโดยไม่มีฟีเจอร์ `tor`
core-tor-install-via-brew-install = ติดตั้งผ่าน `brew install obfs4proxy`
core-tor-install-via-apt-install = ติดตั้งผ่าน `apt install obfs4proxy` (หรือตัวจัดการแพ็กเกจของดิสโทรของคุณ)
core-tor-download-obfs4proxy-exe-from = ดาวน์โหลด `obfs4proxy.exe` จาก torproject.org แล้วเพิ่มลงใน PATH
core-tor-obfs4-supported-android-yet = Android ยังไม่รองรับ Obfs4
core-tor-install-obfs4proxy-platform-add = ติดตั้ง `obfs4proxy` สำหรับแพลตฟอร์มของคุณแล้วเพิ่มลงใน PATH
core-tor-obfs4-bridges-configured-but = ตั้งค่าบริดจ์ Obfs4 แล้ว แต่ไม่พบ `obfs4proxy` (หรือ `lyrebird`) { $hint }
core-tor-not-running = Tor ไม่ได้ทำงาน

core-transfer-code-look-right-number = รหัสนั้นดูไม่ถูกต้อง รหัสคือตัวเลขและคำสามคำ เช่น 7-orbit-lemon-stage
core-transfer-one-code-words-check = "{ $word }" ไม่ใช่คำในรหัส ตรวจสอบการสะกด
core-transfer-account-no-key-device = บัญชีนี้ไม่มีคีย์บนอุปกรณ์นี้ให้ย้าย
core-transfer-newer-transfer-replaced-one = การย้ายที่ใหม่กว่าแทนที่การย้ายนี้แล้ว
core-transfer-no-transfer-running = ไม่มีการย้ายที่กำลังทำงาน
core-transfer-codes-match-check-code = รหัสไม่ตรงกัน ตรวจสอบรหัสแล้วลองอีกครั้ง
core-transfer-another-device-tried-use = มีอุปกรณ์อื่นพยายามใช้รหัสนี้ การย้ายจึงหยุด เริ่มใหม่ด้วยรหัสใหม่
core-transfer-both-devices-signed-new = อุปกรณ์ทั้งสองเข้าสู่ระบบแล้ว บนอุปกรณ์ใหม่ ให้เลือก เข้าสู่ระบบด้วยอุปกรณ์อื่น ในหน้าเข้าสู่ระบบ
core-transfer-neither-device-signed-signed = อุปกรณ์ทั้งสองยังไม่ได้เข้าสู่ระบบ บนอุปกรณ์ที่เข้าสู่ระบบอยู่ ให้เปิดการตั้งค่าแล้วเลือก เข้าสู่ระบบบนอุปกรณ์อื่น
core-transfer-other-device-running-different = อุปกรณ์อีกเครื่องใช้ Vector คนละเวอร์ชัน อัปเดตทั้งสองเครื่องแล้วลองอีกครั้ง
core-transfer-declined-other-device = การย้ายถูกปฏิเสธบนอุปกรณ์อีกเครื่องของคุณ
core-transfer-account-arrive-intact-nothing = บัญชีมาถึงไม่สมบูรณ์ จึงไม่ได้บันทึกอะไรเลย โปรดลองอีกครั้ง
core-transfer-number-entered-wrong-too = กรอกตัวเลขผิดหลายครั้งเกินไป เริ่มใหม่
core-transfer-something-went-wrong-between = เกิดข้อผิดพลาดระหว่างอุปกรณ์ทั้งสอง โปรดลองอีกครั้ง
core-transfer-both-devices-same-side = อุปกรณ์ทั้งสองอยู่ฝั่งเดียวกันของการย้าย เครื่องหนึ่งต้องเข้าสู่ระบบอยู่ และอีกเครื่องต้องเป็นเครื่องใหม่
core-transfer-the-number-was-entered-wrong-too = กรอกตัวเลขผิดหลายครั้งเกินไปบนอุปกรณ์อีกเครื่องของคุณ เริ่มใหม่
core-transfer-other-device-stopped-waiting = อุปกรณ์อีกเครื่องของคุณหยุดรอ เริ่มใหม่
core-transfer-cancelled-other-device = การย้ายถูกยกเลิกบนอุปกรณ์อีกเครื่องของคุณ
core-transfer-lost-connection-relays-check = การเชื่อมต่อกับรีเลย์หลุด ตรวจสอบการเชื่อมต่อของคุณและตรวจว่านาฬิกาของอุปกรณ์ถูกต้อง
core-transfer-nothing-happened-while-transfer = ไม่มีความเคลื่อนไหวเป็นเวลานาน การย้ายจึงหยุด เริ่มใหม่เมื่อคุณพร้อม
core-transfer-code-expired-start-again = รหัสหมดอายุ เริ่มใหม่เพื่อรับรหัสใหม่
core-transfer-reach-relays-check-connection = เชื่อมต่อรีเลย์ไม่ได้ ตรวจสอบการเชื่อมต่อของคุณแล้วลองอีกครั้ง

core-network-valid-server-address = ที่อยู่เซิร์ฟเวอร์ไม่ถูกต้อง
core-network-enter-b32-i2p-address = กรอกที่อยู่ .b32.i2p
core-network-enter-onion-address = กรอกที่อยู่ .onion
core-network-addresses-supported-yet = ยังไม่รองรับที่อยู่ { $kind }
core-network-already-running = มีเครือข่ายทำงานอยู่แล้ว
core-network-add-up-8-outproxies = เพิ่ม outproxy ได้สูงสุด 8 ตัว
core-network-enter-name-up-32 = กรอกชื่อไม่เกิน 32 ตัวอักษร
core-network-enter-b32-i2p-i2p = กรอกที่อยู่ .b32.i2p หรือ .i2p
core-network-outproxy-already-list = outproxy นี้อยู่ในรายการแล้ว
core-network-keep-one-outproxy-turn = เปิด outproxy ไว้อย่างน้อยหนึ่งตัว หรือเปิด I2P-Only
core-network-save-applies-until-vector = บันทึกไม่ได้ การตั้งค่านี้มีผลจนกว่า Vector จะรีสตาร์ท
core-network-vector-still-connecting = Vector ยังเชื่อมต่อไม่เสร็จ
core-network-still-connecting = { $network } ยังเชื่อมต่อไม่เสร็จ
core-network-cant-reach-tor = เชื่อมต่อ Tor ที่ 127.0.0.1:{ $port } ไม่ได้
core-network-i2p-name-router-address = ชื่อ I2P นี้ไม่อยู่ในสมุดที่อยู่ของเราเตอร์ของคุณ ใช้ที่อยู่ .b32.i2p ของมัน
core-network-i2p-address-online-right = ที่อยู่ I2P นี้ไม่ได้ออนไลน์อยู่ในขณะนี้
core-network-outproxy-reach-server = outproxy { $name } เชื่อมต่อเซิร์ฟเวอร์นี้ไม่ได้
core-network-no-outproxy-here-allows = ไม่มี outproxy ที่นี่อนุญาตพอร์ต { $port }
core-network-timed-out = หมดเวลา
core-network-use-wss-ws-i2p = ใช้ wss:// หรือ ws:// สำหรับที่อยู่ .i2p หรือ .onion
core-network-relay-url-must-include = URL รีเลย์ต้องมีโฮสต์
core-network-server-only-reachable-over = เซิร์ฟเวอร์นี้เข้าถึงได้ผ่าน { $network } เท่านั้น
core-network-vector-reach-addresses-yet = Vector ยังเข้าถึงที่อยู่ { $network } ไม่ได้
core-network-i2p-only-server-off = I2P-Only เปิดอยู่ เซิร์ฟเวอร์นี้จึงถูกปิด
core-network-i2p-reach-bare-ip = I2P เข้าถึงที่อยู่ IP เปล่าไม่ได้
core-network-local-addresses-reachable-over = ที่อยู่ภายในเครื่องเข้าถึงผ่าน I2P ไม่ได้
core-network-blocked = ถูกบล็อก: { $detail }
core-network-inside = ภายใน { $network }
core-network-through-onion-address = ผ่านที่อยู่ onion ของเซิร์ฟเวอร์
core-network-through-i2p-address = ผ่านที่อยู่ I2P ของเซิร์ฟเวอร์
core-network-through-tor = ผ่าน Tor
core-network-through-outproxy = ผ่าน outproxy { $name }
core-network-through-an-outproxy = ผ่าน outproxy
core-network-build-include = เวอร์ชันนี้ไม่รวม { $network }
core-network-look-up-i2p-only = ค้นหาในโหมด I2P-Only ไม่ได้
core-network-relay-no-onion-address = รีเลย์นี้ไม่ได้ระบุที่อยู่ onion
core-network-relay-no-i2p-address = รีเลย์นี้ไม่ได้ระบุที่อยู่ I2P
core-network-relay-onion-address = รีเลย์นี้ระบุที่อยู่ onion
core-network-relay-i2p-address = รีเลย์นี้ระบุที่อยู่ I2P
core-network-checked-serves = ตรวจสอบแล้ว ให้บริการ { $host }
core-network-address-serve-vector-use = ที่อยู่นี้ไม่ให้บริการ { $host } Vector จะไม่ใช้
core-network-connect-check-address = เชื่อมต่อ { $network } เพื่อตรวจสอบที่อยู่นี้
core-network-server-no-onion-address = เซิร์ฟเวอร์นี้ยังไม่มีที่อยู่ onion
core-network-server-no-i2p-address = เซิร์ฟเวอร์นี้ยังไม่มีที่อยู่ I2P
core-network-cancelled = ยกเลิกแล้ว

core-wallpaper-image-too-large-mb = รูปภาพใหญ่เกินไป ({ $size } MB) วอลเปเปอร์ใหญ่ได้สูงสุด { $max } MB
core-wallpaper-wallpapers-must-image-files = วอลเปเปอร์ต้องเป็นไฟล์รูปภาพ
core-wallpaper-svg-too-complex-use = SVG นั้นซับซ้อนเกินกว่าจะใช้เป็นวอลเปเปอร์
core-wallpaper-no-wallpaper-preview-publish = ไม่มีตัวอย่างวอลเปเปอร์ให้เผยแพร่ เลือกรูปภาพก่อน
core-wallpaper-upload-failed = อัปโหลดวอลเปเปอร์ไม่สำเร็จ: { $error }
core-wallpaper-send-wallpaper-check-relays = ส่งวอลเปเปอร์ไม่ได้ ตรวจสอบว่ารีเลย์ที่คุณและผู้ติดต่อใช้ร่วมกันเข้าถึงได้ แล้วลองอีกครั้ง ({ $error })
core-wallpaper-download-failed = ดาวน์โหลดวอลเปเปอร์ไม่สำเร็จ: { $error }
core-wallpaper-remove-wallpaper-check-relays = ลบวอลเปเปอร์ไม่ได้ ตรวจสอบว่ารีเลย์ที่คุณและผู้ติดต่อใช้ร่วมกันเข้าถึงได้ แล้วลองอีกครั้ง ({ $error })

core-permission-read-clipboard = อ่านคลิปบอร์ด
core-permission-write-clipboard = เขียนคลิปบอร์ด
core-permission-autoplay-media = เล่นสื่ออัตโนมัติ
core-permission-screen-capture = จับภาพหน้าจอ
core-permission-midi-devices = อุปกรณ์ MIDI
core-permission-keep-screen = เปิดหน้าจอค้างไว้
core-permission-speaker-selection = เลือกลำโพง
core-permission-light-sensor = เซนเซอร์แสง
core-permission-access-microphone-voice-chat = เข้าถึงไมโครโฟนของคุณเพื่อแชทด้วยเสียงหรือบันทึกเสียง
core-permission-access-camera-video-calls = เข้าถึงกล้องของคุณเพื่อโทรวิดีโอหรือถ่ายภาพ
core-permission-access-device-location = เข้าถึงตำแหน่งของอุปกรณ์ของคุณ
core-permission-read-text-from-clipboard = อ่านข้อความจากคลิปบอร์ดของคุณ
core-permission-copy-text-clipboard = คัดลอกข้อความไปยังคลิปบอร์ดของคุณ
core-permission-enter-fullscreen-mode = เข้าสู่โหมดเต็มหน้าจอ
core-permission-automatically-play-audio-video = เล่นเสียงและวิดีโออัตโนมัติ
core-permission-capture-screen-window = จับภาพหน้าจอหรือหน้าต่างของคุณ
core-permission-connect-midi-instruments-controllers = เชื่อมต่อกับเครื่องดนตรีและตัวควบคุม MIDI
core-permission-play-video-floating-window = เล่นวิดีโอในหน้าต่างลอย
core-permission-prevent-screen-from-sleeping = ป้องกันไม่ให้หน้าจอดับ
core-permission-choose-which-speaker-use = เลือกลำโพงที่ใช้เล่นเสียง
core-permission-detect-device-acceleration-movement = ตรวจจับความเร่งและการเคลื่อนไหวของอุปกรณ์
core-permission-detect-device-rotation-orientation = ตรวจจับการหมุนและทิศทางของอุปกรณ์
core-permission-access-compass-magnetic-field = เข้าถึงข้อมูลเข็มทิศและสนามแม่เหล็ก
core-permission-detect-ambient-light-levels = ตรวจจับระดับแสงโดยรอบ
core-permission-connect-bluetooth-devices = เชื่อมต่อกับอุปกรณ์บลูทูธ
core-permission-camera = กล้อง
core-permission-location = ตำแหน่ง
core-permission-fullscreen = เต็มหน้าจอ
core-permission-accelerometer = เครื่องวัดความเร่ง
core-permission-gyroscope = ไจโรสโคป
core-permission-magnetometer = เครื่องวัดสนามแม่เหล็ก
core-permission-bluetooth = บลูทูธ

core-miniapp-listing-keeps-app-id = รายการยังคงใช้ App ID เดิม
core-miniapp-only-publisher-edit-listing = มีเพียงผู้เผยแพร่เท่านั้นที่แก้ไขรายการนี้ได้
core-miniapp-realtime-unavailable = ใช้เรียลไทม์ไม่ได้: { $error }
core-miniapp-not-community-channel = ไม่ใช่ช่องของคอมมูนิตี้
core-miniapp-invalid-mini-app = มินิแอปไม่ถูกต้อง: { $error }
core-miniapp-invalid-manifest-too-large = manifest ไม่ถูกต้อง: ใหญ่เกินไป
core-miniapp-invalid-manifest = manifest ไม่ถูกต้อง: { $error }
core-search-prepare-failed = เตรียมคำค้นหาไม่สำเร็จ: { $error }
core-search-query-failed = เรียกใช้คำค้นหาไม่สำเร็จ: { $error }
core-signer-not-answering = ผู้ลงนามของคุณไม่ตอบ ตรวจสอบว่าเปิดอยู่และออนไลน์
core-signer-undecided = ผู้ลงนามของคุณไม่ได้รับคำตอบทันเวลา อนุมัติคำขอที่แอปนั้น แล้วลองอีกครั้ง
core-signer-relays-unreachable = ติดต่อรีเลย์ของผู้ลงนามไม่ได้เลย ตรวจสอบการเชื่อมต่อของคุณ
core-signer-declined = ผู้ลงนามของคุณปฏิเสธคำขอนี้
core-signer-dismissed = ผู้ลงนามถูกปิดก่อนที่จะตอบ
core-signer-needs-foreground = ผู้ลงนามต้องการการอนุมัติจากคุณ เปิด Vector แล้วลองอีกครั้ง
core-signer-missing = แอปผู้ลงนามของคุณไม่ได้ติดตั้งอยู่แล้ว ติดตั้งใหม่ แล้วลองอีกครั้ง
