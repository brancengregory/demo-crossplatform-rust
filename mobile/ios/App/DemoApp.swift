import Shared
import SwiftUI

@main
struct DemoApp: App {
    var body: some Scene {
        WindowGroup {
            ComposeRoot().ignoresSafeArea()
        }
    }
}

/// Thin SwiftUI host for the Compose Multiplatform `App()` exported by `MainViewController.kt`.
private struct ComposeRoot: UIViewControllerRepresentable {
    func makeUIViewController(context: Context) -> UIViewController {
        MainViewControllerKt.mainViewController()
    }

    func updateUIViewController(_ controller: UIViewController, context: Context) {}
}
