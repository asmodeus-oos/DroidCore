import SwiftUI

struct TerminalView: View {
    @State private var device: String = "emulator-5554"
    @State private var command: String = ""
    @State private var output: String = ""
    @State private var history: [String] = []
    @State private var favorites: [String] = ["pm list packages", "dumpsys battery"]
    @State private var fontSize: CGFloat = 12
    @State private var showWarning = true

    var body: some View {
        VStack(spacing: 0) {
            HStack {
                Text("Device: \(device)").font(.caption.weight(.semibold))
                Spacer()
                Stepper("Font", value: $fontSize, in: 9...24)
            }
            .padding(8).background(.bar)

            if showWarning {
                Text("Warning: arbitrary commands can alter the device. Target device is fixed for this session.")
                    .font(.caption).foregroundStyle(.orange).padding(8)
            }

            ScrollView {
                Text(output)
                    .font(.system(size: fontSize, design: .monospaced))
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding(6)
            }
            .background(Color.black.opacity(0.9))
            .foregroundStyle(.green)

            HStack {
                TextField("Command", text: $command)
                    .textFieldStyle(.roundedBorder)
                    .onSubmit { runCommand() }
                Button("Run") { runCommand() }
                Button("Clear") { output = "" }
                Menu("Favorites") {
                    ForEach(favorites, id: \.self) { f in
                        Button(f) { command = f }
                    }
                }
            }
            .padding(8)
        }
        .navigationTitle("Terminal")
    }

    private func runCommand() {
        guard !command.trimmingCharacters(in: .whitespaces).isEmpty else { return }
        history.append(command)
        let cmd = command
        output += "$ \(cmd)\n"
        // Simulate execution
        output += "Command executed on \(device)\n"
        command = ""
    }
}
