import SwiftUI
import Combine

enum AppSystemFilter: String, CaseIterable {
    case all, system, user
}

enum AppEnabledFilter: String, CaseIterable {
    case all, enabled, disabled
}

enum AppSort: String, CaseIterable {
    case name, size, version
}

@MainActor
final class ApplicationManager: ObservableObject {
    @Published var applications: [Application] = []
    @Published var searchText: String = ""
    @Published var packageSearch: String = ""
    @Published var systemFilter: AppSystemFilter = .all
    @Published var enabledFilter: AppEnabledFilter = .all
    @Published var riskFilter: AppRisk? = nil
    @Published var sort: AppSort = .name
    @Published var selectedIDs: Set<UUID> = []
    @Published var isRefreshing: Bool = false

    var filteredApplications: [Application] {
        let q = searchText.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        let pq = packageSearch.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        var result = applications.filter { app in
            switch systemFilter {
            case .all: break
            case .system: guard app.classification == .system else { return false }
            case .user: guard app.classification == .user else { return false }
            }
            switch enabledFilter {
            case .all: break
            case .enabled: guard app.isEnabled else { return false }
            case .disabled: guard !app.isEnabled else { return false }
            }
            if let rf = riskFilter, app.risk != rf { return false }
            if !q.isEmpty {
                let haystack = [app.displayName, app.packageName].joined(separator: " ").lowercased()
                guard haystack.contains(q) else { return false }
            }
            if !pq.isEmpty {
                guard app.packageName.lowercased().contains(pq) else { return false }
            }
            return true
        }
        switch sort {
        case .name:
            result.sort { $0.displayName.localizedCaseInsensitiveCompare($1.displayName) == .orderedAscending }
        case .size:
            result.sort { ($0.sizeBytes ?? 0) > ($1.sizeBytes ?? 0) }
        case .version:
            result.sort { ($0.version ?? "") < ($1.version ?? "") }
        }
        return result
    }

    var selectedCount: Int { selectedIDs.count }

    var selectedApplications: [Application] {
        applications.filter { selectedIDs.contains($0.id) }
    }

    func refresh() async {
        await MainActor.run { isRefreshing = true }
        try? await Task.sleep(nanoseconds: 200_000_000)
        await MainActor.run { isRefreshing = false }
    }

    func toggleFavorite(_ app: Application) {
        if let idx = applications.firstIndex(where: { $0.id == app.id }) {
            applications[idx].isFavorite.toggle()
        }
    }

    func selectAll() {
        selectedIDs = Set(filteredApplications.map(\.id))
    }

    func clearSelection() {
        selectedIDs.removeAll()
    }

    func addMockApplications() {
        applications = [
            Application(packageName: "com.android.chrome", label: "Chrome", classification: .user,
                        isEnabled: true, version: "120.0", versionCode: 120, sizeBytes: 150_000_000, risk: .low),
            Application(packageName: "com.google.android.gms", label: "Google Play services", classification: .system,
                        isEnabled: true, version: "23.45", versionCode: 2345, sizeBytes: 300_000_000, risk: .low),
            Application(packageName: "com.bloatware.ads", label: "Ads SDK", classification: .user,
                        isEnabled: false, version: "1.0", versionCode: 1, sizeBytes: 5_000_000, isFavorite: false, risk: .high),
            Application(packageName: "com.example.app", label: "Example", classification: .user,
                        isEnabled: true, version: "2.1", versionCode: 21, sizeBytes: 20_000_000, isFavorite: true, risk: .medium),
        ]
    }
}
