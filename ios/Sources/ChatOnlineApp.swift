import SwiftUI
import WebKit

@main
struct ChatOnlineRustApp: App {
    private let serverPort: UInt16

    init() {
        let assetsDir = Bundle.main.resourceURL?.appendingPathComponent("WebAssets").path ?? ""
        let apiKey = (Bundle.main.object(forInfoDictionaryKey: "FIREBASE_API_KEY") as? String ?? "")
            .trimmingCharacters(in: .whitespacesAndNewlines)
        self.serverPort = RustBridge.startServer(assetsDir: assetsDir, firebaseApiKey: apiKey)
    }

    var body: some Scene {
        WindowGroup {
            RustWebView(url: URL(string: "http://127.0.0.1:\(serverPort)/")!)
                .ignoresSafeArea()
                .background(Color(red: 0.09, green: 0.10, blue: 0.11).ignoresSafeArea())
        }
    }
}

struct RustWebView: UIViewRepresentable {
    let url: URL

    func makeCoordinator() -> Coordinator { Coordinator() }

    func makeUIView(context: Context) -> WKWebView {
        let cfg = WKWebViewConfiguration()
        cfg.allowsInlineMediaPlayback = true
        cfg.mediaTypesRequiringUserActionForPlayback = []
        cfg.websiteDataStore = .default()

        let wv = WKWebView(frame: .zero, configuration: cfg)
        wv.navigationDelegate = context.coordinator
        wv.uiDelegate = context.coordinator
        wv.scrollView.bounces = false
        wv.isOpaque = false
        wv.backgroundColor = UIColor(red: 0.09, green: 0.10, blue: 0.11, alpha: 1.0)
        wv.load(URLRequest(url: url))
        return wv
    }

    func updateUIView(_ uiView: WKWebView, context: Context) {}

    final class Coordinator: NSObject, WKNavigationDelegate, WKUIDelegate {
        func webView(_ webView: WKWebView, decidePolicyFor navigationAction: WKNavigationAction, decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
            guard let target = navigationAction.request.url else {
                decisionHandler(.allow)
                return
            }
            let str = target.absoluteString
            if str.hasPrefix("http://127.0.0.1:") || str.hasPrefix("http://localhost:") || str == "about:blank" {
                decisionHandler(.allow)
                return
            }
            if str.contains("dl.vietqr.io/pay?app=vcb") || str.hasPrefix("vcb://") || str.hasPrefix("vietcombank://") {
                if let vcb = URL(string: "vietcombank://"), UIApplication.shared.canOpenURL(vcb) {
                    UIApplication.shared.open(vcb)
                } else {
                    UIApplication.shared.open(target)
                }
                decisionHandler(.cancel)
                return
            }
            if navigationAction.navigationType == .linkActivated {
                UIApplication.shared.open(target)
                decisionHandler(.cancel)
                return
            }
            decisionHandler(.allow)
        }

        func webView(_ webView: WKWebView, createWebViewWith configuration: WKWebViewConfiguration, for navigationAction: WKNavigationAction, windowFeatures: WKWindowFeatures) -> WKWebView? {
            if let target = navigationAction.request.url {
                UIApplication.shared.open(target)
            }
            return nil
        }
    }
}
