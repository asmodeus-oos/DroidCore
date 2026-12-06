import SwiftUI

struct ScreenControlView: View {
    @State private var resolution: String = "1080p"
    @State private var bitrate: String = "8 Mbps"
    @State private var fps: String = "60"
    @State private var audio: Bool = true
    @State private var displaySize: String = "1080x2400"
    @State private var density: String = "420"
    @State private var showConfirm = false

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                GroupBox("scrcpy") {
                    HStack {
                        Button("Launch") {}
                        Button("Screenshot") {}
                        Button("Record") {}
                    }
                    Picker("Resolution", selection: $resolution) {
                        Text("720p").tag("720p"); Text("1080p").tag("1080p")
                    }
                    Picker("Bitrate", selection: $bitrate) {
                        Text("4 Mbps").tag("4 Mbps"); Text("8 Mbps").tag("8 Mbps")
                    }
                    Picker("FPS", selection: $fps) {
                        Text("30").tag("30"); Text("60").tag("60")
                    }
                    Toggle("Audio forwarding", isOn: $audio)
                }

                GroupBox("Device utilities") {
                    HStack {
                        Button("Reboot") { showConfirm = true }
                        Button("Recovery") {}
                        Button("Bootloader") {}
                    }
                    Grid(alignment: .leading) {
                        GridRow { Text("Display size").bold(); Text(displaySize) }
                        GridRow { Text("Density").bold(); Text(density) }
                    }
                    HStack {
                        Button("Change size") {}
                        Button("Change density") {}
                        Button("Restore original") {}
                    }
                }

                GroupBox("Status bar controls") {
                    Text("Supported controls available where permitted.").font(.caption)
                }
            }
            .padding(6)
        }
        .navigationTitle("Screen Control")
        .alert("Confirm reboot?", isPresented: $showConfirm) {
            Button("Cancel", role: .cancel) {}
            Button("Reboot", role: .destructive) {}
        }
    }
}
