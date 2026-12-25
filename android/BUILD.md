# Android APK build: success (upstream 511b1de)

```
---
[1m[94m17[0m [1m[94m|[0m fn wipe_credential_blob(bytes: &mut [u8]) {
   [1m[94m|[0m    [1m[33m^^^^^^^^^^^^^^^^^^^^[0m

[1m[33mwarning[0m[1m: function `map_secret_buffer_error` is never used[0m
  [1m[94m--> [0m/home/runner/work/Kira-Android/Kira-Android/rust/kira_host/src/credential_vault.rs:21:4
   [1m[94m|[0m
[1m[94m21[0m [1m[94m|[0m fn map_secret_buffer_error(error: SecretBufferError) -> CredentialVaultError {
   [1m[94m|[0m    [1m[33m^^^^^^^^^^^^^^^^^^^^^^^[0m

[1m[33mwarning[0m: `kira-host` (lib) generated 6 warnings
[1m[92m   Compiling[0m tauri-plugin-fs v2.3.0
[1m[92m   Compiling[0m tauri-plugin-notification v2.2.3
[1m[92m   Compiling[0m tauri-plugin-clipboard-manager v2.2.3
[1m[92m   Compiling[0m tauri-plugin-dialog v2.2.2
[1m[92m   Compiling[0m kira-desktop-app v0.1.0 (/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri)
[1m[92m   Compiling[0m tauri-runtime-wry v2.8.1
w: file:///home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-2.8.0/mobile/android/src/main/java/app/tauri/plugin/PluginMethodData.kt:11:23 Parameter 'methodDecorator' is never used
[1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 13.57s
[1m[32m        Info[0m symlinking lib "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/debug/libkira_mobile.so" in jniLibs dir "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/app/src/main/jniLibs/arm64-v8a"
[1m[32m        Info[0m "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/debug/libkira_mobile.so" requires shared lib "libandroid.so"
[1m[32m        Info[0m "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/debug/libkira_mobile.so" requires shared lib "libaaudio.so"
[1m[32m        Info[0m "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/debug/libkira_mobile.so" requires shared lib "libdl.so"
[1m[32m        Info[0m "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/debug/libkira_mobile.so" requires shared lib "liblog.so"
[1m[32m        Info[0m "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/debug/libkira_mobile.so" requires shared lib "libm.so"
[1m[32m        Info[0m "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/target/aarch64-linux-android/debug/libkira_mobile.so" requires shared lib "libc.so"
w: file:///home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-plugin-clipboard-manager-2.2.3/android/src/main/java/ClipboardPlugin.kt:62:7 'when' is exhaustive so 'else' is redundant here
w: file:///home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-plugin-clipboard-manager-2.2.3/android/src/main/java/ClipboardPlugin.kt:98:9 'when' is exhaustive so 'else' is redundant here
w: file:///home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-plugin-notification-2.2.3/android/src/main/java/NotificationSchedule.kt:99:7 'when' is exhaustive so 'else' is redundant here
w: file:///home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/app/src/main/java/com/kira/app/generated/RustWebView.kt:26:18 'setter for databaseEnabled: Boolean' is deprecated. Deprecated in Java

[Incubating] Problems report is available at: file:///home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 9.0.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/8.14.3/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.
    Finished 1 APK at:
        /home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk

```
