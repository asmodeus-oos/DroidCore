import SwiftUI

struct PairingView: View {
    @Environment(\.dismiss) private var dismiss
    @State private var host: String = ""
    @State private var port: String = "5555"
    @State private var pairingCode: String = ""
    @State private var mode: PairingMode = .code
    @State private var statusMessage: String?

    enum PairingMode: String, CaseIterable {
        case code = "Pairing Code"
        case qr = "QR Code"
    }

    var body: some View {
        VStack(spacing: 16) {
            Text("Pair Wireless Device")
                .font(.subheadline.weight(.semibold))
            Picker("Mode", selection: $mode) {
                ForEach(PairingMode.allCases, id: \.self) { m in
                    Text(m.rawValue).tag(m)
                }
            }
            .pickerStyle(.segmented)

            if mode == .code {
                codeEntry
            } else {
                qrEntry
            }

            if let msg = statusMessage {
                Text(msg).foregroundStyle(.secondary)
            }

            HStack {
                Button("Cancel") { dismiss() }
                Spacer()
                Button("Connect") { connect() }
                    .buttonStyle(.borderedProminent)
            }
        }
        .padding(6)
        .frame(width: 420)
    }

    private var codeEntry: some View {
        VStack(spacing: 8) {
            TextField("Device IP", text: $host)
                .accessibilityLabel("Device IP address")
            TextField("Port", text: $port)
                .accessibilityLabel("Device port")
            TextField("Pairing Code", text: $pairingCode)
                .accessibilityLabel("Pairing code")
        }
    }

    private var qrEntry: some View {
        VStack(spacing: 8) {
            Image(systemName: "qrcode")
                .font(.system(size: 120))
                .foregroundStyle(.secondary)
                .accessibilityLabel("QR code scanning placeholder")
            Text("Open the pairing QR code on the device and scan it with the camera.")
                .font(.caption)
                .foregroundStyle(.secondary)
                .multilineTextAlignment(.center)
        }
    }

    private func connect() {
        statusMessage = "Connecting to \(host):\(port)…"
        // Placeholder for real ADB pairing.
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) {
            statusMessage = "Paired successfully"
            dismiss()
        }
    }
}
