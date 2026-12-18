// Optional native watchOS stub. It calls the Rust core directly through the
// generated DemoFFI Swift bindings, without going through Compose.
//
// Building this target on macOS requires adding the watchOS Rust targets
// (for example aarch64-apple-watchos, arm64_32-apple-watchos and
// aarch64-apple-watchos-sim) and a watchOS slice in DemoFFI.xcframework.
// It is intentionally excluded from mobile/ios/project.yml by default.

import DemoFFI
import SwiftUI

@main
struct DemoWatchApp: App {
    var body: some Scene {
        WindowGroup {
            WatchRoot()
        }
    }
}

private struct WatchRoot: View {
    @State private var message = "Hello, Watch!"

    var body: some View {
        VStack(spacing: 8) {
            Text(message)
                .font(.headline)
            Button("Greet") {
                do {
                    message = try greeting(name: "Watch").message
                } catch {
                    message = "Rust core unavailable"
                }
            }
        }
        .padding()
    }
}
