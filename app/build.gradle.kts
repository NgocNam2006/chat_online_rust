plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "com.chatonline.io"
    compileSdk = 34

    defaultConfig {
        val pkgId = (System.getenv("APP_PACKAGE_ID") ?: "").trim().ifEmpty { "com.chatonline.io" }
        applicationId = pkgId
        minSdk = 26
        targetSdk = 34
        versionCode = 11
        versionName = "3.5.3-rust"

        ndk {
            abiFilters += listOf("arm64-v8a", "armeabi-v7a")
        }

        val firebaseApiKey = (System.getenv("FIREBASE_API_KEY") ?: "")
            .trim()
            .replace("\"", "\\\"")
        val firebaseProjectId = (System.getenv("FIREBASE_PROJECT_ID") ?: "")
            .trim()
            .ifEmpty { "chat-online-rust-747" }
            .replace("\"", "\\\"")
        val firebaseAndroidAppId = (System.getenv("FIREBASE_ANDROID_APP_ID") ?: "")
            .trim()
            .ifEmpty { "1:573246024457:android:b7d395b6a25d811856c1d8" }
            .replace("\"", "\\\"")
        val firebaseSenderId = (System.getenv("FIREBASE_SENDER_ID") ?: "")
            .trim()
            .ifEmpty { "573246024457" }
            .replace("\"", "\\\"")

        buildConfigField("String", "FIREBASE_API_KEY", "\"$firebaseApiKey\"")
        buildConfigField("String", "FIREBASE_PROJECT_ID", "\"$firebaseProjectId\"")
        buildConfigField("String", "FIREBASE_ANDROID_APP_ID", "\"$firebaseAndroidAppId\"")
        buildConfigField("String", "FIREBASE_SENDER_ID", "\"$firebaseSenderId\"")

        val smtpEmail = (System.getenv("SMTP_EMAIL") ?: "Nam858307@gmail.com")
            .trim()
            .replace("\"", "\\\"")
        val smtpAppPassword = (System.getenv("SMTP_APP_PASSWORD") ?: "")
            .trim()
            .replace("\"", "\\\"")
        buildConfigField("String", "SMTP_EMAIL", "\"$smtpEmail\"")
        buildConfigField("String", "SMTP_APP_PASSWORD", "\"$smtpAppPassword\"")

        vectorDrawables {
            useSupportLibrary = true
        }
    }

    signingConfigs {
        create("release") {
            val keystorePath = (System.getenv("KEYSTORE_PATH") ?: "").trim()
            if (keystorePath.isNotEmpty()) {
                storeFile = file(keystorePath)
                storePassword = System.getenv("KEYSTORE_PASSWORD")
                keyAlias = (System.getenv("KEY_ALIAS") ?: "").trim()
                keyPassword = System.getenv("KEY_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            val keystorePath = (System.getenv("KEYSTORE_PATH") ?: "").trim()
            if (keystorePath.isNotEmpty()) {
                signingConfig = signingConfigs.getByName("release")
            }
            isMinifyEnabled = false
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
    }
    buildFeatures {
        compose = true
        buildConfig = true
    }
    composeOptions {
        kotlinCompilerExtensionVersion = "1.5.8"
    }
    sourceSets {
        getByName("main") {
            jniLibs.srcDirs("src/main/jniLibs")
        }
    }
    packaging {
        resources {
            excludes += "/META-INF/{AL2.0,LGPL2.1}"
        }
    }
}

dependencies {
    implementation("androidx.core:core-ktx:1.12.0")
    implementation("androidx.lifecycle:lifecycle-runtime-ktx:2.7.0")
    implementation("androidx.activity:activity-compose:1.8.2")
    implementation("androidx.biometric:biometric:1.1.0")
    implementation(platform("androidx.compose:compose-bom:2024.02.00"))
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.ui:ui-graphics")
    implementation("androidx.compose.ui:ui-tooling-preview")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.material:material-icons-extended")
    implementation("com.google.code.gson:gson:2.10.1")
    implementation("io.coil-kt:coil-compose:2.6.0")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.7.3")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-play-services:1.7.3")

    // Firebase Online Backend (Auth + Cloud Firestore)
    implementation(platform("com.google.firebase:firebase-bom:32.7.4"))
    implementation("com.google.firebase:firebase-auth-ktx")
    implementation("com.google.firebase:firebase-firestore-ktx")
}
