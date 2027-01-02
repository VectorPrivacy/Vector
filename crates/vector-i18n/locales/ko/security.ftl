### ko: machine-drafted, awaiting review by native speakers.

security-pin = PIN
security-password = 비밀번호
security-pin-desc = 숫자 6자리예요. 빠르고 편해요.
security-password-desc = 글자로 된 비밀번호예요. 더 안전하지만 입력하는 데 시간이 걸려요.
security-continue = 계속

security-checking-pin = PIN 확인 중…
security-checking-password = 비밀번호 확인 중…
security-incorrect-pin = PIN이 맞지 않아요. 다시 시도하세요.
security-incorrect-password = 비밀번호가 맞지 않아요. 다시 시도하세요.
security-locked-minutes = 너무 많이 틀렸어요. { $count }분 후에 다시 시도하세요.
security-locked-seconds = 너무 많이 틀렸어요. { $count }초 후에 다시 시도하세요.
security-verify-failed = 확인하지 못했어요

security-pin-rules = 6자리 PIN을 입력하세요.
security-password-rules = 비밀번호를 입력하세요 (4자 이상).
security-password-short = 너무 짧아요. 4자 이상 입력하세요.
security-create-pin = PIN 만들기
security-create-password = 비밀번호 만들기
security-confirm-pin = PIN 확인
security-confirm-password = 비밀번호 확인
security-reenter-pin = PIN을 다시 입력하세요.
security-reenter-password = 비밀번호를 다시 입력하세요.
security-mismatch-pin = PIN이 서로 달라요. 다시 시도하세요.
security-mismatch-password = 비밀번호가 서로 달라요. 다시 시도하세요.

security-enable-title = 암호화 설정
security-enable-text = 이 기기의 데이터를 무엇으로 보호할지 선택하세요. 잊어버리면 복구할 방법이 없어요!
security-enabling = 암호화 켜는 중
security-enabled = 암호화가 켜졌어요
security-enable-failed = 암호화하지 못했어요
security-enable-failed-text = 암호화를 켜지 못했어요: { $error }

security-disable-title = 암호화를 끌까요?
security-disable-text = 이 기기에 있는 모든 데이터의 암호화가 풀리고 PIN 보호도 사라져요.<br><br><b>메시지와 키가 암호화되지 않은 상태로 저장돼요.</b><br><br>혼자 쓰는 기기라면 앱이 더 빨리 켜지지만, 기기를 잃어버리거나 도난당했을 때는 위험할 수 있어요.
security-disable-enter-pin = PIN 입력
security-disable-enter-password = 비밀번호 입력
security-disable-lead-pin = 로컬 암호화를 끄려면 PIN을 입력하세요.
security-disable-lead-password = 로컬 암호화를 끄려면 비밀번호를 입력하세요.
security-disabling = 암호화 끄는 중
security-disabled = 암호화가 꺼졌어요
security-disable-failed = 암호화를 풀지 못했어요
security-disable-failed-text = 암호화를 끄지 못했어요: { $error }

security-current-pin = 현재 PIN 입력
security-current-password = 현재 비밀번호 입력
security-current-lead-pin = 계속하려면 현재 PIN을 입력하세요.
security-current-lead-password = 계속하려면 현재 비밀번호를 입력하세요.
security-change-pin = PIN 변경
security-change-password = 비밀번호 변경
security-change-text = 새 잠금 방식을 고르고 PIN이나 비밀번호를 정하세요.
security-changing = PIN 또는 비밀번호 변경 중
security-changed = 잠금 해제 방법을 바꿨어요
security-change-failed = 새 키로 바꾸지 못했어요
security-change-failed-text = PIN 또는 비밀번호를 바꾸지 못했어요: { $error }

security-preparing = 준비 중…
security-phase-decrypting = 메시지 암호화 푸는 중… { $done } / { $total }
security-phase-encrypting = 메시지 암호화 중… { $done } / { $total }
security-phase-rekeying = 메시지를 다시 암호화하는 중… { $done } / { $total }
security-phase-finalizing = 마무리 중…
security-dont-close = 끝날 때까지 앱을 닫지 마세요

security-keys-ask = 개인 키를 볼까요?
security-keys-title = 내 키
security-keys-enter = 개인 키 보기
security-keys-lead-pin = 키를 보려면 PIN을 입력하세요.
security-keys-lead-password = 키를 보려면 비밀번호를 입력하세요.
security-keys-transfer = 다른 기기에서 로그인
security-keys-transfer-hint = 다른 기기에서 Vector를 쓰려는 거라면 <b>{ $button }</b> 기능을 이용하세요. 더 빠르고, 키는 다른 사람이 읽을 수 없게 암호화된 채로만 전송돼요.
security-keys-warning = 키는 오프라인에 백업하거나 다른 Nostr 앱에서 쓸 때만 확인하세요. 키를 본 사람은 누구나 내 메시지를 읽고 나인 척할 수 있어요.
security-keys-proceed = 그래도 키 보기
security-keys-lead = 키가 곧 내 계정이에요. 키를 가진 사람은 누구나 내 메시지를 읽고 나인 척 말할 수 있어요. <b>종이에 적어 안전한 곳에 두고, 절대 공유하지 마세요.</b>
security-keys-seed = 복구 구문
security-keys-nsec = 개인 키
security-keys-copy = 복사
security-keys-reveal = 탭해서 보기
security-keys-done = 완료
security-keys-moving = 기기를 바꾸시나요? 새 기기에서 코드로 로그인하세요
security-export-failed = 내보내지 못했어요

security-migration-running = 이미 데이터를 옮기는 중이에요
security-wait-for-change = 암호화 변경이 끝날 때까지 기다려 주세요
security-not-enabled = 로컬 암호화가 켜져 있지 않아요
security-already-enabled = 암호화가 이미 켜져 있어요
security-account-changed = 계정이 바뀌어서 아무것도 변경하지 않았어요
security-export-external = 서명 앱으로 로그인한 계정이에요. 키가 이 기기가 아니라 서명 앱에 있어서 여기서 내보낼 것이 없어요.
security-export-account-changed = 계정이 바뀌어서 아무것도 내보내지 않았어요

security-rekey-starting = 시작 중…
security-rekey-keep-open = 끝날 때까지 앱을 닫지 마세요

security-biometric-offer-title = 생체 인증으로 보호할까요?
security-biometric-offer-text = 지문, 얼굴 또는 기기 PIN으로 Vector의 잠금을 푸세요. Vector PIN을 따로 외울 필요가 없어요.<br><br>PIN이나 비밀번호를 쓰고 싶다면 취소를 누르세요.
security-use-biometrics = 생체 인증 사용
security-biometric-warning-title = 계속하기 전에
security-biometric-warning-text = Vector가 기기의 화면 잠금(지문, 얼굴 또는 기기 PIN)으로 보호돼요.<br><br><b>휴대폰의 화면 잠금을 없애려면 반드시 Vector에서 로컬 암호화를 먼저 끄세요.</b> 그러지 않으면 이 기기에서 암호화된 데이터를 열 수 없게 되어 키로 다시 로그인해야 해요.<br><br>기기 PIN을 바꾸거나 지문을 추가하는 건 언제든 괜찮아요.
security-biometric-rejected = 기기의 생체 인증에서 키를 받아 주지 않았어요. 다시 시도하세요
security-biometric-failed = 생체 인증을 켜지 못했어요
security-switch-credential-title = PIN이나 비밀번호로 바꾸기
security-switch-credential-text = 앞으로 Vector의 잠금을 풀 방법을 선택하세요. 잊어버리면 복구할 방법이 없어요!
security-switch-biometric-lead-pin = 생체 인증으로 바꾸려면 현재 PIN을 입력하세요.
security-switch-biometric-lead-password = 생체 인증으로 바꾸려면 현재 비밀번호를 입력하세요.
security-now-biometric = 이제 생체 인증으로 잠금을 풀어요
security-switch-failed = 바꾸지 못했어요
