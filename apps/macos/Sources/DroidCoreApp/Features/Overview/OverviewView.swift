import SwiftUI

struct OverviewView: View {
    @StateObject private var deviceManager = DeviceManager()

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 12) {
                Text("Overview").font(.subheadline.weight(.semibold))
                HStack(spacing: 8) {
                    metricCard("Devices", value: "\(deviceManager.devices.count)")
                    metricCard("Apps", value: "\(deviceManager.appTotal)")
                    metricCard("User Apps", value: "\(deviceManager.appUser)")
                }
                if let err = deviceManager.errorMessage {
                    Text(err).foregroundStyle(.red).font(.caption)
                }
                if let device = deviceManager.devices.first(where: { $0.state == .online }) {
                    GroupBox("Connected Device") {
                        VStack(alignment: .leading, spacing: 4) {
                            infoRow("Model", device.model ?? device.serial)
                            infoRow("Manufacturer", device.manufacturer)
                            if let info = device.info {
                                infoRow("Android", info.androidRelease)
                                infoRow("SDK", info.sdkLevel)
                                infoRow("Fingerprint", info.buildFingerprint)
                            }
                        }
                    }
                } else {
                    Text("No online devices").foregroundStyle(.secondary).font(.caption)
                }

                GroupBox("Phone Screen (Preview)") {
                    ZStack {
                        RoundedRectangle(cornerRadius: 24)
                            .fill(.black)
                            .frame(width: 120, height: 240)
                        Image("phone_preview", bundle: .module)
                            .resizable()
                            .scaledToFill()
                            .frame(width: 108, height: 228)
                            .clipShape(RoundedRectangle(cornerRadius: 18))
                    }
                    .frame(maxWidth: .infinity)
                }
            }
            .padding(6)
        }
        .navigationTitle("Overview")
        .onAppear { Task { await deviceManager.refresh() } }
    }

    private func metricCard(_ title: String, value: String) -> some View {
        VStack(spacing: 2) {
            Text(title).font(.caption).foregroundStyle(.secondary)
            Text(value).font(.subheadline.weight(.semibold))
        }
        .frame(maxWidth: .infinity)
        .padding(8)
        .background(.quaternary, in: RoundedRectangle(cornerRadius: 8))
    }

    private func infoRow(_ label: String, _ value: String?) -> some View {
        HStack {
            Text(label).font(.caption).foregroundStyle(.secondary)
            Spacer()
            Text(value ?? "—").font(.caption)
        }
    }
}
