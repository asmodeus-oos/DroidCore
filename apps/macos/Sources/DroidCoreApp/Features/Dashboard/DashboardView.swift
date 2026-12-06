import SwiftUI

struct DashboardView: View {
    @State private var isRefreshing = false
    @State private var lastUpdated = Date()

    var body: some View {
        ScrollView {
            VStack(spacing: 16) {
                HStack {
                    Text("Device Overview").font(.subheadline.weight(.semibold))
                    Spacer()
                    Button("Refresh") { refresh() }
                    Text("Updated \(lastUpdated.formatted(date: .omitted, time: .shortened))")
                        .font(.caption).foregroundStyle(.secondary)
                }

                LazyVGrid(columns: [GridItem(.flexible()), GridItem(.flexible()), GridItem(.flexible())], spacing: 12) {
                    card("Connection", value: "Online", icon: "wifi", color: .green)
                    card("Battery", value: "82%", icon: "battery.75", color: .green)
                    card("Storage", value: "64 / 128 GB", icon: "internaldrive", color: .blue)
                    card("Memory", value: "4.2 / 8 GB", icon: "memorychip", color: .orange)
                    card("CPU", value: "Unavailable", icon: "cpu", color: .gray)
                    card("Network", value: "Wi-Fi", icon: "network", color: .blue)
                }

                GroupBox("Storage") {
                    VStack(alignment: .leading) {
                        ProgressView(value: 0.5)
                        Text("64 GB used of 128 GB").font(.caption).foregroundStyle(.secondary)
                    }
                    .accessibilityLabel("Storage 50 percent used")
                }

                GroupBox("Memory") {
                    VStack(alignment: .leading) {
                        ProgressView(value: 0.52)
                        Text("4.2 GB used of 8 GB").font(.caption).foregroundStyle(.secondary)
                    }
                    .accessibilityLabel("Memory 52 percent used")
                }

                GroupBox("Battery") {
                    VStack(alignment: .leading) {
                        ProgressView(value: 0.82)
                        Text("82% • Charging • 30°C • Good").font(.caption).foregroundStyle(.secondary)
                    }
                    .accessibilityLabel("Battery 82 percent, charging")
                }

                GroupBox("Recent operations") {
                    VStack(alignment: .leading) {
                        Text("• Installed com.example.app").font(.caption)
                        Text("• Cleared cache com.bloatware").font(.caption)
                    }
                }

                GroupBox("Warnings") {
                    Text("No warnings").font(.caption).foregroundStyle(.secondary)
                }
            }
            .padding(6)
        }
    }

    private func card(_ title: String, value: String, icon: String, color: Color) -> some View {
        GroupBox {
            VStack(alignment: .leading, spacing: 4) {
                Image(systemName: icon).foregroundStyle(color)
                Text(title).font(.caption).foregroundStyle(.secondary)
                Text(value).font(.caption.weight(.semibold))
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .accessibilityElement(children: .combine)
        .accessibilityLabel("\(title): \(value)")
    }

    private func refresh() {
        isRefreshing = true
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) {
            lastUpdated = Date()
            isRefreshing = false
        }
    }
}
