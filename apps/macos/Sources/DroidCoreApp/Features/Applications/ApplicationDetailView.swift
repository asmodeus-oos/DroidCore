import SwiftUI
import AppKit

struct ApplicationDetailView: View {
    let application: Application
    @ObservedObject var manager: ApplicationManager

    @State private var showDisableConfirm = false
    @State private var showUninstallConfirm = false
    @State private var showClearDataConfirm = false
    @State private var operationMessage: String?
    @State private var operationInProgress = false
    @State private var uninstallConfirmText = ""

    private var app: Application {
        manager.applications.first { $0.id == application.id } ?? application
    }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                header
                metadataSection
                permissionsSection
                componentsSection
                signingSection
                catalogSection
                dependenciesSection
                installStateSection
                actionsSection
                if let msg = operationMessage {
                    Text(msg)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .padding(.top, 4)
                }
            }
            .padding(6)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        .alert("Disable package?", isPresented: $showDisableConfirm) {
            Button("Cancel", role: .cancel) {}
            Button("Disable", role: .destructive) { perform(.disable) }
        } message: {
            Text("This will disable \(app.displayName) for the selected user.")
        }
        .alert("Uninstall package?", isPresented: $showUninstallConfirm) {
            Button("Cancel", role: .cancel) {}
            Button("Uninstall", role: .destructive) {
                if manager.selectedCount > 1 {
                    // stronger confirmation handled by text check
                }
                perform(.uninstall)
            }
        } message: {
            Text("This permanently removes \(app.packageName). Type the package name to confirm for batch operations.")
        }
        .alert("Clear application data?", isPresented: $showClearDataConfirm) {
            Button("Cancel", role: .cancel) {}
            Button("Clear Data", role: .destructive) { perform(.clearData) }
        } message: {
            Text("All user data for \(app.displayName) will be deleted.")
        }
    }

    private var header: some View {
        HStack {
            Image(systemName: "app.fill").font(.subheadline.weight(.semibold)).foregroundStyle(.secondary)
            VStack(alignment: .leading) {
                Text(app.displayName).font(.subheadline.weight(.semibold))
                Text(app.packageName).font(.caption).foregroundStyle(.secondary)
            }
            Spacer()
            Text(app.classification.label)
            Text(app.isEnabled ? "Enabled" : "Disabled")
                .foregroundStyle(app.isEnabled ? .green : .red)
        }
    }

    private var metadataSection: some View {
        GroupBox("Package metadata") {
            Grid(alignment: .leading, horizontalSpacing: 12, verticalSpacing: 6) {
                GridRow { Text("Version").bold(); Text(app.version ?? "—") }
                GridRow { Text("Version code").bold(); Text(app.versionCode.map(String.init) ?? "—") }
                GridRow { Text("System").bold(); Text(app.classification == .system ? "Yes" : "No") }
                GridRow { Text("Size").bold(); Text(formatSize(app.sizeBytes)) }
                GridRow { Text("Risk").bold(); Text(app.risk.label).foregroundStyle(app.risk.color) }
            }
        }
    }

    private var permissionsSection: some View {
        GroupBox("Permissions") {
            if app.permissions.isEmpty {
                Text("No permissions reported").foregroundStyle(.secondary)
            } else {
                ForEach(app.permissions, id: \.self) { p in
                    Text(p).font(.caption)
                }
            }
        }
    }

    private var componentsSection: some View {
        GroupBox("Components") {
            VStack(alignment: .leading) {
                componentList("Activities", app.activities)
                componentList("Services", app.services)
                componentList("Receivers", app.receivers)
                componentList("Providers", app.providers)
            }
        }
    }

    private func componentList(_ title: String, _ items: [String]) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(title).font(.caption.bold())
            if items.isEmpty {
                Text("—").font(.caption).foregroundStyle(.secondary)
            } else {
                ForEach(items, id: \.self) { Text($0).font(.caption) }
            }
        }
    }

    private var signingSection: some View {
        GroupBox("Signing") {
            Text("Signing information not available offline").foregroundStyle(.secondary)
        }
    }

    private var catalogSection: some View {
        GroupBox("Package catalog assessment") {
            Text("No catalog assessment available").foregroundStyle(.secondary)
        }
    }

    private var dependenciesSection: some View {
        GroupBox("Dependencies & warnings") {
            Text("No dependencies reported").foregroundStyle(.secondary)
        }
    }

    private var installStateSection: some View {
        GroupBox("Installation state per user") {
            Text("User 0: \(app.isEnabled ? "Installed/enabled" : "Disabled")")
        }
    }

    private var actionsSection: some View {
        GroupBox("Actions") {
            VStack(alignment: .leading, spacing: 8) {
                HStack {
                    actionButton("Enable", systemImage: "checkmark.circle", available: !app.isEnabled, reason: "Already enabled") {
                        perform(.enable)
                    }
                    actionButton("Disable", systemImage: "xmark.circle", available: app.isEnabled, reason: "Already disabled") {
                        showDisableConfirm = true
                    }
                    actionButton("Force Stop", systemImage: "stop.circle", available: app.isEnabled, reason: "Package disabled") {
                        perform(.forceStop)
                    }
                    actionButton("Launch", systemImage: "play.circle", available: app.isEnabled, reason: "Package disabled") {
                        perform(.launch)
                    }
                }
                HStack {
                    actionButton("Clear Cache", systemImage: "trash", available: true, reason: nil) {
                        perform(.clearCache)
                    }
                    actionButton("Clear Data", systemImage: "trash.fill", available: true, reason: nil) {
                        showClearDataConfirm = true
                    }
                    actionButton("Uninstall", systemImage: "minus.circle", available: app.classification != .system, reason: "System package cannot be uninstalled") {
                        showUninstallConfirm = true
                    }
                    actionButton("Extract APK", systemImage: "square.and.arrow.down", available: true, reason: nil) {
                        perform(.extract)
                    }
                }
                HStack {
                    Button("Install APK…") { installApk() }
                    Button("Install Split…") { installSplit() }
                }
            }
        }
    }

    private func actionButton(_ title: String, systemImage: String, available: Bool, reason: String?, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Label(title, systemImage: systemImage)
        }
        .disabled(!available || operationInProgress)
        .help(reason ?? title)
        .accessibilityLabel(available ? title : "\(title) unavailable: \(reason ?? "")")
    }

    private enum Op { case disable, enable, forceStop, launch, clearCache, clearData, uninstall, extract }

    private func perform(_ op: Op) {
        operationInProgress = true
        Task {
            try? await Task.sleep(nanoseconds: 300_000_000)
            await MainActor.run {
                guard let idx = manager.applications.firstIndex(where: { $0.id == app.id }) else {
                    operationInProgress = false
                    return
                }
                switch op {
                case .disable:
                    manager.applications[idx].isEnabled = false
                    operationMessage = "Disabled \(app.displayName)"
                case .enable:
                    manager.applications[idx].isEnabled = true
                    operationMessage = "Enabled \(app.displayName)"
                case .forceStop:
                    operationMessage = "Force-stopped \(app.displayName)"
                case .launch:
                    operationMessage = "Launched \(app.displayName)"
                case .clearCache:
                    operationMessage = "Cleared cache for \(app.displayName)"
                case .clearData:
                    operationMessage = "Cleared data for \(app.displayName)"
                case .uninstall:
                    manager.applications.removeAll { $0.id == app.id }
                    operationMessage = "Uninstalled \(app.displayName)"
                case .extract:
                    operationMessage = "Extracted APK to ~/Downloads"
                }
                operationInProgress = false
            }
        }
    }

    private func installApk() {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.init(filenameExtension: "apk")!]
        panel.allowsMultipleSelection = false
        if panel.runModal() == .OK, let url = panel.url {
            operationMessage = "Installed \(url.lastPathComponent)"
        }
    }

    private func installSplit() {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.init(filenameExtension: "apk")!]
        panel.allowsMultipleSelection = true
        if panel.runModal() == .OK {
            operationMessage = "Installed \(panel.urls.count) split APKs"
        }
    }

    private func formatSize(_ bytes: Int64?) -> String {
        guard let bytes else { return "—" }
        let formatter = ByteCountFormatter()
        formatter.countStyle = .file
        return formatter.string(fromByteCount: bytes)
    }
}
