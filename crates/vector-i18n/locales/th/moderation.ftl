### th: machine-drafted, awaiting review by native speakers.
### The Moderation console: its members, the raid warning, and the removal and ban actions.

## Header and tabs

# Shown over the community's name, in capitals
moderation-title = การดูแล
# Stands in for a community with no name
moderation-unnamed = คอมมูนิตี้
# $epoch is the community's key generation, a number.
moderation-epoch = ยุค { $epoch }
moderation-close = ปิด
moderation-tab-members = สมาชิก
moderation-tab-policies = นโยบาย
moderation-search = ค้นหาสมาชิก...

## Lengths of time, written short: 5s, 3m, 2h, 4d, 1.5y

moderation-ago-unknown = ไม่ทราบ
# $count is a number of seconds.
moderation-ago-seconds = { $count } วิ
# $count is a number of minutes.
moderation-ago-minutes = { $count } น.
# $count is a number of hours.
moderation-ago-hours = { $count } ชม.
# $count is a number of days.
moderation-ago-days = { $count } วัน
# $count is a number of years, with one decimal place.
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } ปี

## The raid warning

# $count is how many accounts look like raiders.
moderation-raid = เรด: ติดธง { $count } บัญชี
# $count is how many accounts posted the same thing, $sample the start of what they posted.
moderation-raid-cohort = { $count } บัญชีโพสต์ “{ $sample }”
# $count is how many joined, $span how close together, such as 3m.
moderation-raid-burst = { $count } บัญชีเข้าร่วมภายใน { $span } ของกันและกัน
moderation-raid-unticked = ไม่ได้ติ๊กไว้ตั้งแต่ต้น จึงเป็นกลุ่มที่กำลังจะถูกนำออก
moderation-publishing = กำลังเผยแพร่ เปิดหน้านี้ค้างไว้จนกว่าจะเสร็จ

## Counts across the top, shown in capitals

moderation-stat-members = สมาชิก
moderation-stat-trusted = เชื่อถือได้
moderation-stat-staff = ทีมงาน
moderation-stat-flagged = ติดธง

## The member list

moderation-filter-all = ทุกคน
moderation-filter-removing = ที่นำออก
moderation-filter-staying = ที่อยู่ต่อ
moderation-kept-note = ทุกคนอยู่ต่อโดยค่าเริ่มต้น เอาเครื่องหมายติ๊กออกเพื่อตัดใครสักคนออกในการหมุนเวียนคีย์ครั้งถัดไป
moderation-no-match = ไม่มีสมาชิกที่ตรงกัน
# A member's protection, when the reason isn't given
moderation-protected = ได้รับการคุ้มครอง
# Badges beside a member, shown in capitals
moderation-badge-owner = เจ้าของ
moderation-badge-you = คุณ
moderation-badge-staff = ทีมงาน
moderation-badge-regular = ประจำ
moderation-badge-check = ตรวจสอบ
# How long a member has been here. $age is short, such as 3d. The <b> part is emphasised.
moderation-meta-here = อยู่มา <b>{ $age }</b>
moderation-meta-age-unknown = ไม่ทราบอายุ
# How many messages a member has sent. The <b> part is emphasised.
moderation-meta-messages = <b>{ $count }</b> ข้อความ
# How many of a member's messages differ from each other. The <b> part is emphasised.
moderation-meta-distinct = <b>{ $count }</b> ไม่ซ้ำกัน
# $label is the name of the invite link they joined through.
moderation-meta-via = ผ่าน { $label }

## The footer

# $count is how many members stay. The <b> part is emphasised.
moderation-staying = <b>{ $count }</b> อยู่ต่อ
# $count is how many members are being removed. The <b> part is emphasised.
moderation-removing = <b>{ $count }</b> นำออก
# How full the banlist is. $count is how many are banned, $max the most it holds.
moderation-banlist = รายชื่อที่ถูกแบน { $count }/{ $max }
# $count is how many live invite links there are.
moderation-revoke = เพิกถอนคำเชิญ { $count } รายการ
moderation-no-invites = ไม่มีลิงก์เชิญ
# $count is how many members are being removed.
moderation-remove-rotate = นำออก { $count } และหมุนเวียนคีย์
moderation-rotate = หมุนเวียนคีย์
# $count is how many members are being banned.
moderation-ban-rotate-count = แบน { $count } และหมุนเวียนคีย์
moderation-ban-rotate = แบนและหมุนเวียนคีย์
# $max is the most the banlist holds, $room how many places are left.
moderation-banlist-full = รายชื่อที่ถูกแบนจุได้ { $max } ที่ว่างเหลือเพียง { $room } ที่ ให้หมุนเวียนคีย์แทน ซึ่งไม่มีขีดจำกัด

## Confirming an action

moderation-revoke-title = เพิกถอนลิงก์เชิญทั้งหมด
# $count is how many public invite links there are.
moderation-revoke-text = เลิกใช้ลิงก์เชิญสาธารณะทั้ง { $count } ลิงก์หรือไม่? ผู้ที่ถือลิงก์จะเข้าร่วมไม่ได้อีก สมาชิกปัจจุบันไม่ได้รับผลกระทบ
moderation-remove-title = นำสมาชิกออกและหมุนเวียนคีย์
# $count is how many members are removed, $kept how many remain.
moderation-remove-text = นำสมาชิก { $count } คนออกจากคอมมูนิตี้ แล้วสร้างยุคใหม่ที่มีเพียง { $kept } คนที่เหลือตามได้ พวกเขาจะถูกลบออกจากรายชื่อสมาชิกของทุกคนและสูญเสียการเข้าถึง โดยไม่ถูกแบน
# $count is how many members are removed.
moderation-remove-slow = การดำเนินการนี้เผยแพร่การนำออกทีละสมาชิก ดังนั้น { $count } คนจะใช้เวลาสักพัก
moderation-rotate-title = หมุนเวียนคีย์
moderation-rotate-text = สร้างยุคใหม่สำหรับทุกคนที่อยู่ในคอมมูนิตี้ตอนนี้ ใช้เมื่อลิงก์เชิญรั่วไหลแต่สมาชิกทั้งหมดเป็นตัวจริง
# $count is how many invite links still work.
moderation-links-live = ลิงก์เชิญยังใช้งานได้อยู่ { $count } ลิงก์ ผู้ที่ถือลิงก์เข้าร่วมใหม่ได้ทันทีหลังจากนี้ เพิกถอนลิงก์ก่อน
moderation-ban-title = แบนและหมุนเวียนคีย์
# $count is how many members are banned.
moderation-ban-text = แบนสมาชิก { $count } คนและหมุนเวียนคีย์รอบตัวพวกเขา พวกเขาจะถูกเพิ่มในรายชื่อที่ถูกแบน ถูกถอดบทบาททั้งหมด และเข้าร่วมใหม่ไม่ได้จนกว่าจะถูกปลดแบน

## Progress and results

moderation-revoking = กำลังเพิกถอนลิงก์เชิญ…
# $count is how many links were revoked.
moderation-revoked = เพิกถอนลิงก์เชิญแล้ว { $count } ลิงก์
# $count is how many were revoked, $failed how many couldn't be.
moderation-revoked-some = เพิกถอนแล้ว { $count } ล้มเหลว { $failed }
moderation-revoke-failed = เพิกถอนไม่สำเร็จ
# $count is how many members are being banned.
moderation-banning = กำลังแบน { $count }…
# $done is how many have been removed so far, $total how many in all.
moderation-removing-progress = กำลังนำออก { $done }/{ $total }
# $percent is how far it has got.
moderation-removing-percent = { $percent }% — เปิดหน้านี้ค้างไว้จนกว่าจะเสร็จ
moderation-rotating = กำลังหมุนเวียนคีย์…
# $count is how many members were banned.
moderation-banned = แบน { $count } และหมุนเวียนคีย์แล้ว
# $count is how many members were removed.
moderation-removed = นำออก { $count } และหมุนเวียนคีย์แล้ว
# $count is how many members were removed, $refused how many refused it.
moderation-removed-refused = นำออก { $count } และหมุนเวียนคีย์แล้ว ถูกปฏิเสธ { $refused }
moderation-rotated = หมุนเวียนคีย์แล้ว
moderation-ban-failed = แบนไม่สำเร็จ
moderation-ban-unrotated = แบนแล้ว แต่คีย์ไม่ได้หมุนเวียน
# $count is how many were banned.
moderation-ban-unrotated-text = บัญชีที่ถูกแบน { $count } บัญชีโพสต์ไม่ได้ แต่ยังถือคีย์ปัจจุบันและอ่านได้จนกว่าการหมุนเวียนจะเสร็จ ใช้หมุนเวียนคีย์เพื่อทำให้เสร็จ
moderation-remove-failed = นำออกไม่สำเร็จ
moderation-no-data = ไม่มีข้อมูลการดูแล
