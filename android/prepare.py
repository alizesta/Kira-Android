"""Turn the mirrored desktop Tauri crate into an Android one, in the CI checkout only."""
import json
import pathlib
import re
import shutil

tauri = pathlib.Path("ui/src-tauri")
shutil.copy("android/lib.rs", tauri / "src/lib.rs")
shutil.copy("android/keystore.rs", tauri / "src/keystore.rs")

cargo = (tauri / "Cargo.toml").read_text()
cargo = cargo.replace('"tray-icon", ', "")
cargo = re.sub(r"(?m)^tauri-plugin-global-shortcut.*\n", "", cargo)
# Used by the Android Keystore vault.
cargo, count = re.subn(r"(?m)^(kira-app = .*)$", r'\1\nkira-core = { path = "../../rust/kira-core" }\njni = "0.21"', cargo)
assert count == 1, "kira-app dependency not found"
cargo = cargo.replace("[[bin]]", '[lib]\nname = "kira_mobile"\ncrate-type = ["staticlib", "cdylib", "rlib"]\n\n[[bin]]', 1)
(tauri / "Cargo.toml").write_text(cargo)
(tauri / "src/main.rs").write_text("fn main() {\n    kira_mobile::run();\n}\n")

config = json.loads((tauri / "tauri.conf.json").read_text())
config["identifier"] = "com.kira.app"
config["app"]["windows"] = [{"label": "main", "title": "Kira"}]
config["bundle"].pop("resources", None)
config["bundle"]["targets"] = "all"
# AAudio (libaaudio), used for voice, exists from API 26.
config["bundle"]["android"] = {"minSdkVersion": 26}
(tauri / "tauri.conf.json").write_text(json.dumps(config, indent=2))

capability = json.loads((tauri / "capabilities/main-window.json").read_text())
capability.pop("$schema", None)
capability["permissions"] = [
    p for p in capability["permissions"]
    if p.startswith(("allow-kira-host", "core:event", "clipboard-manager", "dialog", "fs", "notification"))
]
(tauri / "capabilities/main-window.json").write_text(json.dumps(capability, indent=2))
(tauri / "capabilities/companion-window.json").unlink()

build = (tauri / "build.rs").read_text()
build = re.sub(r"commands\(&\[[^\]]*\]\)", 'commands(&["kira_host_dispatch"])', build)
(tauri / "build.rs").write_text(build)

# Gradle calls `npm run tauri` while building the APK, so the script must exist.
package_path = pathlib.Path("ui/package.json")
package = json.loads(package_path.read_text())
package["scripts"]["tauri"] = "tauri"
package_path.write_text(json.dumps(package, indent=2))
