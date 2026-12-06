import SwiftUI

struct ReportsView: View {
    var body: some View {
        VStack {
            Text("Reports & Diagnostics").font(.subheadline.weight(.semibold))
            Text("Diagnostic bundle export with redaction preview (placeholder).")
                .foregroundStyle(.secondary)
            Button("Export Diagnostic Bundle") {}
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .navigationTitle("Reports")
    }
}
