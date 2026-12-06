import SwiftUI

struct DiagnosticsView: View {
    var body: some View {
        VStack {
            Text("Diagnostics").font(.subheadline.weight(.semibold))
            Text("Health checks, logs, connectivity.")
                .foregroundStyle(.secondary)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .navigationTitle("Diagnostics")
    }
}
