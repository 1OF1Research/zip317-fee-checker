use std::process::Command;
fn run(args:&[&str])->(i32,String){let o=Command::new(env!("CARGO_BIN_EXE_zip317-fee-check")).args(args).output().unwrap();(o.status.code().unwrap(),String::from_utf8_lossy(&o.stdout).into_owned())}
const M:&str="18446744073709551615"; // u64::MAX
#[test] fn overflow_sums_refuse_never_wrap(){
 // Each term alone or summed past u64 actions/fee: exit 1, no JSON on stdout.
 let m=M;
 for args in [
  vec!["revision=3".into(),format!("joinsplits={m}")],                       // 2*MAX actions
  vec!["revision=3".into(),format!("sapling_spends={m}"),"orchard_actions=1".into()],
  vec!["revision=3".into(),format!("tx_in_bytes={m}")],                      // ceil/160, fee past u64
  vec!["revision=3".into(),format!("tx_out_bytes={m}")],
  vec!["revision=3".into(),"--v7".into(),format!("legacy_in_bytes={m}"),format!("pq_in_bytes={m}")], // 5T+P in u128
  vec!["revision=3".into(),"--v7".into(),format!("pq_outputs={m}")],         // 42*MAX in u128
  vec!["revision=3".into(),"--v7".into(),format!("tx_out_bytes={m}"),format!("pq_outputs={m}")],
  vec!["revision=0".into(),"orchard_actions=3689348814741911".into()],      // one past 5000-zat fit
 ]{let a:Vec<&str>=args.iter().map(|s|s.as_str()).collect();let(c,o)=run(&a);assert_eq!(c,1,"{args:?}");assert!(o.is_empty(),"{args:?} {o}");}
 // Largest Revision-0 (5000/action) count that fits is accepted exactly.
 let(c,o)=run(&["revision=0","orchard_actions=3689348814741910"]);
 assert_eq!(c,0);assert!(o.contains("\"conventional_fee_zatoshis\":18446744073709550000"),"{o}");
}
#[test] fn rounding_is_ceil_max_not_sum_and_grace(){
 // (args, actions, fee): output ceil edges, transparent/sapling max-not-sum,
 // v7 input-vs-output max, grace at 0/1/2, PQ allowance crossing a 34 edge.
 for (args,a,z) in [
  (vec!["revision=3","tx_out_bytes=34"],1,2000),(vec!["revision=3","tx_out_bytes=35"],2,2000),
  (vec!["revision=3","tx_out_bytes=68"],2,2000),(vec!["revision=3","tx_out_bytes=69"],3,3000),
  (vec!["revision=3","tx_in_bytes=480","tx_out_bytes=68"],3,3000),   // max(3,2) not 5
  (vec!["revision=3","sapling_spends=4","sapling_outputs=4"],4,4000),// max not 8
  (vec!["revision=3","sapling_spends=0","sapling_outputs=5"],5,5000),
  (vec!["revision=3"],0,2000),(vec!["revision=3","orchard_actions=1"],1,2000),
  (vec!["revision=3","orchard_actions=2"],2,2000),(vec!["revision=0"],0,10000),
  (vec!["revision=3","--v7","pq_in_bytes=800","tx_out_bytes=102"],3,3000), // max(1,3)
  (vec!["revision=3","--v7","tx_out_bytes=26","pq_outputs=1"],2,2000),     // 26+42=68 exact
  (vec!["revision=3","--v7","tx_out_bytes=27","pq_outputs=1"],3,3000),     // 69, one past
  (vec!["revision=3","--v7","legacy_in_bytes=1"],1,2000),                  // ceil(5/800)
  (vec!["revision=2","tx_in_bytes=1"],1,2000),
 ]{let(c,o)=run(&args);assert_eq!(c,0,"{args:?}");
   assert!(o.contains(&format!("\"logical_actions\":{a},")),"{args:?} {o}");
   assert!(o.contains(&format!("\"conventional_fee_zatoshis\":{z}}}")),"{args:?} {o}");}
}
#[test] fn every_revision_boundary_both_networks(){
 // -1 / at for NU6.3, Revision 2, NU8 on both networks, plus cross-network
 // confusion: mainnet NU8 height is still Revision 0 on testnet.
 for (net,h,rev) in [
  ("mainnet",3428142,0),("mainnet",3428143,1),("mainnet",3589999,1),("mainnet",3590000,2),
  ("mainnet",3684999,2),("mainnet",3685000,3),
  ("testnet",4133999,0),("testnet",4134000,1),("testnet",4465025,1),("testnet",4465026,2),
  ("testnet",4725999,2),("testnet",4726000,3),
  ("testnet",3685000,0),("mainnet",0,0),("testnet",0,0),
 ]{let(c,o)=run(&[&format!("network={net}"),&format!("height={h}"),"tx_in_bytes=150"]);
   assert_eq!(c,0,"{net} {h}");assert!(o.contains(&format!("\"revision\":{rev},")),"{net} {h} {o}");}
 // v7 one height before NU8, Ironwood one before NU6.3 (testnet): fee refusals.
 assert_eq!(run(&["network=mainnet","height=3684999","--v7","pq_in_bytes=800"]).0,1);
 assert_eq!(run(&["network=testnet","height=4133999","ironwood_actions=1"]).0,1);
 assert_eq!(run(&["network=testnet","height=4134000","ironwood_actions=1"]).0,0);
 // Far-future height pins current behaviour (Revision 3, Draft named); README
 // says recheck before use -- this is a named limit, not a settled claim.
 let(c,o)=run(&["network=mainnet",&format!("height={M}")]);
 assert_eq!(c,0);assert!(o.contains("\"revision\":3")&&o.contains("Draft"),"{o}");
}
#[test] fn cli_spoofs_are_usage_refusals(){
 for args in [
  vec!["revision=3=3"],vec!["revision=3","--v7=1"],vec!["=3"],vec![""],vec!["--"],
  vec!["REVISION=3"],vec![" revision=3"],vec!["revision=3 "],vec!["revision=0x3"],
  vec!["revision=3.0"],vec!["revision=3","tx_in_bytes=1e3"],vec!["revision=\u{663}"],
  vec!["network=mainnet","height=-1"],vec!["network=mainnet=","height=1"],
  vec!["network=","height=1"],vec!["network=regtest","height=1"],
  vec!["revision=3","positional"],vec!["revision=3","--v7","--v7=1"],
  vec!["revision=3","tx_in_bytes=160","tx_in_bytes"],vec!["revision=3","help"],
  vec!["--help"],vec!["revision=3","tx_in_bytes=\u{ff11}\u{ff16}\u{ff10}"],
 ]{let(c,o)=run(&args);assert_eq!(c,2,"{args:?}");assert!(o.is_empty(),"{args:?} {o}");}
 // Revision past the ZIP is a fee refusal (1), consistently for 4 and 255.
 assert_eq!(run(&["revision=4"]).0,1);assert_eq!(run(&["revision=255"]).0,1);
}
#[test] fn field_revision_mismatches_and_zero(){
 for args in [
  vec!["revision=3","legacy_in_bytes=1"],vec!["revision=3","pq_outputs=1"],
  vec!["revision=2","--v7"],vec!["revision=0","--v7","pq_in_bytes=1"],
  vec!["revision=3","--v7","tx_in_bytes=1"],vec!["revision=3","--v7","joinsplits=1"],
  vec!["revision=0","ironwood_actions=1"],
 ]{let(c,o)=run(&args);assert_eq!(c,1,"{args:?}");assert!(o.is_empty(),"{args:?}");}
 // Explicit zeros are absent, byte-identical output (zero carries no claim).
 assert_eq!(run(&["revision=3"]),run(&["revision=3","tx_in_bytes=0","orchard_actions=0","pq_in_bytes=0"]));
 assert_eq!(run(&["revision=3","--v7"]),run(&["revision=3","--v7","tx_in_bytes=0","joinsplits=0"]));
 // Exact whole JSON for one shape, no extra fields.
 assert_eq!(run(&["revision=3","--v7","legacy_in_bytes=179","pq_in_bytes=1505"]),
  (0,"{\"revision\":3,\"zip_status_2026_12_16\":\"Draft\",\"logical_actions\":3,\"conventional_fee_zatoshis\":3000}\n".to_string()));
}
