// cargo-ndk puts the Rust library in src/main/jniLibs/<abi>/ before this runs: see ../README.md.
plugins {
    id("com.android.application")
}

android {
    namespace = "dev.gpui.android.example"
    compileSdk = 35

    defaultConfig {
        applicationId = "dev.gpui.android.example"
        minSdk = 26
        targetSdk = 34
        versionCode = 1
        versionName = "0.1.0"
        ndk {
            abiFilters += listOf("arm64-v8a", "x86_64")
        }
        manifestPlaceholders["nativeLibraryName"] = "android_input"
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }
}
