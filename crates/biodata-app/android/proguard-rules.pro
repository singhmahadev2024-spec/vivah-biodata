# The release build is minified by R8. Without these rules R8 removes or renames the methods the web
# UI calls through `window.AndroidNative` (they are only reachable from JavaScript), which made
# Print / Save / PDF / Share silently do nothing.
-keepattributes *Annotation*,InnerClasses,EnclosingMethod
-keep class dev.dioxus.main.** { *; }
-keepclassmembers class dev.dioxus.main.MainActivity$NativeBridge {
    @android.webkit.JavascriptInterface <methods>;
}
-keep class * extends android.content.BroadcastReceiver
