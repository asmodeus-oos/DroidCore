import SwiftUI

struct DevicesView: View {
    @StateObject private var manager = DeviceManager()
    @State private var showingPairing = false
    @State private var showingDiagnostics = false

    var body: some View {
        NavigationSplitView {
            sidebar
        } detail: {
            detail
        }
        .navigationTitle("Devices")
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Button {
                    manager.manualRefresh()
                } label: {
                    Label("Refresh", systemImage: "arrow.clockwise")
                }
                .disabled(manager.isRefreshing)
                .accessibilityLabel("Refresh device list")
            }
            ToolbarItem {
                Button {
                    showingPairing = true
                } label: {
                    Label("Pair", systemImage: "qrcode")
                }
                .accessibilityLabel("Pair a wireless device")
            }
        }
        .sheet(isPresented: $showingPairing) {
            PairingView()
        }
        .onAppear {
            if manager.devices.isEmpty { Task { await manager.refresh() } }
            manager.startAutoRefresh()
        }
        .onDisappear { manager.stopAutoRefresh() }
    }

    private var sidebar: some View {
        VStack(spacing: 0) {
            searchField
            filterPicker
            List(selection: $manager.selectedDeviceID) {
                ForEach(manager.groupedDevices, id: \.0) { group, devs in
                    Section(group) {
                        ForEach(devs) { device in
                            DeviceRow(device: device, manager: manager)
                                .tag(device.id)
                        }
                    }
                }
            }
            .listStyle(.sidebar)
            .overlay {
                if manager.filteredDevices.isEmpty {
                    emptyState
                }
            }
        }
    }

    private var searchField: some View {
        HStack {
            Image(systemName: "magnifyingglass")
                .foregroundStyle(.secondary)
            TextField("Search devices", text: $manager.searchQuery)
                .textFieldStyle(.plain)
                .accessibilityLabel("Search devices")
        }
        .padding(8)
    }

    private var filterPicker: some View {
        Picker("Filter", selection: $manager.filter) {
            ForEach(DeviceFilter.allCases, id: \.self) { f in
                Text(f.rawValue.capitalized).tag(f)
            }
        }
        .pickerStyle(.segmented)
        .padding(.horizontal, 6)
        .accessibilityLabel("Filter devices")
    }

    private var detail: some View {
        Group {
            if let device = manager.selectedDevice {
                DeviceDetailView(device: device, manager: manager)
            } else {
                VStack(spacing: 12) {
                    Image(systemName: "iphone")
                        .font(.system(size: 24))
                        .foregroundStyle(.secondary)
                    Text("Select a device")
                        .font(.subheadline.weight(.semibold))
                        .foregroundStyle(.secondary)
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
    }

    private var emptyState: some View {
        VStack(spacing: 12) {
            Image(systemName: "cable.connector.slash")
                .font(.system(size: 20))
                .foregroundStyle(.secondary)
            Text("No devices found")
                .font(.caption.weight(.semibold))
            Text("Connect a device via USB or Wi-Fi, or pair wirelessly.")
                .font(.subheadline)
                .foregroundStyle(.secondary)
                .multilineTextAlignment(.center)
            Button("Refresh") { manager.manualRefresh() }
                .buttonStyle(.borderedProminent)
        }
        .padding(6)
    }
}

struct DeviceRow: View {
    let device: Device
    @ObservedObject var manager: DeviceManager

    var body: some View {
        HStack {
            Image(systemName: device.transport.systemImage)
                .foregroundStyle(.secondary)
                .accessibilityLabel(device.transport.label)
            VStack(alignment: .leading) {
                Text(device.displayName)
                    .font(.caption.weight(.semibold))
                Text(device.serial)
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
            Spacer()
            if device.isFavorite {
                Image(systemName: "star.fill")
                    .foregroundStyle(.yellow)
                    .accessibilityLabel("Favorite")
            }
            Text(device.state.label)
                .font(.caption)
                .padding(.horizontal, 6)
                .padding(.vertical, 1)
                .background(device.state.badgeColor.opacity(0.2))
                .foregroundStyle(device.state.badgeColor)
                .clipShape(Capsule())
                .accessibilityLabel("State: \(device.state.label)")
        }
        .contentShape(Rectangle())
        .onTapGesture { manager.select(device) }
        .accessibilityElement(children: .combine)
        .accessibilityLabel("\(device.displayName), \(device.transport.label), \(device.state.label)")
    }
}
