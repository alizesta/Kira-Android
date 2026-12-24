# Android APK build: failure

```
FAILURE: Build failed with an exception.

* Where:
Build file '/home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-plugin-fs-2.3.0/android/build.gradle.kts' line: 12

* What went wrong:
Script compilation error:

  Line 12:         targetSdk = 34
                   ^ Unresolved reference 'targetSdk'.

1 error

* Try:
--
       Error failed to build APK: Failed to assemble APK with /home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/gradlew --project-dir /home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android: command ["/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/gradlew", "--project-dir", "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android"] exited with code 1
---
This class is not used for the public extensions in AGP when android.newDsl=true, which is the default in AGP 9.0, and will be removed in AGP 10.0.
w: file:///home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-plugin-clipboard-manager-2.2.3/android/build.gradle.kts:30:5: 'fun LibraryExtension.kotlinOptions(configure: Action<DeprecatedKotlinJvmOptions>): Unit' is deprecated. Please migrate to the compilerOptions DSL. More details are here: https://kotl.in/u1r8ln.
w: file:///home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-plugin-clipboard-manager-2.2.3/android/build.gradle.kts:31:9: 'var jvmTarget: String' is deprecated. Please migrate to the compilerOptions DSL. More details are here: https://kotl.in/u1r8ln.
w: file:///home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-plugin-dialog-2.2.2/android/build.gradle.kts:6:1: 'fun Project.android(configure: Action<LibraryExtension>): Unit' is deprecated. Replaced by com.android.build.api.dsl.LibraryExtension.
This class is not used for the public extensions in AGP when android.newDsl=true, which is the default in AGP 9.0, and will be removed in AGP 10.0.
w: file:///home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-plugin-dialog-2.2.2/android/build.gradle.kts:30:5: 'fun LibraryExtension.kotlinOptions(configure: Action<DeprecatedKotlinJvmOptions>): Unit' is deprecated. Please migrate to the compilerOptions DSL. More details are here: https://kotl.in/u1r8ln.
w: file:///home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-plugin-dialog-2.2.2/android/build.gradle.kts:31:9: 'var jvmTarget: String' is deprecated. Please migrate to the compilerOptions DSL. More details are here: https://kotl.in/u1r8ln.
e: file:///home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-plugin-fs-2.3.0/android/build.gradle.kts:12:9: Unresolved reference 'targetSdk'.

[Incubating] Problems report is available at: file:///home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/build/reports/problems/problems-report.html

FAILURE: Build failed with an exception.

* Where:
Build file '/home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tauri-plugin-fs-2.3.0/android/build.gradle.kts' line: 12

* What went wrong:
Script compilation error:

  Line 12:         targetSdk = 34
                   ^ Unresolved reference 'targetSdk'.

1 error

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.9.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD FAILED in 1m
Configuration cache entry stored.
failed to build APK: Failed to assemble APK with /home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/gradlew --project-dir /home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android: command ["/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/gradlew", "--project-dir", "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android"] exited with code 1
       Error failed to build APK: Failed to assemble APK with /home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/gradlew --project-dir /home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android: command ["/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android/gradlew", "--project-dir", "/home/runner/work/Kira-Android/Kira-Android/ui/src-tauri/gen/android"] exited with code 1
```
