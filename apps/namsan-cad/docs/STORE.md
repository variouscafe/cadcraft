# Namsan CAD - Google Play listing draft (v1.0.0)

Everything here is a draft for the Play Console. Texts are meant to be pasted; check names and
claims against the final build before submitting.

## Basics

| Field | Value |
|---|---|
| App name | Namsan CAD (30 chars max; 10 used) |
| Package name | `namsancad.suseona.com` (cannot be changed after the first upload) |
| Category | Productivity (alternative: Tools) |
| Type | App, free, no ads, no in-app purchases |
| Contact | (lead: support e-mail and web page needed by Play) |
| Languages | Korean (default), English |

## Short description (80 characters max)

- ko: `DWG·DXF 도면을 휴대폰에서 바로 열고, 확대하고, 길이를 재는 뷰어` (35 chars)
- en: `View DWG and DXF drawings on your phone: zoom, layers, measure.` (62 chars)

## Full description

### Korean

Namsan CAD는 DWG와 DXF 도면을 휴대폰에서 빠르고 또렷하게 보여주는 뷰어입니다. 현장에서 받은 도면을 메신저나 메일에서 바로 열어 보세요.

주요 기능
- 파일 열기: 앱 안의 파일 선택기, 다른 앱의 "공유"/"연결 프로그램", 최근 파일, 샘플 도면
- 부드러운 보기: 한 손가락 이동, 두 손가락 확대·축소, 두 번 탭 확대, 화면 맞춤, 가로·세로 화면
- 모형/배치 전환
- 레이어: 검색, 켜기/끄기, 전체 켜기
- 객체 정보: 탭하면 종류, 레이어, 색, 길이·면적 등 확인
- 측정: 두 점 사이 거리·ΔX·ΔY·각도 (끝점·중간점·중심·교차점 스냅)
- 내보내기: 현재 화면을 PNG로, 도면을 PDF로 공유
- 어둡게/밝게 화면, 한국어/영어

개인정보
- 계정, 광고, 분석 도구가 없습니다. 권한을 요구하지 않으며, 열어 본 도면은 기기 밖으로 나가지 않습니다.

참고
- 보기 전용 앱입니다. 도면을 편집하거나 저장하지 않습니다.
- DWG는 Autodesk, Inc.의 상표입니다. Namsan CAD는 Autodesk와 관련이 없으며 보증을 받지 않았습니다.
- 매우 크거나 손상된 도면은 일부만 표시되거나 열리지 않을 수 있습니다.

### English

Namsan CAD shows DWG and DXF drawings quickly and sharply on your phone. Open a drawing you received by chat or e-mail without a computer.

Features
- Open files: the built-in picker, "Share" / "Open with" from other apps, recent files, a sample drawing
- Smooth viewing: one-finger pan, two-finger zoom, double-tap zoom, fit to screen, portrait and landscape
- Switch between Model and Layouts
- Layers: search, show/hide, show all
- Object information: tap an object for its type, layer, colour, length, area and more
- Measure: distance, delta X, delta Y and angle between two points (snaps to endpoints, midpoints, centres, intersections)
- Share: the current view as PNG, the drawing as PDF
- Dark and light appearance, Korean and English

Privacy
- No account, no ads, no analytics. The app asks for no permissions, and the drawings you open never leave your device.

Notes
- A viewer only: it does not edit or save drawings.
- DWG is a trademark of Autodesk, Inc. Namsan CAD is not affiliated with or endorsed by Autodesk.
- Very large or damaged drawings may show only in part or fail to open.

## Graphics

| Asset | File | Notes |
|---|---|---|
| App icon 512x512 | `icon/ic_launcher_512.png` | from `tools/gen-icons.sh` |
| Feature graphic 1024x500 | `out/store/feature-graphic-1024x500.png` | `tools/gen-store-graphic.py`, source `icon/feature-graphic.svg` (English text only) |
| Phone screenshots (1080x2400, portrait) | `out/store/phone-01-start.png` ... `phone-05-info.png` | see below; captured on the emulator, light app chrome over the dark drawing canvas, Korean UI |

Screenshot order and captions (Play shows them in this order):
1. `phone-01-start.png` - start screen with recent files ("Open drawings from anywhere")
2. `phone-02-drawing.png` - a plan in the viewer ("Fast, sharp viewing")
3. `phone-03-layers.png` - layers sheet ("Layers on and off")
4. `phone-04-measure.png` - measuring a distance ("Measure distances")
5. `phone-05-info.png` - object information sheet ("Tap an object for details")

Tablet screenshots (7"/10") are optional for a phone-first app; add them if Play asks for tablet
support in the form factor questions (landscape captures from a tablet AVD).

## Content rating (IARC questionnaire, draft answers)

- Category: Utility, Productivity, Communication, or Other (not a game)
- Violence, blood, fear, sexual content, profanity, drugs, gambling: No to all
- User-generated content shared between users / user interaction / chat: No
- Shares the user's location: No
- Digital purchases: No
- Expected result: Everyone / PEGI 3 / IARC 3+

## Data safety form (draft answers)

- Does the app collect or share any of the required user data types? **No**
- Is all of the user data collected by your app encrypted in transit? Not applicable (no data collected, no network use by the app)
- Do you provide a way for users to request that their data is deleted? Not applicable (no data collected)
- Notes for the reviewer: the app declares no permissions (no INTERNET). Files are opened with the system file picker or received from other apps and copied to the app's private storage (recent list); uninstalling removes them. Crash notes stay on the device.
- Ads: No. Target audience: 18+ / general (not directed at children).
- Backup: auto backup is turned off (`allowBackup=false`) so private drawings are not uploaded to a cloud backup.

## App access, ads, other declarations

- App access: all functionality available without login
- Ads: none
- Government app: no; News app: no; Financial features: none; Health: none
- Target SDK 36, 64-bit (arm64-v8a, x86_64), 16 KB page-size compatible native libraries

## Privacy policy (draft text; publish it on a public web page and put the URL in the Play Console)

> **Namsan CAD privacy policy**
> Last updated: (date of publication)
>
> Namsan CAD ("the app") is a viewer for DWG and DXF drawings published by (publisher name).
>
> **What we collect.** Nothing. The app has no account, no advertising and no analytics, and it does not request any permission, including network access. We do not receive, store or share your drawings, your files, your device identifiers or your usage.
>
> **What stays on your device.** When you open a drawing, the app keeps a private copy in its own storage so it can show it in the recent list. You can delete any entry from the list (long press), and uninstalling the app removes everything. If the app closes unexpectedly it keeps a short technical note (thread, code location, message) on the device to tell you next time; this note is never sent anywhere. Drawings you export (PNG or PDF) are passed to the app you choose in the Android share sheet; what that app does with them is governed by its own policy.
>
> **Children.** The app is not directed at children and collects no data from anyone.
>
> **Changes.** If this ever changes we will update this page and the app description.
>
> **Contact.** (support e-mail)

## Release notes (first version)

- ko: `첫 출시: DWG·DXF 보기, 레이어, 객체 정보, 거리 측정, PNG·PDF 공유.`
- en: `First release: DWG and DXF viewing, layers, object information, distance measuring, PNG and PDF sharing.`
