# Links open-vodozemac's prebuilt iOS library; nothing is compiled from Rust
# here. When CocoaPods reads this file, the XCFramework for this package
# version is downloaded from its GitHub Release and checked against the
# SHA-256 recorded in ../binaries.sha256 at the same release tag, so an app's
# builder needs no Rust toolchain.

require 'digest'
require 'fileutils'
require 'tmpdir'

package_root = File.expand_path('..', __dir__)
version = File.read(File.join(package_root, 'pubspec.yaml'))[/^version:\s*(\S+)/, 1]
archive = "open-vodozemac-ios-#{version}.zip"
checksums = File.join(package_root, 'binaries.sha256')
expected = File.exist?(checksums) &&
           File.readlines(checksums).map(&:split).find { |line| line[1] == archive }&.first
unless expected
  raise "open_vodozemac: binaries.sha256 records no #{archive}. " \
        "Depend on a release tag of open-vodozemac, such as ref: v#{version}."
end

libraries = File.join(__dir__, 'Frameworks', version)
verified = File.join(libraries, '.sha256')
unless File.exist?(verified) && File.read(verified).strip == expected
  url = "https://github.com/clusterz-eu/open-vodozemac/releases/download/v#{version}/#{archive}"
  Dir.mktmpdir do |download|
    zip = File.join(download, archive)
    system('curl', '--fail', '--silent', '--show-error', '--location', '--retry', '3',
           '--output', zip, url) or raise "open_vodozemac: could not download #{url}"
    actual = Digest::SHA256.file(zip).hexdigest
    unless actual == expected
      raise "open_vodozemac: #{archive} has SHA-256 #{actual}, but binaries.sha256 records #{expected}."
    end
    FileUtils.rm_rf(libraries)
    FileUtils.mkdir_p(libraries)
    system('unzip', '-q', zip, '-d', libraries) or raise "open_vodozemac: could not unpack #{archive}"
    File.write(verified, expected)
  end
end

xcframework = "${PODS_TARGET_SRCROOT}/Frameworks/#{version}/OpenVodozemac.xcframework"

Pod::Spec.new do |s|
  s.name             = 'open_vodozemac'
  s.version          = version
  s.summary          = 'Olm from vodozemac for Flutter, with a Swift entry point.'
  s.homepage         = 'https://github.com/clusterz-eu/open-vodozemac'
  s.license          = 'Apache-2.0'
  s.author           = 'open-vodozemac contributors'
  s.source           = { :path => '.' }
  s.source_files     = 'Classes/**/*'
  s.public_header_files = 'Classes/**/*.h'
  s.platform = :ios, '13.0'
  s.swift_version = '5.0'

  # The whole library is loaded, not just what the Swift code calls: the Dart
  # side looks its functions up by name at run time. This needs the app's
  # Podfile to keep `use_frameworks!`, Flutter's default.
  s.pod_target_xcconfig = {
    'DEFINES_MODULE' => 'YES',
    'EXCLUDED_ARCHS[sdk=iphonesimulator*]' => 'i386',
    'OTHER_LDFLAGS[sdk=iphoneos*]' => "-force_load \"#{xcframework}/ios-arm64/libopen_vodozemac.a\"",
    'OTHER_LDFLAGS[sdk=iphonesimulator*]' =>
      "-force_load \"#{xcframework}/ios-arm64_x86_64-simulator/libopen_vodozemac.a\"",
  }
end
