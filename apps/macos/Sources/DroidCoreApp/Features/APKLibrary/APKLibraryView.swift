import SwiftUI
import UniformTypeIdentifiers

struct APKLibraryView: View {
    @StateObject private var manager = APKLibraryManager()
    @State private var showImporter = false

    var body: some View {
        VStack(spacing: 0) {
            HStack {
                Image(systemName: "magnifyingglass").foregroundStyle(.secondary)
                TextField("Search library", text: $manager.searchText)
                    .textFieldStyle(.plain)
                Button("Import APK") { showImporter = true }
                Button("Import Folder") { importFolder() }
            }
            .padding(8)
            .background(.bar)

            List {
                ForEach(manager.filteredItems) { item in
                    HStack {
                        Image(systemName: "shippingbox")
                        VStack(alignment: .leading) {
                            Text(item.label ?? item.fileName).font(.caption.weight(.semibold))
                            Text(item.packageName ?? "Unknown package")
                                .font(.caption).foregroundStyle(.secondary)
                            Text("v\(item.versionName ?? "?") (\(item.versionCode.map(String.init) ?? "?")) • \(item.sha256.prefix(12))…")
                                .font(.caption2).foregroundStyle(.secondary)
                        }
                        Spacer()
                        if item.duplicateOf != nil {
                            Text("Duplicate").font(.caption2).foregroundStyle(.orange)
                        }
                        Button("Install") { install(item) }
                        Button("Remove") { manager.remove(item) }
                            .foregroundStyle(.red)
                    }
                }
            }
            .onDrop(of: [UTType.fileURL], isTargeted: nil) { providers in
                handleDrop(providers)
                return true
            }
        }
        .navigationTitle("APK Library")
        .fileImporter(isPresented: $showImporter, allowedContentTypes: [UTType(filenameExtension: "apk")!, UTType(filenameExtension: "apks")!], allowsMultipleSelection: true) { result in
            if case .success(let urls) = result {
                manager.importFiles(urls)
            }
        }
        .overlay {
            if manager.isImporting {
                VStack {
                    ProgressView()
                    Text(manager.progressMessage ?? "Importing…")
                }
                .padding(6)
                .background(.regularMaterial)
                .cornerRadius(8)
            }
        }
        .alert("Error", isPresented: Binding(get: { manager.errorMessage != nil }, set: { if !$0 { manager.errorMessage = nil } })) {
            Button("OK") { manager.errorMessage = nil }
        } message: {
            Text(manager.errorMessage ?? "")
        }
    }

    private func importFolder() {
        let panel = NSOpenPanel()
        panel.canChooseDirectories = true
        panel.canChooseFiles = false
        if panel.runModal() == .OK, let url = panel.url {
            let files = (try? FileManager.default.contentsOfDirectory(at: url, includingPropertiesForKeys: nil))?.filter { $0.pathExtension.lowercased() == "apk" } ?? []
            manager.importFiles(files)
        }
    }

    private func handleDrop(_ providers: [NSItemProvider]) {
        var urls: [URL] = []
        let group = DispatchGroup()
        for provider in providers {
            group.enter()
            provider.loadItem(forTypeIdentifier: UTType.fileURL.identifier, options: nil) { item, _ in
                if let data = item as? Data, let url = URL(dataRepresentation: data, relativeTo: nil) {
                    urls.append(url)
                } else if let url = item as? URL {
                    urls.append(url)
                }
                group.leave()
            }
        }
        group.notify(queue: .main) {
            manager.importFiles(urls)
        }
    }

    private func install(_ item: ApkLibraryItem) {
        // placeholder: install to selected device
        manager.progressMessage = "Installing \(item.fileName)…"
    }
}
