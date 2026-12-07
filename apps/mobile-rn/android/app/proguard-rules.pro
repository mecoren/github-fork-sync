# Add project specific ProGuard rules here.
# By default, the flags in this file are appended to flags specified
# in /usr/local/Cellar/android-sdk/24.3.3/tools/proguard/proguard-android.txt
# You can edit the include path and order by changing the proguardFiles
# directive in build.gradle.
#
# For more details, see
#   http://developer.android.com/guide/developing/tools/proguard.html

# Add any project specific keep options here:

# Rust C ABI / TurboModule 入口由 JSI 按名称查找，不能被 R8 重命名或裁掉。
-keep class ai.githubforksync.rn.NativeGfsCoreSpec { *; }
-keep class ai.githubforksync.rn.NativeGfsCoreModule { *; }
-keep class ai.githubforksync.rn.NativeGfsCorePackage { *; }
-keepclasseswithmembers class ai.githubforksync.rn.NativeGfsCoreModule {
    native <methods>;
}
