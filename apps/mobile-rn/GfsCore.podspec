Pod::Spec.new do |s|
  s.name = 'GfsCore'
  s.version = '0.1.0'
  s.summary = 'Rust gfs-state bridge for the React Native mobile app.'
  s.homepage = 'https://github.com/mecoren/github-fork-sync'
  s.license = { :type => 'MIT' }
  s.author = { 'github-fork-sync' => 'noreply@example.com' }
  s.source = { :path => '.' }
  s.source_files = 'ios/GfsCore/**/*.{h,m,mm}'
  s.resources = 'ios/Fonts/*.ttf'
  s.vendored_frameworks = 'ios/Rust/GfsFFI.xcframework'
  s.requires_arc = true
  s.library = 'c++'
  s.pod_target_xcconfig = {
    'CLANG_CXX_LANGUAGE_STANDARD' => 'c++20',
    'DEFINES_MODULE' => 'YES'
  }
  s.dependency 'React-Core'
  s.dependency 'ReactCodegen'
end
