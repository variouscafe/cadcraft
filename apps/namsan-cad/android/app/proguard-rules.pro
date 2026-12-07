# Rust finds these classes and methods by name through JNI (see src/platform/): keep them all.
-keep class namsancad.suseona.com.** { *; }
-keepclasseswithmembernames class * { native <methods>; }
