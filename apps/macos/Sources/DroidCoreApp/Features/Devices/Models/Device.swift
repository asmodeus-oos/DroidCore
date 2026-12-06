import SwiftUI

enum DeviceTransport: String, Codable, CaseIterable {
    case usb, wifi, agent

    var label: String {
        switch self {
        case .usb: "USB"
        case .wifi: "Wi-Fi"
        case .agent: "Agent"
        }
    }

    var systemImage: String {
        switch self {
        case .usb: "cable.connector"
        case .wifi: "wifi"
        case .agent: "antenna.radiowaves.left.and.right"
        }
    }
}

enum DeviceState: String, Codable {
    case online, offline, unauthorized, error

    var badgeColor: Color {
        switch self {
        case .online: .green
        case .offline: .gray
        case .unauthorized: .orange
        case .error: .red
        }
    }

    var label: String {
        switch self {
        case .online: "Online"
        case .offline: "Offline"
        case .unauthorized: "Unauthorized"
        case .error: "Error"
        }
    }
}

struct Device: Identifiable, Hashable, Codable, Sendable {
    let id: UUID
    var serial: String
    var alias: String?
    var displayName: String { alias ?? model ?? serial }
    var manufacturer: String?
    var model: String?
    var transport: DeviceTransport
    var state: DeviceState
    var isFavorite: Bool
    var group: String?
    var lastSeen: Date
    var info: DeviceInfo?

    init(id: UUID = UUID(), serial: String, alias: String? = nil,
         manufacturer: String? = nil, model: String? = nil,
         transport: DeviceTransport = .usb, state: DeviceState = .online,
         isFavorite: Bool = false, group: String? = nil,
         lastSeen: Date = Date(), info: DeviceInfo? = nil) {
        self.id = id
        self.serial = serial
        self.alias = alias
        self.manufacturer = manufacturer
        self.model = model
        self.transport = transport
        self.state = state
        self.isFavorite = isFavorite
        self.group = group
        self.lastSeen = lastSeen
        self.info = info
    }
}

struct DeviceInfo: Hashable, Codable, Sendable {
    var androidRelease: String?
    var sdkLevel: String?
    var buildFingerprint: String?
    var battery: String?
}
