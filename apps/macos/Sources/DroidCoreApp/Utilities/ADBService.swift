import Foundation

struct ADBService {
    static let shared = ADBService()

    func locateADB() -> String? {
        let env = ProcessInfo.processInfo.environment
        if let home = env["DROIDCORE_ADB_HOME"] {
            let p = (home as NSString).appendingPathComponent("adb")
            if FileManager.default.isExecutableFile(atPath: p) { return p }
        }
        // Bundled in app resources.
        if let res = Bundle.main.resourceURL {
            let bundled = res.appendingPathComponent("platform-tools/platform-tools/adb").path
            if FileManager.default.isExecutableFile(atPath: bundled) { return bundled }
            let bundled2 = res.appendingPathComponent("platform-tools/adb").path
            if FileManager.default.isExecutableFile(atPath: bundled2) { return bundled2 }
        }
        // Project-managed location (relative to repo root when run from source tree).
        let project = "/Users/vlad/Desktop/adb_Control/tools/platform-tools/platform-tools/adb"
        if FileManager.default.isExecutableFile(atPath: project) { return project }
        // Common locations
        for p in ["/opt/homebrew/bin/adb", "/usr/local/bin/adb", "/Users/Shared/adb/adb"] {
            if FileManager.default.isExecutableFile(atPath: p) { return p }
        }
        // PATH
        if let path = env["PATH"] {
            for dir in path.split(separator: ":") {
                let p = "\(dir)/adb"
                if FileManager.default.isExecutableFile(atPath: p) { return p }
            }
        }
        return nil
    }

    func run(_ args: [String]) -> String {
        guard let adb = locateADB() else { return "" }
        let process = Process()
        process.executableURL = URL(fileURLWithPath: adb)
        process.arguments = args
        let pipe = Pipe()
        process.standardOutput = pipe
        process.standardError = Pipe()
        do {
            try process.run()
        } catch {
            return ""
        }
        let data = pipe.fileHandleForReading.readDataToEndOfFile()
        process.waitUntilExit()
        return String(data: data, encoding: .utf8) ?? ""
    }

    func fetchDevices() -> (devices: [Device], error: String?) {
        guard locateADB() != nil else {
            return ([], "ADB executable not found. Set DROIDCORE_ADB_HOME or install platform-tools.")
        }
        let output = run(["devices", "-l"])
        var devices: [Device] = []
        for line in output.split(separator: "\n") {
            let trimmed = line.trimmingCharacters(in: .whitespaces)
            if trimmed.isEmpty || trimmed.hasPrefix("List of devices") { continue }
            let parts = trimmed.split(whereSeparator: { $0 == " " || $0 == "\t" })
            guard parts.count >= 2 else { continue }
            let serial = String(parts[0])
            let stateToken = String(parts[1])
            let state: DeviceState
            switch stateToken {
            case "device": state = .online
            case "offline": state = .offline
            case "unauthorized": state = .unauthorized
            default: state = .error
            }
            let transport: DeviceTransport = serial.contains(":") ? .wifi : .usb
            var manufacturer: String?
            var model: String?
            if state == .online {
                manufacturer = run(["-s", serial, "shell", "getprop", "ro.product.manufacturer"])
                    .trimmingCharacters(in: .whitespacesAndNewlines)
                let m = run(["-s", serial, "shell", "getprop", "ro.product.model"])
                    .trimmingCharacters(in: .whitespacesAndNewlines)
                model = m.isEmpty ? nil : m
                manufacturer = manufacturer?.isEmpty == true ? nil : manufacturer
            }
            let info = state == .online ? DeviceInfo(
                androidRelease: run(["-s", serial, "shell", "getprop", "ro.build.version.release"]).trimmingCharacters(in: .whitespacesAndNewlines).nilIfEmpty,
                sdkLevel: run(["-s", serial, "shell", "getprop", "ro.build.version.sdk"]).trimmingCharacters(in: .whitespacesAndNewlines).nilIfEmpty,
                buildFingerprint: run(["-s", serial, "shell", "getprop", "ro.build.fingerprint"]).trimmingCharacters(in: .whitespacesAndNewlines).nilIfEmpty,
                battery: nil
            ) : nil
            devices.append(Device(serial: serial, manufacturer: manufacturer, model: model,
                                 transport: transport, state: state, info: info))
        }
        return (devices, nil)
    }

    func appCounts(for serial: String) -> (total: Int, user: Int, system: Int) {
        let all = run(["-s", serial, "shell", "pm", "list", "packages"])
        let user = run(["-s", serial, "shell", "pm", "list", "packages", "-3"])
        let system = run(["-s", serial, "shell", "pm", "list", "packages", "-s"])
        let totalCount = all.split(separator: "\n").filter { $0.hasPrefix("package:") }.count
        let userCount = user.split(separator: "\n").filter { $0.hasPrefix("package:") }.count
        let systemCount = system.split(separator: "\n").filter { $0.hasPrefix("package:") }.count
        return (totalCount, userCount, systemCount)
    }

    func screenshot(for serial: String) -> Data? {
        guard let adb = locateADB() else { return nil }
        let process = Process()
        process.executableURL = URL(fileURLWithPath: adb)
        process.arguments = ["-s", serial, "exec-out", "screencap", "-p"]
        let pipe = Pipe()
        process.standardOutput = pipe
        process.standardError = Pipe()
        do {
            try process.run()
        } catch {
            return nil
        }
        let data = pipe.fileHandleForReading.readDataToEndOfFile()
        process.waitUntilExit()
        return data.isEmpty ? nil : data
    }
}

private extension String {
    var nilIfEmpty: String? { isEmpty ? nil : self }
}
