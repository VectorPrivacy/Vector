### zh-Hant: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = 總覽
community-settings-page-relays = 中繼站
community-settings-page-roles = 身分組
community-settings-page-bans = 停權名單
community-settings-page-audit = 稽核記錄

## Sections

community-settings-section-identity = 圖示與名稱
    .keys = 圖示 頭像 標誌 圖片 名稱 標題 重新命名 icon avatar logo name
community-settings-section-banner = 橫幅
    .keys = 橫幅 封面 標頭 背景 圖片 banner cover header
community-settings-section-description = 說明
    .keys = 說明 簡介 關於 摘要 description about bio
community-settings-section-system-messages = 系統訊息
    .keys = 系統訊息 加入 離開 歡迎 頻道 system messages join leave welcome
community-settings-section-landing-channel = 起始頻道
    .keys = 起始頻道 新成員 規則 歡迎 驗證 新手引導 landing channel rules onboarding
community-settings-section-relay-list = 代管中繼站
    .keys = 中繼站 伺服器 代管 網路 relays servers hosting nostr
community-settings-section-voice-relays = 語音中繼站
    .keys = 語音 中繼站 通話 音訊 voice relays iroh calls audio
community-settings-section-ban-list = 已停權成員
    .keys = 停權 解除停權 封鎖 移除 bans banned unban
community-settings-section-audit-list = 稽核記錄
    .keys = 稽核 記錄 歷史 變更 操作 誰 何時 audit log history changes

## Checking a relay address as it's added

community-settings-relay-invalid = 這不是中繼站位址。
community-settings-relay-scheme = 請使用 wss://；.onion 或 .i2p 位址可用 ws://。
community-settings-relay-listed = 該中繼站已在清單中。
community-settings-voice-relay-scheme = 語音中繼站是 https:// 位址。
# $count is the most voice relays a community can list.
community-settings-voice-relays-max = 最多 { $count } 個語音中繼站。

## Overview

# A tag on an icon or banner picked but not saved yet
community-settings-new = 新
community-settings-add-banner = 新增橫幅
community-settings-no-banner = 無橫幅
community-settings-change-icon = 更換圖示
community-settings-change-banner = 更換橫幅
community-settings-remove = 移除
community-settings-remove-banner = 移除橫幅
community-settings-name = 社群名稱
community-settings-icon-hint = 圖示會顯示在社群列和每個邀請旁。正方形圖片裁切效果最好。
community-settings-description-hint = 這個社群的主題
community-settings-system-messages = 加入與離開訊息
community-settings-system-messages-hint = 在私人頻道中，只有能閱讀該頻道的成員看得到。
community-settings-landing = 新成員的起點
community-settings-landing-hint = 加入後會先開啟此頻道，直到他們選擇其他頻道。
community-settings-landing-first = 他們能閱讀的第一個頻道
community-settings-system-messages-off = 關閉

## Relays

community-settings-auth-tip = AUTH 是什麼意思
community-settings-add = 新增
community-settings-no-relays = 此社群沒有已記錄的中繼站。
community-settings-iroh-relays = 使用 n0 營運的 iroh 公共中繼站。
community-settings-learn-more = 瞭解更多
community-settings-relays-lede = 此社群的每則訊息、頻道和成員名單都存放在這些中繼站上，並經端對端加密。
community-settings-relays-hint = 新的中繼站會先經過檢查，並取得此社群的完整歷史後，才會讓任何人遷移過去，舊的中繼站會告訴成員大家搬去了哪裡。
# Tag on a relay that asks members to sign in before reading. Shown in capitals.
community-settings-relay-auth = AUTH
community-settings-voice-relays-lede = 語音頻道透過這些中繼站連線，並經端對端加密。每個中繼站都看得到通話者從哪裡連線。

## Bans

community-settings-no-matches = 沒有相符項目。
community-settings-no-bans = 此社群沒有人被停權。
# $count is how many banned members the list shows.
community-settings-select-all = 全選（{ $count }）
# $count is how many banned members the list shows.
community-settings-deselect-all = 取消全選（{ $count }）
# $count is how many banned members match the search.
community-settings-select-matches = 選取相符項目（{ $count }）
# $count is how many banned members match the search.
community-settings-deselect-matches = 取消選取相符項目（{ $count }）
community-settings-bans-lede = 被停權的成員會在此社群各處被禁言，且在解除停權前無法重新加入。
# How full the ban list is. $count is how many are banned, $max the most it holds.
community-settings-bans-count = { $count } / { $max }
community-settings-unban-all = 全部解除停權
# $count is how many selected members the button unbans.
community-settings-unban = 解除停權 { $count } 位
# $count is how many members are being unbanned.
community-settings-unbanning = 正在解除停權 { $count } 位…
# $count is how many banned members are selected.
community-settings-selected = 已選取 { $count } 位成員
community-settings-clear = 清除

## Audit Log

community-settings-audit-reading = 正在讀取此社群的歷史…
community-settings-audit-empty = 這裡還沒發生任何事。
community-settings-show-more = 顯示更多
community-settings-audit-compacted = 此裝置未經歷過的一次金鑰輪換之前的部分歷史，無法讀回。
community-settings-sync-report = 同步報告
community-settings-refresh = 重新整理
community-settings-audit-lede = 此社群的每項變更，都由做出變更的人簽署。

## The save bar

# $percent is how much of an upload has gone.
community-settings-saving-progress = 正在儲存 { $percent }%
community-settings-saving = 正在儲存…
community-settings-save-before-closing = 關閉前請先儲存或重設你的變更
community-settings-unsaved = 你有尚未儲存的變更
community-settings-reset = 重設
community-settings-save = 儲存變更

# The title over the pages when the community has no name
community-settings-unnamed = 社群

## Sync Report

community-settings-report-reading = 正在讀取控制平面…
community-settings-report-flagged = 值得留意
community-settings-report-full = 完整報告
community-settings-report-lede = 此裝置如何解讀這個社群。僅含版本和簡短 ID，可安心分享。
community-settings-report-close = 關閉
community-settings-report-copy = 複製報告

## Leaving or deleting a community

community-settings-not-deleted = 未刪除
community-settings-not-deleted-text = 名稱不相符，因此沒有任何變更。
community-settings-delete-failed = 刪除失敗
community-settings-leave-failed = 離開失敗

## Relays

community-settings-auth-title = 此中繼站使用 AUTH
community-settings-auth-text = AUTH 中繼站會要求每個應用以其 Nostr 金鑰登入。Vector 會以你的身分登入，因此每次連線時，中繼站都能將你的 npub 與此社群關聯起來。沒有 AUTH 時，中繼站只能透過 Concord 的匿名金鑰看到此社群。

    若要更快的連線和更多隱私，請使用沒有 AUTH 的中繼站。
# $max is the most relays a community can have.
community-settings-relays-max = 最多 { $max } 個中繼站。
community-settings-relays-checking = 正在檢查新的中繼站
community-settings-relay-refused = 此中繼站無法代管這個社群
# $relay is the relay's address.
community-settings-relay-cant-hold = { $relay } 無法容納此社群。
community-settings-move-title = 此社群遷移之前
# <br> is a line break. $cautions is each caution, already set out as paragraphs.
community-settings-move-text = { $cautions }<br><br>仍要遷移嗎？
community-settings-move-anyway = 仍要遷移
community-settings-moving = 正在遷移到新的中繼站
community-settings-moved = 所有人都會跟著社群遷移到新的中繼站
community-settings-moved-gaps = 已遷移，但有少許缺漏
community-settings-unban-failed = 解除停權失敗
community-settings-report-copied = 已複製同步報告
community-settings-report-unread = 無法讀取報告。
community-settings-audit-unread = 無法讀取稽核記錄。

## What could go wrong moving to these relays.

# $relays lists the relays, in bold.
community-settings-caution-throttled = { $relays } 讓一小波測試事件變慢了。位於有速率限制的中繼站上的社群，在忙碌時可能掉訊息並失去同步。
# $relays lists the relays and $count is how many.
community-settings-caution-tor = { $relays } 只能透過 Tor 連線。以標準網路或 I2P 使用 Vector 的成員將無法連到它。
# $relays lists the relays and $count is how many. Every relay is Tor-only.
community-settings-caution-tor-last = { $relays } 只能透過 Tor 連線。以標準網路或 I2P 使用 Vector 的成員將無法連到它，而且沒有其他中繼站可用時，他們就會失去此社群。
# $relays lists the relays and $count is how many.
community-settings-caution-i2p = { $relays } 只能透過 I2P 連線。以標準網路或 Tor 使用 Vector 的成員將無法連到它。
# $relays lists the relays and $count is how many. Every relay is I2P-only.
community-settings-caution-i2p-last = { $relays } 只能透過 I2P 連線。以標準網路或 Tor 使用 Vector 的成員將無法連到它，而且沒有其他中繼站可用時，他們就會失去此社群。

## Changing a community's icon or banner

community-art-upload-stopped = 上傳已停止
community-art-icon-failed = 無法更新圖示
community-art-pick-icon = 選擇社群圖示
community-art-pick-image = 選擇圖片
community-art-unreadable = 無法讀取該圖片
