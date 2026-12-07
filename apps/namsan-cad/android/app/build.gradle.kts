import java.util.Properties

// Upload key: android/keystore.properties (storeFile, storePassword, keyAlias, keyPassword), never committed.
val ksProps = Properties().apply {
    val f = rootProject.file("keystore.properties")
    if (f.exists()) f.inputStream().use { load(it) }
}

plugins {
    id("com.android.application")
}

android {
    namespace = "namsancad.suseona.com"
    compileSdk = 36
    buildToolsVersion = "36.0.0"
    ndkVersion = "29.0.13113456"

    defaultConfig {
        applicationId = "namsancad.suseona.com"
        minSdk = 28
        targetSdk = 36
        versionCode = 1
        versionName = "1.0.0"
        ndk { abiFilters += listOf("arm64-v8a", "x86_64") }
    }

    signingConfigs {
        create("upload") {
            if (ksProps.isNotEmpty()) {
                storeFile = rootProject.file(ksProps.getProperty("storeFile"))
                storePassword = ksProps.getProperty("storePassword")
                keyAlias = ksProps.getProperty("keyAlias")
                keyPassword = ksProps.getProperty("keyPassword")
            }
        }
    }

    buildTypes {
        release {
            // The Java side is a few small classes; this shrinks/obfuscates only that (Rust is native code).
            isMinifyEnabled = true
            isShrinkResources = true
            isDebuggable = false
            // Native symbol tables for Play's crash reports (the .so files themselves ship stripped).
            ndk { debugSymbolLevel = "SYMBOL_TABLE" }
            proguardFiles("proguard-rules.pro")
            // Without android/keystore.properties the release is signed with the debug key: good
            // enough to check the build, NOT uploadable to Google Play (see docs/RELEASE.md).
            signingConfig = if (ksProps.isNotEmpty()) signingConfigs.getByName("upload") else signingConfigs.getByName("debug")
        }
    }

    sourceSets {
        getByName("main") { jniLibs.srcDirs("src/main/jniLibs") }
    }

    packaging {
        // Extracted to the native library folder: the DWG worker executable (libdwgworker.so) can
        // only be started from there (Android refuses to execute files from the app's data folder).
        jniLibs { useLegacyPackaging = true }
    }
}
