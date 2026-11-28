use std::{
	env,
	path::{Path, PathBuf},
	process::Command,
};

use shipfitter::macos::MacApp;

const EXECUTABLE: &str = "tdsr-server";
// A menu bar app, so it gets no Dock icon or app menu. Without a usage description, macOS blocks
// the Apple Events that prism sends VoiceOver, and never asks.
const EXTRA_PLIST: &str = "\t<key>LSUIElement</key>\n\t<true/>\n\t<key>NSAppleEventsUsageDescription</key>\n\t<string>TDSR Server sends text to VoiceOver so it can speak it.</string>\n";

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().ok_or("xtask has no parent directory")?;
	let target_dir = env::var_os("CARGO_TARGET_DIR").map_or_else(|| root.join("target"), PathBuf::from);
	let release_dir = target_dir.join("release");
	let status = Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
		.args(["build", "--release", "--package", EXECUTABLE])
		.current_dir(root)
		.status()?;
	if !status.success() {
		return Err("cargo build failed".into());
	}
	let app = MacApp {
		name: "TDSR Server",
		identifier: "com.trypsynth.tdsr-server",
		executable: EXECUTABLE,
		version: env!("CARGO_PKG_VERSION"),
		icon: None,
		extra: EXTRA_PLIST,
	};
	let bundle = app.bundle(&release_dir, &release_dir.join(EXECUTABLE), &[], &[])?;
	println!("Built {}", bundle.display());
	Ok(())
}
