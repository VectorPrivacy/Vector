### zh-Hans: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = 概览
community-settings-page-relays = 中继
community-settings-page-roles = 角色
community-settings-page-bans = 封禁名单
community-settings-page-audit = 审计日志

## Sections

community-settings-section-identity = 图标和名称
    .keys = 图标 头像 标志 logo 图片 名称 名字 标题 改名 重命名
community-settings-section-banner = 横幅
    .keys = 横幅 封面 头图 背景 图片
community-settings-section-description = 简介
    .keys = 简介 描述 介绍 说明 关于
community-settings-section-system-messages = 系统消息
    .keys = 系统消息 加入 退出 离开 欢迎 频道 通知 system
community-settings-section-landing-channel = 默认频道
    .keys = 默认频道 首个频道 新成员 群规 规则 欢迎 验证 入群 新手 引导 landing
community-settings-section-relay-list = 社区中继
    .keys = 中继 服务器 托管 网络 relay nostr
community-settings-section-voice-relays = 语音中继
    .keys = 语音 中继 iroh 通话 音频
community-settings-section-ban-list = 已封禁成员
    .keys = 封禁 已封禁 解封 拉黑 移除 黑名单
community-settings-section-audit-list = 审计日志
    .keys = 审计 日志 历史 更改 操作 谁 时间 记录

## Checking a relay address as it's added

community-settings-relay-invalid = 这不是有效的中继地址。
community-settings-relay-scheme = 请使用 wss://。.onion 或 .i2p 地址也可以用 ws://。
community-settings-relay-listed = 该中继已在列表中。
community-settings-voice-relay-scheme = 语音中继地址须以 https:// 开头。
community-settings-voice-relays-max = 最多 { $count } 个语音中继。

## Overview

community-settings-new = 新
community-settings-add-banner = 添加横幅
community-settings-no-banner = 无横幅
community-settings-change-icon = 更换图标
community-settings-change-banner = 更换横幅
community-settings-remove = 移除
community-settings-remove-banner = 移除横幅
community-settings-name = 社区名称
community-settings-icon-hint = 图标会显示在侧边栏和每个邀请旁边，建议使用方形图片。
community-settings-description-hint = 介绍一下这个社区
community-settings-system-messages = 加入和退出消息
community-settings-system-messages-hint = 如果选了私密频道，只有能查看该频道的成员才能看到这些消息。
community-settings-landing = 新成员最先看到的频道
community-settings-landing-hint = 新成员加入后会先打开这个频道，之后可自行切换。
community-settings-landing-first = 第一个有权查看的频道
community-settings-system-messages-off = 关闭

## Relays

community-settings-auth-tip = 什么是 AUTH
community-settings-add = 添加
community-settings-no-relays = 此社区没有任何中继记录。
community-settings-iroh-relays = 当前使用 iroh 的公共中继，由 n0 运营。
community-settings-learn-more = 了解更多
community-settings-relays-lede = 这个社区的所有消息、频道和成员列表都存放在这些中继上，全程端到端加密。
community-settings-relays-hint = 迁移之前，会先检查新中继，并把社区的全部历史记录复制过去。旧中继会告诉成员社区搬到了哪里。
community-settings-relay-auth = AUTH
community-settings-voice-relays-lede = 语音频道通过这些中继连接，全程端到端加密。每个中继都能看到通话者的网络位置。

## Bans

community-settings-no-matches = 没有找到结果。
community-settings-no-bans = 此社区没有封禁任何人。
community-settings-select-all = 全选（{ $count }）
community-settings-deselect-all = 取消全选（{ $count }）
community-settings-select-matches = 选择搜索结果（{ $count }）
community-settings-deselect-matches = 取消选择搜索结果（{ $count }）
community-settings-bans-lede = 被封禁的成员无法在此社区的任何地方发言，解封之前也无法重新加入。
community-settings-bans-count = { $count } / { $max }
community-settings-unban-all = 全部解封
community-settings-unban = 解封 { $count } 人
community-settings-unbanning = 正在解封 { $count } 人…
community-settings-selected = 已选择 { $count } 位成员
community-settings-clear = 清空

## Audit Log

community-settings-audit-reading = 正在读取此社区的历史记录…
community-settings-audit-empty = 这里还没有任何记录。
community-settings-show-more = 显示更多
community-settings-audit-compacted = 有一次更换密钥发生在此设备加入之前，更早的部分历史记录无法读取。
community-settings-sync-report = 同步报告
community-settings-refresh = 刷新
community-settings-audit-lede = 社区的每一项更改都有操作者的签名。

## The save bar

community-settings-saving-progress = 正在保存 { $percent }%
community-settings-saving = 正在保存…
community-settings-save-before-closing = 关闭前请先保存或重置更改
community-settings-unsaved = 有未保存的更改
community-settings-reset = 重置
community-settings-save = 保存更改

community-settings-unnamed = 社区

## Sync Report

community-settings-report-reading = 正在读取社区的管理数据…
community-settings-report-flagged = 值得留意
community-settings-report-full = 完整报告
community-settings-report-lede = 显示此设备读取社区数据的情况。只包含版本号和短 ID，可以放心分享。
community-settings-report-close = 关闭
community-settings-report-copy = 复制报告

## Leaving or deleting a community

community-settings-not-deleted = 未删除
community-settings-not-deleted-text = 输入的名称不一致，未做任何更改。
community-settings-delete-failed = 删除失败
community-settings-leave-failed = 退出失败

## Relays

community-settings-auth-title = 此中继使用 AUTH
community-settings-auth-text = AUTH 中继会要求每个应用用自己的 Nostr 密钥登录。Vector 用的是你的身份，因此你每次连接，中继都能把你的 npub 与这个社区对应起来。如果没有 AUTH，中继只能看到 Concord 的匿名密钥。

    为了更快的连接和更好的隐私，请使用没有 AUTH 的中继。
community-settings-relays-max = 最多 { $max } 个中继。
community-settings-relays-checking = 正在检查新中继
community-settings-relay-refused = 此中继无法承载社区
community-settings-relay-cant-hold = { $relay } 无法承载此社区。
community-settings-move-title = 迁移社区之前
community-settings-move-text = { $cautions }<br><br>仍要迁移吗？
community-settings-move-anyway = 仍然迁移
community-settings-moving = 正在迁移到新中继
community-settings-moved = 所有人都会跟随社区换到新中继
community-settings-moved-gaps = 已迁移，但有少量内容缺失
community-settings-unban-failed = 解封失败
community-settings-report-copied = 已复制同步报告
community-settings-report-unread = 无法读取该报告。
community-settings-audit-unread = 无法读取审计日志。

## What could go wrong moving to these relays

community-settings-caution-throttled = { $relays } 对短时间内的大量测试请求进行了限速。使用限速中继的社区，在繁忙时可能会丢失消息、无法及时同步。
community-settings-caution-tor = { $relays } 只能通过 Tor 访问。使用标准网络或 I2P 的成员将无法连接。
community-settings-caution-tor-last = { $relays } 只能通过 Tor 访问。使用标准网络或 I2P 的成员将无法连接；由于没有其他中继可用，他们会失去这个社区。
community-settings-caution-i2p = { $relays } 只能通过 I2P 访问。使用标准网络或 Tor 的成员将无法连接。
community-settings-caution-i2p-last = { $relays } 只能通过 I2P 访问。使用标准网络或 Tor 的成员将无法连接；由于没有其他中继可用，他们会失去这个社区。

## Changing a community's icon or banner

community-art-upload-stopped = 上传已停止
community-art-icon-failed = 无法更新图标
community-art-pick-icon = 选择社区图标
community-art-pick-image = 选择图片
community-art-unreadable = 无法读取这张图片
