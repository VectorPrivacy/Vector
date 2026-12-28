### ko: machine-drafted, awaiting review by native speakers.

## Sections

roles-section-role-list = 역할 목록
    .keys = 역할 목록 순서 등급 만들기 권한 roles role list order rank create permissions
roles-section-everyone-permissions = 권한
    .keys = 모두 전체 역할 권한 밴 추방 강퇴 관리 everyone role permissions ban kick manage
roles-section-role-display = 표시
    .keys = 역할 이름 색상 색 접근 채널 범위 role name colour color access channel scope
roles-section-role-permissions = 권한
    .keys = 역할 권한 밴 추방 강퇴 관리 role permissions ban kick manage
roles-section-role-members = 멤버
    .keys = 역할 멤버 보유자 지정 부여 role members holders assign give

## Permissions

roles-perm-manage-community = 커뮤니티 관리
    .desc = 커뮤니티 이름, 아이콘, 소개를 바꿀 수 있어요.
roles-perm-manage-channels = 채널 관리
    .desc = 채널을 만들고, 이름을 바꾸고, 삭제할 수 있어요.
roles-perm-manage-roles = 역할 관리
    .desc = 자기보다 낮은 역할을 만들고 수정하고, 멤버에게 줄 수 있어요.
roles-perm-create-invites = 초대 만들기
    .desc = 초대 링크를 만들거나 사람을 직접 초대할 수 있어요.
roles-perm-view-audit-log = 감사 로그 보기
    .desc = 운영과 관리 기록을 볼 수 있어요.
roles-perm-kick = 멤버 추방
    .desc = 자기보다 역할이 낮은 멤버를 내보낼 수 있어요. 추방된 멤버는 다시 가입할 수 있어요.
roles-perm-ban = 멤버 밴
    .desc = 자기보다 역할이 낮은 멤버를 밴할 수 있어요. 밴되면 글을 올릴 수 없고 다시 가입할 수도 없어요.
roles-perm-manage-messages = 메시지 관리
    .desc = 자기보다 역할이 낮은 멤버의 메시지를 숨길 수 있어요.
roles-perm-pin = 메시지 고정
    .desc = 모두가 볼 수 있게 채널에 메시지를 고정할 수 있어요.
roles-perm-manage-threads = 스레드 관리
    .desc = 게시글을 잠그고, 모든 게시글의 제목과 태그를 수정할 수 있어요.
roles-perm-timeout = 멤버 타임아웃
    .desc = 자기보다 역할이 낮은 멤버를 일정 시간 동안 말하지 못하게 할 수 있어요.
roles-perm-manage-nicknames = 닉네임 관리
    .desc = 자기보다 역할이 낮은 멤버의 닉네임을 바꿀 수 있어요.
roles-perm-view-channels = 채널 보기
    .desc = 채널과 채널에 올라온 글을 볼 수 있어요.
roles-perm-view-channels-locks = 꺼져 있으면 채널이 비공개가 돼요. 채널에서 허용한 역할과 멤버만 읽을 수 있어요.
roles-perm-send = 메시지 보내기
    .desc = 채널에 글을 올릴 수 있어요.
roles-perm-threads = 스레드에서 메시지 보내기
    .desc = 스레드에 답장할 수 있어요.
roles-perm-attach = 파일 첨부
    .desc = 이미지, 동영상, 파일을 공유할 수 있어요.
roles-perm-react = 반응 추가
    .desc = 메시지에 반응을 남길 수 있어요.
roles-perm-history = 메시지 기록 읽기
    .desc = 채널이 보이기 전에 올라온 글도 읽을 수 있어요.
roles-perm-connect = 연결
    .desc = 통화에 참여할 수 있어요.
roles-perm-speak = 말하기
    .desc = 통화에서 말할 수 있어요.
roles-perm-video = 영상
    .desc = 통화에서 카메라나 화면을 공유할 수 있어요.
roles-perm-priority = 우선 발언권
    .desc = 말하는 동안 다른 사람의 소리를 줄여 더 잘 들리게 해요.
roles-perm-mute = 멤버 음소거
    .desc = 통화에서 자기보다 역할이 낮은 멤버를 음소거할 수 있어요.
roles-perm-deafen = 멤버 헤드셋 음소거
    .desc = 통화에서 자기보다 역할이 낮은 멤버가 소리를 듣지 못하게 할 수 있어요.
roles-perm-move = 멤버 이동
    .desc = 자기보다 역할이 낮은 멤버를 다른 통화로 옮길 수 있어요.
roles-perm-mention-everyone = @everyone 멘션
    .desc = 모두에게 한 번에 알리고, 어떤 역할이든 멘션할 수 있어요.
roles-perm-change-nickname = 닉네임 변경
    .desc = 이 커뮤니티에서 쓸 자기 이름을 정할 수 있어요.

## Groups

roles-group-community = 커뮤니티
roles-group-moderation = 운영
roles-group-channels = 채널
roles-group-voice = 음성
roles-group-chat = 채팅

## The role list

roles-title = 역할
roles-loading = 불러오는 중…
roles-private-channel = 비공개 채널
roles-owner = 소유자
roles-none = 아직 역할이 없어요. 역할을 만들어 멤버에게 권한을 줘 보세요.
roles-unnamed = 이름 없는 역할
roles-held = { $count ->
   *[other] 멤버 { $count }명
}
roles-held-everyone = 모든 멤버
roles-upgrade-title = 새 역할 체계가 나왔어요
roles-upgrade-text = @everyone, 채널·음성 권한, 역할 삭제 기능이 생겨요. 기존 역할은 모두 그대로 옮겨지고, 비공개 채널을 볼 수 있는 사람도 바뀌지 않아요.
roles-upgrade = 전환하기
roles-create = 역할 만들기
roles-lede = 멤버는 자신이 가진 모든 역할의 권한을 받아요. 역할은 자기보다 아래에 있는 역할만 관리할 수 있어서 순서가 중요해요. 드래그해서 순서를 바꾸세요.
roles-count = 역할 { $count }/{ $max }개

## One role's pages

roles-back = 모든 역할
roles-everyone-lede = 역할이 없어도 모든 멤버가 갖는 기본 권한이에요. 역할로 권한을 더할 수는 있지만 뺄 수는 없어요.
roles-custom-colour = 직접 색상 선택
roles-preview-unnamed = 새 역할
roles-new = 새 역할
roles-read-only = 내 역할과 같거나 더 높은 역할이라 볼 수만 있고 바꿀 수는 없어요.
roles-name = 역할 이름
roles-colour = 역할 색상
roles-display-separately = 멤버를 따로 표시
    .desc = 멤버 목록에서 이 역할의 멤버를 역할 이름 아래에 모아서 보여 줘요.
roles-mentionable = 누구나 이 역할을 멘션할 수 있게 허용
    .desc = 끄면 @everyone을 멘션할 수 있는 멤버만 이 역할을 멘션해 알림을 보낼 수 있어요.
roles-access = 접근
roles-access-every-channel = 모든 채널
roles-access-only = #{ $channel } 전용
roles-access-hint = 비공개 채널 전용 역할은 그 채널을 볼 수 있는 사람을 정해요. 이 역할이 있어야 채널을 읽을 수 있고, 역할을 만든 뒤에는 바꿀 수 없어요.
roles-access-scoped = #{ $channel } 전용이에요. 이 역할이 있어야 채널을 읽을 수 있어요.
roles-access-everywhere = 모든 채널에 적용돼요.
roles-permissions-lede = 나에게 있는 권한만 켤 수 있어요.
roles-all-hold = 모든 멤버가 이미 이 역할을 갖고 있어요.
roles-no-matches = 일치하는 항목이 없어요.
roles-cancel = 취소
roles-adding = 추가하는 중…
roles-add = 추가
roles-add-count = { $count }명 추가
roles-nobody = 아직 이 역할을 가진 사람이 없어요.
roles-remove = 역할에서 빼기
roles-members = 멤버
roles-add-members = 멤버 추가
roles-delete = 역할 삭제

## Deleting a role

roles-new-name = 새 역할
roles-this-role = 이 역할
roles-delete-title = 역할 삭제
roles-delete-text = { $holders ->
    [0] { $name } 역할을 삭제할까요? 되돌릴 수 없어요.
   *[other] { $name } 역할을 삭제할까요? 이 역할을 가진 멤버 { $holders }명이 이 역할의 권한을 잃어요. 되돌릴 수 없어요.
}
roles-switch-title = 새 역할 체계로 전환
roles-switch-text = @everyone, 채널 권한, 역할 삭제 기능이 생겨요. 기존 역할은 모두 그대로 옮겨져요. 이전 버전의 Vector를 쓰는 멤버에게는 전환 전의 역할이 그대로 보이고, 업데이트하기 전까지 이후에 바뀐 내용이 보이지 않아요.
roles-switch = 전환
roles-name-required = 역할 이름을 입력하세요
roles-change-failed = 역할을 바꾸지 못했어요
roles-holders-failed = 이 역할의 멤버를 바꾸지 못했어요
