import SwiftUI
import Combine

enum DeviceFilter: String, CaseIterable {
    case all, favorites, usb, wifi, unauthorized, offline
}

@MainActor
final class DeviceManager: ObservableObject {
    @Published var devices: [Device] = []
    @Published var searchQuery: String = ""
    @Published var filter: DeviceFilter = .all
    @Published var selectedDeviceID: UUID?
    @Published var isRefreshing: Bool = false
    @Published var errorMessage: String?
    @Published var appTotal: Int = 0
    @Published var appUser: Int = 0
    @Published var appSystem: Int = 0
    @Published var screenshotData: Data?
    @Published var autoRefreshEnabled: Bool = true
    @Published var autoRefreshInterval: TimeInterval = 5

    private var refreshTimer: Timer?

    var selectedDevice: Device? {
        devices.first { $0.id == selectedDeviceID }
    }

    var filteredDevices: [Device] {
        let q = searchQuery.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        return devices.filter { d in
            switch filter {
            case .all: break
            case .favorites: guard d.isFavorite else { return false }
            case .usb: guard d.transport == .usb else { return false }
            case .wifi: guard d.transport == .wifi else { return false }
            case .unauthorized: guard d.state == .unauthorized else { return false }
            case .offline: guard d.state == .offline else { return false }
            }
            if q.isEmpty { return true }
            let haystack = [d.serial, d.alias ?? "", d.model ?? "", d.manufacturer ?? ""]
                .joined(separator: " ").lowercased()
            return haystack.contains(q)
        }
    }

    var groupedDevices: [(String, [Device])] {
        let groups = Dictionary(grouping: filteredDevices) { $0.group ?? "Ungrouped" }
        return groups.sorted { $0.key < $1.key }
    }

    func refresh() async {
        await MainActor.run { isRefreshing = true; errorMessage = nil }
        let result = await Task.detached(priority: .userInitiated) { ADBService.shared.fetchDevices() }.value
        await MainActor.run {
            // Preserve user metadata by serial.
            let previous = Dictionary(uniqueKeysWithValues: devices.map { ($0.serial, $0) })
            devices = result.devices.map { d in
                var nd = d
                if let old = previous[d.serial] {
                    nd.alias = old.alias
                    nd.isFavorite = old.isFavorite
                    nd.group = old.group
                }
                return nd
            }
            errorMessage = result.error
            if let first = devices.first(where: { $0.state == .online })?.serial {
                let counts = ADBService.shared.appCounts(for: first)
                appTotal = counts.total
                appUser = counts.user
                appSystem = counts.system
                screenshotData = ADBService.shared.screenshot(for: first)
            } else {
                appTotal = 0
                appUser = 0
                appSystem = 0
                screenshotData = nil
            }
            isRefreshing = false
        }
    }

    func manualRefresh() {
        Task { await refresh() }
    }

    func refreshScreenshot() {
        guard let first = devices.first(where: { $0.state == .online })?.serial else { screenshotData = nil; return }
        Task.detached(priority: .userInitiated) {
            let data = ADBService.shared.screenshot(for: first)
            await MainActor.run { self.screenshotData = data }
        }
    }

    func startAutoRefresh() {
        stopAutoRefresh()
        guard autoRefreshEnabled else { return }
        refreshTimer = Timer.scheduledTimer(withTimeInterval: autoRefreshInterval, repeats: true) { [weak self] _ in
            Task { @MainActor in self?.manualRefresh() }
        }
    }

    func stopAutoRefresh() {
        refreshTimer?.invalidate()
        refreshTimer = nil
    }

    func toggleFavorite(_ device: Device) {
        if let idx = devices.firstIndex(where: { $0.id == device.id }) {
            devices[idx].isFavorite.toggle()
        }
    }

    func setAlias(_ device: Device, alias: String?) {
        if let idx = devices.firstIndex(where: { $0.id == device.id }) {
            devices[idx].alias = alias?.isEmpty == true ? nil : alias
        }
    }

    func setGroup(_ device: Device, group: String?) {
        if let idx = devices.firstIndex(where: { $0.id == device.id }) {
            devices[idx].group = group?.isEmpty == true ? nil : group
        }
    }

    func select(_ device: Device) {
        selectedDeviceID = device.id
    }

    func connect(_ device: Device) async {
        await MainActor.run {
            if let idx = devices.firstIndex(where: { $0.id == device.id }) {
                devices[idx].state = .online
            }
        }
    }

    func disconnect(_ device: Device) async {
        await MainActor.run {
            if let idx = devices.firstIndex(where: { $0.id == device.id }) {
                devices[idx].state = .offline
            }
        }
    }

    func reconnect(_ device: Device) async {
        await disconnect(device)
        try? await Task.sleep(nanoseconds: 200_000_000)
        await connect(device)
    }

    func removeDevice(_ device: Device) {
        devices.removeAll { $0.id == device.id }
        if selectedDeviceID == device.id { selectedDeviceID = nil }
    }

    func addMockDevices() {
        devices = [
            Device(serial: "emulator-5554", alias: "Pixel Emulator", model: "Pixel 7",
                   transport: .usb, state: .online, isFavorite: true, group: "Emulators"),
            Device(serial: "ABC123", manufacturer: "Samsung", model: "Galaxy S23",
                   transport: .usb, state: .unauthorized, group: "Physical"),
            Device(serial: "192.168.1.5:5555", alias: "Living Room TV Stick",
                   transport: .wifi, state: .offline, group: "Wi-Fi"),
        ]
    }
}
