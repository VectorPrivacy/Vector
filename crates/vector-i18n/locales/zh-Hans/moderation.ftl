### zh-Hans: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = 管理
moderation-unnamed = 社区
moderation-epoch = 第 { $epoch } 代密钥
moderation-close = 关闭
moderation-tab-members = 成员
moderation-tab-policies = 规则
moderation-search = 搜索成员…

## Lengths of time

moderation-ago-unknown = 未知
moderation-ago-seconds = { $count } 秒
moderation-ago-minutes = { $count } 分钟
moderation-ago-hours = { $count } 小时
moderation-ago-days = { $count } 天
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } 年

## The raid warning

moderation-raid = 突袭：已标记 { $count } 个账号。
moderation-raid-cohort = { $count } 个账号发了“{ $sample }”。
moderation-raid-burst = { $count } 个账号在 { $span } 内先后加入。
moderation-raid-unticked = 他们默认未勾选，也就是将被移除的人。
moderation-publishing = 正在发布，完成前请勿关闭此页面。

## Counts across the top

moderation-stat-members = 成员
moderation-stat-trusted = 受信任
moderation-stat-staff = 管理人员
moderation-stat-flagged = 已标记

## The member list

moderation-filter-all = 所有人
moderation-filter-removing = 将移除
moderation-filter-staying = 将保留
moderation-kept-note = 默认保留所有人。取消勾选后，该成员会在下次更换密钥时被排除在外。
moderation-no-match = 没有匹配的成员。
moderation-protected = 受保护
moderation-badge-owner = 所有者
moderation-badge-you = 你
moderation-badge-staff = 管理人员
moderation-badge-regular = 老成员
moderation-badge-check = 待核实
moderation-meta-here = 已加入 <b>{ $age }</b>
moderation-meta-age-unknown = 加入时间未知
moderation-meta-messages = <b>{ $count }</b> 条消息
moderation-meta-distinct = <b>{ $count }</b> 条不重复
moderation-meta-via = 通过 { $label } 加入

## The footer

moderation-staying = 保留 <b>{ $count }</b> 人
moderation-removing = 移除 <b>{ $count }</b> 人
moderation-banlist = 封禁名单 { $count }/{ $max }
moderation-revoke = 撤销 { $count } 个邀请
moderation-no-invites = 没有邀请链接
moderation-remove-rotate = 移除 { $count } 人并更换密钥
moderation-rotate = 更换密钥
moderation-ban-rotate-count = 封禁 { $count } 人并更换密钥
moderation-ban-rotate = 封禁并更换密钥
moderation-banlist-full = 封禁名单最多 { $max } 人，目前只剩 { $room } 个名额。请改用更换密钥，人数不限。

## Confirming an action

moderation-revoke-title = 撤销所有邀请链接
moderation-revoke-text = { $count ->
    [1] 停用公开邀请链接？拿到该链接的人将无法再加入，现有成员不受影响。
   *[other] 停用全部 { $count } 个公开邀请链接？拿到这些链接的人将无法再加入，现有成员不受影响。
}
moderation-remove-title = 移除成员并更换密钥
moderation-remove-text = 将 { $count } 位成员移出社区，并换上只有其余 { $kept } 人能收到的新密钥。被移除的人会从所有人的成员列表中消失，失去访问权限，但不会被封禁。
moderation-remove-slow = 每移除一位成员都要单独发布一条记录，移除 { $count } 人需要一些时间。
moderation-rotate-title = 更换密钥
moderation-rotate-text = 为社区现有的所有人换上新密钥。适合邀请链接泄露、但成员都没有问题的情况。
moderation-links-live = { $count ->
    [1] 还有 1 个邀请链接有效，拿到它的人可以在更换后马上重新加入。请先撤销它。
   *[other] 还有 { $count } 个邀请链接有效，拿到链接的人可以在更换后马上重新加入。请先撤销它们。
}
moderation-ban-title = 封禁并更换密钥
moderation-ban-text = 封禁 { $count } 位成员，并换上他们收不到的新密钥。他们会被加入封禁名单，失去所有角色，解封前无法重新加入。

## Progress and results

moderation-revoking = 正在撤销邀请链接…
moderation-revoked = 已撤销 { $count } 个邀请链接
moderation-revoked-some = 已撤销 { $count } 个，{ $failed } 个失败
moderation-revoke-failed = 无法撤销
moderation-banning = 正在封禁 { $count } 人…
moderation-removing-progress = 正在移除 { $done }/{ $total }
moderation-removing-percent = { $percent }%，完成前请勿关闭此页面。
moderation-rotating = 正在更换密钥…
moderation-banned = 已封禁 { $count } 人并更换密钥。
moderation-removed = 已移除 { $count } 人并更换密钥。
moderation-removed-refused = 已移除 { $count } 人并更换密钥，另有 { $refused } 人未能移除。
moderation-rotated = 密钥已更换。
moderation-ban-failed = 无法封禁
moderation-ban-unrotated = 已封禁，但密钥尚未更换
moderation-ban-unrotated-text = 这 { $count } 个账号已被封禁，无法发言。但他们手里仍有当前密钥，在密钥更换之前还能看到消息。请使用“更换密钥”完成操作。
moderation-remove-failed = 无法完成移除
moderation-no-data = 暂无管理数据。
