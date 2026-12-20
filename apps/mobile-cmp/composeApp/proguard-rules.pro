# kotlinx.serialization 与 JNI 反射入口保留。
-keepattributes *Annotation*,InnerClasses,Signature,Exceptions
-keepclassmembers class **$$serializer { *; }
-keepclassmembers class ai.githubforksync.mobile.** {
    *** Companion;
    *** INSTANCE;
}
-keepclasseswithmembers class ai.githubforksync.mobile.** {
    kotlinx.serialization.KSerializer serializer(...);
}
-keep class ai.githubforksync.mobile.core.NativeBridge { *; }
-keep, includedescriptorclasses class org.rustls.platformverifier.** { *; }
-dontwarn org.jetbrains.annotations.**
