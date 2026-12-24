# Navigation
nav-radio = 라디오
nav-stations = 방송국
nav-signal = 신호
nav-settings = 설정

# Player
recent-stations = 최근
your-stations = 내 방송국
your-stations-empty = 방송국의 하트를 누르면 여기에 보관됩니다.
play = 재생
stop = 정지
previous-station = 이전 방송국
next-station = 다음 방송국
favourite-add = 내 방송국에 추가
favourite-remove = 내 방송국에서 제거
volume = 음량
mute = 음소거
unmute = 음소거 해제
channel = 채널
frequency = 주파수
bitrate = 비트 전송률
format = 형식
connecting = 연결 중…
no-signal = 신호 없음
in-browser = 웹 브라우저에서 재생 중
in-browser-text = 여기에서 들으려면 재생을 누르세요.
no-station = 들을 방송국을 선택하세요
station-artwork = { $station }에서 보낸 이미지
picture-choose = 이미지 선택…
picture-remove = 이미지 제거

# Finding stations
scan-start = 방송국 찾기
scan-again = 다시 검색
scan-cancel = 취소
scan-channel = { $channel } 채널 검색 중…
scan-found = { $count ->
   *[other] 방송국 { $count }개를 찾음
}
station-count = { $count ->
   *[other] 방송국 { $count }개
}
search-stations = 방송국 검색
search-empty = 검색과 일치하는 방송국이 없습니다.
welcome-title = DABoxide에 오신 것을 환영합니다
welcome-text = RTL-SDR 수신기와 안테나를 연결하면 DABoxide가 가까운 방송국을 찾아 줍니다. 1~2분 정도 걸립니다.

# Reception
signal-good = 수신 상태 좋음
signal-good-text = 모든 신호가 깨끗하게 들어옵니다.
signal-fair = 수신 상태 보통
signal-fair-text = 짧게 끊길 수 있습니다. 안테나를 조금 옮기면 나아질 수 있습니다.
signal-poor = 수신 상태 나쁨
signal-poor-text = 안테나를 창가에 똑바로 세우고 컴퓨터와 다른 전자 기기에서 떨어뜨려 놓으세요.
signal-none = 수신 안 됨
signal-idle-text = 방송국을 재생하면 수신 상태를 볼 수 있습니다. 그런 다음 안테나를 움직이며 표시를 확인하세요.
signal-snr = 신호 대 잡음비
signal-intact = 온전히 수신된 소리
signal-level = 입력 레벨
signal-gain = 튜너 이득
signal-offset = 주파수 편차
signal-tuner = 튜너
signal-multiplex = 멀티플렉스
signal-protection = 오류 보호

# Receiver
receiver = 수신기
receiver-connected = RTL-SDR 연결됨
receiver-disconnected = 연결된 수신기 없음

# Settings
automatic = 자동
settings-general = 일반
language = 언어
appearance = 화면 모드
appearance-light = 밝게
appearance-dark = 어둡게
keep-playing = 창을 닫아도 계속 재생
online-logos = 없는 방송국 로고를 온라인에서 찾기
online-logos-text = 방송사들이 직접 운영하는 목록인 RadioDNS를 사용합니다. 나머지 기능은 인터넷 없이 작동합니다.
receiver-network = 네트워크 수신기
receiver-address = 주소
receiver-address-hint = rtl_tcp 서버의 주소(예: 192.168.1.20:1234)

# Web server
web-server = 웹 서버
web-text = 웹 브라우저에서 라디오를 듣고 조작합니다.
web-port = 포트
web-access = 접속 범위
web-access-local = 이 컴퓨터만
web-access-network = 홈 네트워크
web-password = 비밀번호
web-password-hint = 선택 사항
web-open = 웹 페이지 열기
web-running = { $address }에서 실행 중
web-port-busy = 다른 프로그램이 { $port } 포트를 사용하고 있습니다. 다른 포트를 선택하세요.
web-port-reserved = { $port } 포트에는 관리자 권한이 필요합니다. 1024~65535 중에서 선택하세요.
web-failed = 웹 서버를 시작할 수 없습니다.
web-open-warning = 비밀번호가 없으면 네트워크의 누구나 라디오를 조작할 수 있습니다.

# Web page
web-sign-in = 로그인
web-wrong-password = 비밀번호가 올바르지 않습니다.
web-on-computer = 컴퓨터에서 재생 중입니다. 여기에서 들으려면 재생을 누르세요.
web-elsewhere = 다른 브라우저에서 재생 중입니다. 함께 들으려면 재생을 누르세요.
web-disconnected = DABoxide와의 연결이 끊어졌습니다. 다시 시도하는 중…

# About
about = 정보
about-text = 컴퓨터로 듣는 디지털 라디오
about-author = 제작: { $name }
about-version = 버전 { $version }
about-licence = Mozilla Public License 2.0을 따르는 무료 오픈 소스
about-source = 소스 코드
about-report = 문제 신고
about-licences = 오픈 소스 라이선스

# Menus and tray
menu-main = 기본 메뉴
menu-about = DABoxide 정보
menu-settings = 설정…
menu-show = DABoxide 보기
menu-hide = DABoxide 가리기
menu-hide-others = 기타 가리기
menu-show-all = 모두 보기
menu-quit = DABoxide 종료
menu-edit = 편집
menu-cut = 오려두기
menu-copy = 복사
menu-paste = 붙여넣기
menu-select-all = 모두 선택
menu-playback = 재생
menu-window = 윈도우
menu-close = 닫기
menu-minimise = 최소화
background-title = DABoxide가 계속 실행 중입니다
background-menu-bar = 다시 열려면 메뉴 막대에서 아이콘을 클릭하세요.
background-taskbar = 다시 열려면 작업 표시줄 모서리에서 아이콘을 클릭하세요.
background-desktop = 앱 목록에서 다시 열 수 있습니다.

# Problems
retry = 다시 시도
problem-no-receiver = 라디오 수신기를 찾을 수 없음
problem-no-receiver-text = 이 컴퓨터에 RTL-SDR 수신기를 연결하세요. DABoxide가 알아서 계속합니다.
problem-receiver-busy = 라디오 수신기가 사용 중임
problem-receiver-busy-text = 다른 라디오 프로그램을 닫고 다시 시도하세요.
problem-permission = 라디오 수신기에 권한이 필요함
problem-permission-text = Linux에서 아직 이 수신기를 사용할 수 없습니다. DABoxide가 한 번만 설정하면 됩니다. 그런 다음 수신기를 뽑았다가 다시 연결하세요.
problem-permission-action = 접근 허용
problem-permission-failed = 접근 권한을 설정할 수 없음
problem-permission-failed-text = 대신 터미널에 다음 명령을 입력한 다음 수신기를 다시 연결하세요.
problem-driver-missing = 라디오 수신기에 드라이버가 필요함
problem-driver-missing-text = Windows에 이미 알맞은 드라이버가 있습니다. DABoxide가 이 수신기에 맞게 설정할 수 있습니다. 먼저 Windows에서 허용할지 묻습니다.
problem-driver-missing-action = 드라이버 설정
problem-unknown-tuner = 지원되지 않는 라디오 수신기
problem-unknown-tuner-text = DABoxide가 이 수신기의 튜너 칩을 인식하지 못합니다.
problem-receiver-lost = 라디오 수신기의 연결이 끊어짐
problem-receiver-lost-text = 다시 연결하세요. DABoxide가 알아서 계속합니다.
problem-network-receiver = 네트워크 수신기가 응답하지 않음
problem-network-receiver-text = 수신기가 실행 중인지, 설정의 주소가 맞는지 확인하세요.
problem-installation = DABoxide가 완전히 설치되지 않음
problem-installation-text = 라디오 수신기와 통신하는 부분이 없습니다. DABoxide를 다시 설치하세요.
problem-audio-output = 소리 출력 장치 없음
problem-audio-output-text = 스피커나 헤드폰을 연결하거나 이 컴퓨터의 소리 설정을 확인하세요.
problem-nothing-found = 방송국을 찾을 수 없음
problem-nothing-found-text = 안테나가 연결되어 있는지 확인하고 창가에 똑바로 세운 다음 다시 검색하세요.
problem-no-signal = 지금은 이 방송국을 수신할 수 없음
problem-no-signal-text = 안테나를 옮겨 보세요. 신호가 돌아오면 DABoxide가 계속합니다.

# Driver guide (Windows)
driver-failed = 드라이버를 자동으로 설정할 수 없음
driver-step-download = 웹사이트에서 Zadig을 다운로드하여 여세요.
driver-step-list = Zadig에서 ‘Options’를 선택한 다음 ‘List All Devices’를 선택하세요.
driver-step-choose = 목록에서 ‘Bulk-In, Interface (Interface 0)’를 선택하세요. ‘RTL2832U’로 표시되는 수신기도 있습니다.
driver-step-install = 오른쪽에 WinUSB가 표시되는지 확인한 다음 ‘Replace Driver’ 또는 ‘Install Driver’를 선택하세요.
driver-open = Zadig 웹사이트 열기

# Command line
cli-no-stations = 아직 방송국이 없습니다. 먼저 다음 명령으로 검색하세요: daboxide-cli scan
cli-unknown-station = ‘{ $name }’(이)라는 방송국이 없습니다.
cli-stop-hint = 중지하려면 Ctrl+C를 누르세요.
