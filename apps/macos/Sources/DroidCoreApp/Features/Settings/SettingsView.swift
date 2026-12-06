import SwiftUI

struct SettingsView: View {
    @AppStorage("theme") private var theme: String = "system"
    @AppStorage("tableDensity") private var density: String = "comfortable"

    var body: some View {
        Form {
            Picker("Theme", selection: $theme) {
                Text("System").tag("system")
                Text("Light").tag("light")
                Text("Dark").tag("dark")
            }
            Picker("Table density", selection: $density) {
                Text("Comfortable").tag("comfortable")
                Text("Compact").tag("compact")
            }
            Section("Data") {
                Button("Export local data") {}
                Button("Delete local data", role: .destructive) {}
            }
        }
        .padding(6)
        .navigationTitle("Settings")
    }
}
