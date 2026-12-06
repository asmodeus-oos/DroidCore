import SwiftUI

struct AboutView: View {
    var body: some View {
        VStack(spacing: 8) {
            Text("DroidCore").font(.headline.weight(.semibold))
            Text("Native macOS Android management suite")
            Text("Version 0.1.0").foregroundStyle(.secondary)
        }
        .padding(6)
    }
}
