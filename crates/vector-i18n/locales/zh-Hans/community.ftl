### zh-Hans: machine-drafted, awaiting review by native speakers.

community-hide-banner = 隐藏横幅
community-show-banner = 显示横幅

## The community's menu

community-invite = 邀请他人
community-nickname = 更改昵称
community-settings = 社区设置
community-moderation = 管理
community-flagged = 已标记 { $count } 人
community-delete = 删除社区
community-leave = 退出社区

## A channel's or category's menu

channel-menu-delete = 删除频道
channel-menu-edit-category = 编辑分类
channel-menu-delete-category = 删除分类

## Leaving or deleting a community

community-delete-title = 删除此社区？
community-delete-text = 这将对所有人（包括你）永久终止“<b>{ $name }</b>”。无法再发送新消息，也没有人能重新加入。大家仍可删除自己过去的消息。此操作无法撤销。<br><br>请输入社区名称以确认：
community-leave-text = 退出“<b>{ $name }</b>”？之后需要新的邀请才能重新加入。

## A member posting without a membership on record

community-departed-title = 已离开的成员
community-departed-text = 他们已离开或被移除，却仍在发言。这可能有可疑之处，请留意。
community-unannounced-title = 未公告的成员
community-unannounced-text = 他们加入并在发言，却从未发布过加入事件。这可能有可疑之处，请留意。

community-private-channel = 私密频道
community-name-placeholder = 社区名称
community-description-placeholder = 告诉大家这里为何而聚

## Setting a nickname in a community

community-nickname-title = 更改昵称
community-nickname-title-other = 更改 { $name } 的昵称
community-nickname-placeholder = 昵称
community-nickname-text-mine = 此社区中的所有人都能看到。留空则使用你自己的名字。
community-nickname-text-theirs = 此社区中的所有人都能看到。留空则使用对方自己的名字。
community-nickname-failed = 无法设置昵称

## Joining

community-invalid-invite = 邀请无效
community-invalid-invite-text = 无法加载此邀请链接。
community-invalid-invite-why = 无法加载此邀请链接。

    { $error }
community-invite-loading = 正在加载社区邀请…
community-join-title = 加入 { $name }？
community-join-text = 你受邀加入 { $name }。
community-joining = 正在加入 { $name }…
community-join-failed = 加入失败
community-join-refused = 无法加入
community-removed-by-admin = 你已被管理员移出此社区
community-move-failed = 无法迁移

## Opening a go link

go-broken = 该链接已失效
go-not-member = 你不在此社区中
go-channel-unavailable = 你无法访问该频道
go-message-deleted = 该消息已被删除
go-message-not-yet = 该消息尚未同步到本设备
go-message-missing = 本设备上没有该消息

## A channel row's buttons, and the header's

community-channel-invite = 邀请他人
community-channel-edit = 编辑频道
community-channel-chat = 打开聊天
community-add-channel-to = 在 { $category } 中添加频道
community-chat-options = 聊天选项
community-details-hide = 隐藏详情
community-details-show = 显示详情
community-member-count = { $count ->
   *[other] { $count } 位成员
}

## Unread hints

community-unread-messages = 未读消息
community-unread-mentions = 未读提及

## The member list

community-section-admin = 管理员
community-section-members = 成员
community-owner = 所有者
community-bot = 机器人
community-departed = 离开后仍在发言
community-unannounced = 从未公告加入
community-members-loading = 正在加载成员…
community-members-quiet = 还没有人发言。成员发言后会出现在这里。
community-members-no-matches = 无匹配项。

## An invite to a community

community-invite-card = 社区邀请
community-invite-accept = 接受邀请
community-invite-decline = 拒绝邀请
community-invite-from = 来自
community-invite-owner = 所有者
community-invite-sent = 已发送
community-invite-received = 已收到
community-invite-expires = 到期
community-invite-accept-short = 接受
community-invite-decline-short = 拒绝

## Why a community step failed

community-not-found = 未找到社区
community-unknown-channel = 未知的社区频道
community-channel-not-found = 在社区中未找到频道
community-channel-needs-name = 频道需要名称
community-no-relays = 没有可用于托管社区的中继
community-no-media-servers = 未配置 Blossom 服务器。
community-first-channel = 社区的第一个频道无法删除
community-empty-attachment = 附件为空
community-signer-unavailable = 签名器不可用：{ $error }
community-upload-failed = 上传失败：{ $error }
