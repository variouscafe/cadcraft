# Namsan CAD — 결정 기록

한 줄씩, 최신이 아래. 형식: `날짜 | 마일스톤 | 결정 | 이유`

- 2026-12-07 | M0 | Flutter 대신 Rust 네이티브(eframe + android-activity NativeActivity) | engine/io/render/ui-egui 가 무수정으로 aarch64-linux-android 빌드됨, GPU 캔버스(wgpu)·DWG 리더 그대로 재사용, upstream 충돌 최소
- 2026-12-07 | M0 | 앱은 `apps/namsan-cad` 새 크레이트 하나로, upstream 파일 수정은 SPEC 1절 허용 목록만 | upstream(storytold/cadcraft) 머지 비용 최소화
- 2026-12-07 | M0 | applicationId `namsancad.suseona.com` (사용자 지정) | 사용자 지시. 출시 후 변경 불가. 역도메인 관례(com.suseona.namsancad)와 다름을 알린 뒤 사용자가 그대로 확정(2026-12-07)
- 2026-12-07 | M0 | 에뮬레이터(arm64, Apple M1 Max 호스트)에서 wgpu 는 Vulkan(MoltenVK) 어댑터 선택, GL 어댑터도 존재. `SURFACE_VIEW_FORMATS` downlevel 경고는 무해 | 첫 실행 logcat 확인. 실기기 Vulkan 드라이버 문제 대비 GL 폴백은 M5 에서
- 2026-12-07 | M0 | 데스크톱 `CadApp::ui` 를 그대로 띄우면 상태바와 겹치고(엣지 투 엣지) 폰에서 쓸 수 없음 → M1 에서 모바일 셸로 교체 | `out/shots/m0-skeleton.png`
- 2026-12-07 | M0 | debug arm64 APK 85MB (폰트 미포함 상태) | M1 에서 크기 줄이기 목표 확인
- 2026-12-07 | M1 | 프레임 다리 `crates/ui-egui/src/mobile.rs::viewer_ui` (+`pub mod mobile;`) — `CadApp::ui` 의 1·2차 패스 처리·`ui_frame_begin`·`note_pass_geometry`·`with_language`·`ui_frames` 를 그대로 복제하고 `draw` 대신 body 호출. 뒤에 `opening.show`·`dialogs::show`·`run_framework_dialogs` 만 그려 열기 오류는 보이게 하고, 저장 확인/닫기 프롬프트는 그리지 않음 | 뷰어는 편집이 없어 미저장 상태가 없음. `ui_frame_begin` 의 `menus::shortcuts`(키보드 단축키)는 터치 기기에선 무해, 블루투스 키보드에서만 반응
- 2026-12-07 | M1 | upstream 추가 수정 1건: `canvas.rs` 의 `CanvasState::hide_viewport_label`(기본 false)로 데스크톱의 "+ | Top | 2D Wireframe" 라벨을 모바일에서만 숨김 (LOCAL 주석 2곳) | 그 라벨은 토글이 없어 다리만으로 못 숨김. 데스크톱 동작 불변. 명령줄·뷰큐브는 기존 `ui.show_command_line/show_viewcube`, 격자·동적입력은 `session.settings.gridmode/dynmode` 를 셸에서 끔
- 2026-12-07 | M1 | 창 인셋·로캘·다크모드는 최소 `MainActivity extends NativeActivity`(Java) 가 `nativeInsets/nativeLocale/nativeNight` 세 static native 메서드로 Rust 에 전달(원자 변수 저장, `jni` 크레이트 불필요). 매니페스트 `hasCode=true`, activity 이름 `.MainActivity`, 실행 `am start -n namsancad.suseona.com/.MainActivity` | JNI 로 Rust 가 Java 를 부르는 것보다 단순·견고(회전·다크 전환 때 리스너가 알아서 갱신). NativeActivity 는 라이브러리를 dlopen 만 하므로 클래스 로더에 등록되도록 Java 에서 `System.loadLibrary("namsan_cad")` 를 한 번 더 해야 UnsatisfiedLinkError 가 안 남. release+minify(M6) 시 이 세 메서드는 keep 규칙 필요
- 2026-12-07 | M1 | 엣지 투 엣지: Java 에서 `setDecorFitsSystemWindows(false)`(API<30 은 시스템 UI 플래그), 투명 바, 컷아웃 SHORT_EDGES; 인셋(px)은 `getInsets(systemBars|displayCutout)` → Rust 가 `pixels_per_point` 로 나눠 pt(=dp)로 사용. 상태바 아이콘 밝기는 Java 가 uiMode 로 전환(앱 테마가 시스템을 따르는 동안; M5 설정 도입 시 Rust→Java 호출 추가 필요) | 라이트 테마에서 흰 아이콘이 안 보이는 문제 방지
- 2026-12-07 | M1 | 상·하단 바는 반투명 오버레이가 아니라 캔버스를 위아래로 밀어내는 불투명 패널(상태바/내비바 영역까지 바 색으로 채움) | 화면 맞춤(zoom.extents)과 제스처 시작점이 바에 가려지지 않게. 필요하면 M4 에서 재검토
- 2026-12-07 | M1 | 앱 테마는 시스템 다크/라이트를 Java 가 알려 `ui.theme` 을 Dark/Light 로 직접 설정(`ThemePref::System` 은 winit NativeActivity 가 테마를 안 알려 기본 Dark 로 떨어짐). 언어도 Java 가 알려 `system_languages=["ko"|"en"]` 로 설정 | 에뮬레이터에서 `cmd uimode night yes/no`, `cmd locale set-app-locales ... --locales ko-KR` 로 실시간 전환 확인
- 2026-12-07 | M1 | pixels_per_point: eframe/winit 이 기기 밀도를 그대로 사용(에뮬 420dpi → 2.625). 따로 설정하지 않음; 디자인 토큰(`ui/tokens.rs`)은 pt=dp 로 정의(터치 48, 상단바 56, 툴바 64, 본문 16, 캡션 12) | 스크린샷에서 48dp 버튼이 126px 로 확인
- 2026-12-07 | M1 | 한글 글꼴: `tools/fonts-subset/build.sh` 가 craft-fonts 의 NanumGothic Regular 에서 KS X 1001(한글 2350자+기호)+ASCII+자모만 남긴 부분 집합(1.3MB, 원본 2.0MB)과 `fonts/manifest.txt` 를 `apps/namsan-cad/target-fonts/` 에 생성(fonttools 필요, 없으면 .venv 자동 생성), `android-build.sh` 가 `CRAFT_FONTS_DIR` 로 지정. 굵은 글꼴은 미포함(제목 강조는 크기로) | 부분 집합이 KS X 1001 밖의 한글(옛 한글, 희귀 음절)은 표시 못 함 — 도면 텍스트는 별도 도면 글꼴 경로를 쓰므로 UI 문자열만 영향
- 2026-12-07 | M1 | `CRAFT_I18N_DIR`(엔진 메시지 한국어)는 켜지 않음: 현재 `../craft-i18n` 체크아웃이 이 cadcraft 버전과 어긋나(`projected key "Construction Geometry" ... differs`) ui-egui 빌드가 실패. ko 카탈로그(cadcraft.tsv 48KB+common.tsv 29KB)는 크기 부담이 작음 → 체크아웃을 맞추면 켤 가치 있음 | M1 화면은 전부 strings.rs 라 영향 없음. 엔진 메시지(오류·상태)가 한국어가 되려면 M3 이후 필요
- 2026-12-07 | M1 | 화면 회전(세로↔가로) 때 `zoom_pending=true` 로 도면 재맞춤. 사용자가 이동한 뷰 보존은 M2 제스처 때 다듬기 | 회전 후 도면이 점처럼 작아지던 것 방지
- 2026-12-07 | M1 | 자리만 있는 버튼(파일 열기·레이어·배치·측정·더보기)은 "곧 제공될 기능입니다" 토스트를 띄움(성공처럼 보이지 않게, AGENTS 15) | 레이어/배치/측정은 M4, 파일 열기는 M3
- 2026-12-07 | M1 | 알려진 문제: `cargo xtask layers` 가 `namsan-cad` 를 "unknown workspace crate" 로 실패시킴(M0 부터). 고치려면 upstream `xtask/src/layers.rs` TABLE 수정이 필요해 SPEC 1절 허용 목록 밖이라 보류 | 리드 결정 필요
- 2026-12-07 | M1 | debug arm64 APK 80.35MB(.so 77.8MB, 한글 부분 집합 포함; M0 은 85MB 였음). gradle 증분 빌드를 반복하면 APK 가 158MB 로 부풀어(미정리 zip) `gradlew clean` 후 다시 빌드해야 정확한 크기가 나옴 | 크기 측정 시 주의
- 2026-12-07 | M1 검토 | 리드 결정: `xtask/src/layers.rs` TABLE 에 namsan-cad 를 Exempt 로 등록(LOCAL 주석), SPEC 1절 허용 목록에 추가. canvas.rs `hide_viewport_label` 도 허용 목록에 추가 | `cargo xtask layers` 통과(15 crates)
