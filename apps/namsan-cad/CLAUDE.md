# Namsan CAD (apps/namsan-cad)

LOCAL 포크 추가 앱: CADCraft 위에 만든 Android 모바일 DWG/DXF 뷰어. 저장소 전체 규칙은 루트 `AGENTS.md`.

- 작업 전 반드시 읽기: `docs/SPEC.md`(구현 지시서·정본), `docs/DECISIONS.md`(결정 기록).
- 빌드/설치: `tools/android-build.sh debug --install` (ANDROID_SERIAL=emulator-5566 — AVD `cadcraft`. emulator-5554 는 다른 작업용, 건드리지 말 것)
- upstream 파일 수정은 SPEC 1절 허용 목록만, 줄마다 `// LOCAL(namsan):`.
- 파일 500줄 이하, unwrap/expect/panic 금지, 사용자 문자열은 strings.rs(ko/en).
