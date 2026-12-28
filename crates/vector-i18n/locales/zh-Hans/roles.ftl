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
    .keys = 角色 成员 拥有者 分配 授予

## Permissions

roles-perm-manage-community = 管理社区
    .desc = 更改社区的名称、图标和简介。
roles-perm-manage-channels = 管理频道
    .desc = 创建、重命名和删除频道。
roles-perm-manage-roles = 管理角色
    .desc = 创建和编辑层级低于自己的角色，并将其授予成员。
roles-perm-create-invites = 创建邀请
    .desc = 生成邀请链接，并直接邀请他人。
roles-perm-view-audit-log = 查看审计日志
    .desc = 查看各项管理操作的记录。
roles-perm-kick = 踢出成员
    .desc = 移出层级低于自己的成员。被踢出的成员可以重新加入。
roles-perm-ban = 封禁成员
    .desc = 封禁层级低于自己的成员，使其无法发言，并永久失去访问权限。
roles-perm-manage-messages = 管理消息
    .desc = 隐藏层级低于自己的成员的消息。
roles-perm-pin = 置顶消息
    .desc = 将消息置顶到频道，让所有人看到。
roles-perm-manage-threads = 管理子区
    .desc = 锁定帖子，编辑任何帖子的标题和标签。
roles-perm-timeout = 禁言成员
    .desc = 对层级低于自己的成员实施临时禁言。
roles-perm-manage-nicknames = 管理昵称
    .desc = 更改层级低于自己的成员的昵称。
roles-perm-view-channels = 查看频道
    .desc = 查看频道并阅读其中的内容。
roles-perm-view-channels-locks = 关闭时，频道会变为私密：只有频道允许的角色和成员能读取。
roles-perm-send = 发送消息
    .desc = 在频道中发言。
roles-perm-threads = 在子区发言
    .desc = 在子区中回复。
roles-perm-attach = 添加附件
    .desc = 发送图片、视频和文件。
roles-perm-react = 添加表情回应
    .desc = 用表情回应消息。
roles-perm-history = 查看历史消息
    .desc = 查看自己能看到该频道之前的聊天内容。
roles-perm-connect = 连接
    .desc = 加入通话。
roles-perm-speak = 发言
    .desc = 在通话中讲话。
roles-perm-video = 视频
    .desc = 打开摄像头或共享屏幕。
roles-perm-priority = 优先发言
    .desc = 讲话时压低其他人的音量。
roles-perm-mute = 将成员静音
    .desc = 在通话中将层级低于自己的成员静音。
roles-perm-deafen = 将成员设为拒听
    .desc = 在通话中将层级低于自己的成员设为拒听。
roles-perm-move = 移动成员
    .desc = 将层级低于自己的成员移到其他通话。
roles-perm-mention-everyone = 提及 @everyone
    .desc = 一次通知所有人，并可提及任何角色。
roles-perm-change-nickname = 更改昵称
    .desc = 选择自己在此社区中的称呼。

## Groups

roles-group-community = 社区
roles-group-moderation = 管理
roles-group-channels = 频道
roles-group-voice = 语音
roles-group-chat = 聊天

## The role list

roles-title = 角色
roles-loading = 正在加载…
roles-private-channel = 私密频道
roles-owner = 所有者
roles-none = 还没有角色。创建一个，就能给成员授予权限。
roles-unnamed = 未命名角色
roles-held = { $count } 位成员
roles-held-everyone = 所有成员
roles-upgrade-title = 新角色系统已推出
roles-upgrade-text = 新增 @everyone、频道权限和语音权限，角色也可以删除了。现有角色全部保留，私密频道仍只有原来的人能看。
roles-upgrade = 切换
roles-create = 创建角色
roles-lede = 成员拥有自己所有角色的权限。角色只能管理排在它下面的角色，所以顺序很重要：拖动即可排列。
roles-count = { $count }/{ $max } 个角色

## One role's pages

roles-back = 所有角色
roles-everyone-lede = 每位成员不靠任何角色就拥有的权限。角色只能在此基础上增加，不能减少。
roles-custom-colour = 自定义颜色
roles-preview-unnamed = 新角色
roles-new = 新角色
roles-read-only = 此角色与你的层级相同或更高，你可以查看，但无法更改。
roles-name = 角色名称
roles-colour = 角色颜色
roles-display-separately = 单独显示成员
    .desc = 在成员列表中，把拥有此角色的成员单独列在角色名称下。
roles-mentionable = 允许任何人提及此角色
    .desc = 关闭时，只有能提及 @everyone 的成员才能用它通知大家。
roles-access = 访问范围
roles-access-every-channel = 所有频道
roles-access-only = 仅限 #{ $channel }
roles-access-hint = 限定在某个私密频道的角色，就是该频道的准入名单：拥有它的人才能阅读频道内容。角色创建后无法更改此项。
roles-access-scoped = 仅限 #{ $channel }。拥有此角色的人才能阅读该频道。
roles-access-everywhere = 所有频道。
roles-permissions-lede = 你只能开启自己拥有的权限。
roles-all-hold = 所有人都已拥有此角色。
roles-no-matches = 没有找到结果。
roles-cancel = 取消
roles-adding = 正在添加…
roles-add = 添加
roles-add-count = 添加 { $count } 人
roles-nobody = 还没有人拥有此角色。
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
    [1] 删除 { $name }？拥有它的那位成员将失去相应权限。此操作无法撤销。
   *[other] 删除 { $name }？拥有它的 { $holders } 位成员将失去相应权限。此操作无法撤销。
}
roles-switch-title = 切换到新角色系统
roles-switch-text = 新增 @everyone、频道权限和角色删除功能，现有角色全部保留。使用旧版 Vector 的成员看到的仍是切换前的角色，更新后才能看到之后的更改。
roles-switch = 切换
roles-name-required = 请为角色命名
roles-change-failed = 无法更改角色
roles-holders-failed = 无法更改谁拥有此角色
