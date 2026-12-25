### zh-Hant: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = 管理
moderation-unnamed = 社群
moderation-epoch = 金鑰版本 { $epoch }
moderation-close = 關閉
moderation-tab-members = 成員
moderation-tab-policies = 規則
moderation-search = 搜尋成員…

## Lengths of time, written short: 5s, 3m, 2h, 4d, 1.5y

moderation-ago-unknown = 未知
moderation-ago-seconds = { $count } 秒
moderation-ago-minutes = { $count } 分鐘
moderation-ago-hours = { $count } 小時
moderation-ago-days = { $count } 天
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } 年

## The raid warning

moderation-raid = 突襲：已標記 { $count } 個帳號。
moderation-raid-cohort = { $count } 個帳號發了「{ $sample }」。
moderation-raid-burst = { $count } 個帳號在 { $span } 內相繼加入。
moderation-raid-unticked = 這些帳號預設沒有勾選，也就是會被移除。
moderation-publishing = 正在發布，完成前請不要關閉這個畫面。

## Counts across the top, shown in capitals

moderation-stat-members = 成員
moderation-stat-trusted = 受信任
moderation-stat-staff = 管理團隊
moderation-stat-flagged = 可疑

## The member list

moderation-filter-all = 所有人
moderation-filter-removing = 將移除
moderation-filter-staying = 保留
moderation-kept-note = 預設會保留所有人。取消勾選的人，下次更新金鑰後就無法再存取。
moderation-no-match = 找不到符合的成員。
moderation-protected = 受保護
moderation-badge-owner = 擁有者
moderation-badge-you = 你
moderation-badge-staff = 管理團隊
moderation-badge-regular = 常客
moderation-badge-check = 待確認
moderation-meta-here = 加入 <b>{ $age }</b>
moderation-meta-age-unknown = 加入時間不明
moderation-meta-messages = <b>{ $count }</b> 則訊息
moderation-meta-distinct = <b>{ $count }</b> 則內容不重複
moderation-meta-via = 透過 { $label } 加入

## The footer

moderation-staying = 保留 <b>{ $count }</b> 人
moderation-removing = 移除 <b>{ $count }</b> 人
moderation-banlist = 停權名單 { $count }/{ $max }
moderation-revoke = 撤銷 { $count } 個邀請
moderation-no-invites = 沒有邀請連結
moderation-remove-rotate = 移除 { $count } 人並更新金鑰
moderation-rotate = 更新金鑰
moderation-ban-rotate-count = 停權 { $count } 人並更新金鑰
moderation-ban-rotate = 停權並更新金鑰
moderation-banlist-full = 停權名單最多 { $max } 人，目前只剩 { $room } 個名額。請改用「更新金鑰」，沒有人數上限。

## Confirming an action

moderation-revoke-title = 撤銷所有邀請連結
moderation-revoke-text = 要停用全部 { $count } 個公開邀請連結嗎？之後拿著連結的人將無法加入，現有成員不受影響。
moderation-remove-title = 移除成員並更新金鑰
moderation-remove-text = 將從社群移除 { $count } 位成員，並換上只有留下的 { $kept } 位成員才能取得的新金鑰。被移除的人會從所有人的成員列表中消失，也無法再存取社群，但不會被停權。
moderation-remove-slow = 每移除一位成員都要發布一次，所以 { $count } 人需要一點時間。
moderation-rotate-title = 更新金鑰
moderation-rotate-text = 為目前社群裡的所有人換上新金鑰。適合邀請連結外流，但成員都沒有問題的時候使用。
moderation-links-live = 還有 { $count } 個邀請連結有效。拿著連結的人在更新後馬上就能再加入，請先撤銷連結。
moderation-ban-title = 停權並更新金鑰
moderation-ban-text = 將停權 { $count } 位成員，並更新金鑰將他們排除在外。他們會列入停權名單、失去所有身分組，解除停權前無法重新加入。

## Progress and results

moderation-revoking = 正在撤銷邀請連結…
moderation-revoked = 已撤銷 { $count } 個邀請連結
moderation-revoked-some = 已撤銷 { $count } 個，{ $failed } 個失敗
moderation-revoke-failed = 無法撤銷
moderation-banning = 正在停權 { $count } 人…
moderation-removing-progress = 正在移除 { $done }/{ $total }
moderation-removing-percent = { $percent }%：完成前請不要關閉。
moderation-rotating = 正在更新金鑰…
moderation-banned = 已停權 { $count } 人並更新金鑰。
moderation-removed = 已移除 { $count } 人並更新金鑰。
moderation-removed-refused = 已移除 { $count } 人並更新金鑰，另有 { $refused } 人無法移除。
moderation-rotated = 金鑰已更新。
moderation-ban-failed = 無法停權
moderation-ban-unrotated = 已停權，但金鑰尚未更新
moderation-ban-unrotated-text = 這 { $count } 個帳號已被停權，無法發言，但手上仍有目前的金鑰，在金鑰更新完成前還是看得到內容。請使用「更新金鑰」完成最後一步。
moderation-remove-failed = 無法完成移除
moderation-no-data = 沒有管理資料。
