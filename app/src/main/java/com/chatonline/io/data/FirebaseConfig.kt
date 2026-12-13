package com.chatonline.io.data

import android.content.Context
import com.chatonline.io.BuildConfig
import com.google.firebase.FirebaseApp
import com.google.firebase.FirebaseOptions

/**
 * Cấu hình kết nối Firebase Online cho Chat Online Rust:
 * - Project name: Chat Online Rust
 * - Project ID: chat-online-rust-747
 * - Package ID: com.chatonline.io
 */
object FirebaseConfig {
    val DEFAULT_API_KEY: String = BuildConfig.FIREBASE_API_KEY
    val DEFAULT_APP_ID: String = BuildConfig.FIREBASE_ANDROID_APP_ID
    val DEFAULT_PROJECT_ID: String = BuildConfig.FIREBASE_PROJECT_ID
    val DEFAULT_SENDER_ID: String = BuildConfig.FIREBASE_SENDER_ID

    fun ensureInitialized(context: Context): Boolean {
        if (FirebaseApp.getApps(context).isNotEmpty()) return true

        val prefs = context.getSharedPreferences("firebase_online_cfg", Context.MODE_PRIVATE)
        val savedProj = prefs.getString("project_id", "")?.trim().orEmpty()
        val apiKey = if (savedProj == DEFAULT_PROJECT_ID) {
            prefs.getString("api_key", DEFAULT_API_KEY)?.trim().orEmpty().ifEmpty { DEFAULT_API_KEY }
        } else {
            DEFAULT_API_KEY
        }
        val appId = if (savedProj == DEFAULT_PROJECT_ID) {
            prefs.getString("app_id", DEFAULT_APP_ID)?.trim().orEmpty().ifEmpty { DEFAULT_APP_ID }
        } else {
            DEFAULT_APP_ID
        }
        val projectId = DEFAULT_PROJECT_ID

        return if (apiKey.isNotEmpty() && appId.isNotEmpty() && projectId.isNotEmpty()) {
            try {
                val options = FirebaseOptions.Builder()
                    .setApiKey(apiKey)
                    .setApplicationId(appId)
                    .setProjectId(projectId)
                    .setGcmSenderId(DEFAULT_SENDER_ID)
                    .setStorageBucket("$projectId.firebasestorage.app")
                    .build()
                FirebaseApp.initializeApp(context.applicationContext, options)
                true
            } catch (_: Exception) {
                false
            }
        } else {
            false
        }
    }

    fun saveRuntimeConfig(context: Context, apiKey: String, appId: String, projectId: String): Boolean {
        val prefs = context.getSharedPreferences("firebase_online_cfg", Context.MODE_PRIVATE)
        prefs.edit()
            .putString("api_key", apiKey.trim())
            .putString("app_id", appId.trim())
            .putString("project_id", projectId.trim())
            .commit()
        return ensureInitialized(context)
    }

    fun getSavedConfig(context: Context): Triple<String, String, String> {
        val prefs = context.getSharedPreferences("firebase_online_cfg", Context.MODE_PRIVATE)
        return Triple(
            prefs.getString("api_key", DEFAULT_API_KEY).orEmpty().ifEmpty { DEFAULT_API_KEY },
            prefs.getString("app_id", DEFAULT_APP_ID).orEmpty().ifEmpty { DEFAULT_APP_ID },
            prefs.getString("project_id", DEFAULT_PROJECT_ID).orEmpty().ifEmpty { DEFAULT_PROJECT_ID }
        )
    }
}
