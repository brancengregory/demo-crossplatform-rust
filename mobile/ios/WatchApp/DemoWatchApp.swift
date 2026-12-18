import Foundation
import SwiftUI

@main
struct DemoWatchApp: App {
    var body: some Scene {
        WindowGroup {
            WatchRoot()
        }
    }
}

/// First-class watchOS shell that calls the Rust core directly through the
/// UniFFI-generated `DemoFFI.swift` bindings compiled into this target, without
/// going through Compose.
private struct WatchRoot: View {
    @State private var greetingMessage = "Loading..."
    @State private var count: UInt32 = 0
    @State private var failure: String?

    var body: some View {
        ScrollView {
            VStack(spacing: 8) {
                Text(greetingMessage)
                    .font(.headline)
                    .multilineTextAlignment(.center)
                Text("Count: \(count)")
                    .font(.body)
                    .foregroundStyle(.secondary)
                Button("Increment") {
                    count = increment()
                }
                .buttonStyle(.borderedProminent)
                if let failure = failure {
                    Text(failure)
                        .font(.footnote)
                        .foregroundStyle(.red)
                        .multilineTextAlignment(.center)
                }
            }
            .padding(.horizontal, 8)
        }
        .task {
            loadGreeting()
        }
    }

    private func loadGreeting() {
        do {
            let result = try greeting(name: "Watch")
            greetingMessage = result.message
            count = result.count
        } catch {
            failure = error.localizedDescription
        }
    }
}
