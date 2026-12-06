import SwiftUI
import CryptoKit
import UniformTypeIdentifiers

@MainActor
final class APKLibraryManager: ObservableObject {
    @Published var items: [ApkLibraryItem] = []
    @Published var searchText: String = ""
    @Published var filterPackage: String = ""
    @Published var isImporting: Bool = false
    @Published var progressMessage: String?
    @Published var errorMessage: String?

    var filteredItems: [ApkLibraryItem] {
        let q = searchText.lowercased()
        return items.filter { item in
            if !q.isEmpty {
                let haystack = [item.fileName, item.packageName ?? "", item.label ?? ""].joined(separator: " ").lowercased()
                guard haystack.contains(q) else { return false }
            }
            if !filterPackage.isEmpty {
                guard (item.packageName ?? "").lowercased().contains(filterPackage.lowercased()) else { return false }
            }
            return true
        }
    }

    func importFiles(_ urls: [URL]) {
        isImporting = true
        Task {
            for url in urls {
                await importOne(url)
            }
            await MainActor.run { isImporting = false; progressMessage = "Import complete" }
        }
    }

    private func importOne(_ url: URL) async {
        await MainActor.run { progressMessage = "Importing \(url.lastPathComponent)" }
        do {
            let data = try Data(contentsOf: url)
            let hash = SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
            var item = ApkLibraryItem(fileURL: url)
            item.sha256 = hash
            item.sizeBytes = Int64(data.count)
            // metadata via aapt if available
            let meta = await extractMetadata(url)
            item.packageName = meta.packageName
            item.label = meta.label
            item.versionName = meta.versionName
            item.versionCode = meta.versionCode
            item.abi = meta.abi
            item.minSdk = meta.minSdk
            item.targetSdk = meta.targetSdk
            // duplicate detection
            if items.contains(where: { $0.sha256 == hash }) {
                item.duplicateOf = items.first(where: { $0.sha256 == hash })?.id
            }
            await MainActor.run { items.append(item) }
        } catch {
            await MainActor.run { errorMessage = "Failed to import \(url.lastPathComponent): \(error.localizedDescription)" }
        }
    }

    private struct Meta { var packageName: String?; var label: String?; var versionName: String?; var versionCode: Int?; var abi: [String] = []; var minSdk: Int?; var targetSdk: Int? }

    private func extractMetadata(_ url: URL) async -> Meta {
        var meta = Meta()
        // try aapt
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/bin/which")
        // just attempt aapt
        let aapt = Process()
        aapt.executableURL = URL(fileURLWithPath: "/bin/sh")
        aapt.arguments = ["-c", "command -v aapt"]
        let pipe = Pipe()
        aapt.standardOutput = pipe
        try? aapt.run()
        aapt.waitUntilExit()
        let aaptPath = String(data: pipe.fileHandleForReading.readDataToEndOfFile(), encoding: .utf8)?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        guard !aaptPath.isEmpty else { return meta }
        let p2 = Process()
        p2.executableURL = URL(fileURLWithPath: aaptPath)
        p2.arguments = ["dump", "badging", url.path]
        let pipe2 = Pipe()
        p2.standardOutput = pipe2
        p2.standardError = Pipe()
        try? p2.run()
        p2.waitUntilExit()
        let output = String(data: pipe2.fileHandleForReading.readDataToEndOfFile(), encoding: .utf8) ?? ""
        // parse
        for line in output.split(separator: "\n") {
            let t = line.trimmingCharacters(in: .whitespaces)
            if t.hasPrefix("package:") {
                // name='...' versionCode='...' versionName='...'
                meta.packageName = extractAttr(t, "name")
                if let vc = extractAttr(t, "versionCode") { meta.versionCode = Int(vc) }
                meta.versionName = extractAttr(t, "versionName")
            } else if t.hasPrefix("application-label:") {
                meta.label = t.replacingOccurrences(of: "application-label:", with: "").trimmingCharacters(in: .whitespaces).trimmingCharacters(in: CharacterSet(charactersIn: "'"))
            } else if t.hasPrefix("sdkVersion:") {
                let s = t.replacingOccurrences(of: "sdkVersion:", with: "").trimmingCharacters(in: .whitespaces).trimmingCharacters(in: CharacterSet(charactersIn: "'"))
                meta.minSdk = Int(s, radix: 10)
            } else if t.hasPrefix("targetSdkVersion:") {
                let s = t.replacingOccurrences(of: "targetSdkVersion:", with: "").trimmingCharacters(in: .whitespaces).trimmingCharacters(in: CharacterSet(charactersIn: "'"))
                meta.targetSdk = Int(s, radix: 10)
            } else if t.hasPrefix("native-code:") {
                meta.abi = t.replacingOccurrences(of: "native-code:", with: "").split(separator: " ").map { $0.trimmingCharacters(in: CharacterSet(charactersIn: "'")) }.filter { !$0.isEmpty }.map { String($0) }
            }
        }
        return meta
    }

    private func extractAttr(_ s: String, _ key: String) -> String? {
        let needle = "\(key)='"
        guard let range = s.range(of: needle) else { return nil }
        let rest = s[range.upperBound...]
        guard let end = rest.firstIndex(of: "'") else { return nil }
        return String(rest[..<end])
    }

    func remove(_ item: ApkLibraryItem) {
        items.removeAll { $0.id == item.id }
    }

    func export(_ item: ApkLibraryItem, to destination: URL) {
        try? FileManager.default.copyItem(at: item.fileURL, to: destination)
    }

    func detectDowngrade(for item: ApkLibraryItem, existingVersionCode: Int?) -> Bool {
        guard let existing = existingVersionCode, let new = item.versionCode else { return false }
        return new < existing
    }

    func signatureMismatch(_ a: String?, _ b: String?) -> Bool {
        guard let a, let b else { return false }
        return a != b
    }
}
