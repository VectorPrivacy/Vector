### zh-Hant: machine-drafted, awaiting review by native speakers.

community-hide-banner = 隱藏橫幅
community-show-banner = 顯示橫幅

## The community's menu

community-invite = 邀請成員
community-nickname = 變更暱稱
community-settings = 社群設定
community-moderation = 管理
# Beside Moderation during a raid. $count is how many members are flagged.
community-flagged = 已標記 { $count } 人
community-delete = 刪除社群
community-leave = 離開社群

## A channel's or category's menu

channel-menu-delete = 刪除頻道
channel-menu-edit-category = 編輯類別
channel-menu-delete-category = 刪除類別

## Leaving or deleting a community

community-delete-title = 要刪除這個社群嗎？
# <b> is bold, <br> a line break. $name is the community's name.
community-delete-text = 這會為所有人（包括你）永久結束「<b>{ $name }</b>」。之後無法再傳送新訊息，也沒有人能重新加入。大家仍可刪除自己過去的訊息。這個操作無法復原。<br><br>請輸入社群名稱以確認：
# <b> is bold. $name is the community's name.
community-leave-text = 要離開「<b>{ $name }</b>」嗎？之後需要新的邀請才能重新加入。

## A member posting without a membership on record, on clicking their mark

community-departed-title = 已離開的成員
community-departed-text = 對方已離開或被移除，卻仍在發言。情況可疑，請多加留意。
community-unannounced-title = 未公告加入的成員
community-unannounced-text = 對方從未發布加入記錄，卻已加入並發言。情況可疑，請多加留意。

# A private channel whose name this device can't read.
community-private-channel = 私人頻道
# The community name field's and description field's placeholders.
community-name-placeholder = 社群名稱
community-description-placeholder = 告訴大家這個社群的主題

## Setting a nickname in a community

community-nickname-title = 變更暱稱
# $name is the member's name.
community-nickname-title-other = 變更 { $name } 的暱稱
community-nickname-placeholder = 暱稱
community-nickname-text-mine = 這個社群的所有人都看得到。留空則使用你自己的名稱。
community-nickname-text-theirs = 這個社群的所有人都看得到。留空則使用對方自己的名稱。
community-nickname-failed = 無法設定暱稱

## Joining

community-invalid-invite = 邀請無效
community-invalid-invite-text = 無法載入這個邀請連結。
# $error is why, as the relays gave it.
community-invalid-invite-why = 無法載入這個邀請連結。

    { $error }
community-invite-loading = 正在載入社群邀請…
# $name is the community's name.
community-join-title = 要加入 { $name } 嗎？
# $name is the community's name.
community-join-text = 你受邀加入 { $name }。
# $name is the community's name.
community-joining = 正在加入 { $name }…
community-join-failed = 加入失敗
community-join-refused = 無法加入
community-removed-by-admin = 管理員已將你移出這個社群
community-move-failed = 無法移動

## Opening a go link

go-broken = 這個連結已損壞
go-not-member = 你不在這個社群中
go-channel-unavailable = 你無法使用這個頻道
go-message-deleted = 這則訊息已被刪除
go-message-not-yet = 這台裝置尚未收到這則訊息
go-message-missing = 這台裝置上沒有這則訊息

## A channel row's buttons, and the header's

community-channel-invite = 邀請成員
community-channel-edit = 編輯頻道
community-channel-chat = 開啟聊天室
# $category is the category's name.
community-add-channel-to = 在 { $category } 新增頻道
community-chat-options = 聊天選項
community-details-hide = 隱藏詳細資料
community-details-show = 顯示詳細資料
# $count is how many members the community has.
community-member-count = { $count } 位成員

## A quiet hint at the top or bottom edge of the channel list.

community-unread-messages = 未讀訊息
# Shown instead when one of those channels mentions you.
community-unread-mentions = 未讀的提及

community-no-access-title = 尚無存取權限
community-no-access-text = 你在這裡暫時看不到任何頻道。取得可檢視頻道的身分組後，它們就會出現。
community-keys-wait-title = 正在解鎖你的頻道
community-keys-wait-text = 你已獲准進入。頻道金鑰送達這部裝置後，頻道就會出現。
community-no-channels-title = 尚無頻道
community-no-channels-wait = 這個社群沒有頻道。有人新增後會顯示在這裡。
community-no-channels-create = 建立第一個頻道，讓大家有地方聊天。

## The member list. Section headings are shown in capitals.

community-section-admin = 管理員
community-section-members = 成員
community-owner = 擁有者
community-bot = 機器人
community-departed = 離開後仍在發言
community-unannounced = 從未公告加入
community-members-loading = 正在載入成員…
community-members-quiet = 還沒有人發言。成員發言後會顯示在這裡。
community-members-no-matches = 沒有符合的結果。

## An invite to a community

community-invite-card = 社群邀請
community-invite-accept = 接受邀請
community-invite-decline = 拒絕邀請
community-invite-from = 邀請人
community-invite-owner = 擁有者
community-invite-sent = 傳送時間
community-invite-received = 收到時間
community-invite-expires = 到期時間
community-invite-accept-short = 接受
community-invite-decline-short = 拒絕

## Why a community step failed

community-not-found = 找不到社群
community-unknown-channel = 未知的社群頻道
community-channel-not-found = 在社群中找不到頻道
community-channel-needs-name = 頻道需要名稱
community-no-relays = 沒有可代管這個社群的中繼站
community-no-media-servers = 尚未設定 Blossom 伺服器。
community-first-channel = 社群的第一個頻道無法刪除
community-empty-attachment = 附件是空的
# $error is why.
community-signer-unavailable = 簽署器無法使用：{ $error }
# $error is why.
community-upload-failed = 上傳失敗：{ $error }
