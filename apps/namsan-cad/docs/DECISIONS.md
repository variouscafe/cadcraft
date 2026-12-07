# Namsan CAD — 결정 기록

한 줄씩, 최신이 아래. 형식: `날짜 | 마일스톤 | 결정 | 이유`

- 2026-12-07 | M0 | Flutter 대신 Rust 네이티브(eframe + android-activity NativeActivity) | engine/io/render/ui-egui 가 무수정으로 aarch64-linux-android 빌드됨, GPU 캔버스(wgpu)·DWG 리더 그대로 재사용, upstream 충돌 최소
- 2026-12-07 | M0 | 앱은 `apps/namsan-cad` 새 크레이트 하나로, upstream 파일 수정은 SPEC 1절 허용 목록만 | upstream(storytold/cadcraft) 머지 비용 최소화
- 2026-12-07 | M0 | applicationId `namsancad.suseona.com` (사용자 지정) | 사용자 지시. 출시 후 변경 불가
- 2026-12-07 | M0 | 에뮬레이터(arm64, Apple M1 Max 호스트)에서 wgpu 는 Vulkan(MoltenVK) 어댑터 선택, GL 어댑터도 존재. `SURFACE_VIEW_FORMATS` downlevel 경고는 무해 | 첫 실행 logcat 확인. 실기기 Vulkan 드라이버 문제 대비 GL 폴백은 M5 에서
- 2026-12-07 | M0 | 데스크톱 `CadApp::ui` 를 그대로 띄우면 상태바와 겹치고(엣지 투 엣지) 폰에서 쓸 수 없음 → M1 에서 모바일 셸로 교체 | `out/shots/m0-skeleton.png`
- 2026-12-07 | M0 | debug arm64 APK 85MB (폰트 미포함 상태) | M1 에서 크기 줄이기 목표 확인
