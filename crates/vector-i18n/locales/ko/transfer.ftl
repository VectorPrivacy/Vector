### ko: machine-drafted, awaiting review by native speakers.

## Approving the transfer with your PIN or password

transfer-approve-title = 전송 승인
transfer-approve-pin = 이 계정을 새 기기로 보내려면 PIN을 입력하세요.
transfer-approve-password = 이 계정을 새 기기로 보내려면 비밀번호를 입력하세요.

## The card's title at each step

transfer-title-match = 숫자 확인
transfer-title-approve = 새 기기에서 로그인할까요?
transfer-title-finishing = 로그인하는 중
transfer-title-sent = 전송 완료
transfer-title-done = 준비 완료
transfer-title-stopped = 전송 중단됨
transfer-title-send = 다른 기기에서 로그인
transfer-title-receive = 다른 기기로 로그인

## Scanning the other device's code

transfer-pick-lead = 로그인되어 있는 기기에서 설정을 열고 '다른 기기에서 로그인'을 선택하세요. 그런 다음 표시되는 QR 코드를 스캔하세요.
transfer-scan = QR 코드 스캔
transfer-text-instead = 텍스트 코드 사용
transfer-scan-other-instead = 대신 다른 기기 스캔
transfer-scan-instead = 대신 스캔

## Showing a code

transfer-unnamed = 이름 없는 계정
transfer-code-lead-send = 새 기기에서 로그인을 누른 다음 '다른 기기로 로그인'을 선택하고, 이 코드를 스캔하거나 입력하세요.
transfer-code-lead-receive = 로그인되어 있는 기기에서 설정을 열고 '다른 기기에서 로그인'을 선택한 다음, 이 코드를 스캔하거나 입력하세요.
transfer-copy = 복사
transfer-code-copied = 코드를 복사했어요
transfer-expires = { $clock } 후 만료
transfer-expired = 만료됨
transfer-new-code = 새 코드 받기
transfer-type-instead = 대신 다른 기기의 코드 입력

## Typing a code

transfer-enter-lead = 다른 기기에 표시된 코드를 입력하세요. 숫자 하나와 단어 세 개로 이뤄져 있어요.
transfer-connect = 연결
transfer-connecting = 연결하는 중…
transfer-show-instead = 대신 이 기기에 코드 표시

## Matching the number

transfer-match-lead = 승인하려면 다른 기기에서 이 숫자를 입력하세요.
transfer-signing-in-as = 로그인할 계정
transfer-approve-warning = 이 계정의 모든 권한을 다른 기기에 영구적으로 넘기게 돼요. <b>지금 내 기기를 설정하는 중일 때만 계속하세요.</b> Vector는 확인, 잠금 해제, 참여를 위해 이 작업을 요구하지 않아요.
transfer-number-label = 새 기기에 표시된 숫자
transfer-approve = 승인
transfer-deny = 거부
transfer-wrong-number = { $count ->
   *[other] 새 기기에 표시된 숫자와 달라요. { $count }번 남았어요.
}

## Sending and finishing

transfer-sending = 계정을 보내는 중…
transfer-sent-unconfirmed = 계정을 보냈어요. 새 기기에서 로그인을 마무리하세요.
transfer-sent = 새 기기에서 로그인하는 중이에요. 채팅과 커뮤니티는 자동으로 동기화돼요.
transfer-done = 완료
transfer-signing-in = 로그인하는 중…
transfer-try-again = 다시 시도

## When it stops

transfer-stopped-early = 전송이 시작되기 전에 중단됐어요
transfer-ended = 전송이 끝났어요
transfer-stopped = 전송이 중단됐어요.
transfer-arrival-expired = 도착한 계정이 만료됐어요. 처음부터 다시 시작하세요.
transfer-finish-failed = 로그인을 마치지 못했어요: { $error }

## Why an account transfer was refused

transfer-not-waiting = 전송이 더 이상 승인을 기다리고 있지 않아요
transfer-signer-account = 이 계정의 키는 서명기 앱에 있어서 여기서 보낼 수 있는 것이 없어요. 다른 기기에서 서명기로 로그인하세요.
transfer-sign-in-first = 먼저 로그인하세요
transfer-account-changed = 계정이 바뀌어서 아무것도 보내지 않았어요
transfer-key-mismatch = 이 기기에 저장된 키가 계정과 달라서 아무것도 보내지 않았어요
