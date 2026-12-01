#[cfg(windows)]
fn main() {
	extern crate embed_resource;

	println!("cargo:rerun-if-changed=./assets/assets.rc");
	println!("cargo:rerun-if-changed=./assets/favicon.ico");
	embed_resource::compile("./assets/assets.rc", embed_resource::NONE)
		.manifest_optional()
		.unwrap();

	set_windows_stack_size();
}

#[cfg(not(windows))]
fn main() {
	set_windows_stack_size();
}

// Windows gives the main thread a 1 MB stack, while Linux and macOS give it
// 8 MB. Unoptimised builds of the view tree need about 1 MB of stack when
// switching to AppState::Ready, which overflowed on Windows, so match the other
// platforms. This checks the target, not the host, so cross builds get it too.
fn set_windows_stack_size() {
	if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
		return;
	}
	match std::env::var("CARGO_CFG_TARGET_ENV").as_deref() {
		Ok("msvc") => println!("cargo:rustc-link-arg-bins=/STACK:8388608"),
		Ok("gnu") => println!("cargo:rustc-link-arg-bins=-Wl,--stack,8388608"),
		_ => {},
	}
}
