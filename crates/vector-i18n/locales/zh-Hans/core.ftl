### zh-Hans: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = 上传停滞：{ $server } 已有 { $seconds } 秒未接收任何数据（已发送 { $sent }/{ $total } 字节）
core-upload-stalled-received-all-bytes = 上传停滞：{ $server } 已收到全部 { $total } 字节，但 { $seconds } 秒内未响应
core-upload-request-failed = 上传请求失败：{ $error }
core-upload-no-upload-attempts-were = 未尝试任何上传
core-upload-accepted-upload-but-blob = { $server } 已接收上传，但无法取回该文件
core-upload-no-media-server-configured = 未配置媒体服务器。
core-upload-accept-files = { $host } 不接受 { $kind } 文件。
core-upload-refused-files-before = { $host } 之前拒绝过 { $size } 的文件。
core-upload-today-upload-allowance-used = 今日在 { $host } 上的 { $limit } 上传额度已用完（已上传 { $used }），将于 UTC 午夜重置。
core-upload-today-s-upload-allowance-on-is = 今日在 { $host } 上的上传额度已用完，将于 UTC 午夜重置。
core-upload-storage-full-delete-some = 你在 { $host } 上的存储空间已满（{ $used }/{ $limit }）。请删除部分文件，或改用其他服务器。
core-upload-storage-full = 你在 { $host } 上的存储空间已满。
core-upload-allows-files-up-account = { $host } 对你的账号允许最大 { $limit } 的文件。
core-upload-accept-file-large = { $host } 不接受这么大的文件。
core-upload-accept-kind-file = { $host } 不接受此类文件。
core-upload-only-takes-uploads-from = { $host } 只接受其认可的 Vector 账号上传。{ $detail }
core-upload-rate-limiting-try-again = { $host } 对你限流了，请 { $seconds } 秒后重试。
core-upload-is-rate-limiting-you-try-again = { $host } 对你限流了，请稍后重试。
core-upload-out-space = { $host } 空间不足。
core-upload-blocked-file = { $host } 已屏蔽此文件。
core-upload-vector-checking-time-relays = Vector 正在向你的中继核对时间，请稍后再试。
core-upload-turn-decentralised-clock-settings = 请在设置中开启“去中心化时钟”，或将此设备的时钟设为自动更新。
core-upload-rejected-upload-signature-timestamp = { $host } 拒绝了上传签名的时间戳，可能是此设备的时钟不准。
core-upload-rejected-upload-authorization = { $host } 拒绝了上传授权（{ $detail }）。
core-upload-hit-internal-error = { $host } 发生内部错误。
core-upload-refused-vector-upload-signature = { $host } 拒绝了 Vector 的上传签名（{ $detail }）。
core-upload-having-trouble-http = { $host } 出现故障（HTTP { $status }）。
core-upload-request-failed-short = 上传请求失败
core-upload-cancelled = 上传已取消
core-upload-stalled = 上传停滞
core-upload-stopped-accepting-file-mid = { $host } 在中途停止接收文件。
core-upload-could-not-reached = 无法连接 { $host }。
core-upload-altered-file-instead-storing = { $host } 修改了文件，而不是原样保存。
core-upload-no-media-server-is-configured-add = 未配置媒体服务器。请在“设置 → 网络”中添加。
core-upload-no-media-server-accepted = 没有媒体服务器接受该文件：
core-upload-i2p-only-media-servers = 已开启仅 I2P 模式，因此媒体服务器已关闭。
core-upload-take-uploads-from-account = { $host } 不接受此账号的上传。
core-upload-allows-files-up = { $host } 允许最大 { $bytes } 的文件。
core-upload-invalid-server-url = 服务器网址无效：{ $error }
core-upload-clock-slow = { $host } 表示此设备的时钟慢了约 { $span }。{ $hint }
core-upload-clock-fast = { $host } 表示此设备的时钟快了约 { $span }。{ $hint }
core-span-seconds = { $count ->
   *[other] { $count } 秒
}
core-span-minutes = { $count ->
   *[other] { $count } 分钟
}
core-span-hours = { $count ->
   *[other] { $count } 小时
}
core-span-days = { $count ->
   *[other] { $count } 天
}

core-media-server-url-cannot-empty = 网址不能为空
core-media-server-url-must-use-https = 网址必须以 https:// 或 http:// 开头
core-media-server-url-must-include-host = 网址必须包含主机名
core-media-server-invalid-url = 网址无效：{ $error }

core-reaction-message-reached-reaction-limit = 这条消息的回应数已达上限
core-reaction-used-all-new-reactions = 你在这条消息上的新回应次数已用完

core-call-calls-not-available = 通话不可用
core-call-voice-available-platform-yet = 此平台暂不支持语音
core-call-not-available-platform = 此平台不可用
core-call-not-valid-npub = 不是有效的 npub
core-call-leave-voice-channel-first = 请先离开语音频道
core-call-already-call = 已在通话中
core-call-no-incoming-call-accept = 没有可接听的来电
core-call-no-call = 没有通话
core-call-they-cannot-receive-video = 对方无法接收视频
core-call-screen-recording-off-vector = 系统设置中未允许 Vector 录制屏幕

core-voice-not-call = 不在此通话中
core-voice-unavailable = 语音不可用：{ $error }
core-voice-end-call-first = 请先结束当前通话
core-voice-channel = 这不是语音频道
core-voice-channel-key-hasn-arrived = 此频道的密钥尚未送达
core-voice-connect-channel = 你无法连接此频道
core-voice-share-video-channel = 你无法在此频道分享视频
core-voice-not-in-that-call = 不在该通话中
core-voice-moderator-muted-call = 版主已在此通话中将你静音
core-voice-moderator-deafened-call = 版主已在此通话中将你设为拒听
core-voice-video-ready-call-yet = 此通话的视频尚未就绪
core-voice-they-share-video-here = 对方无法在此分享视频
core-voice-no-such-channel = 没有这个频道

core-preset-one-message = { $count ->
   *[other] { $count } 次命中
}（单条消息内）
core-preset-window = { $count ->
   *[other] { $count } 次命中
}（时间窗口内）
core-preset-trips = 达到 { $thresholds } 时触发。
core-preset-list-matched-whole-words = 列表中有 { $count ->
   *[other] { $count } 个词
}，按整词匹配，用 * 包起来则不受此限。
core-preset-link-domains = 链接域名
core-preset-blocked-subdomains-included = 已屏蔽 { $count ->
   *[other] { $count } 个域名
}，含其子域名。
core-preset-same-message-repeated = 重复相同消息
core-preset-one-account-posting-same = 同一账号在 { $minutes ->
   *[other] { $minutes } 分钟
}内反复发送相同内容。大小写、标点和数字会被忽略，改动它们也无济于事。
core-preset-one-account-posting-the-same-thing = 同一账号反复发送相同内容。大小写、标点和数字会被忽略，改动它们也无济于事。
core-preset-posting-too-fast = 发送过快
core-preset-one-account-messages-counted = 统计同一账号在任意 { $seconds ->
   *[other] { $seconds } 秒
}内发送的消息，不论内容。
core-preset-mass-tagging = 大量 @ 提及
core-preset-how-many-distinct-people = 一条消息提及了多少个不同的人。重复提及同一个人只算一次。
core-preset-many-accounts-one-line = 多个账号，同一句话
core-preset-more-separate-accounts-posting = 有 { $count } 个或更多不同账号同时发送同一句话。这是突袭的典型特征。
core-preset-join-flood = 集中涌入
core-preset-more-joins-within-minutes = { $minutes ->
   *[other] { $minutes } 分钟
}内有 { $count } 人或更多加入。
core-preset-new-account = 新账号
core-preset-joined-less-than-hours = 加入不满 { $hours ->
   *[other] { $hours } 小时
}。
core-preset-barely-posted = 几乎没发过言
core-preset-posted-most = 最多发过 { $count ->
   *[other] { $count } 条消息
}。
core-preset-someone-posts-word-from = 有人发送了词表中的词。
core-preset-words-catch = 要拦截的词
core-preset-one-per-line-use = 每行一个。用 *词* 可匹配较长词语的内部。
core-preset-someone-posts-link-domain = 有人发送了词表中域名的链接。
core-preset-domains-block = 要屏蔽的域名
core-preset-one-per-line-matches = 每行一个。匹配该域名及其子域名。
core-preset-one-account-posting-same-thing-over-over = 同一账号在半小时内反复发送相同内容。大小写、标点和数字会被忽略，改动它们也无济于事。
core-preset-one-message-naming-crowd = 一条消息提及了一大群人。统计的是不同的人，所以对同一个人 @ 二十次只算一个人，烦人，但不算突袭。
core-preset-one-account-posting-faster = 同一账号发送速度超出正常打字速度，不论内容。可抓住那些每次略改文字以显得不同的垃圾信息发送者。
core-preset-over-how-many-seconds = 统计多少秒内
core-preset-span-counts-within-10 = 统计所用的时间跨度。10 可抓突发，60 可抓持续刷屏。
core-preset-separate-accounts-posting-same = 不同账号同时发送同一句话。这是突袭的典型特征。
core-preset-vector-defaults = Vector 默认
core-preset-raid-detection-running-here = 突袭检测已在这里运行。打开可查看每条规则，也可保存你自己的版本。
core-preset-swarm-fresh-accounts-posting = 一批新账号发送同一句话
core-preset-built-anti-raid-policy = 内置反突袭策略：主动检测突袭，并列出嫌疑账号供你快速处理。
core-preset-what-these-rules-do = 这些规则的作用
core-preset-every-rule-runs-here = 此处运行的每条规则，按顺序排列。
core-preset-how-much-takes-trip = 触发一条规则所需的程度，以及结果的可信度。
core-preset-scam-links = 诈骗链接
core-preset-blocks-link-shorteners-redirectors = 屏蔽诈骗常用的短链接和跳转链接。
core-preset-claim-airdrop-bit-ly = 前往 bit.ly/… 领取空投
core-preset-only-catches-shorteners-bundled = 只拦截内置列表中的短链接服务，以及你添加的域名。
core-preset-also-block-these-domains = 同时屏蔽这些域名
core-preset-one-per-line-bundled = 每行一个。内置的短链接列表始终生效。
core-preset-never-flag-these-domains = 永不标记这些域名
core-preset-own-links-docs-anything = 你自己的链接、文档，以及任何你信任的内容。
core-preset-no-spam = 禁止刷屏
core-preset-same-message-over-over = 同一条消息被一个或多个账号反复发送。
core-preset-same-pitch-twelve-times = 同一段推销，发了十二遍
core-preset-counts-shapes-not-words = 按形态而非字词统计：改变大小写、标点或数字对垃圾信息发送者没用。
core-preset-word-filter = 词语过滤
core-preset-any-list-words-choose = 你选定的任意词表，可按频道设置例外。
core-preset-spoilers-slurs-scam-phrase = 剧透、侮辱性词语或诈骗话术
core-preset-whole-words-default-filtering = 默认按整词匹配，所以过滤“art”不会误伤“start”。
core-preset-allowed-these-channels = 在这些频道中允许
core-preset-filter-ignores-these-channels = 过滤器会完全忽略这些频道。
core-preset-mass-tagging-name = 大量 @ 提及
core-preset-one-message-names-crowd = 一条消息提及的是一大群人，而不是某个人。
core-preset-post-tagging-twelve-people = 一条同时 @ 十二个人的消息
core-preset-counts-distinct-people-per = 按每条消息中不同的人统计：对同一个人 @ 二十次只算一个，因为本来就是一个人。
core-preset-announcement-channels-where-tagging = 公告频道，@ 所有人正是其用途。
core-preset-rate-limit = 频率限制
core-preset-too-many-messages-too = 同一账号在短时间内发送过多消息，不论内容。
core-preset-twelve-messages-ten-seconds = 十秒内十二条消息
core-preset-counts-messages-not-content = 只统计条数，不看内容：在热闹频道里打字快的人也可能触发，所以启用前请先预览。
core-preset-start-from-scratch = 从零开始
core-preset-empty-policy-name-add = 一个空策略。给它命名，添加你想要的规则，运行前先预览。
core-preset-whatever-community-actually-needs = 这个社区真正需要的任何规则
core-preset-policy-no-rules-catches = 没有规则的策略什么也拦不到，预览时也会如此提示。
core-preset-policy-name = 策略名称
core-preset-what-will-see-list = 将显示在列表中的名称。
core-preset-add-many-like-any = 想加多少加多少，其中任何一条都可单独判定违规。
core-preset-these-channels-ignored-entirely = 这些频道会被完全忽略。
core-preset-new-policy = 新策略
core-preset-words = 词语
core-preset-patterns = 模式
core-preset-rules = 规则
core-preset-expressions = { $count ->
   *[other] { $count } 个表达式
}，逐条与消息匹配。
core-preset-hits = { $count ->
   *[other] { $count } 次命中
}
core-preset-then = { $first }，然后 { $next }

core-policy-posted-same-message-other = 与另外 { $count ->
   *[other] { $count } 名成员
}发送了相同的消息：“{ $quoted }”
core-policy-joined-burst = 在 { $count } 人的集中加入中入群
core-policy-barely-posted = 几乎没发过言
core-policy-repeated-one-message-times = 重复发送同一条消息 { $count ->
   *[other] { $count } 次
}
core-policy-posted-flagged-link = 发送了 { $count ->
   *[other] { $count } 个被标记的链接
}
core-policy-posted-flagged-link-s = 发送了 { $count ->
   *[other] { $count } 个被标记的链接
}：{ $domains }
core-policy-used-time = 使用了 { $name } { $count ->
   *[other] （{ $count } 次）
}
core-policy-matched-rule = 命中规则 { $rule }
core-policy-long-standing-member = 老成员
core-policy-sent-messages = 在 { $seconds } 秒内发送了 { $count ->
   *[other] { $count } 条消息
}

core-raid-community-owner = 社区所有者
core-raid-holds-role = 拥有角色
core-raid-posted-same-message-other = 与另外 { $count ->
   *[other] { $count } 名成员
}发送了相同的消息
core-raid-joined-last-24h = 24 小时内加入
core-raid-never-posted = 从未发过言
core-raid-only-message = 仅发过 { $count ->
   *[other] { $count } 条消息
}
core-raid-repeats-one-message = 重复发送同一条消息
core-raid-long-standing-active-member = 活跃的老成员
core-raid-varied-conversation-history = 对话记录丰富多样

core-community-svg-supported-community-icons = 社区图标和横幅不支持 SVG
core-community-relay-stopped-answering = 中继已停止响应
core-community-still-connecting-wait-moment = { $network } 仍在连接中，请稍候再试。
core-community-none-community-relays-reachable = 此社区的中继在 { $network } 上均无法连接。
core-community-no-relay-accepted-event = 没有中继接受该事件
core-community-no-relay-accepted-the-event-within = { $seconds } 秒内没有中继接受该事件
core-community-only-community-staff-hold = 只有社区管理人员持有此社区的写入密钥，请让管理员重新发送你的晋升
core-community-already-invite-link-labeled = 你已有一个标签为“{ $label }”的邀请链接，请换一个标签。
core-community-needs-permission = { $action }需要“{ $permission }”权限
core-community-category-needs-name = 分类需要名称
core-community-holds-most-categories = 一个社区最多有 { $max } 个分类
core-community-no-room-another-category = 无法再添加分类
core-community-no-room-between-those = 这些分类之间没有空位
core-community-no-room-between-those-channels = 这些频道之间没有空位
core-community-category-sets-own-permissions = 此分类设有自己的权限，因此其中的频道需要“管理角色”权限才能更改
core-community-duplicate-private-channel-read = 你无法复制自己看不到的私密频道
core-community-channel-permissions-set-above = 此频道的权限设置高于你的角色，只有比你更高级的人才能复制
core-community-channel-made-but-not = 频道已创建，但并非所有内容都已复制过去：{ $error }
core-community-no-room-order-these = 没有空位可以排列这些项目
core-community-making-channel-private-needs = 将频道设为私密需要社区使用新角色体系
core-community-only-edit-private-channel = 你只能编辑自己看得到的私密频道
core-community-channel-public-every-member = 频道是公开的：每位成员都能看到
core-community-channel-is-public-every-member-already = 频道是公开的，每位成员都能看到
core-community-not-authorized-manage-channel = 你无权管理此频道的访问权限
core-community-channel-no-permission-less = 此频道没有可授予的无权限访问角色
core-community-channel-public-there-no = 频道是公开的，没有可撤销的访问权限
core-community-owner-supreme-cannot-removed = 所有者至高无上，无法被移除
core-community-channel-access-role-not = 此频道的访问角色尚未生效，请待控制平面提供后再试
core-community-we-hold-no-key = 我们没有此频道的密钥，因此无法轮换
core-community-roster-read-whole-no = 无法完整读取成员名册，因此尚未轮换任何频道
core-community-the-roster-couldn-t-be-read = 无法完整读取成员名册，因此尚未轮换任何频道；将在下次跟进时重试
core-community-too-many-invite-links = 要同步的邀请链接太多：请先撤销一些，或等它们过期
core-community-private-channel-key-not = 此私密频道的密钥尚未送达
core-community-copy-invite-list-read = 无法读取你的邀请列表副本，因此不会覆盖它：{ $error }
core-community-channel-pins-sealed-under = 此频道的置顶内容由你没有的密钥封存，置顶会将其抹掉
core-community-channel-already-holds-pins = 此频道已有 { $max } 条置顶，请先取消一条
core-community-message-not-found-device = 在此设备的历史记录中找不到该消息
core-community-message-wrap-no-longer = 此社区的中继已不再提供该消息的封装
core-community-message-from-key-epoch = 该消息来自此设备已不再持有的密钥纪元
core-community-message-seal-form-cannot = 此消息的封存形式无法置顶
core-community-message-proof-did-not = 此消息的证明未通过验证
core-community-message-from-root-epoch = 该消息来自此设备已不再持有的根纪元
core-community-no-invite-list-found = 找不到可供撤销的邀请列表
core-community-control-plane-read-whole = 无法完整读取控制平面
core-community-invite-expired = 此邀请已过期
core-community-invite-link-been-revoked = 此邀请链接已被撤销
core-community-invite-bundle-not-found = 在中继上找不到邀请包
core-community-timed-out-here-until = 你在这里被禁言，直到 { $time }
core-community-not-authorized-kick-member = 你无权踢出此成员
core-community-only-time-out-members = 你只能凭“禁言成员”权限禁言级别低于你的成员
core-community-nickname-hold-line-breaks = 昵称不能包含换行或控制字符
core-community-nickname-most-characters = 昵称最多 { $max } 个字符
core-community-change-nickname-here = 你无法在这里更改昵称
core-community-only-change-nicknames-members = 你只能凭“管理昵称”权限更改级别低于你的成员的昵称
core-community-do-not-outrank-member = 你的级别不高于此成员
core-community-rescuing-stranded-members-requires = 救援滞留成员需要轮换权限（所有者或封禁权限）
core-community-rescue-requires-split-community = 救援需要拆分式社区（未持有控制公钥）
core-community-dissolved-accepts-no-new = 此社区已解散，不再接受新的管理操作
core-community-hide-message-channel = 你无法在此频道隐藏该消息
core-community-only-owner-dissolve-community = 只有所有者可以解散社区
core-community-been-dissolved-cannot-founded = 此社区已解散，无法重建
core-community-founding-requires-ban-permission = 重建社区需要封禁权限，并且级别高于每位被移除的成员
core-community-control-plane-too-deep = 社区的控制平面层级过深，目前无法完整读取；已停止重建，以免遗漏任何成员。
core-community-do-member = 你不能对此成员执行该操作
core-community-move-them-voice-channel = 请将其移到语音频道
core-community-banned-from-community = 你已被此社区封禁
core-community-fragment-would-not-open = 有一个分片无法打开，且可能是最新副本，拒绝写入
core-community-no-relay-we-write = 我们写入的中继均未响应读取
core-community-hold-fragments-refusing-rewrite = 仅持有 { $total } 个分片中的 { $count } 个，拒绝重写尚未完整读取的集合
core-community-tombstone-published-but-relays = 墓碑已发布，但中继上没有
core-community-admin-rights-synced-device = 你的管理员权限尚未同步到此设备，请重新打开社区后重试
core-community-founded-mid-action-epoch = 操作过程中社区已重建（纪元 { $old } -> { $new }），请重试
core-community-hold-community-staff-write = 你没有此社区的管理人员写入密钥，因此暂时无法晋升为管理人员
core-community-held-staff-write-key = 此社区持有的管理人员写入密钥已损坏，请先重新同步再晋升
core-community-only-community-owner-grant = 只有社区所有者可以授予 @admin
core-community-only-community-owner-revoke = 只有社区所有者可以撤销 @admin
core-community-managing-roles-needs-manage = 管理角色需要“管理角色”权限
core-community-role-current-state-could = 无法获取此角色的当前状态，请待中继提供控制平面后再试
core-community-holds-most-roles = 一个社区最多有 { $max } 个角色
core-community-there-no-room-beneath = 你的角色之下没有空位容纳新角色，请先调整角色顺序
core-community-give-role-permissions-hold = 你不能授予角色你自己没有的权限
core-community-only-edit-roles-beneath = 你只能编辑级别低于你的角色
core-community-role-channel-changed-once = 角色创建后无法更改其频道
core-community-move-permissions-hold = 你无法移动“{ $role }”：它含有你没有的权限
core-community-still-uses-legacy-roster = 此社区仍在使用旧版名册
core-community-roles-read-try-again = 无法读取社区的角色，请重试
core-community-no-room-left-bottom = 底部没有空位了，请先调整角色顺序
core-community-only-move-roles-beneath = 你只能移动级别低于你的角色，且只能移到你的级别之下
core-community-no-room-between-those-roles-move = 这些角色之间没有空位，请先移动相邻角色
core-community-moving-there-would-take = 将“{ $role }”移到那里，会让你无法授予它的成员失去它
core-community-only-delete-roles-beneath = 你只能删除级别低于你的角色
core-community-give-everyone-permissions-hold = 你不能授予所有人你自己没有的权限
core-community-only-channel-permissions-set = 只能按频道设置频道权限
core-community-no-such-channel-category = 没有这个频道或分类
core-community-owner-holds-every-permission = 所有者在任何地方都拥有所有权限
core-community-only-set-permissions-hold = 你只能为级别低于你的角色和成员设置你自己拥有的权限
core-community-syncing-swaps-permissions-set = 同步会替换你无法设置的权限，请找有权限的人处理
core-community-change-who-see-private = 你无法更改谁能看到此私密频道，因为你自己无权访问它。
core-community-device-hold-channel-key = 此设备没有该频道的密钥
core-community-active-signer-account = 当前签名者不是此账号
core-community-roster-read-whole-no-key-delivered = 无法完整读取成员名册，未发送任何密钥
core-community-only-owner-moves-community = 只有所有者可以将社区迁移到新角色体系
core-community-already-uses-new-roles = 此社区已在使用新角色体系
core-community-moves-new-roles-most = 频道数最多 { $max } 个的社区才能迁移到新角色体系
core-community-too-many-roles-carry = 角色太多，无法迁移
core-community-the-control-plane-couldn-t-be = 无法完整读取控制平面，未做任何更改
core-community-member-holds-permissions-their = 此成员拥有你没有的权限，因此无法保留其决定，请找拥有这些权限的人处理
core-community-member-decided-more-than = 此成员的决定超出一条记录所能容纳的范围，未做任何更改
core-community-member-earlier-record-being = 此成员更早的记录暂未提供，未做任何更改，请稍后再试
core-community-only-owner-sets-owner = 只有所有者可以设置所有者的角色
core-community-owner-holds-roles-only = 所有者仅在新角色体系中持有角色
core-community-only-change-roles-members = 你只能更改级别低于你的成员的角色
core-community-grant-beneath-own-role = 你无法授予“{ $role }”：它不低于你自己的角色
core-community-remove-beneath-own-role = 你无法移除“{ $role }”：它不低于你自己的角色
core-community-member-holds-most-roles = 一名成员最多拥有 { $max } 个角色
core-community-give-opens-access-someone = 你无法授予 { $what }：它会开放 { $channels }，而你无权访问。需要有权访问的人来操作，或你先获得访问权限。
core-community-member-current-grant-could = 无法获取此成员当前的授权，请待中继提供控制平面后再试
core-community-editing-banlist-needs-ban = 编辑封禁名单需要封禁权限
core-community-you-do-not-outrank-a-member = 你的级别不高于此封禁所针对的某位成员
core-community-private-channel-details-sealed = 此私密频道的详细信息由此设备没有的密钥封存
core-community-history-read-full-try = 无法完整读取此社区的历史记录，请稍后再试

core-move-relay-address = { $address } 不是中继地址
core-move-community-needs-least-one = 社区至少需要一个中继
core-move-community-lists-most-relays = 一个社区最多列出 { $max } 个中继
core-move-answer = { $relay } 没有响应
core-move-account-changed-during-move = 迁移期间账号已变更
core-move-accept-which-concord-community = { $relay } 不接受 { $what }，而 Concord 社区需要它，因此未做任何更改。它返回：{ $error }
core-move-rate-limiting-check-relay = 它对检查进行了限流；而繁忙时会丢弃已接受内容的中继，会让此社区的帖子丢失。
core-move-said-saved-test-but = { $relay } 称已保存测试用的 { $what }，但无法读回，因此未做任何更改。{ $load }
core-move-only-reached-over-device = { $relay } 只能通过 { $kind } 连接，而此设备当前未使用 { $kind }，因此无法检查，未做任何更改。
core-move-checking = 正在检查 { $relay }
core-move-checking-relays = 正在检查 { $count ->
   *[other] { $count } 个中继
}
core-move-copying-message-history-far = 正在复制消息历史（已复制 { $count } 条）
core-move-refused-some-message-history = { $relay } 拒绝了部分消息历史（{ $error }）
core-move-catching-up-anything-posted = 正在补上期间发布的内容
core-move-channel-histories-read-whole = 有 { $count ->
   *[other] { $count } 个频道的历史记录
}无法从旧中继完整读取，因此新中继上可能缺少部分旧帖子
core-move-reading-community-from-relays = 正在从中继读取社区
core-move-none-relays-could-read = 其所有中继均无法读取
core-move-read-end = 无法读取 { $relay } 直到末尾
core-move-read-whole = 无法完整读取
core-move-community-rules-read-full = 无法完整读取此社区的规则（{ $error }），因此未做任何更改。
core-move-parts-community-history-read = 社区历史中有 { $count ->
   *[other] { $count } 部分
}无法从其旧中继完整读取
core-move-copying-community-structure = 正在复制社区结构
core-move-accept-all-community-events = { $relay } 没有接受社区的全部事件，因此未做任何更改。它返回：{ $error }
core-move-confirming-holds = 正在确认 { $relay } 已保存
core-move-accepted-community-events-but = { $relay } 接受了社区的事件，但无法全部读回，因此未做任何更改。
core-move-announcing-move = 正在公布迁移
core-move-community-no-longer-held = 不再持有此社区
core-move-community-relays-changed-while = 迁移期间社区的中继发生了变化，因此未公布任何内容，请重试
core-move-none-current-relays-took = 当前没有任何中继接收该公告，成员无法获知迁移，因此未做任何更改（{ $error }）
core-move-take-announcement = { $relay } 未接收公告（{ $error }）
core-move-updating-community-list = 正在更新你的社区列表

core-channel-join-calls-channel = 你无法加入此频道的通话
core-channel-only-channel-writers-post = 只有此频道的写入者可以在此发言

core-crypto-account-changed-before-write = 写入前账号已变更，其密钥已不再处于解锁状态
core-crypto-decryption-failed-wrong-key = 解密失败（密钥错误或数据已损坏）
core-crypto-account-key-derivation-from = 此账号的密钥派生来自更新版本的 Vector，请更新后再解锁
core-crypto-account-key-derivation-record = 此账号的密钥派生记录已损坏
core-crypto-account-encryption-changed-while = 解锁期间此账号的加密发生了变化，请重新输入 PIN
core-crypto-incorrect-password = 密码错误
core-crypto-encryption-failed = 加密失败：{ $error }
core-crypto-file-too-large-encrypt = 文件太大，无法作为单个附件加密（超过 64 GiB）
core-crypto-refusing-download-name-outside = 拒绝使用位于下载文件夹之外的下载文件名
core-crypto-file-changed-while-being = 文件在发送过程中发生了变化，请重新添加后再发送。

core-delete-account-changed-before-deletion = 删除签名前账号已变更

core-emoji-pack-not-found-any = 在所有中继上都找不到该表情包
core-emoji-equip-most-packs-remove = 最多可装备 { $max } 个表情包，请先移除一个再添加。
core-emoji-pack-hold-most-emojis = 一个表情包最多容纳 { $max } 个表情。
core-emoji-cannot-delete-pack-own = 无法删除不属于你的表情包
core-emoji-account-swapped-during-reorder = 排序期间账号已切换，已中止

core-send-too-large-send-once = 太大，无法发送：加密后为 { $size }，而中继最多接收 64 KB
core-send-read-file = 无法读取文件：{ $error }
core-send-upload-failed = 上传失败：
core-send-upload-failed-error = 上传失败：{ $error }
core-send-no-relay-accepted-message = 没有中继接受该消息。
core-send-failed-send-dm-after = 尝试 { $max } 次后仍发送私信失败（没有中继接受礼物包装）
core-send-invalid-npub = npub 无效：{ $error }

core-i2p-service-port-i2p-sam = 端口 { $port } 上的服务不是 I2P SAM 桥。
core-i2p-sam-port = 端口 { $port } 上的 SAM { $version }
core-i2p-not-answering = 无响应
core-i2p-building = 正在建立… { $seconds } 秒
core-i2p-off-i2p-only = 已关闭（仅 I2P）
core-i2p-no-outproxy-answering = 没有出口代理响应
core-i2p-through = 经由 { $name }
core-i2p-not-used-yet = 尚未使用
core-i2p-reach-i2p-router-127 = 无法连接 127.0.0.1:{ $port } 上的 I2P 路由器。
core-i2p-router-open-session = 你的路由器无法打开会话：{ $error }
core-i2p-lost-i2p-session-reconnecting = I2P 会话已丢失，正在重新连接。
core-i2p-refused-port = 拒绝了端口 { $port }（{ $code }）
core-i2p-busy = 繁忙（{ $code }）
core-i2p-router-closed-session = 路由器关闭了会话
core-i2p-router-closed-connection = 路由器关闭了连接
core-i2p-no-router-answered-port = 端口 { $port } 上没有路由器响应
core-i2p-found-router-sam = 已找到路由器，SAM { $version }。
core-i2p-no-router-answered-on-this-port = 此端口上没有路由器响应。
core-i2p-port-sam-bridge = 此端口不是 SAM 桥。
core-i2p-router-asks-sam-username = 你的路由器要求提供 SAM 用户名和密码。
core-i2p-router-turned-down-sam = 你的路由器拒绝了 SAM 用户名或密码。
core-i2p-router-sam-too-old = 你的路由器的 SAM 版本过旧，Vector 需要 3.2 或更高版本。
core-i2p-router-speaks-sam-vector = 你的路由器使用 SAM { $version }，Vector 需要 3.2 或更高版本。
core-i2p-looking = 正在查找…
core-i2p-tunnels = 隧道
core-i2p-ready = 已就绪
core-i2p-waiting = 等待中…

core-image-svg-images-supported-use = 不支持 SVG 图片，请使用 PNG、JPEG、GIF 或 WebP
core-image-not-image-vector-read = 这不是 Vector 能读取的图片（PNG、JPEG、GIF 或 WebP）
core-image-read-strip-metadata = 无法读取此 { $format } 以清除其元数据
core-image-x-too-many-pixels = 此图片为 { $width }x{ $height }，像素过多，无法重新编码
core-image-brought-under-kb = 此图片无法压缩到 { $size } KB 以内
core-image-gif-declares-x-canvas = 此 GIF 声明的画布为 { $width }x{ $height }，最大为 4096x4096

core-inbox-i2p-only-their-inbox = 已开启仅 I2P 模式，因此对方的收件中继已关闭。
core-inbox-their-inbox-relays-only = 对方的收件中继只能通过 { $network } 连接。
core-inbox-none-their-inbox-relays = 对方的收件中继在此网络上均无法连接。
core-inbox-i2p-only-vector-find = 已开启仅 I2P 模式，因此 Vector 找不到对方的收件中继。
core-inbox-vector-find-their-inbox = Vector 在此网络上找不到对方的收件中继。

core-app-dms-no-per-message = 私信不支持按消息设置到期时间
core-app-only-own-author-withdraw = 只有回应的作者本人可以撤回
core-app-empty-image-file = 图片文件为空
core-app-no-blossom-servers-configured = 未配置 Blossom 服务器
core-app-not-vector-invite-link = 不是 Vector 邀请链接
core-app-community-been-dissolved-invite = 此社区已解散，邀请已被移除
core-app-npub-hex-pubkey = { $bot } 不是 npub 或十六进制公钥
core-app-empty-file = 文件为空
core-app-community-been-dissolved = 此社区已解散
core-app-reacted-message-not-found = 找不到被回应的消息
core-app-message-not-found-already = 找不到该消息（已被删除？）
core-app-no-such-channel-community = 此社区中没有这个频道
core-app-private-channel-no-key = 此私密频道还没有密钥（等待重新分发密钥）
core-app-moderation-tools-require-concord = 管理工具需要 Concord v2 社区
core-app-policies-require-concord-v2 = 策略需要 Concord v2 社区
core-app-policy-exceeds-maximum-document = 策略超出文档大小上限
core-app-none-relays-answered = 你的中继均未响应
core-app-founding-requires-concord-v2 = 重建社区需要 Concord v2 社区
core-app-kicking-requires-concord-v2 = 踢出成员需要 Concord v2 社区
core-app-pins-only-available-concord = 置顶仅适用于 Concord v2 社区
core-app-message-not-pinned = 该消息未置顶
core-app-pin-carries-no-attachment = 此置顶不含附件
core-app-roles-need-concord-v2 = 角色需要 Concord v2 社区
core-app-new-roles-channel-access = 在新角色体系中，频道访问权限在频道上设置
core-app-needs-concord-v2-community = 这需要 Concord v2 社区
core-app-rescuing-requires-concord-v2 = 救援需要 Concord v2 社区
core-app-community-image-url-refused = 社区图片网址被拒绝：{ $error }
core-app-community-image-too-large = 社区图片太大
core-app-community-image-failed-integrity = 社区图片未通过完整性校验
core-app-relay-address = { $relay } 不是中继地址
core-app-voice-relay-https-address = { $relay }：语音中继应为 https:// 地址
core-app-most-voice-relays = 语音中继最多 { $max } 个
core-app-join-leave-messages-go = 加入和退出消息要发到聊天频道
core-app-new-members-start-public = 新成员从公开的文字或论坛频道开始
core-app-send-uncompressed-share = { $error }；请以未压缩的原样发送
core-app-invalid-nsec = nsec 无效：{ $error }

core-media-file-changed-while-being = 文件在移入过程中发生了变化
core-media-keep-file = 无法保存文件：{ $error }

core-net-only-http-urls-allowed = 只允许 HTTP(S) 网址
core-net-private-internal-ip-addresses = 不允许使用私有/内部 IP 地址
core-net-local-hostnames-not-allowed = 不允许使用本地主机名
core-net-vector-open-local-proxy = Vector 无法打开其本地代理。
core-net-network-changed = 网络已变化。

core-embed-not-post-article-video = 不是帖子、文章或视频引用
core-embed-not-found-any-relay = 在所有中继上都找不到
core-embed-repost-say-what-reposted = 此转发没有说明转发了什么
core-embed-reposted-post-wasn-found = 找不到被转发的帖子
core-embed-unsupported-nostr-event-kind = 不支持的 Nostr 事件（类型 { $kind }）

core-notify-sent-message = 发送了一条消息
core-notify-sent-you-a-message = 给你发送了一条消息
core-notify-new-message = 新消息
core-notify-received-message = 你收到一条消息

core-pins-pin-up-chats-unpin = 最多可置顶 { $max } 个聊天，请先取消一个
core-pins-chat-not-pinned = 该聊天未置顶

core-profile-relays-one-vector-read = 中继上的你的个人资料不是 Vector 能读取的格式，因此保持原样
core-profile-find-profile-relays = 在你的中继上找不到你的个人资料
core-profile-read-profile-from-relays = 无法从你的中继读取你的个人资料

core-rail-arranged-newer-version-vector = 此侧栏由更新版本的 Vector 排列
core-rail-holds-most-folders = 侧栏最多容纳 { $max } 个文件夹
core-rail-no-such-folder = 没有这个文件夹
core-rail-no-such-row = 没有这一行
core-rail-no-such-community = 没有这个社区

core-download-file-exceeds-maximum-download = 文件超出下载大小上限
core-download-cancelled = 下载已取消
core-download-failed-prepare-download = 无法准备下载
core-download-failed-save-download = 无法保存下载

core-expiry-message-already-expired = 该消息已过期

core-signer-network-changed-try-again = 网络已变化，请重试。
core-signer-connected-yet = 你的签名器尚未连接。
core-signer-invalid-bunker-url = bunker 网址无效：{ $error }

core-start-pinned = 无法固定该项
core-start-pins-were-arranged-newer = 你的固定项由更新版本的 Vector 排列，请更新后再修改
core-start-holds-up-pins = 开始菜单最多固定 { $max } 项

core-sync-archive-full-chats = 归档已满（{ $max } 个聊天）
core-sync-still-syncing-settings-try = 仍在同步你的设置，请稍后再试
core-sync-list-full-would-no = 此列表已满：再添加就无法放进一个事件了

core-tor-exit-timed-out-reaching = Tor 出口连接此服务器超时。
core-tor-timed-out-building-path = Tor 建立线路超时，请重试。
core-tor-server-refused-connection-from = 此服务器拒绝了来自 Tor 的连接。
core-tor-no-tor-exit-allows = 没有 Tor 出口允许此端口。
core-tor-exit-find-server = Tor 出口找不到此服务器。
core-tor-exit-reach-server = Tor 出口无法连接此服务器。
core-tor-server-closed-connection = 此服务器关闭了连接。
core-tor-relays-busy-try-again = Tor 中继繁忙，请重试。
core-tor-onion-service-found = 找不到此洋葱服务。
core-tor-onion-service-online-right = 此洋葱服务当前不在线。
core-tor-reach-onion-service = 无法连接此洋葱服务。
core-tor-onion-service-answered-incorrectly = 此洋葱服务的响应有误。
core-tor-onion-service-needs-key = 此洋葱服务需要 Vector 没有的密钥。
core-tor-onion-address-valid = 该洋葱地址无效。
core-tor-reach-server = Tor 无法连接此服务器。
core-tor-needs-data-directories = Tor 需要其数据目录。
core-tor-timed-out-after = Tor 在 { $seconds } 秒后超时。
core-tor-closed-connection = Tor 关闭了连接。
core-tor-program-port-tor = 此端口上的程序不是 Tor。
core-tor-refused-vector-connection = Tor 拒绝了 Vector 的连接。
core-tor-answered-incorrectly = Tor 的响应有误。
core-tor-exit-policy-refused-connection = Tor 的出口策略拒绝了此连接。
core-tor-exit-reach-server-network = Tor 出口无法连接此服务器所在的网络。
core-tor-onion-service-descriptor-invalid = 此洋葱服务的描述符无效。
core-tor-waiting-tor-port-open = 正在等待端口 { $port } 上的 Tor。请打开 Tor 浏览器或启动 tor。
core-tor-waiting-tor-open-tor = 正在等待 Tor。请打开 Tor 浏览器或启动 tor。
core-tor-vector-built-without-tor = 此 Vector 构建时未包含 `tor` 功能。
core-tor-install-via-brew-install = 请通过 `brew install obfs4proxy` 安装。
core-tor-install-via-apt-install = 请通过 `apt install obfs4proxy`（或你的发行版的包管理器）安装。
core-tor-download-obfs4proxy-exe-from = 请从 torproject.org 下载 `obfs4proxy.exe` 并添加到 PATH。
core-tor-obfs4-supported-android-yet = Android 暂不支持 Obfs4。
core-tor-install-obfs4proxy-platform-add = 请为你的平台安装 `obfs4proxy` 并添加到 PATH。
core-tor-obfs4-bridges-configured-but = 已配置 Obfs4 网桥，但未找到 `obfs4proxy`（或 `lyrebird`）。{ $hint }
core-tor-not-running = Tor 未运行

core-transfer-code-look-right-number = 这个代码好像不对。它由一个数字和三个单词组成，例如 7-orbit-lemon-stage。
core-transfer-one-code-words-check = “{ $word }”不是代码中的单词，请检查拼写。
core-transfer-account-no-key-device = 此账号在此设备上没有可迁移的密钥
core-transfer-newer-transfer-replaced-one = 较新的转移已取代此次转移
core-transfer-no-transfer-running = 没有正在进行的转移
core-transfer-codes-match-check-code = 代码不匹配，请检查代码后重试。
core-transfer-another-device-tried-use = 另一台设备尝试使用此代码，因此转移已停止。请用新代码重新开始。
core-transfer-both-devices-signed-new = 两台设备都已登录。请在新设备的登录界面选择“用另一台设备登录”。
core-transfer-neither-device-signed-signed = 两台设备都未登录。请在已登录的设备上打开设置，选择“在另一台设备上登录”。
core-transfer-other-device-running-different = 另一台设备运行的 Vector 版本不同。请将两台都更新后重试。
core-transfer-declined-other-device = 转移已在你的另一台设备上被拒绝。
core-transfer-account-arrive-intact-nothing = 账号未完整送达，因此没有保存任何内容，请重试。
core-transfer-number-entered-wrong-too = 数字输错次数过多，请重新开始。
core-transfer-something-went-wrong-between = 两台设备之间出了点问题，请重试。
core-transfer-both-devices-same-side = 两台设备处于转移的同一端。必须一台已登录，另一台是新设备。
core-transfer-the-number-was-entered-wrong-too = 你的另一台设备上数字输错次数过多，请重新开始。
core-transfer-other-device-stopped-waiting = 你的另一台设备已停止等待，请重新开始。
core-transfer-cancelled-other-device = 转移已在你的另一台设备上取消。
core-transfer-lost-connection-relays-check = 与中继的连接已断开。请检查网络，并确认设备时钟正确。
core-transfer-nothing-happened-while-transfer = 一段时间没有动静，转移已停止。准备好后请重新开始。
core-transfer-code-expired-start-again = 代码已过期，请重新开始以获取新代码。
core-transfer-reach-relays-check-connection = 无法连接中继，请检查网络后重试。

core-network-valid-server-address = 这不是有效的服务器地址。
core-network-enter-b32-i2p-address = 请输入 .b32.i2p 地址。
core-network-enter-onion-address = 请输入 .onion 地址。
core-network-addresses-supported-yet = 暂不支持 { $kind } 地址。
core-network-already-running = 已有网络在运行。
core-network-add-up-8-outproxies = 最多可添加 8 个出口代理。
core-network-enter-name-up-32 = 请输入不超过 32 个字符的名称。
core-network-enter-b32-i2p-i2p = 请输入 .b32.i2p 或 .i2p 地址。
core-network-outproxy-already-list = 此出口代理已在列表中。
core-network-keep-one-outproxy-turn = 请至少保持开启一个出口代理，或开启仅 I2P 模式。
core-network-save-applies-until-vector = 无法保存。此设置在 Vector 重启前有效。
core-network-i2p-address = I2P 地址
core-network-vector-still-connecting = Vector 仍在连接中。
core-network-still-connecting = { $network } 仍在连接中。
core-network-cant-reach-tor = 无法连接 127.0.0.1:{ $port } 上的 Tor。
core-network-i2p-name-router-address = 此 I2P 名称不在你路由器的地址簿中，请使用其 .b32.i2p 地址。
core-network-i2p-address-online-right = 此 I2P 地址当前不在线。
core-network-outproxy-reach-server = { $name } 出口代理无法连接此服务器。
core-network-no-outproxy-here-allows = 这里没有出口代理允许端口 { $port }。
core-network-timed-out = 已超时。
core-network-use-wss-ws-i2p = 请使用 wss://；.i2p 或 .onion 地址可使用 ws://。
core-network-relay-url-must-include = 中继网址必须包含主机名
core-network-server-only-reachable-over = 此服务器只能通过 { $network } 连接。
core-network-vector-reach-addresses-yet = Vector 暂时无法连接 { $network } 地址。
core-network-i2p-only-server-off = 已开启仅 I2P 模式，因此此服务器已关闭。
core-network-i2p-reach-bare-ip = I2P 无法连接纯 IP 地址。
core-network-local-addresses-reachable-over = 无法通过 I2P 连接本地地址。
core-network-blocked = 已屏蔽：{ $detail }
core-network-inside = 在 { $network } 内
core-network-through = 经由其 { $address }
core-network-through-tor = 经由 Tor
core-network-through-outproxy = 经由 { $name } 出口代理
core-network-through-an-outproxy = 经由出口代理
core-network-build-include = 此版本不包含 { $network }。
core-network-look-up-i2p-only = 仅 I2P 模式下无法查询。
core-network-relay-list = 此中继没有列出{ $noun }。
core-network-relay-lists = 此中继列出了{ $noun }。
core-network-checked-serves = 已检查，它提供 { $host }。
core-network-address-serve-vector-use = 此地址不提供 { $host }，Vector 不会使用它。
core-network-connect-check-address = 请连接 { $network } 以检查此地址。
core-network-server-no-yet = 此服务器还没有 { $address }。
core-network-cancelled = 已取消。

core-wallpaper-image-too-large-mb = 图片太大（{ $size } MB），壁纸最大 { $max } MB。
core-wallpaper-wallpapers-must-image-files = 壁纸必须是图片文件。
core-wallpaper-svg-too-complex-use = 该 SVG 太复杂，无法用作壁纸。
core-wallpaper-no-wallpaper-preview-publish = 没有可发布的壁纸预览，请先选一张图片。
core-wallpaper-upload-failed = 壁纸上传失败：{ $error }
core-wallpaper-send-wallpaper-check-relays = 无法发送壁纸。请检查你和联系人共用的中继是否可连接，然后重试。（{ $error }）
core-wallpaper-download-failed = 壁纸下载失败：{ $error }
core-wallpaper-remove-wallpaper-check-relays = 无法移除壁纸。请检查你和联系人共用的中继是否可连接，然后重试。（{ $error }）

core-permission-read-clipboard = 读取剪贴板
core-permission-write-clipboard = 写入剪贴板
core-permission-autoplay-media = 自动播放媒体
core-permission-screen-capture = 屏幕捕获
core-permission-midi-devices = MIDI 设备
core-permission-keep-screen = 保持屏幕常亮
core-permission-speaker-selection = 扬声器选择
core-permission-light-sensor = 光线传感器
core-permission-access-microphone-voice-chat = 使用麦克风进行语音聊天或录音
core-permission-access-camera-video-calls = 使用相机进行视频通话或拍照
core-permission-access-device-location = 获取设备位置
core-permission-read-text-from-clipboard = 读取剪贴板中的文字
core-permission-copy-text-clipboard = 将文字复制到剪贴板
core-permission-enter-fullscreen-mode = 进入全屏模式
core-permission-automatically-play-audio-video = 自动播放音频和视频
core-permission-capture-screen-window = 捕获你的屏幕或窗口
core-permission-connect-midi-instruments-controllers = 连接 MIDI 乐器和控制器
core-permission-play-video-floating-window = 在悬浮窗口中播放视频
core-permission-prevent-screen-from-sleeping = 防止屏幕休眠
core-permission-choose-which-speaker-use = 选择用于播放音频的扬声器
core-permission-detect-device-acceleration-movement = 检测设备的加速度和移动
core-permission-detect-device-rotation-orientation = 检测设备的旋转和方向
core-permission-access-compass-magnetic-field = 获取指南针和磁场数据
core-permission-detect-ambient-light-levels = 检测环境光强度
core-permission-connect-bluetooth-devices = 连接蓝牙设备
core-permission-camera = 相机
core-permission-location = 位置
core-permission-fullscreen = 全屏
core-permission-accelerometer = 加速度计
core-permission-gyroscope = 陀螺仪
core-permission-magnetometer = 磁力计
core-permission-bluetooth = 蓝牙

core-miniapp-listing-keeps-app-id = 上架信息保留其应用 ID
core-miniapp-only-publisher-edit-listing = 只有发布者可以编辑此上架信息
core-miniapp-realtime-unavailable = 实时功能不可用：{ $error }
core-miniapp-not-community-channel = 不是社区频道
core-miniapp-invalid-mini-app = 小程序无效：{ $error }
core-miniapp-invalid-manifest-too-large = 清单无效：太大
core-miniapp-invalid-manifest = 清单无效：{ $error }
core-search-prepare-failed = 无法准备搜索查询：{ $error }
core-search-query-failed = 无法执行搜索查询：{ $error }
