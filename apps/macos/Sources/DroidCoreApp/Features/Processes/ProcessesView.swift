import SwiftUI

struct ProcItem: Identifiable {
    let id = UUID()
    let pid: Int
    let name: String
    let memoryKB: Int?
    let system: Bool
}

@MainActor
final class ProcessesManager: ObservableObject {
    @Published var processes: [ProcItem] = []
    @Published var searchText: String = ""
    @Published var filterPackage: String = ""
    @Published var sortByMemory: Bool = true
    @Published var autoRefresh: Bool = false

    var filtered: [ProcItem] {
        var res = processes.filter { p in
            if !searchText.isEmpty && !p.name.lowercased().contains(searchText.lowercased()) { return false }
            if !filterPackage.isEmpty && !p.name.lowercased().contains(filterPackage.lowercased()) { return false }
            return true
        }
        if sortByMemory {
            res.sort { ($0.memoryKB ?? 0) > ($1.memoryKB ?? 0) }
        } else {
            res.sort { $0.name < $1.name }
        }
        return res
    }

    func load() {
        processes = [
            ProcItem(pid: 1, name: "init", memoryKB: 1000, system: true),
            ProcItem(pid: 1234, name: "com.example.app", memoryKB: 50000, system: false),
            ProcItem(pid: 5678, name: "com.bloatware.ads", memoryKB: 20000, system: false),
        ]
    }
}

struct ProcessesView: View {
    @StateObject private var manager = ProcessesManager()

    var body: some View {
        VStack(spacing: 0) {
            HStack {
                Image(systemName: "magnifyingglass").foregroundStyle(.secondary)
                TextField("Search processes", text: $manager.searchText).textFieldStyle(.plain)
                TextField("Package filter", text: $manager.filterPackage).textFieldStyle(.plain).frame(maxWidth: 200)
                Toggle("Sort by memory", isOn: $manager.sortByMemory)
                Button("Refresh") { manager.load() }
            }
            .padding(8).background(.bar)

            List(manager.filtered) { p in
                HStack {
                    Text("\(p.pid)").font(.caption).frame(width: 60, alignment: .leading)
                    Text(p.name).font(.caption.weight(.semibold))
                    Spacer()
                    Text(p.memoryKB.map { "\($0) KB" } ?? "—").font(.caption)
                    if p.system {
                        Text("system").font(.caption2).foregroundStyle(.secondary)
                    }
                    if !p.system {
                        Button("Force Stop") {}
                            .disabled(false)
                    }
                }
            }
        }
        .navigationTitle("Processes")
        .onAppear { if manager.processes.isEmpty { manager.load() } }
    }
}
