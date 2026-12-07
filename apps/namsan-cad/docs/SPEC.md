# Namsan CAD — Android 모바일 CAD 뷰어 구현 지시서 (v1)

> 이 문서는 구현 에이전트가 **그대로 따라 하는 정본**이다. 여기서 정하지 않은 결정은 "상용 앱 품질"과 "upstream 충돌 최소화" 두 기준으로 판단하고, 판단 근거를 커밋 메시지와 `apps/namsan-cad/docs/DECISIONS.md` 에 한 줄씩 남긴다.

## 0. 제품 정의

| 항목 | 값 |
|---|---|
| 앱 이름 (런처·스토어) | **Namsan CAD** |
| applicationId / namespace | **`namsancad.suseona.com`** (사용자 지정, 스토어 출시 후 변경 불가 — 임의로 바꾸지 말 것) |
| 첫 출시 | Google Play, Android 9(API 28)+ , arm64-v8a + x86_64 |
| 성격 | **DWG/DXF 뷰어**. 편집 기능 없음. 휴대폰 세로 화면 우선, 가로·태블릿도 깨지지 않게 |
| 품질 목표 | 상용 앱 수준: 60fps 팬/줌, 크래시 0, 첫 실행부터 한국어/영어 자연스러움, 스토어 심사 통과 |

### 핵심 기능 (v1.0 범위)
1. 파일 열기: 앱 안 파일 선택기(SAF), 다른 앱의 "다른 앱으로 열기/공유"(DWG·DXF), 최근 파일, 샘플 도면
2. 도면 보기: 전체 화면 캔버스, 한 손가락 팬, 두 손가락 핀치 줌(+동시 팬), 더블탭 확대, 두 손가락 탭 축소, 화면 맞춤(Fit) 버튼, 관성 스크롤(fling)
3. 모형/배치(Model/Layout) 전환
4. 레이어: 목록·검색·켜기/끄기·전체 켜기
5. 객체 정보: 탭하면 객체 선택 + 하단 시트에 종류·레이어·색·길이/면적 등
6. 측정: 두 점 거리(객체 스냅: 끝점·중간점·중심·교차), 결과 배너
7. 내보내기/공유: 현재 화면 PNG, 도면 PDF → Android 공유 시트
8. 설정: 배경(어두움/밝음/시스템), 선가중치 표시, 언어(시스템/한국어/English), 오픈소스 라이선스, 앱 정보

### 범위 밖 (v1.0)
편집·저장(원본 덮어쓰기), 클라우드 로그인, 3D 궤도 보기, 광고/결제, 분석 SDK(개인정보 수집 0 유지).

---

## 1. 저장소·작업 규칙 (반드시 지킬 것)

- 저장소: `/Users/macstudio/workspace/cadcraft`. 리모트 `origin`=variouscafe/cadcraft(포크), `upstream`=storytold/cadcraft(원본).
- 작업 브랜치: **`mobile/namsan-cad`** (이미 존재). 다른 브랜치로 바꾸지 말 것. push 하지 말 것(리드가 함).
- 먼저 읽을 것: `AGENTS.md`(저장소 규칙), 이 지시서 전체, `apps/namsan-cad/docs/DECISIONS.md`, 지난 마일스톤 커밋(`git log --oneline main..HEAD`).
- **upstream 파일 수정 최소화**: 모든 코드는 `apps/namsan-cad/` 안에 둔다. 예외는 아래뿐이며 각 수정 줄에 `// LOCAL(namsan):` 주석을 단다.
  - `crates/ui-egui/src/lib.rs` 에 `pub mod mobile;` 한 줄 (M1에서 추가)
  - `xtask/src/layers.rs` TABLE 에 `("namsan-cad", Class::Exempt)` 한 줄 (리드 결정 2026-12-07, M1 후)
  - `crates/ui-egui/src/canvas.rs` 의 `hide_viewport_label` 플래그 (M1, 데스크톱 동작 불변)
  - `crates/ui-egui/src/canvas.rs` 의 `hide_origin_axes` 플래그 (M6b, 격자·원점 축선·UCS 아이콘 숨김, 데스크톱 동작 불변)
  - `crates/ui-egui/src/mobile.rs` 새 파일 (크레이트 내부 private 메서드 `ui_frame_begin` 등을 호출하기 위한 얇은 다리. 로직은 넣지 말고 앱 크레이트에서 구현)
  - 그 밖에 upstream 크레이트를 고쳐야만 하는 경우: 최소 수정 + `DECISIONS.md` 에 이유 기록.
- 코드 규칙
  - Rust edition 2024, 워크스페이스 clippy 규칙. 앱 크레이트는 `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, ...)]` 유지 — `unwrap/expect/panic` 금지.
  - `unsafe` 는 앱 크레이트에서만, JNI/NativeActivity 진입점처럼 피할 수 없는 곳에 한해 `#[allow(unsafe_code)]` + `// SAFETY:` 주석.
  - **파일 하나 500줄 이하**, 기능별 모듈. 넘으면 나눈다.
  - 플랫폼 독립 로직(제스처 인식, 문자열 표, 최근 파일 목록 직렬화, 측정 포맷팅 등)은 `#[cfg(target_os = "android")]` 밖의 순수 모듈로 두어 **맥에서 `cargo test -p namsan-cad` 로 단위 테스트**한다.
  - Java 코드는 Java 17 (Kotlin 플러그인 추가 금지), `apps/namsan-cad/android/app/src/main/java/namsancad/suseona/com/` 아래.
  - 모든 사용자 문자열은 `strings.rs` 표(ko/en)에서만 가져온다. 하드코딩 금지.
- 커밋: 마일스톤마다 의미 단위 1~3개. 메시지 형식
  ```
  LOCAL(namsan): <요약>

  <무엇/왜>

  Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
  ```
- 끝낼 때 보고: 바뀐 파일, 테스트 결과(명령과 결과 숫자), 에뮬레이터 스크린샷 경로, 남은 문제/위험. **실패를 숨기지 말 것.**

## 2. 빌드·실행·테스트 환경

- NDK `~/Library/Android/sdk/ndk/29.0.13113456`, JDK 17(`/opt/homebrew/opt/openjdk@17/...`), `cargo-ndk` 설치됨.
- 빌드: `apps/namsan-cad/tools/android-build.sh debug --install` (arm64 전용, 에뮬레이터 공용). release/bundle 은 M6.
- **에뮬레이터는 `emulator-5566`(AVD `cadcraft`)만 사용**. `export ANDROID_SERIAL=emulator-5566`. `emulator-5554` 는 다른 작업 중이니 절대 건드리지 말 것. 5566이 꺼져 있으면:
  `~/Library/Android/sdk/emulator/emulator -avd cadcraft -port 5566 -no-snapshot -no-boot-anim -gpu host &` (백그라운드) 후 `adb wait-for-device` + `getprop sys.boot_completed`==1 대기.
- 실행/관찰:
  - 실행 `adb shell am start -n namsancad.suseona.com/.MainActivity` (M3 이전엔 `android.app.NativeActivity`)
  - 로그 `adb logcat -d -s namsan:* RustStdoutStderr:* AndroidRuntime:* DEBUG:*` — 패닉/네이티브 크래시 없어야 함
  - 화면 `adb exec-out screencap -p > apps/namsan-cad/out/shots/<마일스톤>-<이름>.png` 저장 후 **Read 도구로 직접 보고** 레이아웃을 확인한다.
  - 입력 `adb shell input tap X Y`, `input swipe x1 y1 x2 y2 ms`, `input keyevent KEYCODE_BACK`. 핀치는 adb로 어렵다 → 제스처 로직은 단위 테스트로 검증 + 필요하면 `adb shell input motionevent` 불가 시 생략 가능(보고에 명시).
  - 파일 넣기: `adb push file.dwg /sdcard/Download/` 후 앱의 파일 선택기 또는 `am start -a android.intent.action.VIEW -d content://...`(M3에서 테스트 명령 확정해 DECISIONS.md에 기록)
- 테스트 도면: 저장소 샘플(`ui.sample`), `examples/` 폴더 파일, `crates/io` 테스트 픽스처 중 DWG·DXF 하나씩. 큰 도면 성능 테스트용으로 몇 MB급 DXF를 찾아 쓰거나 생성.
- 마일스톤 완료 기준(공통): `cargo clippy -p namsan-cad --target aarch64-linux-android -- -D warnings`(cargo ndk 경유), `cargo test -p namsan-cad`(맥), `cargo build -p cadcraft-ui-egui`(맥, upstream 깨짐 없음) 통과 + 에뮬레이터 스크린샷 확인 + logcat 깨끗.

## 3. 아키텍처

```
apps/namsan-cad/
  Cargo.toml            # [lib] cdylib+rlib, lib name namsan_cad
  src/lib.rs            # android_main 진입점(안드로이드 전용), 모듈 선언
  src/io_hooks.rs       # 엔진 파일 훅 → cadcraft-io (완성됨)
  src/shell.rs          # eframe::App: CadApp 소유, 화면 상태 머신(Start / Viewer)
  src/ui/               # 모바일 UI (상단바, 하단 툴바, 하단 시트들, 시작 화면, 배너, 토스트)
  src/gesture.rs        # 순수 제스처 인식기 (단위 테스트)
  src/strings.rs        # ko/en 문자열 표 (단위 테스트: 키 누락 없음)
  src/recent.rs         # 최근 파일 목록 (JSON, 단위 테스트)
  src/platform/         # 안드로이드 전용: jni 다리, 인셋, 파일 수신함, 공유, 햅틱, 로캘
  android/              # Gradle 프로젝트 (MainActivity.java extends NativeActivity)
  tools/android-build.sh
  docs/SPEC.md (이 문서), docs/DECISIONS.md, docs/STORE.md(M6)
crates/ui-egui/src/mobile.rs   # LOCAL 다리 (아래 4.1)
```

### 3.1 그리기 파이프라인
- 데스크톱 크롬(메뉴·리본·명령줄·팔레트)은 **쓰지 않는다**. `CadApp::ui()` 대신 `mobile::viewer_ui(app, ui, |app, ui| { ... })` 로 프레임 준비(폰트·테마·입력 처리)만 공유하고, 화면 구성은 모바일 UI가 직접 한다.
- 도면 영역은 `cadcraft_ui_egui::canvas::show(app, ui)` 를 그대로 써서 GPU 캔버스(`gpu.rs`)·선택 하이라이트·스냅 표시를 재사용한다.
- `canvas::show` 의 데스크톱 마우스 해석(드래그=창 선택 등)이 터치와 충돌하므로, **제스처 계층이 raw input 단계에서 터치를 가로채** 팬/줌은 직접 뷰를 바꾸고(`state_mut().set_view_quiet(View{..})`, `session.zoom_about(factor, world_pt)`), 캔버스에는 "탭 = 클릭" 한 번만 합성해 넘긴다(그 외 포인터 이벤트는 제거). 참고 코드: `crates/ui-egui/src/canvas.rs` 340–420행(팬), 387행(핀치), `Xform::to_world/screen_delta_to_world`.
- egui-winit 의 안드로이드 이벤트 형태(Touch + 합성 Pointer 이벤트 중복)는 실제 로그로 먼저 확인하고 처리한다. **같은 탭이 두 번 눌림으로 세지는 문제**(wordcraft에서 실제 발생)를 반드시 막는다.

### 3.2 명령 사용 (엔진 JSON 명령, `app.run(id, json)` 또는 `app.session.execute`)
관련 id: `zoom.extents`, `zoom.in`, `zoom.out`, `zoom.previous`, `layout.list`, `layout.set`, `layer`(목록 옵션 확인), `layoff`, `layon`, `layer.set`, `properties.describe`, `dist`, `measuregeom`, `id`, `list`, `export`, `exportpdf`, `selectall`, `units`. 각 명령의 파라미터는 `crates/engine/src/cmd/**` 의 `CommandSpec::new("<id>", ...)` 정의와 params 문서를 읽고 쓴다. 헤드리스로 미리 시험: `cargo run -p cadcraft-cli -- run --sample --script '...'`.
- 객체 정보는 `cadcraft_engine::properties::describe(drawing, &[handle], None)` 를 우선 검토.

### 3.3 안드로이드 플랫폼 다리
- `MainActivity extends android.app.NativeActivity` (Java). 역할: SAF 파일 선택기(`ACTION_OPEN_DOCUMENT`), 들어온 `ACTION_VIEW`/`ACTION_SEND` 인텐트 처리, content URI 바이트를 `cacheDir/inbox/` 로 복사, 공유 시트(`FileProvider`), 햅틱, 창 인셋(`WindowInsets`) 값 보관, 시스템 로캘, 다크 모드.
- Rust→Java: `jni` 크레이트 + `ndk-context`(winit/android-activity가 설정) 로 `MainActivity` 의 static/instance 메서드 호출. Java→Rust: Java가 큐(동기화된 static 리스트)에 넣고 Rust가 매 프레임(또는 `logic`) 폴링. 새 파일이 오면 `ctx.request_repaint()` 가 되도록 Java에서 깨울 방법이 없으면 폴링 주기를 `request_repaint_after(250ms)`(파일 대기 중에만)로.
- **엣지 투 엣지(targetSdk 35+ 강제)**: 상태바·내비게이션바·디스플레이 컷아웃 영역에 UI 버튼이 겹치면 안 된다. Java에서 `WindowInsets` 를 받아 px 값을 Rust에 넘기고, 모바일 UI가 상단/하단 여백으로 쓴다. 캔버스 자체는 전체 화면으로 그려도 됨.
- 수명 주기: 백그라운드 → 복귀 시 wgpu 서피스 재생성, 화면 회전, 다크 모드 변경에서 크래시·검은 화면 없어야 한다.
- 뒤로 가기: 열린 시트 닫기 → 측정 모드 종료 → 선택 해제 → 도면 닫고 시작 화면 → 앱 종료(시작 화면에서). `KEYCODE_BACK` 이 NativeActivity에서 egui 키 이벤트로 오는지 확인하고, 안 오면 Java `onBackPressed`/`OnBackInvokedCallback` 에서 큐로 넘긴다.

## 4. 마일스톤

각 마일스톤 = 서브에이전트 1회. **순서대로**. 끝나면 커밋하고 보고한다.

### M1 — 모바일 셸·프레임 다리·레이아웃 뼈대
1. `crates/ui-egui/src/mobile.rs` + `lib.rs` 에 `pub mod mobile;`(LOCAL 주석). 내용: `pub fn viewer_ui(app: &mut CadApp, ui: &mut egui::Ui, body: impl FnOnce(&mut CadApp, &mut egui::Ui))` — `CadApp::ui` 의 첫 패스/둘째 패스 처리, `ui_frame_begin`, `capture::note_pass_geometry`, `i18n::with_language`, `ui_frames` 증가와 동일하게 하되 `self.draw(ui)` 대신 `body` 호출. 데스크톱 전용(메뉴 단축키 등)이 무해한지 확인. 모달/대화상자(`modal`, 저장 확인 등)가 뜨는 경로는 모바일에서 막거나 렌더되게 처리 방안 기록.
2. `shell.rs`: 화면 상태 `Screen::Start | Screen::Viewer`. Viewer 레이아웃 = 상단바(뒤로/파일명/더보기), 전체 화면 캔버스, 하단 툴바(화면맞춤 · 레이어 · 배치 · 측정 · 더보기), 인셋 반영. 시트·버튼 동작은 자리만(M4).
3. 디자인 토큰: 터치 대상 최소 48dp, 본문 글자 15–16sp 상당, 아이콘+라벨, 반투명 바(캔버스 위에 떠 있음, 배경색 대비 확보), 다크/라이트 둘 다. `ctx.pixels_per_point` 가 기기 밀도(예 2.625)에 맞는지 확인하고 아니면 설정.
4. 시작 화면: 앱 로고 텍스트 "Namsan CAD", [파일 열기] [샘플 도면] 버튼, 최근 파일 자리.
5. 한글 표시: `CRAFT_FONTS_DIR` 로 **필요한 글꼴만 담은 부분 집합**(Nanum Gothic + 라틴 UI 글꼴 등)을 빌드 단계에서 만들어 지정(`crates/fonts/build.rs` 의 manifest 형식 따름, `tools/fonts-subset/` 생성 스크립트). APK 크기 목표: debug arm64 ≤ 80MB, release AAB 다운로드 ≤ 40MB. `CRAFT_I18N_DIR`(`../craft-i18n`, `cadcraft.tsv`) 로 엔진 메시지 한국어도 검토 — 크기·효과 보고.
6. 검증: 샘플 도면이 시작 화면 → [샘플] 로 열리고, 상·하단 바가 상태바/내비바와 겹치지 않는 스크린샷(세로·가로 각 1장, 다크·라이트 각 1장).

### M2 — 터치 제스처
1. `gesture.rs`(순수): 입력 = (포인터 id, 단계 Start/Move/End/Cancel, 위치, 시각). 출력 = `Pan(dx,dy)`, `Zoom{factor, focus}`, `Tap(pos)`, `DoubleTap(pos)`, `TwoFingerTap(center)`, `LongPress(pos)`, `Fling(vx,vy)`. 임계값: 탭 이동 허용 8dp, 탭 시간 ≤ 300ms, 더블탭 간격 ≤ 300ms & 거리 ≤ 24dp, 롱프레스 500ms, 핀치는 두 손가락 거리 비 + 중점 이동을 동시에(팬+줌). 손가락 수가 바뀔 때 튀지 않게 기준점 재설정.
2. 단위 테스트 ≥ 15개: 각 제스처, 경계값, 손가락 1→2→1 전환, 취소, 중복 이벤트(같은 탭 두 번 들어옴) 무시.
3. 적용: `raw_input_hook` 에서 터치 이벤트를 제스처 인식기로 보내고 결과를 뷰 변경으로 바꾼다. 더블탭=그 점 기준 2배 확대(애니메이션 150–200ms), 두 손가락 탭=0.5배, 관성 감속(마찰 상수 조절, 60fps에서 자연스럽게), 줌 한계는 `session.zoom_limits()` 준수. 탭은 M4의 선택으로 넘김.
4. 성능: 팬/줌 중 프레임 시간 로그(디버그 빌드 옵션) — 샘플과 큰 도면에서 측정치 보고. 정지 상태에선 다시 그리기 멈춤(배터리).
5. 검증: `adb shell input swipe` 로 팬 전후 스크린샷 차이, 더블탭(`input tap` 두 번 빠르게) 확대 확인.

### M3 — 파일 열기·최근 파일·인텐트
1. Gradle: `android:hasCode="true"`, `MainActivity.java`, `lib_name` 메타데이터 유지, `FileProvider`(`res/xml/file_paths.xml`).
2. 매니페스트 인텐트 필터: `ACTION_VIEW`/`ACTION_SEND` — MIME `image/vnd.dwg`, `application/acad`, `application/x-acad`, `application/dwg`, `image/x-dwg`, `application/dxf`, `image/vnd.dxf`, `image/x-dxf`, `application/octet-stream`(+ `content`/`file` 스킴, `.*\\.dwg`/`.*\\.dxf` pathPattern). 권한 요청 없이 동작(SAF만).
3. 열기: 바이트를 받아 `app.open_bytes(name, &bytes)` 또는 경로 `app.open_path` — 큰 파일에서 UI가 멈추지 않는지 확인(필요하면 백그라운드 스레드 + 진행 표시). 실패 시 사람이 읽을 수 있는 오류 시트(지원 형식, DWG 버전 안내). DWG 읽기 경고(`read_notes`)는 "일부 요소가 표시되지 않을 수 있음" 배너로.
4. 최근 파일: 앱 전용 저장소에 사본 보관(최대 20개 / 총 500MB 넘으면 오래된 것부터 삭제), 제목·크기·마지막 연 시각·썸네일(가능하면 `cadcraft_io::png` 로 256px). 시작 화면 목록, 길게 눌러 삭제.
5. 검증: adb로 DWG·DXF를 넣고 (a) 앱 내 선택기, (b) `am start -a VIEW` 인텐트 둘 다로 열기. 앱 재시작 후 최근 목록 유지.

### M4 — 뷰어 패널(레이어·배치·객체 정보·측정)
하단 시트 공통 컴포넌트: 드래그 핸들, 절반/전체 높이 스냅, 배경 탭·뒤로 가기로 닫힘, 열고 닫을 때 애니메이션, 시트가 열려도 캔버스 제스처는 시트 밖에서 동작.
1. 레이어 시트: 이름 검색, 색 견본, 켜기/끄기 스위치, 동결 표시, [모두 켜기], 개수 표시. 변경은 엔진 명령으로(되돌리기 기록 남아도 무방, 저장은 안 함).
2. 배치 시트(또는 상단 칩): Model + 각 Layout, 현재 표시. 전환 시 화면 맞춤.
3. 객체 정보: 탭 → 선택(손가락 크기 aperture ≈ 24dp를 월드 단위로 환산해 `pick_object`/`idle_click`), 선택 하이라이트, 시트에 종류·핸들·레이어·색·선종류·길이/면적/반지름/블록 이름/문자 내용 등. 빈 곳 탭 = 선택 해제. 겹친 객체는 다시 탭하면 순환(`pick_candidates`).
4. 측정 모드: 툴바 → 안내 배너 "첫 점을 탭하세요" → 두 점(스냅 표시: 끝점/중간점/중심/교차, 손가락 위치 위 오프셋 돋보기 또는 십자 표시로 가림 보정) → 거리·ΔX·ΔY·각도를 도면 단위(`units`)로 배너 표시, 복사 버튼. 다시 측정/종료.
5. 뒤로 가기 체인(3.3절) 구현 — M3 리뷰 결정으로 M4로 당김. 시트/측정/선택/도면 닫기/앱 종료 순. 앱 종료 시 NativeActivity 정리에서 멈춤(ANR) 없는지 확인.
6. 플링/트윈을 멈춘 터치는 Tap 으로 만들지 않기(M2 리뷰 결정, `touch.rs`).
7. 검증: 각 시트 스크린샷, 레이어 끄면 도면에서 사라짐, 배치 전환 확인.

### M5 — 마감 품질(공유·설정·수명주기·안정성)
> 리드 결정(M4 검토): M5 는 두 에이전트로 나눠 순서대로 진행. **M5a** = 항목 1·2·5 + 아래 추가 A. **M5b** = 항목 3·4·6·7·8 + 아래 추가 B.
> - 추가 A: 객체 정보 시트를 닫으면(뒤로/X/드래그) 선택도 함께 해제. 가로 화면에서 정보·레이어 시트는 오른쪽 사이드 패널(폭 ≈ 360dp)로.
> - 추가 B2(M5a 검토): 가로 사이드 패널 레이어 시트 머리 부분 압축(제목 행에 개수·모두 켜기, 검색 칸 40dp) — 낮은 화면에서 목록이 최소 4행 보이게. PNG 내보내기는 흰 바탕(종이) 스타일로 PDF 와 통일.
> - 추가 B: 탭 선택 후보 수 상한(예: 화면 근처 우선 2000개)으로 큰 도면 탭 지연 제한. "활동 유지 안 함" 등 시스템이 액티비티를 파괴할 때도 멈춤 없이 종료/재시작되도록 `onDestroy` 처리.
1. 더보기 메뉴: 화면 PNG 공유(현재 뷰 해상도 ×2 범위 내, `cadcraft_io::png_framed`), PDF 공유(`exportpdf` 또는 io 함수), 도면 정보(단위, 범위, 개체 수, 파일 버전), 설정, 앱 정보.
2. 설정(저장 유지): 배경 테마, 선가중치 표시, 언어, 화면 회전 잠금(선택), 오픈소스 라이선스 화면(`ATTRIBUTION.md`, `licenses/`, MIT/Apache 고지 — 스토어 앱에 필수).
3. 수명주기 매트릭스 테스트: 홈→복귀, 회전 5회, 다크모드 전환, 열린 시트 상태에서 회전, 메모리 압박(`adb shell am send-trim-memory namsancad.suseona.com RUNNING_LOW`) — 크래시·검은 화면·상태 유실 없어야 함. 결과 표를 보고에 포함.
4. 안정성: 패닉 훅으로 logcat 기록 + 다음 실행 시 "이전에 문제가 있었습니다" 안내(외부 전송 없음). 손상된 파일/0바이트/거대한 파일에서 크래시 없음.
5. 아이콘: 적응형 아이콘(전경/배경 벡터 또는 PNG mipmap 전 밀도), 단색 아이콘(Android 13 테마 아이콘), 스플래시(Android 12 SplashScreen 테마 색). 디자인: 남산타워 실루엣을 제도선 느낌(얇은 선 + 치수선 모티프)으로, 남색 배경. 생성 스크립트로 만들고 원본 SVG 보관.
6. GPU 폴백: wgpu 기본(Vulkan 우선)으로 어댑터/서피스 생성이 실패하거나 알려진 문제 드라이버면 GL(GLES3) 백엔드로 재시도(`NativeOptions.wgpu_options` 의 `WgpuSetup::CreateNew` backends, `apps/cadcraft-web/src/main.rs` 의 `?webgl` 처리 참고). 설정에 숨은 옵션 "그래픽 호환 모드(GL)" 제공. 그래도 실패하면 `set_wgpu` 없이 egui 도형 캔버스로라도 표시.
8. DWG 격리(M3 리뷰 결정): 현재 `allow_in_process()` 로 앱 프로세스 안에서 읽음. 손상/악성 DWG가 앱 전체를 죽이지 않도록 별도 프로세스(`android:process=":dwg"` 서비스 또는 nativeLibraryDir 의 실행 파일) 격리 방안을 조사·구현하고, 비용이 과하면 근거를 DECISIONS에 남긴다.
7. 성능 목표 검증·보고: 콜드 스타트 ≤ 1.5s(에뮬 기준 측정값 보고), 샘플 팬/줌 60fps, 큰 도면 열기 시간.

### M6 — 출시 준비
> 리드 결정(M5b 검토) — M6 앞부분에서 먼저 처리:
> - P1. 시스템이 프로세스를 죽인 뒤 다시 켜지면 마지막 도면(최근 목록 사본)과 뷰를 복원. 사용자가 뒤로로 닫았거나 앱 종료한 경우는 시작 화면.
> - P2. 오래 걸리는 열기에 [취소] 버튼(워커 종료), craft-dwg 타임아웃은 120초로.
> - P3. 워커를 못 띄워 in-process 로 읽는 경우는 파일 크기 상한을 20MB 로 낮추고 그 이상은 안내 후 거부.
> - P4. `apartment.dwg` 세로 화면 맞춤이 아래로 치우치는 문제 원인 조사·수정(범위 계산에 보이지 않는 개체가 끼는지 등). 사전 존재 문제라도 고칠 것.
> - P5. 흰 바탕 PNG 에서 노랑·하늘색 등 밝은 색 대비: 내보내기 때만 밝은 색을 적당히 어둡게(명도 상한) 처리 가능하면 적용, 어렵다면 기록.
1. release 빌드: `android-build.sh release|bundle`(arm64+x86_64), `isMinifyEnabled`(Java만 해당, Rust 무관) 설정, 16KB 페이지 정렬 확인(`zipalign -c -P 16`), `debuggable=false`.
2. 서명: `android/keystore.properties` 방식(저장소에 안 넣음). 업로드 키 생성은 **리드에게 비밀번호 결정 요청** — 에이전트가 임의 생성 금지. 없을 땐 debug 서명으로 빌드만 확인.
3. 버전: versionName `1.0.0`, versionCode 1. 출력 `apps/namsan-cad/out/namsan-cad-1.0.0.apk` / `.aab`.
4. `docs/STORE.md`: 앱 이름, 짧은 설명(80자), 전체 설명(ko/en), 카테고리(생산성/도구), 콘텐츠 등급 답변 초안, 데이터 보안 양식(수집 없음), 개인정보처리방침 초안 문구, 스크린샷 목록(폰 세로 4장 이상: 시작, 도면, 레이어, 측정, 객체 정보 — 1080×2400 에뮬 캡처), 그래픽 이미지 1024×500 생성.
5a. 라이선스 고지 완성(M5a 검토): cargo-about 방식으로 크레이트별 저작권 줄과 BSD/ISC/Zlib/Unicode 등 전문을 `assets/licenses.txt` 에 포함.
5. 사전 점검: `bundletool`/Play 정책 체크리스트(targetSdk 36, 권한 0개, 백업 정책, 64비트), 라이선스 호환(MIT/Apache 의존성, GPL 없음 — `cargo tree` 라이선스 확인).

## 5. 품질 체크리스트 (모든 마일스톤 보고에 해당 항목 체크)
- [ ] 패닉/ANR/네이티브 크래시 0 (logcat)
- [ ] 모든 터치 대상 ≥ 48dp, 시스템 바와 겹침 없음
- [ ] 한국어·영어 문자열 누락/잘림 없음
- [ ] 다크·라이트 둘 다 대비 충분
- [ ] upstream 파일 변경은 1절의 허용 목록뿐 (`git diff main --stat -- crates/ xtask/ Cargo.toml` 확인)
- [ ] 500줄 초과 파일 없음 (`wc -l apps/namsan-cad/src/**/*.rs`)
- [ ] clippy -D warnings, 단위 테스트 통과
