import SwiftUI

struct ApplicationsView: View {
    @StateObject private var manager = ApplicationManager()
    @State private var showingDetail = false

    var body: some View {
        VStack(spacing: 0) {
            toolbar
            HStack(spacing: 0) {
                listPane
                Divider()
                detailPane
            }
        }
        .navigationTitle("Applications")
        .onAppear {
            if manager.applications.isEmpty { manager.addMockApplications() }
        }
    }

    private var toolbar: some View {
        VStack(spacing: 8) {
            HStack {
                Image(systemName: "magnifyingglass").foregroundStyle(.secondary)
                TextField("Search apps", text: $manager.searchText)
                    .textFieldStyle(.plain)
                Image(systemName: "magnifyingglass").foregroundStyle(.secondary)
                TextField("Package name", text: $manager.packageSearch)
                    .textFieldStyle(.plain)
                    .frame(maxWidth: 220)
                Picker("System", selection: $manager.systemFilter) {
                    ForEach(AppSystemFilter.allCases, id: \.self) { f in
                        Text(f.rawValue.capitalized).tag(f)
                    }
                }
                .frame(maxWidth: 120)
                Picker("State", selection: $manager.enabledFilter) {
                    ForEach(AppEnabledFilter.allCases, id: \.self) { f in
                        Text(f.rawValue.capitalized).tag(f)
                    }
                }
                .frame(maxWidth: 120)
                Menu("Risk") {
                    Button("All") { manager.riskFilter = nil }
                    ForEach(AppRisk.allCases, id: \.self) { r in
                        Button(r.label) { manager.riskFilter = r }
                    }
                }
                Picker("Sort", selection: $manager.sort) {
                    ForEach(AppSort.allCases, id: \.self) { s in
                        Text(s.rawValue.capitalized).tag(s)
                    }
                }
                .frame(maxWidth: 100)
            }
            .padding(.horizontal, 8)
            .padding(.vertical, 4)

            HStack {
                Text("\(manager.filteredApplications.count) apps")
                    .font(.caption)
                    .foregroundStyle(.secondary)
                if manager.selectedCount > 0 {
                    Text("• \(manager.selectedCount) selected")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
                Spacer()
                Button("Select All") { manager.selectAll() }
                Button("Clear") { manager.clearSelection() }
                    .disabled(manager.selectedCount == 0)
            }
            .padding(.horizontal, 8)
            .padding(.vertical, 2)
        }
        .background(.bar)
    }

    private var listPane: some View {
        List(selection: $manager.selectedIDs) {
            ForEach(manager.filteredApplications) { app in
                ApplicationRow(app: app, manager: manager)
                    .tag(app.id)
            }
        }
        .listStyle(.inset)
        .frame(minWidth: 420)
    }

    private var detailPane: some View {
        Group {
            if let app = manager.selectedApplications.first {
                VStack(alignment: .leading, spacing: 12) {
                    Text(app.displayName).font(.title2.bold())
                    Text(app.packageName).font(.caption).foregroundStyle(.secondary)
                    Grid(alignment: .leading, horizontalSpacing: 12, verticalSpacing: 8) {
                        GridRow { Text("Classification").bold(); Text(app.classification.label) }
                        GridRow { Text("Enabled").bold(); Text(app.isEnabled ? "Yes" : "No") }
                        GridRow { Text("Version").bold(); Text(app.version ?? "—") }
                        GridRow { Text("Size").bold(); Text(formatSize(app.sizeBytes)) }
                        GridRow { Text("Risk").bold(); Text(app.risk.label).foregroundStyle(app.risk.color) }
                    }
                    Spacer()
                }
                .padding()
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
            } else {
                VStack {
                    Image(systemName: "app.badge")
                        .font(.system(size: 48))
                        .foregroundStyle(.secondary)
                    Text("Select an application")
                        .foregroundStyle(.secondary)
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
        .frame(minWidth: 320)
    }

    private func formatSize(_ bytes: Int64?) -> String {
        guard let bytes else { return "—" }
        let formatter = ByteCountFormatter()
        formatter.countStyle = .file
        return formatter.string(fromByteCount: bytes)
    }
}

struct ApplicationRow: View {
    let app: Application
    @ObservedObject var manager: ApplicationManager

    var body: some View {
        HStack(spacing: 10) {
            Image(systemName: "app.fill")
                .foregroundStyle(.secondary)
                .accessibilityLabel("App icon")
            VStack(alignment: .leading, spacing: 2) {
                HStack {
                    Text(app.displayName).font(.headline)
                    if app.isFavorite {
                        Image(systemName: "star.fill").foregroundStyle(.yellow)
                    }
                }
                Text(app.packageName)
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
            Spacer()
            Text(app.classification.label)
                .font(.caption2)
                .padding(.horizontal, 6).padding(.vertical, 2)
                .background(app.classification == .system ? Color.blue.opacity(0.15) : Color.green.opacity(0.15))
                .clipShape(Capsule())
            Text(app.isEnabled ? "Enabled" : "Disabled")
                .font(.caption2)
                .foregroundStyle(app.isEnabled ? .green : .red)
            Text(app.version ?? "—")
                .font(.caption)
                .frame(width: 70, alignment: .trailing)
            Text(formatSize(app.sizeBytes))
                .font(.caption)
                .frame(width: 80, alignment: .trailing)
            Button {
                manager.toggleFavorite(app)
            } label: {
                Image(systemName: app.isFavorite ? "star.fill" : "star")
            }
            .buttonStyle(.plain)
        }
        .contentShape(Rectangle())
        .accessibilityElement(children: .combine)
        .accessibilityLabel("\(app.displayName), \(app.packageName), \(app.classification.label)")
    }

    private func formatSize(_ bytes: Int64?) -> String {
        guard let bytes else { return "—" }
        let formatter = ByteCountFormatter()
        formatter.countStyle = .file
        return formatter.string(fromByteCount: bytes)
    }
}
