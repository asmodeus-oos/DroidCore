import SwiftUI

enum Route: String, CaseIterable, Identifiable {
    case overview, devices, applications, debloat, processes, permissions
    case network, apkLibrary, files, terminal, logcat, screenControl
    case automation, history, reports, settings, agent, diagnostics

    var id: String { rawValue }

    var title: String {
        switch self {
        case .overview: "Overview"
        case .devices: "Devices"
        case .applications: "Applications"
        case .debloat: "Debloat"
        case .processes: "Processes"
        case .permissions: "Permissions"
        case .network: "Network"
        case .apkLibrary: "APK Library"
        case .files: "Files"
        case .terminal: "Terminal"
        case .logcat: "Logcat"
        case .screenControl: "Screen Control"
        case .automation: "Automation"
        case .history: "History"
        case .reports: "Reports"
        case .settings: "Settings"
        case .agent: "Agent"
        case .diagnostics: "Diagnostics"
        }
    }

    var systemImage: String {
        switch self {
        case .overview: "gauge"
        case .devices: "iphone"
        case .applications: "app.badge"
        case .debloat: "trash"
        case .processes: "cpu"
        case .permissions: "lock.shield"
        case .network: "network"
        case .apkLibrary: "shippingbox"
        case .files: "folder"
        case .terminal: "terminal"
        case .logcat: "doc.text"
        case .screenControl: "display"
        case .automation: "gearshape.2"
        case .history: "clock"
        case .reports: "chart.bar"
        case .settings: "gear"
        case .agent: "antenna.radiowaves.left.and.right"
        case .diagnostics: "stethoscope"
        }
    }
}
