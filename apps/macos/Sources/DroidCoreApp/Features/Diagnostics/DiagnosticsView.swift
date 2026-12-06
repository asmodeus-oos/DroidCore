import SwiftUI

struct DiagnosticsView: View {
    var body: some View {
        VStack {
            Text("Diagnostics").font(.title2.bold())
            Text("Health checks, logs, connectivity.")
                .foregroundStyle(.secondary)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .navigationTitle("Diagnostics")
    }
}
