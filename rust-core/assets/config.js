/**
 * Fallback template for Chat Online Rust (com.chatonline.io)
 * Runtime /config.js is dynamically served by the embedded Rust HTTP server (rust-core/src/server.rs)
 * with FIREBASE_API_KEY injected at compile time via GitHub Actions Secrets.
 */
window.CHAT_ONLINE_CONFIG = {
  siteDomain: "com.chatonline.io",
  appVersion: "1.0-rust",
  firebase: {
    apiKey: "INJECTED_AT_BUILD_TIME",
    authDomain: "chat-online-rust-747.firebaseapp.com",
    projectId: "chat-online-rust-747",
    storageBucket: "chat-online-rust-747.firebasestorage.app",
    messagingSenderId: "573246024457",
    appId: "1:573246024457:web:ac67a5a62b40206956c1d8"
  }
};
