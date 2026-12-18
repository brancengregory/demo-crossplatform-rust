// Optional native AppIntents stub. It calls the Rust core directly through the
// generated DemoFFI Swift bindings (built into DemoFFI.xcframework by
// scripts/build-ios-ffi.sh), without going through Compose.
//
// Not included in the default XcodeGen target so the base app builds without
// AppIntents/XcodeGen extra configuration. Add this file and
// build/ios/bindings/DemoFFI.swift to a target to enable it.

import AppIntents
import DemoFFI

struct HelloIntent: AppIntent {
    static let title: LocalizedStringResource = "Greet from Rust"
    static let description = IntentDescription("Reads the greeting and counter from the shared Rust core.")

    func perform() async throws -> some IntentResult & ProvidesDialog {
        let result = try greeting(name: "World")
        return .result(dialog: "\(result.message) Count: \(result.count)")
    }
}
