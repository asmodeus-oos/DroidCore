import SwiftUI

struct ContentView: View {
    @State private var selection: Route? = .overview
    @State private var showCommandPalette = false
    @State private var searchText = ""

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
                case .overview:
                    OverviewView()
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
        .toolbar {
            ToolbarItem(placement: .automatic) {
                Button("Command-K") { showCommandPalette = true }
                    .keyboardShortcut("k", modifiers: .command)
            }
        }
        .background(.ultraThinMaterial)
        .onAppear {
            for window in NSApplication.shared.windows {
                window.isOpaque = false
                window.backgroundColor = .clear
                window.titlebarAppearsTransparent = true
            }
        }
        .sheet(isPresented: $showCommandPalette) {
            VStack {
                Text("Command Palette").font(.subheadline.weight(.semibold))
                TextField("Search commands", text: $searchText).textFieldStyle(.roundedBorder)
                List(Route.allCases.filter { searchText.isEmpty || $0.title.localizedCaseInsensitiveContains(searchText) }) { route in
                    Button(route.title) { selection = route; showCommandPalette = false }
                }
            }
            .padding(6)
            .frame(width: 400, height: 300)
        }
    }
}
