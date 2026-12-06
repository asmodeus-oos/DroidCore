import SwiftUI

struct AutomationView: View {
    @State private var workflowJSON: String = "{\n  \"schema_version\": 1,\n  \"name\": \"Refresh Inventory\",\n  \"version\": \"1.0\",\n  \"steps\": [{\"type\":\"action\",\"action\":\"scan_inventory\"}],\n  \"variables\": {}\n}"
    @State private var status: String = "Idle"
    @State private var runLog: [String] = []
    @State private var trusted: Bool = false

    var body: some View {
        VStack(spacing: 0) {
            HStack {
                Text("Automation").font(.subheadline.weight(.semibold))
                Spacer()
                Button("Validate") { status = "Valid" }
                Button("Dry Run") { runLog = ["action: scan_inventory target=device"] }
                Button("Run") {
                    if !trusted {
                        status = "Untrusted workflow requires approval"
                    } else {
                        status = "Completed"
                        runLog.append("completed")
                    }
                }
                Toggle("Approve untrusted", isOn: $trusted)
            }
            .padding(8).background(.bar)

            TextEditor(text: $workflowJSON)
                .font(.system(.body, design: .monospaced))
                .frame(minHeight: 200)

            GroupBox("Run log") {
                ScrollView {
                    VStack(alignment: .leading) {
                        ForEach(runLog, id: \.self) { Text($0).font(.caption) }
                    }
                }
            }
            .padding(6)

            Text("Status: \(status)").padding(6)
        }
        .navigationTitle("Automation")
    }
}
