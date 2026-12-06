import SwiftUI

struct OverviewView: View {
    @StateObject private var deviceManager = DeviceManager()

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                Text("Overview").font(.title.bold())
                LazyVGrid(columns: [GridItem(.adaptive(minimum: 180))], spacing: 12) {
                    metricCard("Devices", value: "\(deviceManager.devices.count)")
                    metricCard("Applications", value: "0")
                    metricCard("Processes", value: "0")
                    metricCard("Network", value: "0")
                }
                if let err = deviceManager.errorMessage {
                    Text(err).foregroundStyle(.red).font(.caption)
                }
                Text("Recent activity will appear here.")
                    .foregroundStyle(.secondary)
            }
            .padding()
        }
        .navigationTitle("Overview")
        .onAppear { Task { await deviceManager.refresh() } }
    }

    private func metricCard(_ title: String, value: String) -> some View {
        VStack {
            Text(title).font(.headline)
            Text(value).font(.title2)
        }
        .frame(maxWidth: .infinity)
        .padding()
        .background(.quaternary, in: RoundedRectangle(cornerRadius: 12))
    }
}
