### zh-Hant: machine-drafted, awaiting review by native speakers.

## Sections. Each section's .keys are the words a search finds it by, separated by spaces.

roles-section-role-list = 身分組列表
    .keys = 身分組 角色 列表 順序 排名 建立 權限 roles role list order rank create permissions
roles-section-everyone-permissions = 權限
    .keys = 所有人 身分組 權限 停權 踢出 管理 everyone role permissions ban kick manage
roles-section-role-display = 顯示
    .keys = 身分組 名稱 顏色 存取 頻道 範圍 role name colour color access channel scope
roles-section-role-permissions = 權限
    .keys = 身分組 權限 停權 踢出 管理 role permissions ban kick manage
roles-section-role-members = 成員
    .keys = 身分組 成員 持有者 指派 授予 role members holders assign give

## Permissions a role can hold. Each has a name and, in .desc, what it allows.

roles-perm-manage-community = 管理社群
    .desc = 變更社群的名稱、圖示與簡介。
roles-perm-manage-channels = 管理頻道
    .desc = 建立、重新命名與刪除頻道。
roles-perm-manage-roles = 管理身分組
    .desc = 建立與編輯低於自己的身分組，並將其授予成員。
roles-perm-create-invites = 建立邀請
    .desc = 製作邀請連結，並直接邀請他人。
roles-perm-view-audit-log = 查看稽核記錄
    .desc = 查看版主與管理員操作的記錄。
roles-perm-kick = 踢出成員
    .desc = 移出低於自己的成員。被踢出的成員可以重新加入。
roles-perm-ban = 停權成員
    .desc = 對低於自己的成員停權，使其禁言並永久隔絕在外。
roles-perm-manage-messages = 管理訊息
    .desc = 隱藏低於自己的成員所發的訊息。
roles-perm-pin = 置頂訊息
    .desc = 將訊息置頂於頻道，讓所有人都能看到。
roles-perm-timeout = 禁言成員
    .desc = 暫時讓低於自己的成員無法發言。
roles-perm-manage-nicknames = 管理暱稱
    .desc = 變更低於自己的成員的暱稱。
roles-perm-view-channels = 查看頻道
    .desc = 查看頻道並閱讀其中發布的內容。
roles-perm-send = 傳送訊息
    .desc = 在頻道中發言。
roles-perm-threads = 在討論串中發言
    .desc = 在討論串中回覆。
roles-perm-attach = 附加檔案
    .desc = 分享圖片、影片與檔案。
roles-perm-react = 新增表情回應
    .desc = 對訊息做出表情回應。
roles-perm-history = 閱讀訊息記錄
    .desc = 閱讀在他們能看到頻道之前發布的內容。
roles-perm-connect = 連線
    .desc = 加入通話。
roles-perm-speak = 發言
    .desc = 在通話中說話。
roles-perm-video = 視訊
    .desc = 在通話中分享相機或畫面。
roles-perm-priority = 優先發言者
    .desc = 說話時，聲音會壓過其他人。
roles-perm-mute = 靜音成員
    .desc = 在通話中對低於自己的成員靜音。
roles-perm-deafen = 拒聽成員
    .desc = 在通話中讓低於自己的成員拒聽。
roles-perm-move = 移動成員
    .desc = 將低於自己的成員在通話之間移動。
roles-perm-mention-everyone = 提及 @everyone
    .desc = 一次通知所有人，並可提及任何身分組。
roles-perm-change-nickname = 變更暱稱
    .desc = 選擇自己在此社群中使用的名稱。

## The groups the permissions are listed under

roles-group-community = 社群
roles-group-moderation = 管理
roles-group-channels = 頻道
roles-group-voice = 語音
roles-group-chat = 聊天

## The role list

roles-title = 身分組
roles-loading = 載入中…
roles-private-channel = 私密頻道
roles-owner = 擁有者
roles-none = 還沒有身分組。建立一個，開始授予成員權限。
roles-unnamed = 未命名的身分組
roles-held = { $count ->
   *[other] { $count } 位成員
}
roles-held-everyone = 所有成員
roles-upgrade-title = 新版身分組已推出
roles-upgrade-text = @everyone、頻道與語音權限，以及可刪除的身分組。所有身分組都會保留，私密頻道也會保留誰能閱讀。
roles-upgrade = 切換
roles-create = 建立身分組
roles-lede = 成員會獲得其持有的所有身分組的權限。身分組只能管理排在其下的身分組，所以順序很重要：拖曳即可調整。
roles-count = { $max ->
   *[other] { $count }／{ $max } 個身分組
}

## One role's pages

roles-back = 所有身分組
roles-everyone-lede = 在任何身分組之前，每位成員都擁有的權限。身分組只能增加，不能減少。
roles-custom-colour = 自訂顏色
roles-preview-unnamed = 新身分組
roles-new = 新身分組
roles-read-only = 此身分組與你的身分組同級或更高，因此你只能查看，無法變更。
roles-name = 身分組名稱
roles-colour = 身分組顏色
roles-display-separately = 分開顯示成員
    .desc = 在成員列表中，將其成員列在該身分組名稱之下。
roles-mentionable = 允許任何人提及此身分組
    .desc = 否則只有能提及 @everyone 的成員才能通知它。
roles-access = 存取
roles-access-every-channel = 所有頻道
roles-access-only = 僅限 #{ $channel }
roles-access-hint = 限定於私密頻道的身分組就是該頻道的存取名單：持有它才能在那裡閱讀。身分組建立後無法更改。
roles-access-scoped = 僅限 #{ $channel }。持有此身分組才能閱讀該頻道。
roles-access-everywhere = 所有頻道。
roles-permissions-lede = 你只能開啟自己持有的權限。
roles-all-hold = 所有人都已持有此身分組。
roles-no-matches = 沒有符合的項目。
roles-cancel = 取消
roles-adding = 新增中…
roles-add = 新增
roles-add-count = 新增 { $count } 位
roles-nobody = 還沒有人持有此身分組。
roles-remove = 從身分組移除
roles-members = 成員
roles-add-members = 新增成員
roles-delete = 刪除身分組

## Deleting a role, and switching a community to the new roles

roles-new-name = 新身分組
roles-this-role = 此身分組
roles-delete-title = 刪除身分組
roles-delete-text = { $holders ->
    [0] 要刪除 { $name } 嗎？此操作無法復原。
   *[other] 要刪除 { $name } 嗎？持有它的 { $holders } 位成員將失去其權限。此操作無法復原。
}
roles-switch-title = 切換至新版身分組
roles-switch-text = 新增 @everyone、頻道權限與身分組刪除功能。所有身分組都會保留。使用舊版 Vector 的成員會保留切換前的身分組，更新後才會看到之後的變更。
roles-switch = 切換
roles-name-required = 身分組需要名稱
roles-change-failed = 無法變更身分組
roles-holders-failed = 無法變更誰持有此身分組
