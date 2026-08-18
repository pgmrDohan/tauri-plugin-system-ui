// swift-tools-version:5.3

import PackageDescription

let package = Package(
    name: "tauri-plugin-system-ui",
    platforms: [
        .iOS(.v13)
    ],
    products: [
        .library(
            name: "tauri-plugin-system-ui",
            type: .static,
            targets: ["tauri-plugin-system-ui"]
        )
    ],
    dependencies: [
        .package(name: "Tauri", path: "../.tauri/tauri-api")
    ],
    targets: [
        .target(
            name: "tauri-plugin-system-ui",
            dependencies: [
                .product(name: "Tauri", package: "Tauri")
            ],
            path: "Sources"
        )
    ]
)
