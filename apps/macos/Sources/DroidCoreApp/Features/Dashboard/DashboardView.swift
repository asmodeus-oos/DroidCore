import SwiftUI

struct DashboardView: View {
    var body: some View {
        VStack(spacing: DroidSpacing.lg) {
            Text("Overview")
                .font(DroidFont.title)
            Text("Device metrics will appear here.")
                .foregroundStyle(.secondary)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}
