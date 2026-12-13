package com.chatonline.io

object RustBridge {
    init {
        System.loadLibrary("chat_online_rust")
    }

    @JvmStatic
    external fun startServer(): Int
}
