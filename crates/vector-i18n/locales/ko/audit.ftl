### ko: machine-drafted, awaiting review by native speakers.

audit-family-all = 모든 활동
audit-family-community = 커뮤니티
audit-family-roles = 역할
audit-family-members = 멤버
audit-family-channels = 채널
audit-family-messages = 메시지
audit-family-voice = 음성

audit-someone = 누군가
audit-deleted-role = 삭제된 역할
audit-private-channel = 비공개 채널
audit-unknown-category = 카테고리
audit-permission-unknown = 권한 { $bit }

audit-community-create = { $actor } 님이 커뮤니티를 만들었어요
audit-community-update = { $actor } 님이 커뮤니티를 수정했어요
audit-roles-activate = { $actor } 님이 커뮤니티를 새 역할 체계로 전환했어요
audit-everyone-update = { $actor } 님이 { $role }의 권한을 변경했어요
audit-role-create = { $actor } 님이 역할을 만들었어요: { $role }
audit-role-update = { $actor } 님이 역할을 수정했어요: { $role }
audit-role-delete = { $actor } 님이 역할을 삭제했어요: { $role }
audit-member-role-give = { $actor } 님이 { $member } 님에게 역할을 부여했어요: { $role }
audit-member-role-take = { $actor } 님이 { $member } 님의 역할을 제거했어요: { $role }
audit-member-roles-update = { $actor } 님이 { $member } 님의 역할을 변경했어요
audit-member-ban = { $actor } 님이 { $member } 님을 밴했어요
audit-member-unban = { $actor } 님이 { $member } 님의 밴을 해제했어요
audit-banlist-update = { $actor } 님이 밴 목록을 수정했어요
audit-member-kick = { $actor } 님이 { $member } 님을 추방했어요
audit-member-timeout = { $actor } 님이 { $member } 님에게 타임아웃을 적용했어요
audit-member-timeout-until = { $actor } 님이 { $member } 님에게 타임아웃을 적용했어요 ({ $until }까지)
audit-member-timeout-remove = { $actor } 님이 { $member } 님의 타임아웃을 해제했어요
audit-nick-set-own = { $actor } 님이 자신의 닉네임을 설정했어요: { $nick }
audit-nick-set = { $actor } 님이 { $member } 님의 닉네임을 설정했어요: { $nick }
audit-nick-remove-own = { $actor } 님이 자신의 닉네임을 삭제했어요
audit-nick-remove = { $actor } 님이 { $member } 님의 닉네임을 삭제했어요
audit-channel-create = { $actor } 님이 채널을 만들었어요: { $channel }
audit-channel-create-private = { $actor } 님이 비공개 채널을 만들었어요: { $channel }
audit-channel-create-voice = { $actor } 님이 음성 채널을 만들었어요: { $channel }
audit-channel-create-private-voice = { $actor } 님이 비공개 음성 채널을 만들었어요: { $channel }
audit-channel-update = { $actor } 님이 채널을 수정했어요: { $channel }
audit-channel-delete = { $actor } 님이 채널을 삭제했어요: { $channel }
audit-category-create = { $actor } 님이 카테고리를 만들었어요: { $category }
audit-category-update = { $actor } 님이 카테고리를 수정했어요: { $category }
audit-category-delete = { $actor } 님이 카테고리를 삭제했어요: { $category }
audit-overwrite-create = { $actor } 님이 { $channel }에서 { $target }의 권한을 설정했어요
audit-overwrite-update = { $actor } 님이 { $channel }에서 { $target }의 권한을 변경했어요
audit-overwrite-delete = { $actor } 님이 { $channel }에서 { $target }의 권한 설정을 지웠어요
audit-channel-sync = { $actor } 님이 { $channel } 채널을 { $category } 카테고리와 동기화했어요
audit-channel-unsync = { $actor } 님이 { $channel } 채널의 카테고리 동기화를 해제했어요
audit-message-pin = { $actor } 님이 { $channel }에서 { $author } 님의 메시지를 고정했어요
audit-message-unpin = { $actor } 님이 { $channel }에서 { $author } 님의 메시지 고정을 해제했어요
audit-pins-update = { $actor } 님이 { $channel }의 고정 메시지를 변경했어요
audit-message-delete = { $actor } 님이 { $channel }에서 { $author } 님의 메시지를 삭제했어요
audit-invite-create = { $count ->
    [1] { $actor } 님이 초대 링크를 만들었어요
   *[other] { $actor } 님이 초대 링크 { $count }개를 만들었어요
}
audit-invite-delete = { $count ->
    [1] { $actor } 님이 초대 링크를 취소했어요
   *[other] { $actor } 님이 초대 링크 { $count }개를 취소했어요
}
audit-keys-lockdown = { $actor } 님이 커뮤니티를 긴급 잠금하고 키를 교체했어요
audit-keys-rotate = { $actor } 님이 커뮤니티 키를 교체했어요
audit-voice-mute = { $actor } 님이 { $channel }에서 { $member } 님을 음소거했어요
audit-voice-unmute = { $actor } 님이 { $channel }에서 { $member } 님의 음소거를 해제했어요
audit-voice-deafen = { $actor } 님이 { $channel }에서 { $member } 님의 헤드셋을 음소거했어요
audit-voice-undeafen = { $actor } 님이 { $channel }에서 { $member } 님의 헤드셋 음소거를 해제했어요
audit-voice-move = { $actor } 님이 { $member } 님을 { $channel } 채널로 옮겼어요
audit-voice-disconnect = { $actor } 님이 { $channel }에서 { $member } 님의 연결을 끊었어요
audit-unknown = { $actor } 님이 변경한 내용이 있어요

audit-view-chat = 텍스트
audit-view-voice = 음성
audit-view-forum = 포럼
audit-colour-none = 없음
audit-detail-rename = 이름: { $old } → { $new }
audit-detail-name = 이름: { $new }
audit-detail-description = 설명을 변경했어요
audit-detail-description-removed = 설명을 삭제했어요
audit-detail-topic = 주제: { $topic }
audit-detail-topic-removed = 주제를 삭제했어요
audit-detail-icon-added = 아이콘을 추가했어요
audit-detail-icon-removed = 아이콘을 삭제했어요
audit-detail-icon-changed = 아이콘을 변경했어요
audit-detail-banner-added = 배너를 추가했어요
audit-detail-banner-removed = 배너를 삭제했어요
audit-detail-banner-changed = 배너를 변경했어요
audit-detail-landing = 새 멤버는 { $channel }에서 시작해요
audit-detail-landing-default = 새 멤버는 기본 채널에서 시작해요
audit-detail-system-off = 입장·퇴장 메시지를 껐어요
audit-detail-system = 입장·퇴장 메시지는 { $channel }에 올라와요
audit-detail-system-default = 입장·퇴장 메시지는 기본 채널에 올라와요
audit-detail-relay-added = 릴레이를 추가했어요: { $relay }
audit-detail-relay-removed = 릴레이를 삭제했어요: { $relay }
audit-detail-voice-relay-added = 음성 릴레이를 추가했어요: { $relay }
audit-detail-voice-relay-removed = 음성 릴레이를 삭제했어요: { $relay }
audit-detail-recolour = 색상: { $old } → { $new }
audit-detail-colour = 색상: { $new }
audit-detail-permissions = 권한: { $list }
audit-detail-granted = 부여됨: { $list }
audit-detail-revoked = 제거됨: { $list }
audit-detail-allowed = 허용: { $list }
audit-detail-unallowed = 허용 해제: { $list }
audit-detail-denied = 거부: { $list }
audit-detail-undenied = 거부 해제: { $list }
audit-detail-position = 목록에서 위치를 옮겼어요
audit-detail-display = 멤버 목록에 따로 표시돼요
audit-detail-display-off = 멤버 목록에 따로 표시되지 않아요
audit-detail-mentionable = 누구나 멘션할 수 있어요
audit-detail-mentionable-off = 이제 아무나 멘션할 수 없어요
audit-detail-view = 유형: { $old } → { $new }
audit-detail-private = 비공개로 바꿨어요
audit-detail-moved = 이동한 카테고리: { $category }
audit-detail-uncategorised = 카테고리에서 뺐어요
audit-detail-role-added = 추가된 역할: { $role }
audit-detail-role-removed = 뺀 역할: { $role }
audit-detail-no-roles = 역할 없음
audit-detail-roles = 보유 역할: { $roles }
audit-detail-renick = 닉네임: { $old } → { $new }
audit-detail-nick-removed = 이전 닉네임: { $old }
audit-detail-no-bans = 밴된 사람이 없어요
audit-detail-bans = 밴한 멤버: { $members }
audit-detail-partial = 커뮤니티 키를 교체할 때 이전 기록이 정리돼서 무엇이 바뀌었는지는 알 수 없어요.

audit-just-now = 방금
audit-minutes-ago = { $count ->
   *[other] { $count }분 전
}
audit-today-at = 오늘 { $time }
audit-yesterday-at = 어제 { $time }
