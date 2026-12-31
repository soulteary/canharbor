// SPDX-License-Identifier: AGPL-3.0-or-later
use std::path::PathBuf;

// Cargo may put each integration test and the cdylib in separate unit output
// directories. Prefer the original shared deps directory when present.
pub fn ffi_dir() -> PathBuf {
    let executable = std::env::current_exe().unwrap();
    let dir = executable.parent().unwrap();
    let library = format!(
        "{}canharbor_ffi{}",
        std::env::consts::DLL_PREFIX,
        std::env::consts::DLL_SUFFIX
    );
    if dir.join(&library).is_file() {
        return dir.to_owned();
    }
    assert_eq!(dir.file_name().unwrap(), "out");
    let package = dir.parent().unwrap().parent().unwrap();
    assert_eq!(package.file_name().unwrap(), "canharbor-ffi");
    let mut candidates = std::fs::read_dir(package)
        .unwrap()
        .map(|unit| unit.unwrap().path().join("out"))
        .filter(|output| output.join(&library).is_file());
    let path = candidates.next().expect("missing canharbor-ffi cdylib");
    assert!(
        candidates.next().is_none(),
        "ambiguous canharbor-ffi builds, run cargo clean -p canharbor-ffi"
    );
    path
}
