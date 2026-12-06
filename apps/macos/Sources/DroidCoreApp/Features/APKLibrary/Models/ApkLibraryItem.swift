import SwiftUI
import CryptoKit

struct ApkLibraryItem: Identifiable, Hashable {
    let id: UUID
    var fileURL: URL
    var fileName: String
    var packageName: String?
    var label: String?
    var versionName: String?
    var versionCode: Int?
    var sha256: String
    var sizeBytes: Int64
    var source: String
    var importedAt: Date
    var abi: [String]
    var minSdk: Int?
    var targetSdk: Int?
    var signingCert: String?
    var duplicateOf: UUID?

    init(fileURL: URL) {
        self.id = UUID()
        self.fileURL = fileURL
        self.fileName = fileURL.lastPathComponent
        self.sha256 = ""
        self.sizeBytes = 0
        self.source = "Imported"
        self.importedAt = Date()
        self.abi = []
    }
}
