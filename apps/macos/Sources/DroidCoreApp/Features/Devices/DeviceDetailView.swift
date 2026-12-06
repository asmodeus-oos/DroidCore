import SwiftUI

struct DeviceDetailView: View {
    let device: Device
    @ObservedObject var manager: DeviceManager
    @State private var aliasText: String = ""
    @State private var groupText: String = ""

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                header
                stateSection
                infoSection
                actionsSection
                metadataSection
            }
            .padding(6)
        }
        .navigationTitle(device.displayName)
        .onAppear {
            aliasText = device.alias ?? ""
            groupText = device.group ?? ""
        }
    }

    private var header: some View {
        HStack {
            Image(systemName: device.transport.systemImage)
                .font(.subheadline.weight(.semibold))
                .foregroundStyle(.secondary)
            VStack(alignment: .leading) {
                Text(device.displayName).font(.headline.weight(.semibold))
                Text(device.serial).font(.subheadline).foregroundStyle(.secondary)
            }
            Spacer()
            Button {
                manager.toggleFavorite(device)
            } label: {
                Image(systemName: device.isFavorite ? "star.fill" : "star")
            }
            .accessibilityLabel(device.isFavorite ? "Remove from favorites" : "Add to favorites")
        }
    }

    private var stateSection: some View {
        HStack {
            Text("State")
            Spacer()
            Text(device.state.label)
                .padding(.horizontal, 6)
                .padding(.vertical, 1)
                .background(device.state.badgeColor.opacity(0.2))
                .foregroundStyle(device.state.badgeColor)
                .clipShape(Capsule())
        }
    }

    private var infoSection: some View {
        GroupBox("Device Information") {
            VStack(alignment: .leading, spacing: 6) {
                infoRow("Manufacturer", device.manufacturer)
                infoRow("Model", device.model)
                infoRow("Transport", device.transport.label)
                if let info = device.info {
                    infoRow("Android", info.androidRelease)
                    infoRow("SDK", info.sdkLevel)
                    infoRow("Fingerprint", info.buildFingerprint)
                    infoRow("Battery", info.battery)
                }
            }
        }
    }

    private func infoRow(_ label: String, _ value: String?) -> some View {
        HStack {
            Text(label).foregroundStyle(.secondary)
            Spacer()
            Text(value ?? "—")
        }
        .accessibilityElement(children: .combine)
    }

    private var actionsSection: some View {
        GroupBox("Actions") {
            HStack {
                Button("Connect") { Task { await manager.connect(device) } }
                    .disabled(device.state == .online)
                Button("Disconnect") { Task { await manager.disconnect(device) } }
                    .disabled(device.state == .offline)
                Button("Reconnect") { Task { await manager.reconnect(device) } }
            }
            .buttonStyle(.bordered)
        }
    }

    private var metadataSection: some View {
        GroupBox("Metadata") {
            VStack(spacing: 8) {
                TextField("Alias", text: $aliasText)
                    .onSubmit { manager.setAlias(device, alias: aliasText) }
                    .accessibilityLabel("Device alias")
                TextField("Group", text: $groupText)
                    .onSubmit { manager.setGroup(device, group: groupText) }
                    .accessibilityLabel("Device group")
                HStack {
                    Button("Export Info") { exportInfo() }
                    Button("Diagnostics") { /* diagnostics */ }
                }
            }
        }
    }

    private func exportInfo() {
        let panel = NSSavePanel()
        panel.nameFieldStringValue = "\(device.serial)-info.json"
        if panel.runModal() == .OK, let url = panel.url {
            let data = try? JSONEncoder().encode(device)
            try? data?.write(to: url)
        }
    }
}
