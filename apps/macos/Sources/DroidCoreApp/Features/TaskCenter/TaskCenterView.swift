import SwiftUI

struct TaskCenterView: View {
    var body: some View {
        VStack {
            Text("Task Center").font(.title2.bold())
            Text("Active and queued operations will appear here.")
                .foregroundStyle(.secondary)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .navigationTitle("Tasks")
    }
}
