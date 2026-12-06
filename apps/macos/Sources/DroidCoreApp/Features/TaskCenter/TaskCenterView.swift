import SwiftUI

struct TaskCenterView: View {
    var body: some View {
        VStack {
            Text("Task Center").font(.subheadline.weight(.semibold))
            Text("Active and queued operations will appear here.")
                .foregroundStyle(.secondary)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .navigationTitle("Tasks")
    }
}
