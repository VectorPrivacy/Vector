### zh-Hant: machine-drafted, awaiting review by native speakers.

## The two ways to protect local data.

security-pin = PIN
security-password = 密碼
security-pin-desc = 6 位數代碼，快速又方便。
security-password-desc = 文字密碼，更安全，但輸入較慢。
security-continue = 繼續

## Checking the PIN or password you entered.

security-checking-pin = 正在檢查你的 PIN…
security-checking-password = 正在檢查你的密碼…
security-incorrect-pin = PIN 不正確，請再試一次。
security-incorrect-password = 密碼不正確，請再試一次。
security-locked-minutes = 錯誤次數過多。請在 { $count } 分鐘後再試。
security-locked-seconds = 錯誤次數過多。請在 { $count } 秒後再試。
security-verify-failed = 無法驗證

## Choosing a new PIN or password

security-pin-rules = 請輸入 6 位數 PIN。
security-password-rules = 請輸入密碼（至少 4 個字元）。
security-password-short = 太短了，請至少使用 4 個字元。
security-create-pin = 建立 PIN
security-create-password = 建立密碼
security-confirm-pin = 確認 PIN
security-confirm-password = 確認密碼
security-reenter-pin = 請再次輸入你的 PIN。
security-reenter-password = 請再次輸入你的密碼。
security-mismatch-pin = 兩次輸入的 PIN 不一致，請再試一次。
security-mismatch-password = 兩次輸入的密碼不一致，請再試一次。

## Turning encryption on

security-enable-title = 設定加密
security-enable-text = 選擇保護本機資料的方式。忘記就無法復原！
security-enabling = 正在啟用加密
security-enabled = 加密已啟用
security-enable-failed = 加密失敗
security-enable-failed-text = 無法啟用加密：{ $error }

## Turning encryption off

security-disable-title = 要停用加密嗎？
security-disable-text = 這會解密你所有的本機資料並移除 PIN 保護。<br><br><b>你的訊息與金鑰將以明文儲存。</b><br><br>這能讓個人裝置的應用程式啟動更快，但裝置遺失或遭竊時安全性較低。
security-disable-enter-pin = 輸入 PIN
security-disable-enter-password = 輸入密碼
security-disable-lead-pin = 輸入你的 PIN 以關閉本機加密。
security-disable-lead-password = 輸入你的密碼以關閉本機加密。
security-disabling = 正在停用加密
security-disabled = 加密已停用
security-disable-failed = 解密失敗
security-disable-failed-text = 無法停用加密：{ $error }

## Changing the PIN or password

security-current-pin = 輸入目前的 PIN
security-current-password = 輸入目前的密碼
security-current-lead-pin = 請輸入目前的 PIN 以繼續。
security-current-lead-password = 請輸入目前的密碼以繼續。
security-change-pin = 變更 PIN
security-change-password = 變更密碼
security-change-text = 選擇新的安全類型與憑證。
security-changing = 正在變更憑證
security-changed = 解鎖方式已更新
security-change-failed = 重新加密金鑰失敗
security-change-failed-text = 無法變更憑證：{ $error }

## While data is being encrypted or decrypted

security-preparing = 準備中…
security-phase-decrypting = 正在解密訊息… { $done } / { $total }
security-phase-encrypting = 正在加密訊息… { $done } / { $total }
security-phase-rekeying = 正在重新加密訊息… { $done } / { $total }
security-phase-finalizing = 即將完成…
security-dont-close = 過程中請勿關閉應用程式

## Showing your private keys

security-keys-ask = 要顯示私密金鑰嗎？
security-keys-title = 你的金鑰
security-keys-enter = 顯示私密金鑰
security-keys-lead-pin = 輸入你的 PIN 以顯示金鑰。
security-keys-lead-password = 輸入你的密碼以顯示金鑰。
security-keys-transfer = 在另一台裝置登入
security-keys-transfer-hint = 若要在另一台裝置使用 Vector，請改用<b>{ $button }</b>。這樣更快，而且你的金鑰不會以他人可讀的形式離開這台裝置。
security-keys-warning = 只有在要離線備份或用於其他 Nostr 應用程式時，才顯示你的金鑰。任何看到金鑰的人都能讀取你的訊息並冒充你。
security-keys-proceed = 仍要顯示金鑰
security-keys-lead = 你的金鑰就是你的帳號。任何擁有金鑰的人都能讀取你的訊息並冒充你發言。<b>請離線抄寫，且絕不要分享。</b>
security-keys-seed = 助記詞
security-keys-nsec = 私密金鑰
security-keys-copy = 複製
security-keys-reveal = 點一下顯示
security-keys-done = 完成
security-keys-moving = 要換裝置嗎？改用代碼在那邊登入
security-export-failed = 匯出失敗

## Why an encryption change or key export was refused

security-migration-running = 已有遷移正在進行
security-wait-for-change = 請等待加密變更完成
security-not-enabled = 未啟用本機加密
security-already-enabled = 加密已啟用
security-account-changed = 帳號已變更，未修改任何內容
security-export-external = 這是外部簽署器帳號。你的身分金鑰存放在簽署器應用程式中，不在這台裝置上，因此無可匯出。
security-export-account-changed = 帳號已變更，因此未匯出任何內容

## Changing how the account is encrypted

security-rekey-starting = 啟動中…
security-rekey-keep-open = 過程中請勿關閉應用程式

## The phone's fingerprint or screen lock as the only credential

security-biometric-offer-title = 要用生物辨識保護嗎？
security-biometric-offer-text = 用指紋、臉部或裝置 PIN 解鎖 Vector，不必記 Vector 的 PIN。<br><br>選擇「取消」可改為設定 PIN 或密碼。
security-use-biometrics = 使用生物辨識
security-biometric-warning-title = 繼續之前
security-biometric-warning-text = Vector 將由你裝置的螢幕鎖定保護：指紋、臉部或裝置 PIN。<br><br><b>請勿在未先停用 Vector 本機加密的情況下移除手機的螢幕鎖定</b>，否則這台裝置將無法存取加密資料，你需要重新用金鑰登入。<br><br>變更 PIN 或新增指紋一律安全。
security-biometric-rejected = 生物辨識硬體拒絕了金鑰，請再試一次
security-biometric-failed = 無法啟用生物辨識
security-switch-credential-title = 切換為 PIN 或密碼
security-switch-credential-text = 選擇之後用來解鎖 Vector 的憑證。忘記就無法復原！
security-switch-biometric-lead-pin = 輸入目前的 PIN 以切換為生物辨識解鎖。
security-switch-biometric-lead-password = 輸入目前的密碼以切換為生物辨識解鎖。
security-now-biometric = 現在使用生物辨識解鎖
security-switch-failed = 無法切換
