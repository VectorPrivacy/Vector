### zh-Hans: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = 概览
community-settings-page-relays = 中继
community-settings-page-roles = 角色
community-settings-page-bans = 封禁
community-settings-page-audit = 审计日志

## Sections

community-settings-section-identity = 图标和名称
    .keys = 图标 头像 标志 logo 图片 名称 名字 标题 改名 重命名
community-settings-section-banner = 横幅
    .keys = 横幅 封面 头图 背景 图片
community-settings-section-description = 简介
    .keys = 简介 描述 介绍 说明 关于
community-settings-section-system-messages = 系统消息
    .keys = 系统消息 加入 退出 离开 欢迎 频道 通知
community-settings-section-landing-channel = 默认频道
    .keys = 默认频道 落地 首个 新成员 规则 欢迎 验证 入群 新手 引导
community-settings-section-relay-list = 托管中继
    .keys = 中继 服务器 托管 网络 nostr
community-settings-section-voice-relays = 语音中继
    .keys = 语音 中继 iroh 通话 音频
community-settings-section-ban-list = 已封禁成员
    .keys = 封禁 已封禁 解封 拉黑 移除 黑名单
community-settings-section-audit-list = 审计日志
    .keys = 审计 日志 历史 更改 操作 谁 时间 记录

## Checking a relay address as it's added

community-settings-relay-invalid = 这不是有效的中继地址。
community-settings-relay-scheme = 请使用 wss://；.onion 或 .i2p 地址可使用 ws://。
community-settings-relay-listed = 该中继已在列表中。
community-settings-voice-relay-scheme = 语音中继是 https:// 地址。
community-settings-voice-relays-max = { $count ->
   *[other] 最多 { $count } 个语音中继。
}

## Overview

community-settings-new = 新
community-settings-add-banner = 添加横幅
community-settings-no-banner = 无横幅
community-settings-change-icon = 更换图标
community-settings-change-banner = 更换横幅
community-settings-remove = 移除
community-settings-remove-banner = 移除横幅
community-settings-name = 社区名称
community-settings-icon-hint = 图标会显示在侧栏和每个邀请旁边。方形图片裁剪效果最好。
community-settings-description-hint = 这个社区是做什么的
community-settings-system-messages = 加入和退出消息
community-settings-system-messages-hint = 在私密频道中，只有能阅读该频道的成员才能看到。
community-settings-landing = 新成员的起始位置
community-settings-landing-hint = 加入后首先打开它，直到他们选择其他频道。
community-settings-landing-first = 他们可阅读的第一个频道
community-settings-system-messages-off = 关闭

## Relays

community-settings-auth-tip = AUTH 是什么意思
community-settings-add = 添加
community-settings-no-relays = 此社区没有记录任何中继。
community-settings-iroh-relays = 使用由 n0 运营的 iroh 公共中继。
community-settings-learn-more = 了解更多
community-settings-relays-lede = 此社区中的每条消息、每个频道和成员列表都存放在这些中继上，并经过端到端加密。
community-settings-relays-hint = 新中继会先经过检查并获得此社区的全部历史记录，然后才会有人迁移过去，旧中继会告诉成员大家去了哪里。
community-settings-relay-auth = AUTH
community-settings-voice-relays-lede = 语音频道通过这些中继连接，并经过端到端加密。每个中继都能看到通话者从哪里连接。

## Bans

community-settings-no-matches = 无匹配项。
community-settings-no-bans = 此社区没有任何人被封禁。
community-settings-select-all = 全选（{ $count }）
community-settings-deselect-all = 取消全选（{ $count }）
community-settings-select-matches = 选择匹配项（{ $count }）
community-settings-deselect-matches = 取消选择匹配项（{ $count }）
community-settings-bans-lede = 被封禁的成员在此社区的任何地方都会被禁言，且在解封之前无法重新加入。
community-settings-bans-count = { $count } / { $max }
community-settings-unban-all = 全部解封
community-settings-unban = 解封 { $count } 人
community-settings-unbanning = 正在解封 { $count } 人...
community-settings-selected = { $count ->
   *[other] 已选择 { $count } 位成员
}
community-settings-clear = 清除

## Audit Log

community-settings-audit-reading = 正在读取此社区的历史记录…
community-settings-audit-empty = 这里还没有发生任何事。
community-settings-show-more = 显示更多
community-settings-audit-compacted = 本设备未经历的一次密钥轮换之前的部分历史记录无法读取。
community-settings-sync-report = 同步报告
community-settings-refresh = 刷新
community-settings-audit-lede = 对此社区的每一项更改，都由更改者签名。

## The save bar

community-settings-saving-progress = 正在保存 { $percent }%
community-settings-saving = 正在保存...
community-settings-save-before-closing = 关闭前请保存或重置你的更改
community-settings-unsaved = 你有未保存的更改
community-settings-reset = 重置
community-settings-save = 保存更改

community-settings-unnamed = 社区

## Sync Report

community-settings-report-reading = 正在读取控制层…
community-settings-report-flagged = 值得留意
community-settings-report-full = 完整报告
community-settings-report-lede = 本设备如何读取此社区。仅包含版本和短 ID，可放心分享。
community-settings-report-close = 关闭
community-settings-report-copy = 复制报告

## Leaving or deleting a community

community-settings-not-deleted = 未删除
community-settings-not-deleted-text = 名称不匹配，因此没有做任何更改。
community-settings-delete-failed = 删除失败
community-settings-leave-failed = 退出失败

## Relays

community-settings-auth-title = 此中继使用 AUTH
community-settings-auth-text = AUTH 中继会要求每个应用用其 Nostr 密钥登录。Vector 会以你的身份登录，因此每次连接时，中继都能把你的 npub 与此社区关联起来。没有 AUTH 时，中继只能通过 Concord 的匿名密钥看到此社区。

    为了更快的连接和更好的隐私，请使用没有 AUTH 的中继。
community-settings-relays-max = 最多 { $max } 个中继。
community-settings-relays-checking = 正在检查新中继
community-settings-relay-refused = 此中继无法托管该社区
community-settings-relay-cant-hold = { $relay } 无法容纳此社区。
community-settings-move-title = 迁移此社区之前
community-settings-move-text = { $cautions }<br><br>仍要迁移吗？
community-settings-move-anyway = 仍然迁移
community-settings-moving = 正在迁移到新中继
community-settings-moved = 所有人都会跟随社区迁移到新中继
community-settings-moved-gaps = 已迁移，但有少量缺失
community-settings-unban-failed = 解封失败
community-settings-report-copied = 已复制同步报告
community-settings-report-unread = 无法读取该报告。
community-settings-audit-unread = 无法读取审计日志。

## What could go wrong moving to these relays

community-settings-caution-throttled = { $relays } 对短时间内的一批测试事件进行了限速。位于限速中继上的社区在繁忙时可能丢失帖子并失去同步。
community-settings-caution-tor = { $count ->
   *[other] { $relays } 只能通过 Tor 访问。使用标准网络或 I2P 的 Vector 成员将无法连接。
}
community-settings-caution-tor-last = { $count ->
   *[other] { $relays } 只能通过 Tor 访问。使用标准网络或 I2P 的 Vector 成员将无法连接，而且没有其他中继可用，他们会失去此社区。
}
community-settings-caution-i2p = { $count ->
   *[other] { $relays } 只能通过 I2P 访问。使用标准网络或 Tor 的 Vector 成员将无法连接。
}
community-settings-caution-i2p-last = { $count ->
   *[other] { $relays } 只能通过 I2P 访问。使用标准网络或 Tor 的 Vector 成员将无法连接，而且没有其他中继可用，他们会失去此社区。
}

## Changing a community's icon or banner

community-art-upload-stopped = 上传已停止
community-art-icon-failed = 无法更新图标
community-art-pick-icon = 选择社区图标
community-art-pick-image = 选择图片
community-art-unreadable = 无法读取该图片
