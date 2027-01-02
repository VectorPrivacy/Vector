### th: machine-drafted, awaiting review by native speakers.

command-text-arg = ข้อความที่จะใส่สี
command-message-arg = ข้อความที่จะพูดก่อนหน้า
command-rainbow = ส่งข้อความของคุณเป็นสีรุ้ง
command-gradient = ไล่สีข้อความของคุณจากสีหนึ่งไปอีกสีหนึ่ง
command-gradient-from = สีที่เริ่มต้น: ชื่อสีหรือ #hex
command-gradient-to = สีที่สิ้นสุด: ชื่อสีหรือ #hex
command-colour = ส่งข้อความของคุณเป็นสีเดียว
command-colour-arg = สีของข้อความ: ชื่อสีหรือ #hex
command-time = เวลาที่ทุกคนเห็นตามเขตเวลาของตัวเอง
command-time-arg = เช่น “friday 8pm” หรือ “in 2 hours”
command-face = เพิ่ม { $face } ลงในข้อความของคุณ
command-coinflip = โยนเหรียญ: หัวหรือก้อย
command-coinflip-heads = 🪙 โยนเหรียญ: **หัว**
command-coinflip-tails = 🪙 โยนเหรียญ: **ก้อย**
command-translate = แปลข้อความของคุณ แล้วแก้ไขก่อนส่ง
command-translate-language = ภาษาหรือรหัสภาษา เช่น “ja” หรือ “German”
command-translate-text = ข้อความที่จะแปล
command-translate-unknown = /translate: Vector แปลเป็น “{ $language }” ไม่ได้

command-arg-too-long = "{ $name }" ยาวเกินไป (สูงสุด 1024 ตัวอักษร)
command-arg-whole-number = "{ $name }" ต้องเป็นจำนวนเต็ม
command-arg-number = "{ $name }" ต้องเป็นตัวเลข
command-arg-bool = "{ $name }" ต้องเป็น true หรือ false
command-arg-user = "{ $name }" ต้องเป็นผู้ใช้ (npub)
command-arg-choice = "{ $name }" ต้องเป็นอย่างใดอย่างหนึ่งต่อไปนี้: { $choices }
command-arg-colour = "{ $name }" ต้องเป็นชื่อสีหรือ #hex
command-arg-missing = ขาดอาร์กิวเมนต์ที่จำเป็น "{ $name }"
command-unclosed-quote = เครื่องหมายอัญประกาศไม่ครบคู่ใน /{ $command }
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
   *[other] กำลังโหลดบอต { $count } ตัว…
}
command-finding-bots = กำลังค้นหาบอต…
command-recent = ใช้ล่าสุด
command-checking-updates = กำลังตรวจสอบการอัปเดต
command-using = ใช้ <b>{ $command }</b> กับ <bot>{ $bot }</bot>
