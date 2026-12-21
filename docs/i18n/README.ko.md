<h1 align="center"><img src="../media/workbench.svg" width="64" height="64" align="absmiddle" alt=""> Enargeia</h1>

<p align="center">
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio"><img alt="Stars" src="https://img.shields.io/github/stars/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=356be2"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/wuyangmiemiecheng-hue/enargeia-studio/total?style=flat&amp;color=168765"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=6e54cb"></a>
  <a href="../quickstart.md"><img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0969da"></a>
  <a href="../../LICENSE"><img alt="MIT core" src="https://img.shields.io/badge/core-MIT-087f72"></a>
  <a href="../licensing.md"><img alt="GPL bridge" src="https://img.shields.io/badge/bridge-GPL--3.0%2B-4d647a"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <b>한국어</b> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (BR)</a> · <a href="README.de.md">Deutsch</a></p>

<h2 align="center">Let words become visible.</h2>

<p align="center">Enargeia는 여러 AI 에이전트를 지원하는 Windows용 3D 작업 공간입니다. 참고 이미지와 자연어 지시로 편집 가능한 Blender 장면을 만들고, 오브젝트를 선택해 수정안을 검토하세요. 카메라 움직임을 조정하고 영상을 내보낼 수 있습니다.</p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><b>Windows 릴리스</b></a> · <a href="../quickstart.md">설정 가이드</a> · <a href="../architecture.md">아키텍처</a> · <a href="../benchmarks/README.md">벤치마크</a></p>

<p align="center"><a href="../media/README.md#opening"><img src="../media/intro.gif" width="820" alt="Enargeia · 시작 애니메이션"></a><br><sub>시작 애니메이션 · <a href="../media/README.md#opening">MP4</a></sub></p>

## Enargeia라는 이름의 유래

고대 그리스 수사학에서 [ἐνάργεια](https://assets.cambridge.org/97805218/44352/excerpt/9780521844352_excerpt.pdf#page=7)는 듣는 이의 눈앞에 장면이 펼쳐질 만큼 생생한 묘사를 뜻했습니다. “카메라가 아일랜드 조리대 모서리를 스치자 호두나무 수납장 문이 줄지어 보인다.” Enargeia에서는 이 문장에 참고 이미지를 더해 공간을 만들고 카메라 움직임을 직접 시험할 수 있습니다.

## 참고 이미지에서 렌더링까지

<p align="center"><a href="../media/README.md"><img src="../media/workspace-overview.png" width="940" alt="Windows에 설치한 Enargeia 1.1 화면 · Kitchen-A · Shot.01 · F060 · 31 mm"></a><br><sub>Windows에 설치한 Enargeia 1.1 화면 · Kitchen-A · Shot.01 · F060 · 31 mm</sub></p>

### 1.2 · 촬영 지시서와 참고 자료 대조하기

폴더나 ZIP 파일을 채팅창에 끌어다 놓거나 파일 탐색기에서 복사한 파일을 **Ctrl+V**로 붙여 넣으세요. **＋** 버튼으로 여러 파일을 선택할 수도 있습니다. 그룹을 펼쳐 에이전트가 읽어도 되는 항목을 확인하세요. Blender를 열기 전에도 자료에 관해 질문할 수 있습니다.

> `A/notes.txt`와 `B/notes.txt`에 적힌 초점 거리 중 어떤 것이 촬영 목록과 일치하나요? 각 파일의 상대 경로와 참고한 표의 행을 알려 주세요.

답변 아래에서 출처를 확인하세요. 미리 보기나 발췌문은 파일의 일부만 보여 줄 수 있습니다. 생소한 바이너리 형식은 시작 위치와 바이트 수를 지정해 원본 데이터를 읽을 수 있습니다. [지원 파일, 개인정보 보호 및 제한 사항](../chat-attachments.md)

### 01 · 공간의 기본 형태 잡기

먼저 Kitchen-A 샘플을 열고 Animation에서 60번째 프레임으로 이동하세요. 장면 전체와 카메라 구도를 비교할 수 있습니다. 이 단계에서는 모델을 호출할 필요가 없습니다.

프로젝트 사본이나 빈 프로젝트로 시작하세요. 참고 이미지를 첨부하고 중요한 치수의 비율을 설명하세요. 사진 한 장으로는 가려진 면의 형태를 알기 어려우므로 장면에서 크기와 깊이를 확인하세요.

모델링과 카메라 연출을 별도의 대화로 진행하세요. 기존 대화로 돌아가 이전 수정 작업을 이어갈 수 있습니다.

### 02 · 오브젝트 하나만 수정하기

키 큰 수납장의 문을 선택하고 현재 뷰를 첨부하세요. 적용하기 전에 수정 대상과 변경 범위를 확인하세요.

> 선택한 문만 올리브 그린으로 바꿔 줘. 문 사이 간격, 두께, 거칠기, 카메라 위치는 유지해 줘.

<p align="center"><a href="../media/README.md"><img src="../media/finish-comparison.gif" width="840" alt="Shot.01 · F060 · Oak → Olive　/　미리 준비한 Kitchen-A와 Kitchen-B의 같은 프레임을 렌더링해 오크색과 올리브 그린을 비교했습니다."></a><br><sub>Shot.01 · F060 · Oak → Olive　/　미리 준비한 Kitchen-A와 Kitchen-B의 같은 프레임을 렌더링해 오크색과 올리브 그린을 비교했습니다.</sub></p>

### 03 · 카메라 움직임 확인하기

카메라의 시작 및 종료 위치와 방향을 지정하거나 원하는 움직임을 말로 설명하세요. 초점 거리 슬라이더와 타임라인을 드래그하며 카메라 뷰와 장면 전체를 비교하세요. Smooth는 실시간으로 재생하고 Inspect frames는 각 프레임이 표시될 때까지 기다립니다.

카메라 연출을 요청하기 전에 오브젝트 선택을 해제하고 앞서 선택한 수납장 문을 지정하는 첨부 파일을 제거하세요.

> 새 샷을 만들고 카메라를 5초 동안 오른쪽으로 35cm 이동해 줘. 수평을 유지하고 주방 아일랜드가 프레임 안에 계속 보이게 해 줘.

<p align="center"><a href="../media/README.md"><img src="../media/lens-preview.gif" width="840" alt="Shot.01 · 24 → 50 → 24 mm　/　Blender에서 카메라를 고정한 채 초점 거리를 바꾼 예시입니다. 수납장 문의 가장자리가 화면에 들어오는 위치를 살펴보세요."></a><br><sub>Shot.01 · 24 → 50 → 24 mm　/　Blender에서 카메라를 고정한 채 초점 거리를 바꾼 예시입니다. 수납장 문의 가장자리가 화면에 들어오는 위치를 살펴보세요.</sub></p>

### 04 · 영상 내보내기

테스트 프레임을 확인하고 장면의 스냅샷을 대기열에 추가하세요. PNG 시퀀스 또는 음성 트랙이 없는 H.264 동영상(MP4 또는 MOV)으로 내보낼 수 있습니다. 이후 장면을 수정해도 대기열에 있는 스냅샷에는 영향을 주지 않습니다.

<p align="center"><img src="../media/output.gif" width="640" alt="Kitchen-A · 영상 내보내기"><br><sub>Kitchen-A　·　0.1.11 RC6H2　·　GIF 10 fps　/　H.264 24 fps　·　5 s</sub></p>

## 지원하는 에이전트

<p align="center"><a href="../agent-compatibility.md"><img src="../media/agent-clients.svg" width="460" alt="Codex · Claude Code"></a></p>

- **Codex** · [1.0.0](../agent-compatibility.md) — Windows에서 프로젝트별 대화, 선택한 오브젝트 수정, 대화 이어가기를 검증했습니다. 공식 클라이언트 사이드바의 자동 분류는 아직 확인하지 않았습니다.
- **Claude Code** — 전용 어댑터가 내장되어 있습니다. 로컬 클라이언트에 로그인하고 연결을 확인한 다음 대화 목록에서 Claude Code 세션을 만드세요. 전송 전에 사용할 계정과 과금 방식을 확인해야 합니다. 실제 기기에서 전체 작업 과정은 아직 검증되지 않았습니다.

[클라이언트별 지원 기능과 제한 사항](../agent-compatibility.md)

## 첫 샷 만들기

Windows x64에 WebView2와 Blender를 설치하세요. AI 수정 기능을 쓰려면 선택한 클라이언트에 로그인하고 MCP for Blender를 설정하세요. 영상 출력에는 libx264를 지원하는 FFmpeg와 ffprobe가 필요합니다.

1.1에서는 제목 표시줄과 창 버튼이 밝은 테마와 어두운 테마에 맞춰 바뀝니다. 설정의 Connections에서 연결 상태를 확인한 뒤 사이드바로 돌아가 화면, 재생, 저장 위치를 조정하세요. About에서 GitHub의 최신 정식 버전을 직접 확인할 수 있습니다.

![어두운 테마의 창 제어 버튼](../media/titlebar-dark.png)
![밝은 테마의 창 제어 버튼](../media/titlebar-light.png)

<p align="center"><a href="../media/README.md"><img src="../media/settings-navigation.gif" width="760" alt="Windows에 설치한 Enargeia 1.1 화면 · 연결 설정과 다른 항목 간 전환"></a><br><sub>Windows에 설치한 Enargeia 1.1 화면 · 연결 설정과 다른 항목 간 전환</sub></p>

장면은 로컬에 저장됩니다. 토론 모드를 포함해 AI 요청 시 프롬프트, 선택한 자료, 장면 정보가 해당 서비스로 전송될 수 있습니다. 첨부 파일을 확인하고 프로젝트를 백업하세요.

앱은 영어와 중국어 간체를 지원합니다. 위의 언어 링크는 이 가이드의 언어를 변경합니다.

[설정 가이드](../quickstart.md) · [Windows 릴리스](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) · [MCP for Blender](https://github.com/ahujasid/mcp-for-blender)

## 기술 구조

Tauri 2 환경에서 React 19와 TypeScript로 만든 인터페이스가 실행됩니다. Rust는 작업 대상을 확인하고 SQLite 라이브러리를 관리합니다. 연결된 Blender 프로세스가 장면을 계산하고 별도 프로세스가 대기열의 스냅샷을 렌더링합니다.

[기술 구조](../architecture.md) · [개발 노트](../field-notes.md) · [Windows 빌드](../build.md) · [데이터 처리](../data-handling.md)

## 벤치마크

### Windows 재생 측정 · 1.0.0 → 1.1.0

같은 PC의 듀얼 뷰에서 녹화를 끄면 초당 화면 변화 횟수는 1.0.0에서 23.756회, 1.1.0에서 23.733회였습니다. 화면을 녹화하면 1.1.0에서 23.200회였습니다.

![Windows 재생 측정](../benchmarks/1.1.0/dual-view.svg)

[Windows 재생 측정](../benchmarks/1.1.0/README.md) · [CSV](../benchmarks/1.1.0/summary.csv) · [P95](../benchmarks/1.1.0/frame-gaps.svg)

### 이전 측정 결과

이전 빌드 0.1.11 RC6H2를 Windows에서 RTX 3060, 960 × 540 뷰 2개, 24 fps 타임라인으로 테스트했습니다. 두 뷰에서 갱신된 프레임 쌍은 초당 23.900쌍과 23.967쌍이었으며, 여러 작업을 동시에 실행했을 때는 12.667쌍으로 떨어졌습니다. 이 수치는 R11 당시 테스트 환경과 샘플 장면에서 측정했습니다.

두 뷰를 처음 재생한 5초 동안 화면 녹화를 끄면 초당 23.4쌍, 녹화를 켜면 12.4쌍의 프레임이 갱신됐습니다. 5초짜리 샷을 처음 볼 때의 재생 품질은 30초 평균보다 이 구간에서 잘 드러납니다.

![첫 재생과 반복 재생의 첫 5초](../benchmarks/opening-window.svg)

![화면 녹화가 첫 재생과 반복 재생에 미치는 영향](../benchmarks/playback.svg)

첫 번째 듀얼 뷰 재생에서 프레임 간격의 95백분위수는 43.3ms였습니다. 화면 녹화 중에는 81.2ms, 렌더링 중에는 141.7ms로 늘어났습니다. 카메라 움직임을 확인할 때는 녹화와 백그라운드 렌더링을 중지해 보세요.

![부하에 따른 프레임 간격](../benchmarks/frame-pacing.svg)

이전 빌드의 검증 항목 109개 중 70개 통과, 27개 진행 중, 6개 재검증 대기, 2개 실패, 4개 진행 불가로 집계됐습니다. 대규모 장면 탐색과 지연이 큰 환경에서 일시 정지할 때의 동기화에 제약이 있습니다.

[벤치마크](../benchmarks/README.md) · [CSV](../benchmarks/playback.csv) · [알려진 문제](../known-issues.md)

## 기여 방법 · 보안

[기여 방법](../../CONTRIBUTING.md) · [보안](../../SECURITY.md) · [Roadmap](../roadmap.md) · [MIT](../../LICENSE) · [GPL-3.0+](../../LICENSES/GPL-3.0-or-later.txt)

자체 개발한 독립 실행 코드에는 MIT, Blender 측 Python 구성 요소에는 GPL-3.0-or-later가 적용됩니다. 타사 구성 요소에는 각각의 이용 조건이 적용됩니다. [라이선스 및 감사의 말](../licensing.md)

[五羊咩咩成](https://orcid.org/0009-0007-7914-0207)의 독립 프로젝트입니다. Blender Foundation, OpenAI 및 Anthropic과 제휴 관계가 없습니다.
