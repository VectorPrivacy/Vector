### zh-Hant: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = 管理
moderation-unnamed = 社群
moderation-epoch = 紀元 { $epoch }
moderation-close = 關閉
moderation-tab-members = 成員
moderation-tab-policies = 政策
moderation-search = 搜尋成員…

## Lengths of time, written short: 5s, 3m, 2h, 4d, 1.5y

moderation-ago-unknown = 未知
moderation-ago-seconds = { $count } 秒
moderation-ago-minutes = { $count } 分
moderation-ago-hours = { $count } 時
moderation-ago-days = { $count } 天
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } 年

## The raid warning

moderation-raid = 突襲：已標記 { $count } 個帳號。
moderation-raid-cohort = { $count } 個帳號發了「{ $sample }」。
moderation-raid-burst = { $count } 個帳號在 { $span } 內相繼加入。
moderation-raid-unticked = 他們預設未勾選，也就是將被移除的對象。
moderation-publishing = 發布中。請保持此視窗開啟直到完成。

## Counts across the top, shown in capitals

moderation-stat-members = 成員
moderation-stat-trusted = 受信任
moderation-stat-staff = 管理團隊
moderation-stat-flagged = 已標記

## The member list

moderation-filter-all = 所有人
moderation-filter-removing = 移除中
moderation-filter-staying = 留下
moderation-kept-note = 預設會保留所有人。取消勾選某人，即可在下次輪換時切斷其存取。
moderation-no-match = 沒有符合的成員。
moderation-protected = 受保護
moderation-badge-owner = 擁有者
moderation-badge-you = 你
moderation-badge-staff = 管理團隊
moderation-badge-regular = 常客
moderation-badge-check = 待查
moderation-meta-here = 已加入 <b>{ $age }</b>
moderation-meta-age-unknown = 加入時間未知
moderation-meta-messages = <b>{ $count }</b> 則訊息
moderation-meta-distinct = <b>{ $count }</b> 則不重複
moderation-meta-via = 透過 { $label }

## The footer

moderation-staying = <b>{ $count }</b> 人留下
moderation-removing = <b>{ $count }</b> 人移除
moderation-banlist = 停權名單 { $count }/{ $max }
moderation-revoke = 撤銷 { $count } 個邀請
moderation-no-invites = 沒有邀請連結
moderation-remove-rotate = 移除 { $count } 人並輪換
moderation-rotate = 輪換金鑰
moderation-ban-rotate-count = 停權 { $count } 人並輪換
moderation-ban-rotate = 停權並輪換
moderation-banlist-full = 停權名單上限為 { $max }，僅剩 { $room } 個空位。請改用輪換：輪換沒有上限。

## Confirming an action

moderation-revoke-title = 撤銷所有邀請連結
moderation-revoke-text = 要停用全部 { $count } 個公開邀請連結嗎？持有連結的人將無法再加入，現有成員不受影響。
moderation-remove-title = 移除成員並輪換
moderation-remove-text = 將從社群移除 { $count } 位成員，然後產生新的紀元，只有其餘 { $kept } 位成員能跟上。他們會從所有人的成員名單中消失並失去存取權，但不會被停權。
moderation-remove-slow = 這會為每位成員各發布一次移除，因此 { $count } 人需要一段時間。
moderation-rotate-title = 輪換金鑰
moderation-rotate-text = 為目前社群中的所有人產生新的紀元。邀請連結外流、但成員都是真人時適用。
moderation-links-live = { $count } 個邀請連結仍然有效。持有連結的人在此之後可立即重新加入。請先撤銷。
moderation-ban-title = 停權並輪換
moderation-ban-text = 將停權 { $count } 位成員，並圍繞他們輪換金鑰。他們會被加入停權名單、失去所有身分組，且在解除停權前無法重新加入。

## Progress and results

moderation-revoking = 正在撤銷邀請連結…
moderation-revoked = 已撤銷 { $count } 個邀請連結
moderation-revoked-some = 已撤銷 { $count } 個，{ $failed } 個失敗
moderation-revoke-failed = 無法撤銷
moderation-banning = 正在停權 { $count } 人…
moderation-removing-progress = 正在移除 { $done }/{ $total }
moderation-removing-percent = { $percent }% — 請保持開啟直到完成。
moderation-rotating = 正在輪換金鑰…
moderation-banned = 已停權 { $count } 人並完成輪換。
moderation-removed = 已移除 { $count } 人並完成輪換。
moderation-removed-refused = 已移除 { $count } 人並完成輪換。{ $refused } 個被拒絕。
moderation-rotated = 金鑰已輪換。
moderation-ban-failed = 無法停權
moderation-ban-unrotated = 已停權，但金鑰尚未輪換
moderation-ban-unrotated-text = { $count } 個帳號已被停權，無法發言。但在輪換完成前，他們仍持有目前的金鑰，仍可閱讀內容。請使用「輪換金鑰」完成設定。
moderation-remove-failed = 無法完成移除
moderation-no-data = 沒有管理資料。
