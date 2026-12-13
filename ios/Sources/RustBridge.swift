import Foundation

enum RustBridge {
    static func startServer(assetsDir: String, firebaseApiKey: String) -> UInt16 {
        assetsDir.withCString { dirPtr in
            firebaseApiKey.withCString { keyPtr in
                rust_start_ios_server(dirPtr, keyPtr)
            }
        }
    }
}
