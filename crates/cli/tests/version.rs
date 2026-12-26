use std::process::Command;

fn poe2a() -> Command {
    Command::new(env!("CARGO_BIN_EXE_poe2a"))
}

#[test]
fn version_flag_prints_version() {
    let out = poe2a().arg("--version").output().unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout), "poe2a 0.1.0\n");
}

#[test]
fn unknown_args_exit_2() {
    let out = poe2a().output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("usage: poe2a"));
}
