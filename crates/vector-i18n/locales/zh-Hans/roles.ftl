### zh-Hans: machine-drafted, awaiting review by native speakers.

## Sections

roles-section-role-list = 角色列表
    .keys = 角色 角色列表 顺序 等级 排序 创建 权限
roles-section-everyone-permissions = 权限
    .keys = 所有人 everyone 角色 权限 封禁 踢出 管理
roles-section-role-display = 显示
    .keys = 角色 名称 名字 颜色 访问 频道 范围
roles-section-role-permissions = 权限
    .keys = 角色 权限 封禁 踢出 管理
roles-section-role-members = 成员
    .keys = 角色 成员 持有者 分配 授予

## Permissions

roles-perm-manage-community = 管理社区
    .desc = 更改社区的名称、图标和简介。
roles-perm-manage-channels = 管理频道
    .desc = 创建、重命名和删除频道。
roles-perm-manage-roles = 管理角色
    .desc = 创建和编辑低于自己的角色，并将其授予成员。
roles-perm-create-invites = 创建邀请
    .desc = 生成邀请链接，并直接邀请他人。
roles-perm-view-audit-log = 查看审计日志
    .desc = 查看管理和管控操作的记录。
roles-perm-kick = 踢出成员
    .desc = 移除地位低于自己的成员。被踢出的成员可以重新加入。
roles-perm-ban = 封禁成员
    .desc = 封禁地位低于自己的成员，使其被禁言并被永久拒之门外。
roles-perm-manage-messages = 管理消息
    .desc = 隐藏地位低于自己的成员的消息。
roles-perm-pin = 置顶消息
    .desc = 将消息置顶到频道，让所有人看到。
roles-perm-timeout = 限时禁言
    .desc = 让地位低于自己的成员暂时禁言。
roles-perm-manage-nicknames = 管理昵称
    .desc = 更改地位低于自己的成员的昵称。
roles-perm-view-channels = 查看频道
    .desc = 查看频道并阅读其中发布的内容。
roles-perm-send = 发送消息
    .desc = 在频道中发言。
roles-perm-threads = 在主题串中发言
    .desc = 在主题串中回复。
roles-perm-attach = 添加附件
    .desc = 分享图片、视频和文件。
roles-perm-react = 添加回应
    .desc = 对消息做出回应。
roles-perm-history = 阅读历史消息
    .desc = 阅读在他们能看到频道之前发布的内容。
roles-perm-connect = 连接
    .desc = 加入通话。
roles-perm-speak = 发言
    .desc = 在通话中讲话。
roles-perm-video = 视频
    .desc = 在通话中共享摄像头或屏幕。
roles-perm-priority = 优先发言
    .desc = 讲话时压过其他人的声音。
roles-perm-mute = 静音成员
    .desc = 在通话中让地位低于自己的成员静音。
roles-perm-deafen = 拒听成员
    .desc = 在通话中让地位低于自己的成员无法收听。
roles-perm-move = 移动成员
    .desc = 将地位低于自己的成员在不同通话之间移动。
roles-perm-mention-everyone = 提及 @everyone
    .desc = 一次通知所有人，并可提及任何角色。
roles-perm-change-nickname = 更改昵称
    .desc = 选择自己在此社区中使用的称呼。

## Groups

roles-group-community = 社区
roles-group-moderation = 管理
roles-group-channels = 频道
roles-group-voice = 语音
roles-group-chat = 聊天

## The role list

roles-title = 角色
roles-loading = 正在加载...
roles-private-channel = 一个私密频道
roles-owner = 所有者
roles-none = 还没有角色。创建一个，开始为成员授予权限。
roles-unnamed = 未命名角色
roles-held = { $count ->
   *[other] { $count } 位成员
}
roles-held-everyone = 所有成员
roles-upgrade-title = 新角色功能已可用
roles-upgrade-text = @everyone、频道和语音权限，以及可删除的角色。所有角色都会保留，私密频道也保留谁能阅读的设置。
roles-upgrade = 切换
roles-create = 创建角色
roles-lede = 成员拥有其所持每个角色的权限。角色只能管理低于它的角色，所以顺序很重要：拖动即可排列。
roles-count = { $max ->
   *[other] { $count } / { $max } 个角色
}

## One role's pages

roles-back = 所有角色
roles-everyone-lede = 每位成员在获得任何角色之前拥有的权限。角色只能在此基础上增加，不能减少。
roles-custom-colour = 自定义颜色
roles-preview-unnamed = 新角色
roles-new = 新角色
roles-read-only = 此角色等级与你相同或更高，所以你只能查看，无法更改。
roles-name = 角色名称
roles-colour = 角色颜色
roles-display-separately = 单独显示成员
    .desc = 在成员列表中，将其成员列在该角色名称之下。
roles-mentionable = 允许任何人提及此角色
    .desc = 否则只有能提及 @everyone 的成员才能通知该角色。
roles-access = 访问范围
roles-access-every-channel = 所有频道
roles-access-only = 仅限 #{ $channel }
roles-access-hint = 限定在某个私密频道的角色就是该频道的访问名单：持有它才能在那里阅读。角色创建后无法更改此项。
roles-access-scoped = 仅限 #{ $channel }。持有此角色才能阅读该频道。
roles-access-everywhere = 所有频道。
roles-permissions-lede = 你只能开启自己拥有的权限。
roles-all-hold = 所有人都已持有此角色。
roles-no-matches = 无匹配项。
roles-cancel = 取消
roles-adding = 正在添加...
roles-add = 添加
roles-add-count = 添加 { $count } 人
roles-nobody = 还没有人持有此角色。
roles-remove = 移出角色
roles-members = 成员
roles-add-members = 添加成员
roles-delete = 删除角色

## Deleting a role, and switching a community to the new roles

roles-new-name = 新角色
roles-this-role = 此角色
roles-delete-title = 删除角色
roles-delete-text = { $holders ->
    [0] 删除 { $name }？此操作无法撤销。
    [one] 删除 { $name }？持有它的成员将失去其权限。此操作无法撤销。
   *[other] 删除 { $name }？持有它的 { $holders } 位成员将失去其权限。此操作无法撤销。
}
roles-switch-title = 切换到新角色功能
roles-switch-text = 新增 @everyone、频道权限和角色删除。所有角色都会保留。使用旧版 Vector 的成员会保留切换前的角色，在更新之前看不到之后的更改。
roles-switch = 切换
roles-name-required = 角色需要一个名称
roles-change-failed = 无法更改角色
roles-holders-failed = 无法更改此角色的持有者
