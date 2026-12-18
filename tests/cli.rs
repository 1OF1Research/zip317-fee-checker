use std::process::Command;
fn run(args: &[&str]) -> (i32, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_zip317-fee-check")).args(args).output().unwrap();
    (o.status.code().unwrap(), String::from_utf8_lossy(&o.stdout).into_owned())
}
#[test] fn cli_refuses_silent_ignores() {
    for args in [
        vec!["revision=256","network=mainnet","height=3685000"],
        vec!["revision=256"],
        vec!["revision=0","network=mainnet","height=3685000"],
        vec!["revision=3","network=mainnet"],
        vec!["revision=3","height=1"],
        vec!["revision=2","revision=3"],
        vec!["revision=3","tx_in_bytes=160","tx_in_bytes=321"],
        vec!["revision=3","--v7","--v7","pq_in_bytes=800"],
        vec!["network=mainnet","network=testnet","height=1"],
    ] { assert_eq!(run(&args).0, 2, "{args:?}"); }
}
#[test] fn cli_good_shapes() {
    let (c, out) = run(&["network=mainnet","height=3428142","tx_in_bytes=150"]);
    assert_eq!(c, 0); assert!(out.contains("\"revision\":0"), "{out}");
    assert_eq!(run(&["network=mainnet","height=3428142","ironwood_actions=3"]).0, 1);
    let (c, out) = run(&["revision=3","--v7","legacy_in_bytes=179","pq_in_bytes=1505"]);
    assert_eq!(c, 0); assert!(out.contains("\"logical_actions\":3"), "{out}");
}

#[test] fn cli_names_zip_status_so_height_mode_is_not_silent() {
    for (h,want) in [("3428142","Active"),("3590000","Proposed"),("3685000","Draft")] {
        let (c,out)=run(&["network=mainnet",&format!("height={h}"),"tx_in_bytes=150"]);
        assert_eq!(c,0); assert!(out.contains(&format!("\"zip_status_2026_12_16\":\"{want}\"")),"{out}");
    }
}

#[cfg(unix)]
#[test] fn cli_refuses_non_utf8_and_v7_sprout() {
    use std::os::unix::ffi::OsStringExt;
    let o = Command::new(env!("CARGO_BIN_EXE_zip317-fee-check"))
        .arg("revision=3").arg(std::ffi::OsString::from_vec(vec![0xff, b'=', b'1']))
        .output().unwrap();
    assert_eq!(o.status.code().unwrap(), 2);
    assert_eq!(run(&["revision=3","--v7","joinsplits=1"]).0, 1);
    assert_eq!(run(&["revision=3","joinsplits=1"]).0, 0); // pre-v7 formula term kept
}
