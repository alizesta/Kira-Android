# Android probe (kira-host, aarch64)

Upstream b037f32836901708cfea9f045c2614ef6c5e1d41, exit code 0.

```
---
    |
800 | fn append_png_chunk(
    |    ^^^^^^^^^^^^^^^^

warning: function `encode_png_bgra` is never used
   --> kira_host/src/capture.rs:816:4
    |
816 | fn encode_png_bgra(
    |    ^^^^^^^^^^^^^^^

warning: function `capture_approved_foreground_window` is never used
   --> kira_host/src/capture.rs:986:4
    |
986 | fn capture_approved_foreground_window(
    |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

warning: function `wipe_credential_blob` is never used
  --> kira_host/src/credential_vault.rs:17:4
   |
17 | fn wipe_credential_blob(bytes: &mut [u8]) {
   |    ^^^^^^^^^^^^^^^^^^^^

warning: function `map_secret_buffer_error` is never used
  --> kira_host/src/credential_vault.rs:21:4
   |
21 | fn map_secret_buffer_error(error: SecretBufferError) -> CredentialVaultError {
   |    ^^^^^^^^^^^^^^^^^^^^^^^

warning: `kira-host` (lib) generated 6 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 38.94s
```
