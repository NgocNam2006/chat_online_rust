plugins {
    id("com.android.application")
}

android {
    namespace = "com.chatonline.io"
    compileSdk = 34

    defaultConfig {
        applicationId = "com.chatonline.io"
        minSdk = 24
        targetSdk = 34
        versionCode = 2
        versionName = "2.0-rust"

        ndk {
            abiFilters += listOf("arm64-v8a", "armeabi-v7a")
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    sourceSets {
        getByName("main") {
            jniLibs.srcDirs("src/main/jniLibs")
        }
    }
}
