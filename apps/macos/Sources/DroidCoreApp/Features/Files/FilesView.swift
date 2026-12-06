import SwiftUI

struct FileItem: Identifiable {
    let id = UUID()
    let name: String
    let path: String
    let isDir: Bool
    let size: Int64?
    let restricted: Bool
}

struct TransferItem: Identifiable {
    let id = UUID()
    let name: String
    var status: String
    var progress: Double
}

@MainActor
final class FilesManager: ObservableObject {
    @Published var currentPath: String = "/sdcard"
    @Published var entries: [FileItem] = []
    @Published var transfers: [TransferItem] = []
    @Published var restrictedMessage: String?

    func load() {
        entries = [
            FileItem(name: "Documents", path: "/sdcard/Documents", isDir: true, size: nil, restricted: false),
            FileItem(name: "photo.jpg", path: "/sdcard/photo.jpg", isDir: false, size: 1_200_000, restricted: false),
            FileItem(name: "Android", path: "/sdcard/Android", isDir: true, size: nil, restricted: true),
        ]
        restrictedMessage = entries.contains(where: { $0.restricted }) ? "Some directories are restricted." : nil
    }

    func upload() {
        transfers.append(TransferItem(name: "upload.zip", status: "running", progress: 0.2))
    }

    func cancelTransfer(_ t: TransferItem) {
        if let idx = transfers.firstIndex(where: { $0.id == t.id }) {
            transfers[idx].status = "cancelled"
        }
    }

    func retryTransfer(_ t: TransferItem) {
        if let idx = transfers.firstIndex(where: { $0.id == t.id }) {
            transfers[idx].status = "running"
            transfers[idx].progress = 0.1
        }
    }
}

struct FilesView: View {
    @StateObject private var manager = FilesManager()

    var body: some View {
        NavigationSplitView {
            List {
                Section("Roots") {
                    Text("/sdcard")
                    Text("/sdcard/Android/data (restricted)")
                }
                Section("Transfers") {
                    ForEach(manager.transfers) { t in
                        HStack {
                            Text(t.name)
                            Spacer()
                            Text(t.status)
                            ProgressView(value: t.progress).frame(width: 80)
                            if t.status == "cancelled" || t.status == "failed" {
                                Button("Retry") { manager.retryTransfer(t) }
                            } else if t.status == "running" {
                                Button("Cancel") { manager.cancelTransfer(t) }
                            }
                        }
                    }
                }
            }
            .frame(minWidth: 220)
        } detail: {
            VStack(spacing: 0) {
                HStack {
                    Text(manager.currentPath).font(.caption.weight(.semibold))
                    Spacer()
                    Button("Upload") { manager.upload() }
                    Button("New Folder") {}
                    Button("Refresh") { manager.load() }
                }
                .padding(8).background(.bar)

                if let msg = manager.restrictedMessage {
                    Text(msg).font(.caption).foregroundStyle(.orange).padding(8)
                }

                List(manager.entries) { e in
                    HStack {
                        Image(systemName: e.isDir ? "folder" : "doc")
                        Text(e.name)
                        Spacer()
                        if let size = e.size {
                            Text(ByteCountFormatter.string(fromByteCount: size, countStyle: .file))
                                .font(.caption).foregroundStyle(.secondary)
                        }
                        if e.restricted {
                            Text("Restricted").font(.caption2).foregroundStyle(.orange)
                        }
                    }
                }
            }
        }
        .navigationTitle("Files")
        .onAppear { if manager.entries.isEmpty { manager.load() } }
    }
}
