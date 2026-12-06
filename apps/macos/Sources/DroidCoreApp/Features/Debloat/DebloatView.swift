import SwiftUI

struct DebloatPackage: Identifiable {
    let id = UUID()
    let name: String
    let risk: String
    let recommendation: String
    let confidence: Int
    let reasons: [String]
    var action: String
}

@MainActor
final class DebloatManager: ObservableObject {
    @Published var profileName: String = "Samsung / Galaxy S23 / API 34"
    @Published var packages: [DebloatPackage] = []
    @Published var level: Int = 1 // 0 conservative 1 moderate 2 aggressive
    @Published var isScanning: Bool = false
    @Published var showConfirm: Bool = false
    @Published var report: String?

    func scan() async {
        isScanning = true
        try? await Task.sleep(nanoseconds: 400_000_000)
        packages = [
            DebloatPackage(name: "com.samsung.bloat", risk: "bloatware", recommendation: "remove", confidence: 85, reasons: ["manufacturer matched", "firmware matched"], action: "remove"),
            DebloatPackage(name: "com.google.essential", risk: "essential", recommendation: "keep", confidence: 95, reasons: ["core service"], action: "keep"),
            DebloatPackage(name: "com.unknown.app", risk: "unknown", recommendation: "review", confidence: 0, reasons: ["no catalog entry"], action: "review"),
            DebloatPackage(name: "com.optional.widget", risk: "optional", recommendation: "remove", confidence: 70, reasons: ["optional component"], action: "remove"),
        ]
        applyLevel()
        isScanning = false
    }

    func applyLevel() {
        for i in packages.indices {
            let risk = packages[i].risk
            let rec = packages[i].recommendation
            switch level {
            case 0:
                packages[i].action = (risk == "bloatware" && rec == "remove") ? "remove" : "keep"
            case 1:
                packages[i].action = (risk == "bloatware" || risk == "optional") && rec == "remove" ? "remove" : "keep"
            default:
                packages[i].action = rec == "remove" ? "remove" : "keep"
            }
            if risk == "unknown" { packages[i].action = "review" }
        }
    }

    func execute() async {
        // verify final state simulated
        report = "Removed \(packages.filter { $0.action == "remove" }.count) packages. Rollback: reinstall from APK library."
        showConfirm = false
    }
}

struct DebloatView: View {
    @StateObject private var manager = DebloatManager()

    var body: some View {
        VStack(spacing: 0) {
            HStack {
                Text("Device profile: \(manager.profileName)")
                Spacer()
                Picker("Level", selection: $manager.level) {
                    Text("Conservative").tag(0)
                    Text("Moderate").tag(1)
                    Text("Aggressive").tag(2)
                }
                .onChange(of: manager.level) { _ in manager.applyLevel() }
                Button("Scan") { Task { await manager.scan() } }
                    .disabled(manager.isScanning)
                Button("Apply") { manager.showConfirm = true }
                    .disabled(manager.packages.isEmpty)
            }
            .padding(8)
            .background(.bar)

            if manager.isScanning {
                ProgressView("Scanning…")
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else {
                List(manager.packages) { pkg in
                    HStack {
                        VStack(alignment: .leading) {
                            Text(pkg.name).font(.caption.weight(.semibold))
                            Text("Risk: \(pkg.risk) • Confidence: \(pkg.confidence)%")
                                .font(.caption).foregroundStyle(.secondary)
                            Text(pkg.reasons.joined(separator: ", "))
                                .font(.caption2).foregroundStyle(.secondary)
                        }
                        Spacer()
                        Text(pkg.action.uppercased())
                            .font(.caption.bold())
                            .foregroundStyle(pkg.action == "remove" ? .red : .green)
                    }
                }
            }

            if let report = manager.report {
                Text(report)
                    .padding(6)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .background(.green.opacity(0.1))
            }
        }
        .navigationTitle("Debloat Center")
        .alert("Confirm debloat?", isPresented: $manager.showConfirm) {
            Button("Cancel", role: .cancel) {}
            Button("Execute", role: .destructive) { Task { await manager.execute() } }
        } message: {
            Text("Review all packages before applying. This may remove apps.")
        }
    }
}
