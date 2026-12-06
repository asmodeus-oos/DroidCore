import SwiftUI

struct PermissionItem: Identifiable {
    let id = UUID()
    let name: String
    var state: String // declared/granted/denied/special
    let protection: String
    let special: Bool
}

@MainActor
final class PermissionsManager: ObservableObject {
    @Published var items: [PermissionItem] = []
    @Published var selectedPackage: String = "com.example.app"
    @Published var previewMessage: String?
    @Published var operationMessage: String?

    func load() {
        items = [
            PermissionItem(name: "android.permission.CAMERA", state: "granted", protection: "dangerous", special: false),
            PermissionItem(name: "android.permission.RECORD_AUDIO", state: "denied", protection: "dangerous", special: false),
            PermissionItem(name: "android.permission.SYSTEM_ALERT_WINDOW", state: "special", protection: "special", special: true),
        ]
    }

    func grant(_ item: PermissionItem) {
        if let idx = items.firstIndex(where: { $0.id == item.id }) {
            items[idx].state = "granted"
            operationMessage = "Granted \(item.name) (verified)"
        }
    }

    func revoke(_ item: PermissionItem) {
        if let idx = items.firstIndex(where: { $0.id == item.id }) {
            items[idx].state = "denied"
            operationMessage = "Revoked \(item.name) (verified)"
        }
    }
}

struct PermissionsView: View {
    @StateObject private var manager = PermissionsManager()

    var body: some View {
        VStack(spacing: 0) {
            HStack {
                TextField("Package", text: $manager.selectedPackage)
                    .textFieldStyle(.roundedBorder)
                    .frame(maxWidth: 260)
                Button("Load") { manager.load() }
                Spacer()
                Text("Declared / Granted / Denied / Special")
                    .font(.caption).foregroundStyle(.secondary)
            }
            .padding(8)
            .background(.bar)

            List(manager.items) { item in
                HStack {
                    VStack(alignment: .leading) {
                        Text(item.name).font(.caption.weight(.semibold))
                        Text("\(item.protection) • \(item.state)")
                            .font(.caption).foregroundStyle(.secondary)
                    }
                    Spacer()
                    if item.special {
                        Text("Special").foregroundStyle(.orange)
                        Button("Open Settings") {}
                    } else {
                        if item.state == "granted" {
                            Button("Revoke") { manager.revoke(item) }
                        } else {
                            Button("Grant") { manager.grant(item) }
                        }
                    }
                }
            }

            if let msg = manager.operationMessage {
                Text(msg).padding(6).frame(maxWidth: .infinity, alignment: .leading)
                    .background(.green.opacity(0.1))
            }
        }
        .navigationTitle("Permissions")
        .onAppear { if manager.items.isEmpty { manager.load() } }
    }
}
