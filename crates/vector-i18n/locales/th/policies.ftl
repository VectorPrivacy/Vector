### th: machine-drafted, awaiting review by native speakers.
### The Moderation console's Policies tab: automatic rules, their templates, and the preview.

## Sensitivity, how much it takes to trip a rule

policies-relaxed = ผ่อนปรน
    .desc = ต้องตรงสองครั้งในข้อความเดียวจึงจะแจ้ง โดยมีความมั่นใจต่ำกว่า
policies-balanced = สมดุล
    .desc = ตรงครั้งเดียวก็พอ ที่ความมั่นใจตามเทมเพลตนี้
policies-strict = เข้มงวด
    .desc = ตรงครั้งเดียวก็พอ โดยมีความมั่นใจสูงกว่า
policies-sensitivity = ความไว
policies-sensitivity-intro = ความไวกำหนดว่าต้องตรงมากแค่ไหนจึงจะเข้ากฎ และผลลัพธ์มั่นใจเพียงใด
policies-sensitivity-relaxed = ผ่อนปรน: ตรงสองครั้งในข้อความเดียว โดยมีความมั่นใจต่ำกว่า
policies-sensitivity-balanced = สมดุล: ตรงครั้งเดียว ที่ความมั่นใจตามเทมเพลต
policies-sensitivity-strict = เข้มงวด: ตรงครั้งเดียว โดยมีความมั่นใจสูงกว่า

## Why a policy can't be previewed yet

policies-not-ready = นโยบายนี้ยังไม่พร้อม
policies-no-rules = เพิ่มกฎอย่างน้อยหนึ่งข้อก่อนดูตัวอย่าง
policies-no-domains = กฎข้อหนึ่งของคุณไม่มีโดเมน
policies-no-words = กฎข้อหนึ่งของคุณไม่มีคำ
policies-invalid = นโยบายนี้ไม่ถูกต้อง
policies-save-failed = บันทึกนโยบายไม่สำเร็จ

## The policy list

policies-builtin = ค่าเริ่มต้นของ Vector
policies-builtin-running = เฝ้าระวังคลื่นเรด · กำลังทำงาน
policies-builtin-replaced = ถูกแทนที่ด้วยเวอร์ชันของคุณเองด้านล่าง
policies-inspect = ดูกฎ
# $count is how many rules the policy has.
policies-active = { $count } กฎ · ใช้งานอยู่
# $count is how many rules the policy has.
policies-paused = { $count } กฎ · หยุดชั่วคราว
# $reason is why the engine refused it, from the engine in English.
policies-not-running = ไม่ทำงาน: { $reason }
policies-not-running-invalid = ไม่ทำงาน: ไม่ถูกต้อง

## Templates and the editor

# Shown in capitals
policies-templates = เริ่มจากเทมเพลต
# $example is a message the template would catch.
policies-catches = จับได้: { $example }
policies-after-another = ทำงานหลังจากกฎอื่นทำงานแล้วเท่านั้น
policies-no-channels = คอมมูนิตี้นี้ไม่มีช่อง
policies-loading-channels = กำลังโหลดช่อง…
policies-words-placeholder = หนึ่งคำต่อบรรทัด
policies-spoiler-placeholder = ตัวกรองสปอยล์

## The preview

# $reason is why the preview couldn't run.
policies-preview-failed = ยังไม่พร้อม: { $reason }
# $count is how many members it would have flagged, $cited how many messages it cited. The <b> parts are emphasised.
policies-preview-head = ใน 7 วันที่ผ่านมา จะติดธงสมาชิก <b>{ $count }</b> คน และอ้างถึง <b>{ $cited }</b> ข้อความ
# $count is how many messages were checked.
policies-preview-nothing = ตรวจกับ { $count } ข้อความ และไม่มีอะไรเข้ากฎนี้ มักเป็นข่าวดี แต่ก็หมายความว่าตัวอย่างบอกไม่ได้ว่ากฎใช้ได้ผลหรือไม่ ลองใช้คำที่คุณรู้ว่ามีคนเคยใช้
# A trusted member the rule also caught. $name is who, $count how many of their messages.
policies-shielded-name = { $name } ({ $count } ข้อความ)
# $count is how many trusted members matched, $names who, separated by commas.
policies-shielded = สมาชิกที่เชื่อถือได้ { $count } คนเข้าข่ายกฎนี้ด้วย และรอดมาเพราะสถานะของพวกเขาเท่านั้น: { $names } หากกฎนี้มีไว้สำหรับผู้บุกรุก แสดงว่ากำลังจับบทสนทนาปกติ
# $rules names the rules the preview couldn't check, separated by commas.
policies-unchecked = ไม่ได้ตรวจที่นี่: { $rules }
# $score is how strongly the member was flagged.
policies-suspected = { $score } · น่าสงสัย
# $score is how strongly the member was flagged.
policies-provable = { $score } · พิสูจน์ได้
policies-checking = กำลังตรวจประวัติจริง…
policies-preview = ดูตัวอย่างกับประวัติจริง
policies-enable = เปิดใช้นโยบายนี้
policies-preview-first = ดูตัวอย่างก่อนเปิดใช้
