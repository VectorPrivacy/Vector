### ko: machine-drafted, awaiting review by native speakers.

server-notice-offline = 최근 Vector가 이 서버에 연결하지 못했어요. 서버가 다시 응답할 때까지 업로드는 다른 곳으로 보내져요.
server-notice-maxed = 이 서버의 허용량을 모두 사용했어요. 여유가 생길 때까지 업로드는 다른 곳으로 보내져요.
server-notice-no-access = 이 서버는 내 계정의 업로드를 받지 않아요.
server-notice-disabled = 사용 안 함 — 업로드가 여기로 보내지지 않아요.
server-remove = 삭제
server-add-failed = 서버를 추가하지 못했어요
server-disable = 사용 안 함
server-enable = 사용
server-latency = 지연 시간
server-upload = 업로드
server-best = 최고
server-unit-ms = ms
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
   *[other] 업로드 { $count }개
}
server-speed-of-last = { $count ->
   *[other] 최근 업로드 { $count }개의 속도
}
server-meter-of = / { $size }
server-accepts-up-to = 최대 { $size }까지의 파일을 받아요.
server-no-access = 접근 불가
server-member = 멤버
server-your-plan = 내 요금제
server-per-file = 파일당
server-storage = 저장 공간
server-files = { $count ->
   *[other] 파일 { $count }개
}
server-today = 오늘
server-resets = 00:00 UTC에 초기화
server-caps-title = 파악한 내용
server-caps-blurb = 이 서버는 받는 파일 종류를 알려 주지 않아서, Vector가 전송하면서 파악해요. 종류별로 받아 준 가장 큰 파일과 거부한 종류를 기억해요. 업로드는 가장 알맞은 서버로 자동으로 보내져요.
server-caps-loading = 불러오는 중…
server-caps-error = 기능 데이터를 불러오지 못했어요.
server-caps-none = 아직 기능 데이터가 없어요. 파일을 보내면서 Vector가 서버별 파일 형식과 크기 제한을 파악해요.
server-caps-accepts = 허용
server-caps-limited = 크기 제한
server-caps-rejects = 거부
server-cap-encrypted = 암호화
    .tip = 암호화된 채팅 데이터로 테스트함
server-cap-public = 공개
    .tip = 공개 업로드(아바타, 배너 등)로 테스트함
server-cap-max = 최대 { $size }
server-cap-rejects-from = { $size } 이상 거부

server-exists = 이미 있는 서버예요
server-not-found = 서버를 찾을 수 없어요
server-is-default = 기본 서버는 사용자 지정 서버로 추가할 수 없어요
