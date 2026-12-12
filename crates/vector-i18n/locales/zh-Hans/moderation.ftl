### zh-Hans: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = 管理
moderation-unnamed = 社区
moderation-epoch = 纪元 { $epoch }
moderation-close = 关闭
moderation-tab-members = 成员
moderation-tab-policies = 策略
moderation-search = 搜索成员...

## Lengths of time

moderation-ago-unknown = 未知
moderation-ago-seconds = { $count }秒
moderation-ago-minutes = { $count }分钟
moderation-ago-hours = { $count }小时
moderation-ago-days = { $count }天
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }年

## The raid warning

moderation-raid = { $count ->
   *[other] 突袭：已标记 { $count } 个账户。
}
moderation-raid-cohort = { $count } 个账户发布了“{ $sample }”。
moderation-raid-burst = { $count } 个账户在彼此 { $span } 内加入。
moderation-raid-unticked = 它们默认未勾选，也就是将被移除的人。
moderation-publishing = 正在发布。请保持此页面打开，直到完成。

## Counts across the top

moderation-stat-members = 成员
moderation-stat-trusted = 受信任
moderation-stat-staff = 管理员
moderation-stat-flagged = 已标记

## The member list

moderation-filter-all = 所有人
moderation-filter-removing = 移除
moderation-filter-staying = 保留
moderation-kept-note = 默认保留所有人。取消勾选某人，即可在下次轮换时将其排除。
moderation-no-match = 没有匹配的成员。
moderation-protected = 受保护
moderation-badge-owner = 所有者
moderation-badge-you = 你
moderation-badge-staff = 管理员
moderation-badge-regular = 常客
moderation-badge-check = 待查
moderation-meta-here = 已加入 <b>{ $age }</b>
moderation-meta-age-unknown = 时长未知
moderation-meta-messages = { $count ->
   *[other] <b>{ $count }</b> 条消息
}
moderation-meta-distinct = <b>{ $count }</b> 条不重复
moderation-meta-via = 通过 { $label }

## The footer

moderation-staying = <b>{ $count }</b> 人保留
moderation-removing = <b>{ $count }</b> 人移除
moderation-banlist = 封禁名单 { $count }/{ $max }
moderation-revoke = { $count ->
   *[other] 撤销 { $count } 个邀请
}
moderation-no-invites = 没有邀请链接
moderation-remove-rotate = 移除 { $count } 人并轮换
moderation-rotate = 轮换密钥
moderation-ban-rotate-count = 封禁 { $count } 人并轮换
moderation-ban-rotate = 封禁并轮换
moderation-banlist-full = { $room ->
   *[other] 封禁名单上限为 { $max }，仅剩 { $room } 个空位。请改用轮换：它没有上限。
}

## Confirming an action

moderation-revoke-title = 撤销所有邀请链接
moderation-revoke-text = { $count ->
    [one] 停用公开邀请链接？持有该链接的人将无法再加入。现有成员不受影响。
   *[other] 停用全部 { $count } 个公开邀请链接？持有任一链接的人将无法再加入。现有成员不受影响。
}
moderation-remove-title = 移除成员并轮换
moderation-remove-text = { $count ->
   *[other] 将 { $count } 位成员移出社区，然后生成新纪元，只有剩下的 { $kept } 人能跟上。他们会从所有人的成员列表中消失并失去访问权限，但不会被封禁。
}
moderation-remove-slow = 这会为每位成员各发布一条移除记录，所以 { $count } 人需要一些时间。
moderation-rotate-title = 轮换密钥
moderation-rotate-text = 为当前社区中的所有人生成新纪元。邀请链接泄露但成员都是真实用户时，请使用此项。
moderation-links-live = { $count ->
    [one] 仍有 1 个邀请链接有效。持有它的人在此操作后可立即重新加入。请先撤销它。
   *[other] 仍有 { $count } 个邀请链接有效。持有任一链接的人在此操作后可立即重新加入。请先撤销它们。
}
moderation-ban-title = 封禁并轮换
moderation-ban-text = { $count ->
   *[other] 封禁 { $count } 位成员，并围绕他们轮换密钥。他们会被加入封禁名单、被取消所有角色，并且在解封之前无法重新加入。
}

## Progress and results

moderation-revoking = 正在撤销邀请链接…
moderation-revoked = { $count ->
   *[other] 已撤销 { $count } 个邀请链接
}
moderation-revoked-some = 已撤销 { $count } 个，{ $failed } 个失败
moderation-revoke-failed = 无法撤销
moderation-banning = 正在封禁 { $count } 人…
moderation-removing-progress = 正在移除 { $done }/{ $total }
moderation-removing-percent = { $percent }% — 请保持此页面打开，直到完成。
moderation-rotating = 正在轮换密钥…
moderation-banned = 已封禁 { $count } 人并完成轮换。
moderation-removed = 已移除 { $count } 人并完成轮换。
moderation-removed-refused = 已移除 { $count } 人并完成轮换。{ $refused } 人拒绝。
moderation-rotated = 密钥已轮换。
moderation-ban-failed = 无法封禁
moderation-ban-unrotated = 已封禁，但密钥尚未轮换
moderation-ban-unrotated-text = { $count ->
   *[other] 这 { $count } 个账户已被封禁，无法发言。但在轮换完成之前，它们仍持有当前密钥，仍然可以阅读。请使用“轮换密钥”完成操作。
}
moderation-remove-failed = 无法完成移除
moderation-no-data = 没有管理数据。
