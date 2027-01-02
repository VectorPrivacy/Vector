# Rust loads these classes and calls them by name over JNI, which R8 cannot see.
-keep class io.vectorapp.** { *; }
# Mini App pages call these by name through window.ipc.
-keepclassmembers class * {
    @android.webkit.JavascriptInterface <methods>;
}
