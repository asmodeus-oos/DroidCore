import SwiftUI

struct AgentView: View {
    var body: some View {
        VStack {
            Text("Companion Agent").font(.subheadline.weight(.semibold))
            Text("Pairing, status, capabilities, revoke access.")
                .foregroundStyle(.secondary)
            Button("Pair Agent") {}
            Button("Revoke Access", role: .destructive) {}
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .navigationTitle("Agent")
    }
}
