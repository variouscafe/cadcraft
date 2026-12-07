# Namsan CAD - release guide (v1.0.0)

Output files (in `apps/namsan-cad/out/`, not committed):
`namsan-cad-1.0.0.apk` (test install, both ABIs) and `namsan-cad-1.0.0.aab` (what Google Play takes).

## What the lead must provide (the agent never creates or chooses these)

### 1. The upload key

Create it once, keep the file and both passwords somewhere safe and backed up (a lost upload key
needs a Play support request to reset; the *app signing key* is held by Google when you enrol in
Play App Signing, which is the default for new apps).

```sh
keytool -genkeypair -v \
  -keystore <PATH>/namsan-cad-upload.jks \
  -storetype PKCS12 \
  -alias <KEY_ALIAS> \
  -keyalg RSA -keysize 2048 -validity 10000 \
  -dname "CN=<YOUR NAME OR COMPANY>, O=<ORGANISATION>, C=KR"
# keytool prompts for the store password and key password (choose strong ones).
```

`<PATH>`, `<KEY_ALIAS>`, the two passwords and the distinguished name are yours to choose.

### 2. `apps/namsan-cad/android/keystore.properties`

A plain properties file next to `build.gradle.kts`'s root. It is git-ignored (check with
`git status` that it does not show up) and never committed:

```properties
storeFile=<PATH>/namsan-cad-upload.jks
storePassword=<STORE_PASSWORD>
keyAlias=<KEY_ALIAS>
keyPassword=<KEY_PASSWORD>
```

`storeFile` is resolved relative to `android/` (an absolute path is fine).

Without this file the release and bundle build still work but are signed with the **debug** key:
fine for checking the build and installing on a test device, **not uploadable** to Play (Play
rejects debug-signed bundles). The v1.0.0 files produced by the agent are of that kind.

### 3. Other things only you can supply

- Play Console developer account, the app entry (`namsancad.suseona.com`), a support e-mail, a public privacy policy URL (text draft in `docs/STORE.md`).
- Content rating and Data safety questionnaires (draft answers in `docs/STORE.md`).
- Real-device checks listed at the end of this file.

## Build

```sh
# Needs: Rust + cargo-ndk, Android SDK 36 + NDK 29, JDK 17 (see tools/android-build.sh).
apps/namsan-cad/tools/android-build.sh release   # out/namsan-cad-1.0.0.apk (arm64-v8a + x86_64)
apps/namsan-cad/tools/android-build.sh bundle    # out/namsan-cad-1.0.0.aab
```

The version comes from `android/app/build.gradle.kts` (`versionName`, `versionCode`); the About
sheet shows the same `versionName`. Raise `versionCode` by one for every upload to Play.

Release type: `debuggable=false`, Java minified/resources shrunk (`proguard-rules.pro` keeps the
classes Rust calls through JNI), auto backup off, no permissions. The Rust code is built with
`--release` (thin LTO) for both ABIs by the same script.

## Checks to run on the files (all passed for the v1.0.0 files made by the agent, see DECISIONS.md)

```sh
BT=$HOME/Library/Android/sdk/build-tools/36.0.0
NDK=$HOME/Library/Android/sdk/ndk/29.0.13113456/toolchains/llvm/prebuilt/darwin-x86_64/bin
APK=apps/namsan-cad/out/namsan-cad-1.0.0.apk

$BT/zipalign -c -P 16 -v 4 $APK | tail -1            # "Verification successful" (16 KB zip alignment)
unzip -q $APK 'lib/*' -d /tmp/ns-libs                  # every .so: LOAD segments aligned to 0x4000 (16 KB)
for f in /tmp/ns-libs/lib/*/*.so; do $NDK/llvm-readelf -lW $f | grep LOAD | awk '{print $NF}' | sort -u; done
$BT/apksigner verify --print-certs $APK                # shows the signer (debug vs your upload key)
$BT/aapt2 dump badging $APK | head -3                  # version, targetSdk 36
$BT/aapt2 dump permissions $APK                        # none
```

For the bundle (`brew install bundletool`):

```sh
AAB=apps/namsan-cad/out/namsan-cad-1.0.0.aab
bundletool validate --bundle=$AAB
bundletool build-apks --bundle=$AAB --output=/tmp/ns.apks --overwrite \
  --ks=<PATH>/namsan-cad-upload.jks --ks-key-alias=<KEY_ALIAS>      # asks for the passwords
echo '{"supportedAbis":["arm64-v8a"],"supportedLocales":["ko","en"],"deviceFeatures":[],"glExtensions":[],"screenDensity":420,"sdkVersion":34}' > /tmp/spec.json
bundletool get-size total --apks=/tmp/ns.apks --device-spec=/tmp/spec.json   # download size
```

A signed release also checks: `apksigner verify --print-certs` must show your upload key's
certificate, not "Android Debug".

## Upload to Google Play

1. Play Console: create the app (name Namsan CAD, default language Korean, App, Free).
2. Set up the store listing from `docs/STORE.md`: short and full descriptions (ko and en), the 512 px icon (`icon/ic_launcher_512.png`), the feature graphic (`out/store/feature-graphic-1024x500.png`) and the phone screenshots (`out/store/phone-0*.png`).
3. App content: privacy policy URL, ads (none), app access (all available), content rating questionnaire, target audience (not children), Data safety (no data collected), government/financial/health (none).
4. Release: Testing -> Internal testing -> Create release -> accept Play App Signing -> upload the signed `namsan-cad-1.0.0.aab` -> release notes (in `docs/STORE.md`) -> roll out to internal testers.
5. Install from the internal-test link on real devices, run the checks below, then promote to Closed / Production. (New personal developer accounts must run a closed test with enough testers for the required period before Production; see the current Play Console requirements.)
6. Keep the `.aab`'s `BUNDLE-METADATA` native symbols (they are in the bundle): Play uses them to symbolise native crashes in Android vitals.

The bundle is ~168 MB because it carries two ABIs and the native symbol tables; Play's limit is
200 MB for the bundle. Users download about 38 MB (arm64 device, measured with `bundletool
get-size`). If a dependency update pushes the bundle over the limit, drop the symbol tables
(`ndk.debugSymbolLevel` in `build.gradle.kts`) or the x86_64 ABI (used by emulators and a few
tablets only).

## Real-device checks (not possible on the emulator)

- Vulkan driver failure path: the app should fall back to GL by itself (`gpu_state`), see DECISIONS.md M5b. On a device with a flaky GPU driver, check that the app starts, and that Settings -> hidden "Graphics compatibility (GL)" (tap the version line in About 7 times) works.
- The DWG worker starts from the native library folder (`libdwgworker.so`): open a DWG, then confirm in `adb logcat -s namsan` the line "DWG files are read in a child process". If it says "read inside the app", the device refused to run the worker (files over 20 MB are then refused, by design).
- Themed (monochrome) launcher icon on Android 13+ with themed icons on.
- Back gesture on Android 9-12 (key event path) and 13+ (predictive back).
- Opening files from Files / Drive / messengers (`content:` URIs of several providers), a few real-world DWG versions (R2000 to 2018) and large drawings.
- 60 fps pan/zoom on a mid-range phone; cold start time; battery after 10 minutes of use.
- A bad-memory phone: the system-killed-process restore (open a drawing, press Home, open many apps, come back: the same drawing and view return).
- Re-run the Play pre-launch report (Console, Testing) after the first upload.
