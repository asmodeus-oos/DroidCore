import SwiftUI

struct ContentView: View {
    @State private var selection: Route? = .overview

    var body: some View {
        NavigationSplitView {
            List(Route.allCases, selection: $selection) { route in
                Label(route.title, systemImage: route.systemImage)
                    .tag(route)
            }
            .navigationTitle("DroidCore")
        } detail: {
            if let selection {
                switch selection {
                case .devices:
                    DevicesView()
                case .applications:
                    ApplicationsView()
                case .apkLibrary:
                    APKLibraryView()
                case .debloat:
                    DebloatView()
                case .permissions:
                    PermissionsView()
                case .processes:
                    ProcessesView()
                case .network:
                    NetworkView()
                case .files:
                    FilesView()
                case .terminal:
                    TerminalView()
                case .logcat:
                    LogcatView()
                case .screenControl:
                    ScreenControlView()
                case .automation:
                    AutomationView()
                case .history:
                    HistoryView()
                case .reports:
                    ReportsView()
                case .settings:
                    SettingsView()
                case .agent:
                    AgentView()
                case .diagnostics:
                    DiagnosticsView()
                default:
                    VStack {
                        Text(selection.title)
                            .font(.largeTitle.bold())
                        Text("Feature module placeholder")
                            .foregroundStyle(.secondary)
                    }
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                }
            } else {
                Text("Select a section")
                    .foregroundStyle(.secondary)
            }
        }
    }
}
