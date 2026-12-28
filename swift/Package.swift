// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathSpecial",
    products: [
        .library(name: "RiceMathSpecial", targets: ["RiceMathSpecial"]),
        .executable(name: "RiceMathSpecialExample", targets: ["RiceMathSpecialExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathSpecial", path: "Sources/CRiceMathSpecial"),
        .target(name: "RiceMathSpecial", dependencies: ["CRiceMathSpecial"]),
        .executableTarget(name: "RiceMathSpecialExample", dependencies: ["RiceMathSpecial"]),
        .testTarget(
            name: "RiceMathSpecialTests",
            dependencies: ["RiceMathSpecial"],
            path: "tests/RiceMathSpecialTests"),
    ],
    swiftLanguageModes: [.v6]
)
