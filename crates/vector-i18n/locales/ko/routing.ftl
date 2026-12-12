### ko: machine-drafted, awaiting review by native speakers.

## Settings > Privacy > Routing

routing-standard = 표준
routing-in-use = 사용 중
routing-choose = Vector의 연결 방식을 선택하세요.
routing-missing = 이 빌드에는 { $network }이(가) 포함되어 있지 않아요.
routing-direct-note = 릴레이와 서버에 바로 연결해요.
routing-connected = 연결됨.
routing-bootstrapping-at = 부트스트랩 중 { $percent }%…
routing-bootstrapping = 부트스트랩 중…
routing-failed = 시작하지 못했어요.
routing-starting = 시작하는 중…
routing-connected-inside = I2P 안에서만 연결됨.
routing-finding-router = 라우터를 찾는 중…
routing-building-tunnels = 터널을 만드는 중…
routing-not-in-use = 사용 안 함.
routing-held-call = 네트워크를 바꾸려면 통화를 끝내세요.
routing-held-tor = Tor 연결이 끝날 때까지 기다리세요.
routing-retrying-in = { $seconds }초 후 다시 시도해요.
routing-retry-now = 지금 재시도
routing-retry = 재시도
routing-choose-title = 네트워크 선택
routing-tor-title = Tor로 트래픽 보내기
routing-direct-title = 직접 연결
routing-route-through = { $network }(으)로 트래픽 보내기
routing-spoken-connected = { $network } 연결됨.
routing-spoken-failed = { $network } 시작 실패.
routing-spoken-connecting = { $network } 연결하는 중.
routing-visit-tor = torproject.org 열기
routing-use = { $network } 사용

## Tor

routing-tor-external = 실행 중인 Tor 사용
routing-save = 저장
routing-find = 찾기
routing-port = 포트
routing-found-tor-browser = 포트 { $port }에서 Tor 브라우저를 찾았어요.
routing-found-tor = 포트 { $port }에서 Tor를 찾았어요.
routing-no-tor = Tor를 찾지 못했어요. Tor 브라우저를 열거나 tor를 시작하세요.
routing-bridges = 브리지 사용
routing-multi-circuit = 다중 회로
routing-bridges-none = 설정된 브리지가 없어요.
routing-bridges-count = { $count ->
   *[other] 브리지 { $count }개 설정됨
}
routing-obfs4-missing = obfs4 브리지를 쓰려면 obfs4proxy가 설치되어 있어야 해요. 설치되기 전에는 저장이 실패해요.
routing-bridges-hint = 한 줄에 브리지 하나씩 입력하세요. obfs4를 권장해요(DPI 우회). 비공개 브리지는 일반 IP:포트 지문 형식도 쓸 수 있어요.
routing-bridges-get = bridges.torproject.org에서 브리지를 받으세요.
routing-apply-reconnect = 적용 및 다시 연결
routing-circuit-new-tip = 새 회로 만들기
routing-circuit-new = 새로 만들기
routing-circuits = 회로
routing-circuit-active = 활성 회로
routing-circuits-external = 회로는 Tor가 만들어요. 새로 만들기를 누르면 모든 서버에 새 회로를 써요.
routing-circuits-active = { $count ->
   *[other] 활성 회로
}
routing-circuits-across = { $hosts ->
   *[other] 릴레이와 서버 { $hosts }곳에 걸쳐 있어요. 각 회로는 해당 정보에서 볼 수 있어요.
}
routing-circuit-building = 회로를 만드는 중…
routing-circuit-failed = 실패: { $error }
routing-circuit-none = 활성 회로가 없어요.
routing-hop-guard = 가드
routing-hop-middle = 중간
routing-hop-exit = 출구
routing-hop-onion = 어니언
routing-hop-rendezvous = 랑데부
routing-hop-bridge = { $position } · 브리지

## I2P

routing-connection = 연결
routing-test = 테스트
routing-router = 라우터
routing-signs-in-as = { $user } 계정으로 로그인해요.
routing-remove = 삭제
routing-sam-password = SAM 비밀번호
routing-username = 사용자 이름
routing-password = 비밀번호
routing-add-sam-password = SAM 비밀번호 추가
routing-address = 주소
routing-address-account = 내 릴레이
routing-address-shared = 다른 서버
routing-new-address = 새 주소
routing-renew = 갱신
routing-i2p-only = I2P 전용
routing-stranded = I2P에 있는 릴레이가 없어요.
routing-open-network = 열린 네트워크
routing-only-note = I2P 서버와 내가 추가한 I2P 주소만 사용해요.
routing-outproxies = 아웃프록시
routing-reset = 초기화
routing-move-up = 위로 이동
routing-move-down = 아래로 이동
routing-stale = 마지막으로 확인된 값이에요. I2P에 연결되어 있지 않아요.
routing-on = 켜짐
routing-off = 꺼짐
routing-name = 이름
routing-add-outproxy = 아웃프록시 추가
routing-outproxies-max = 아웃프록시는 최대 { $count }개까지 추가할 수 있어요.
routing-foot = SAM이 켜진 i2pd 또는 Java I2P에서 작동해요.
routing-health-untried = 시도 안 함
routing-health-resting = { $minutes }분간 쉬는 중
routing-health-failing = 실패 중
routing-health-ok = 정상
routing-health-ok-except = 정상, 포트 { $ports } 제외
routing-health-refuses = 포트 { $ports } 거부
routing-health-unreached = 아직 연결 안 됨

## The line over the chat list while the network holds traffic back.

routing-notice-router-unreachable = I2P 라우터가 응답하지 않아요.
routing-notice-sam-refused = 해당 포트는 I2P 라우터가 아니에요.
routing-notice-sam-too-old = I2P 라우터가 Vector에 비해 너무 오래됐어요.
routing-notice-sam-auth-required = I2P 라우터가 비밀번호를 요구해요.
routing-notice-sam-auth-failed = I2P 라우터가 비밀번호를 거부했어요.
routing-notice-session-failed = I2P 라우터가 세션을 열지 못했어요.
routing-notice-session-lost = I2P에 다시 연결하는 중.
routing-notice-tor-failed = Tor에 연결하지 못했어요.
routing-notice-not-starting = { $network }이(가) 시작되지 않아요.
routing-notice-unnamed-not-starting = 네트워크가 시작되지 않아요.
routing-notice-stranded = I2P 전용이 켜져 있는데 I2P에 있는 릴레이가 없어요.
routing-notice-no-outproxy = 지금 연결할 수 있는 아웃프록시가 없어요.

## Routing's popups, toasts and notes

routing-new-address-toast = 새 I2P 주소를 사용 중이에요.
routing-port-auto = 자동
routing-i2p-only-ask = I2P 전용을 켤까요?
routing-i2p-only-ask-text = I2P에 있는 릴레이가 없어요. 그래도 I2P 전용을 켤까요?
routing-i2p-only-ask-confirm = 켜기
routing-outproxy-remove-ask = 아웃프록시를 삭제할까요? ({ $name })
routing-outproxy-remove-text = Vector가 이 아웃프록시를 더 이상 사용하지 않아요.
routing-outproxies-reset-ask = 기본 제공 아웃프록시를 사용할까요?
routing-outproxies-reset-own = 직접 추가한 아웃프록시가 삭제돼요.
routing-outproxies-reset-order = 기본 순서로 돌아가요.
routing-address-copied = 주소를 복사했어요
routing-no-router = 포트 { $port }에서 응답한 I2P 라우터가 없어요.
routing-switch-i2p-ask = I2P로 전환할까요?
routing-switch-i2p-text = { $reason } 그래도 전환할까요?
routing-switch = 전환
routing-keep-realtime-ask = 미니 앱 세션을 유지할까요?
routing-keep-realtime-text = { $network } 밖에서 직접 연결돼요.
routing-keep-realtime-end = 모든 연결을 { $network }에 두려면 세션을 종료하세요.
routing-keep = 유지
routing-end = 종료
routing-bridges-add-apply = 브리지 줄을 추가한 다음 적용을 누르세요.
routing-bridges-add-save = 브리지 줄을 추가한 다음 저장을 누르세요.
routing-bridges-enabling = 브리지를 켜고 다시 연결하는 중…
routing-bridges-disabling = 브리지를 끄고 다시 연결하는 중…
routing-bridges-applying = 적용하고 다시 연결하는 중…
routing-bridges-saving = 저장하는 중…
routing-bridges-enabled = 브리지를 켰어요. Tor에 다시 연결됐어요.
routing-bridges-disabled = 브리지를 껐어요. Tor에 직접 다시 연결됐어요.
routing-bridges-on = 브리지가 켜졌어요. Tor가 브리지를 통해 연결해요.
routing-bridges-off = 브리지가 꺼졌어요. Tor가 직접 연결해요.
routing-bridges-saved = 브리지를 저장했어요. Tor가 사용해요.
routing-bridges-applied = 브리지를 적용했어요. Tor에 다시 연결됐어요.
routing-port-range = 1에서 65535 사이의 포트를 입력하세요.

## Why a network change was refused

routing-pref-not-loaded = 네트워크 설정을 아직 불러오지 못했어요.
routing-change-before-login = 네트워크는 로그인하기 전에만 여기서 바꿀 수 있어요.
routing-finish-signer = 먼저 서명기 연결을 마치거나 취소하세요.
routing-end-call = 네트워크를 바꾸려면 통화를 끝내세요.
routing-save-failed = 네트워크 선택을 저장하지 못했어요. Vector를 다시 시작할 때까지만 적용돼요.
routing-alias-needs-network = 이 주소를 확인하려면 Tor 또는 I2P를 사용하세요.
routing-alias-own-relays = Vector는 내 릴레이에 대해서만 조회해요.
routing-tor-before-login = Tor는 로그인하기 전에만 여기서 전환할 수 있어요.
routing-circuit-timeout = 회로를 만들거나 읽는 중 시간 초과 (20초)
