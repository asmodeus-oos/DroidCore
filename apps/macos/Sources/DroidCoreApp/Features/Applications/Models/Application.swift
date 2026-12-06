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

    init(id: UUID = UUID(), packageName: String, label: String? = nil,
         classification: AppClassification = .user, isEnabled: Bool = true,
         version: String? = nil, versionCode: Int? = nil, sizeBytes: Int64? = nil,
         isFavorite: Bool = false, risk: AppRisk = .low) {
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
    }

    var displayName: String { label ?? packageName }
}
