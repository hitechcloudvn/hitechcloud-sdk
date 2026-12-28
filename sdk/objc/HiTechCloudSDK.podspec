Pod::Spec.new do |s|
  s.name         = "HiTechCloudSDK"
  s.version      = "2.3.0"
  s.summary      = "HiTechCloud hitechcloud-sdk SDK for Objective-C"
  s.homepage     = "https://github.com/hitechcloudvn/hitechcloud-sdk"
  s.license      = { :type => "MIT" }
  s.author       = "HiTechCloud"
  s.source       = { :git => "https://github.com/hitechcloudvn/hitechcloud-sdk.git", :tag => "v#{s.version}" }
  s.source_files = "Sources/**/*.{h,m}"
  s.platform     = :ios, "13.0"
  s.framework    = "Foundation"
end
