import SwiftUI

struct LogEntry: Identifiable {
    let id = UUID()
    let priority: String
    let tag: String
    let message: String
}

@MainActor
final class LogcatManager: ObservableObject {
    @Published var entries: [LogEntry] = []
    @Published var isRunning: Bool = false
    @Published var isPaused: Bool = false
    @Published var priorityFilter: String = "V"
    @Published var tagFilter: String = ""
    @Published var textSearch: String = ""
    @Published var regexMode: Bool = false

    private let maxEntries = 5000

    func start() { isRunning = true }
    func stop() { isRunning = false; entries.removeAll() }
    func togglePause() { isPaused.toggle() }

    func append(_ entry: LogEntry) {
        guard !isPaused else { return }
        entries.append(entry)
        if entries.count > maxEntries {
            entries.removeFirst(entries.count - maxEntries)
        }
    }

    var filtered: [LogEntry] {
        entries.filter { e in
            if priorityRank(e.priority) < priorityRank(priorityFilter) { return false }
            if !tagFilter.isEmpty && !e.tag.contains(tagFilter) { return false }
            if !textSearch.isEmpty {
                if regexMode {
                    if let re = try? NSRegularExpression(pattern: textSearch) {
                        let range = NSRange(e.message.startIndex..., in: e.message)
                        if re.firstMatch(in: e.message, range: range) == nil { return false }
                    } else { return false }
                } else {
                    if !e.message.localizedCaseInsensitiveContains(textSearch) { return false }
                }
            }
            return true
        }
    }

    private func priorityRank(_ p: String) -> Int {
        switch p {
        case "V": return 0
        case "D": return 1
        case "I": return 2
        case "W": return 3
        case "E": return 4
        case "F": return 5
        default: return 0
        }
    }
}

struct LogcatView: View {
    @StateObject private var manager = LogcatManager()

    var body: some View {
        VStack(spacing: 0) {
            HStack {
                Button(manager.isRunning ? "Stop" : "Start") {
                    if manager.isRunning { manager.stop() } else { manager.start() }
                }
                Button(manager.isPaused ? "Resume" : "Pause") { manager.togglePause() }
                    .disabled(!manager.isRunning)
                Picker("Priority", selection: $manager.priorityFilter) {
                    ForEach(["V","D","I","W","E"], id: \.self) { Text($0).tag($0) }
                }.frame(maxWidth: 80)
                TextField("Tag", text: $manager.tagFilter).frame(maxWidth: 120)
                TextField("Search", text: $manager.textSearch).frame(maxWidth: 160)
                Toggle("Regex", isOn: $manager.regexMode)
                Button("Export") {}
            }
            .padding(8).background(.bar)

            List(manager.filtered) { e in
                HStack {
                    Text(e.priority).font(.caption.bold()).frame(width: 20)
                    Text(e.tag).font(.caption).frame(width: 100, alignment: .leading)
                    Text(e.message).font(.caption)
                }
            }
        }
        .navigationTitle("Logcat")
    }
}
