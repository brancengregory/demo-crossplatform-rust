// Native App Intents extension. It calls the Rust core directly through the
// generated DemoFFI.swift bindings compiled into this target and linked against
// DemoFFI.xcframework, without going through Compose.

import AppIntents

@main
struct DemoIntentsExtension: AppIntentsExtension {}

struct HelloIntent: AppIntent {
    static let title: LocalizedStringResource = "Greet from Rust"
    static let description = IntentDescription("Reads the greeting and counter from the shared Rust core.")

    func perform() async throws -> some IntentResult & ProvidesDialog {
        let result = try greeting(name: "World")
        return .result(dialog: "\(result.message) Count: \(result.count)")
    }
}

struct DemoShortcuts: AppShortcutsProvider {
    static var appShortcuts: [AppShortcut] {
        AppShortcut(
            intent: HelloIntent(),
            phrases: [
                "Greet me in \(.applicationName)",
                "Say hello with \(.applicationName)",
            ],
            shortTitle: "Greet from Rust",
            systemImageName: "hand.wave"
        )
    }
}
