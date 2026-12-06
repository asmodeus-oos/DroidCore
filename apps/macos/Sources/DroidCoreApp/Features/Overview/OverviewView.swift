import SwiftUI
import AppKit

struct OverviewView: View {
    @StateObject private var deviceManager = DeviceManager()
    @State private var timer: Timer?

    var body: some View {
        HStack(spacing: 8) {
            // Left column: metrics + device info
            VStack(alignment: .leading, spacing: 6) {
                Text("Overview").font(.subheadline.weight(.semibold))
                HStack(spacing: 6) {
                    metricCard("Devices", value: "\(deviceManager.devices.count)")
                    metricCard("Apps", value: "\(deviceManager.appTotal)")
                    metricCard("User", value: "\(deviceManager.appUser)")
                    metricCard("System", value: "\(deviceManager.appSystem)")
                }
                if let err = deviceManager.errorMessage {
                    Text(err).foregroundStyle(.red).font(.caption2)
                }
                if let device = deviceManager.devices.first(where: { $0.state == .online }) {
                    GroupBox("Device") {
                        VStack(alignment: .leading, spacing: 2) {
                            infoRow("Model", device.model ?? device.serial)
                            infoRow("Mfr", device.manufacturer)
                            if let info = device.info {
                                infoRow("Android", info.androidRelease)
                                infoRow("SDK", info.sdkLevel)
                            }
                        }
                    }
                } else {
                    Text("No online devices").foregroundStyle(.secondary).font(.caption2)
                }
                Spacer(minLength: 0)
            }
            .frame(maxWidth: 260)

            // Right: live phone screen
            VStack(spacing: 4) {
                Text("Live Screen").font(.caption.weight(.semibold)).foregroundStyle(.secondary)
                phoneFrame
            }
            .frame(maxWidth: .infinity)
        }
        .padding(6)
        .navigationTitle("Overview")
        .onAppear {
            Task { await deviceManager.refresh() }
            timer = Timer.scheduledTimer(withTimeInterval: 2.0, repeats: true) { _ in
                deviceManager.manualRefresh()
            }
        }
        .onDisappear {
            timer?.invalidate()
            timer = nil
        }
    }

    private var phoneFrame: some View {
        ZStack {
            RoundedRectangle(cornerRadius: 20)
                .fill(.black)
            if let data = deviceManager.screenshotData, let img = NSImage(data: data) {
                Image(nsImage: img)
                    .resizable()
                    .scaledToFit()
                    .clipShape(RoundedRectangle(cornerRadius: 16))
                    .padding(4)
            } else {
                VStack(spacing: 4) {
                    ProgressView()
                    Text("Capturing…").font(.caption2).foregroundStyle(.secondary)
                }
            }
        }
        .frame(maxWidth: 220, maxHeight: 460)
    }

    private func metricCard(_ title: String, value: String) -> some View {
        VStack(spacing: 0) {
            Text(title).font(.caption2).foregroundStyle(.secondary)
            Text(value).font(.caption.weight(.bold))
        }
        .frame(maxWidth: .infinity)
        .padding(4)
        .background(.quaternary, in: RoundedRectangle(cornerRadius: 6))
    }

    private func infoRow(_ label: String, _ value: String?) -> some View {
        HStack {
            Text(label).font(.caption2).foregroundStyle(.secondary)
            Spacer()
            Text(value ?? "—").font(.caption2)
        }
    }
}
