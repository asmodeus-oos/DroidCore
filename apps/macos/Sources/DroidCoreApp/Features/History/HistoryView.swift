import SwiftUI

struct HistoryEntry: Identifiable {
    let id = UUID()
    let device: String
    let operation: String
    let target: String
    let status: String
    let started: Date
}

struct HistoryView: View {
    @State private var entries: [HistoryEntry] = [
        HistoryEntry(device: "Pixel 7", operation: "install", target: "com.example", status: "success", started: .now)
    ]
    @State private var search: String = ""

    var body: some View {
        VStack(spacing: 0) {
            HStack {
                TextField("Search", text: $search).textFieldStyle(.roundedBorder)
                Button("Export JSON") {}
                Button("Export CSV") {}
            }.padding(8).background(.bar)
            List(entries.filter { search.isEmpty || $0.operation.contains(search) }) { e in
                HStack {
                    Text(e.operation)
                    Text(e.target).foregroundStyle(.secondary)
                    Spacer()
                    Text(e.status)
                }
            }
        }
        .navigationTitle("History")
    }
}
