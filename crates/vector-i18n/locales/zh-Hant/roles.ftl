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
    .desc = 變更社群的名稱、圖示和說明。
roles-perm-manage-channels = 管理頻道
    .desc = 建立、重新命名和刪除頻道。
roles-perm-manage-roles = 管理身分組
    .desc = 建立和編輯比自己低的身分組，並指派給成員。
roles-perm-create-invites = 建立邀請
    .desc = 建立邀請連結，也可以直接邀請別人。
roles-perm-view-audit-log = 查看稽核記錄
    .desc = 查看管理操作的記錄。
roles-perm-kick = 踢出成員
    .desc = 移除身分組比自己低的成員。被踢出的成員可以重新加入。
roles-perm-ban = 停權成員
    .desc = 對身分組比自己低的成員停權，讓他們無法發言，也無法再回到社群。
roles-perm-manage-messages = 管理訊息
    .desc = 隱藏身分組比自己低的成員所傳的訊息。
roles-perm-pin = 置頂訊息
    .desc = 將訊息置頂在頻道中，讓所有人都看得到。
roles-perm-manage-threads = 管理討論串
    .desc = 鎖定貼文，以及編輯任何貼文的標題和標籤。
roles-perm-timeout = 禁言成員
    .desc = 讓身分組比自己低的成員暫時無法發言。
roles-perm-manage-nicknames = 管理暱稱
    .desc = 變更身分組比自己低的成員的暱稱。
roles-perm-view-channels = 查看頻道
    .desc = 可以看到頻道，並閱讀裡面的內容。
roles-perm-view-channels-locks = 關閉時，頻道會變為私人：只有頻道允許的身分組和成員能讀取。
roles-perm-send = 傳送訊息
    .desc = 在頻道中傳送訊息。
roles-perm-threads = 在討論串中發言
    .desc = 在討論串中回覆。
roles-perm-attach = 附加檔案
    .desc = 分享圖片、影片和檔案。
roles-perm-react = 新增表情回應
    .desc = 對訊息加上表情回應。
roles-perm-history = 閱讀訊息記錄
    .desc = 閱讀自己看得到頻道之前的訊息。
roles-perm-connect = 連線
    .desc = 加入通話。
roles-perm-speak = 說話
    .desc = 讓通話中的人聽見自己說話。
roles-perm-video = 視訊
    .desc = 在通話中開啟相機或分享螢幕。
roles-perm-priority = 優先發言者
    .desc = 說話時，其他人的音量會降低。
roles-perm-mute = 將成員靜音
    .desc = 在通話中將身分組比自己低的成員靜音。
roles-perm-deafen = 讓成員拒聽
    .desc = 在通話中讓身分組比自己低的成員聽不到聲音。
roles-perm-move = 移動成員
    .desc = 將身分組比自己低的成員移到其他通話。
roles-perm-mention-everyone = 提及 @everyone
    .desc = 一次通知所有人，也能提及任何身分組。
roles-perm-change-nickname = 變更暱稱
    .desc = 變更自己在這個社群裡的名稱。

## The groups the permissions are listed under

roles-group-community = 社群
roles-group-moderation = 管理
roles-group-channels = 頻道
roles-group-voice = 語音
roles-group-chat = 聊天

## The role list

roles-title = 身分組
roles-loading = 載入中…
roles-private-channel = 某個私人頻道
roles-owner = 擁有者
roles-none = 還沒有身分組。建立一個，就能開始授予成員權限。
roles-unnamed = 未命名的身分組
roles-held = { $count ->
   *[other] { $count } 位成員
}
roles-held-everyone = 所有成員
roles-upgrade-title = 新版身分組來了
roles-upgrade-text = 新增 @everyone、頻道和語音權限，還能刪除身分組。原有的身分組都會保留，私人頻道能看的人也不變。
roles-upgrade = 切換
roles-create = 建立身分組
roles-lede = 成員會擁有自己所有身分組的權限。身分組只能管理排在它下面的身分組，所以順序很重要，拖曳即可調整。
roles-count = { $count } / { $max } 個身分組

## One role's pages

roles-back = 所有身分組
roles-everyone-lede = 每位成員不需身分組就有的權限。身分組只能增加權限，不能減少。
roles-custom-colour = 自訂顏色
roles-preview-unnamed = 新身分組
roles-new = 新身分組
roles-read-only = 這個身分組和你的同級或更高，所以你只能查看，不能變更。
roles-name = 身分組名稱
roles-colour = 身分組顏色
roles-display-separately = 分開顯示成員
    .desc = 在成員列表中，將這個身分組的成員獨立列在一區。
roles-mentionable = 允許任何人提及這個身分組
    .desc = 關閉時，只有可以提及 @everyone 的成員能通知這個身分組。
roles-access = 適用頻道
roles-access-every-channel = 所有頻道
roles-access-only = 僅限 #{ $channel }
roles-access-hint = 限定在私人頻道的身分組，就是那個頻道的存取名單：有這個身分組的人才看得到頻道內容。身分組建立後就不能再變更這項設定。
roles-access-scoped = 僅限 #{ $channel }。有這個身分組的人才看得到該頻道的內容。
roles-access-everywhere = 所有頻道。
roles-permissions-lede = 你只能開啟自己也有的權限。
roles-all-hold = 所有人都已經有這個身分組了。
roles-no-matches = 沒有符合的成員。
roles-cancel = 取消
roles-adding = 新增中…
roles-add = 新增
roles-add-count = 新增 { $count } 位
roles-nobody = 還沒有人擁有這個身分組。
roles-remove = 從身分組移除
roles-members = 成員
roles-add-members = 新增成員
roles-delete = 刪除身分組

## Deleting a role, and switching a community to the new roles

roles-new-name = 新身分組
roles-this-role = 這個身分組
roles-delete-title = 刪除身分組
roles-delete-text = { $holders ->
    [0] 要刪除 { $name } 嗎？刪除後無法復原。
   *[other] 要刪除 { $name } 嗎？擁有它的 { $holders } 位成員將失去相關權限。刪除後無法復原。
}
roles-switch-title = 切換到新版身分組
roles-switch-text = 新增 @everyone、頻道權限和刪除身分組的功能，原有的身分組都會保留。使用舊版 Vector 的成員會停留在切換前的身分組，更新後才看得到之後的變更。
roles-switch = 切換
roles-name-required = 請為身分組取個名稱
roles-change-failed = 無法變更身分組
roles-holders-failed = 無法變更擁有這個身分組的人
