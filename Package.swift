// swift-tools-version:5.9
// Root manifest so Swift Package Manager can install this repository by URL + semver tag
// (Xcode: File → Add Package Dependencies → https://github.com/hitechcloudvn/hitechcloud-sdk).
// The sources stay in sdk/swift; sdk/swift/Package.swift is kept for local development.
import PackageDescription

let package = Package(
    name: "HiTechCloudSDK",
    platforms: [.macOS(.v12), .iOS(.v15)],
    products: [.library(name: "HiTechCloudSDK", targets: ["HiTechCloudSDK"])],
    targets: [
        .target(name: "HiTechCloudSDK", path: "sdk/swift/Sources/HiTechCloudSDK"),
    ]
)
