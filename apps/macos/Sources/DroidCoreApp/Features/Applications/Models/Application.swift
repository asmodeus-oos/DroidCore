import SwiftUI

enum AppRisk: String, CaseIterable, Codable {
    case low, medium, high, critical

    var label: String { rawValue.capitalized }

    var color: Color {
        switch self {
        case .low: .green
        case .medium: .yellow
        case .high: .orange
        case .critical: .red
        }
    }
}

enum AppClassification: String, CaseIterable, Codable {
    case system, user

    var label: String { rawValue.capitalized }
}

struct Application: Identifiable, Hashable, Codable, Sendable {
    let id: UUID
    var packageName: String
    var label: String?
    var classification: AppClassification
    var isEnabled: Bool
    var version: String?
    var versionCode: Int?
    var sizeBytes: Int64?
    var isFavorite: Bool
    var risk: AppRisk
    var permissions: [String]
    var activities: [String]
    var services: [String]
    var receivers: [String]
    var providers: [String]
    var installer: String?
    var targetSdk: Int?
    var uid: Int?
    var apkPaths: [String]

    init(id: UUID = UUID(), packageName: String, label: String? = nil,
         classification: AppClassification = .user, isEnabled: Bool = true,
         version: String? = nil, versionCode: Int? = nil,          sizeBytes: Int64? = nil,
         isFavorite: Bool = false, risk: AppRisk = .low,
         permissions: [String] = [], activities: [String] = [], services: [String] = [],
         receivers: [String] = [], providers: [String] = [], installer: String? = nil,
         targetSdk: Int? = nil, uid: Int? = nil, apkPaths: [String] = []) {
        self.id = id
        self.packageName = packageName
        self.label = label
        self.classification = classification
        self.isEnabled = isEnabled
        self.version = version
        self.versionCode = versionCode
        self.sizeBytes = sizeBytes
        self.isFavorite = isFavorite
        self.risk = risk
        self.permissions = permissions
        self.activities = activities
        self.services = services
        self.receivers = receivers
        self.providers = providers
        self.installer = installer
        self.targetSdk = targetSdk
        self.uid = uid
        self.apkPaths = apkPaths
    }

    var displayName: String { label ?? packageName }
}
