// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "DroidCoreMacOS",
    platforms: [.macOS(.v14)],
    products: [
        .executable(name: "DroidCore", targets: ["DroidCoreApp"])
    ],
    targets: [
        .executableTarget(
            name: "DroidCoreApp",
            path: "Sources/DroidCoreApp",
            resources: [
                .process("Resources")
            ],
            swiftSettings: [
                .enableUpcomingFeature("StrictConcurrency")
            ]
        ),
        .testTarget(
            name: "DroidCoreAppTests",
            dependencies: ["DroidCoreApp"],
            path: "Tests/DroidCoreAppTests"
        )
    ]
)
