import SwiftUI

struct NetworkPolicyItem: Identifiable {
    let id = UUID()
    let packageName: String
    var action: String
}

@MainActor
final class NetworkManager: ObservableObject {
    @Published var connectivity: String = "Connected"
    @Published var mechanism: String = "none"
    @Published var limitations: String = "No enforcement mechanism available; controls disabled."
    @Published var policies: [NetworkPolicyItem] = []
    @Published var preview: String?
    @Published var emergencyDisabled: Bool = false

    func detect() {
        // Simulated capability detection: no consent -> none
        mechanism = "none"
        limitations = "No enforcement mechanism available; controls disabled."
    }

    func addPolicy(_ pkg: String, action: String) {
        policies.append(NetworkPolicyItem(packageName: pkg, action: action))
    }

    func previewApply() {
        if mechanism == "none" {
            preview = "Cannot apply: no enforcement mechanism."
        } else {
            preview = "Will apply \(policies.count) policies via \(mechanism)."
        }
    }

    func apply() {
        previewApply()
    }

    func emergencyDisable() {
        mechanism = "none"
        emergencyDisabled = true
        limitations = "Feature disabled; connectivity recovered."
    }
}

struct NetworkView: View {
    @StateObject private var manager = NetworkManager()

    var body: some View {
        VStack(spacing: 0) {
            HStack {
                Text("Connectivity: \(manager.connectivity)")
                Spacer()
                Text("Mechanism: \(manager.mechanism)")
                Button("Detect") { manager.detect() }
                Button("Emergency Disable") { manager.emergencyDisable() }
                    .foregroundStyle(.red)
            }
            .padding(8).background(.bar)

            GroupBox("Limitations") {
                Text(manager.limitations).font(.caption)
            }
            .padding(6)

            GroupBox("Per-app policies") {
                List(manager.policies) { p in
                    HStack {
                        Text(p.packageName)
                        Spacer()
                        Text(p.action.uppercased())
                    }
                }
                HStack {
                    Button("Add Block Policy") { manager.addPolicy("com.example.app", action: "block") }
                    Button("Preview") { manager.previewApply() }
                    Button("Apply") { manager.apply() }
                }
            }
            .padding(6)

            if let preview = manager.preview {
                Text(preview).padding(6).frame(maxWidth: .infinity, alignment: .leading)
                    .background(.yellow.opacity(0.1))
            }
        }
        .navigationTitle("Network")
        .onAppear { manager.detect() }
    }
}
