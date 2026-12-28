// swift-tools-version:5.9
// Swift Package for the HiTechCloud User API SDK. The sources live in sdk/swift/; this manifest sits at
// the repository root because SwiftPM resolves packages by git tag from the root:
//   .package(url: "https://github.com/hitechcloudvn/hitechcloud-sdk.git", from: "2.3.0")
import PackageDescription

let package = Package(
    name: "HiTechCloudSDK",
    platforms: [.iOS(.v15), .macOS(.v12), .tvOS(.v15), .watchOS(.v8)],
    products: [
        .library(name: "HiTechCloudSDK", targets: ["HiTechCloudSDK"]),
    ],
    targets: [
        .target(name: "HiTechCloudSDK", path: "sdk/swift/Sources/HiTechCloudSDK"),
        .testTarget(name: "HiTechCloudSDKTests", dependencies: ["HiTechCloudSDK"], path: "sdk/swift/Tests/HiTechCloudSDKTests"),
        .executableTarget(name: "HiTechCloudSDKExample", dependencies: ["HiTechCloudSDK"], path: "sdk/swift/Examples/Basic"),
    ]
)
