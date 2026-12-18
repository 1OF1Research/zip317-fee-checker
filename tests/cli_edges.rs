use std::process::Command;
fn run(args:&[&str])->(i32,String){let o=Command::new(env!("CARGO_BIN_EXE_zip317-fee-check")).args(args).output().unwrap();(o.status.code().unwrap(),String::from_utf8_lossy(&o.stdout).into_owned())}
#[test] fn malformed_numbers_and_keys_are_usage_refusals(){
 for args in [vec!["revision=3","tx_in_bytes=-1"],vec!["revision=3","tx_in_bytes=1_000"],vec!["revision=3","tx_in_bytes="],
  vec!["revision=3","tx_in_bytes= 160"],vec!["revision=3","bogus=1"],vec!["revision"],vec![],
  vec!["network=Mainnet","height=1"],vec!["network=mainnet"],vec!["height=1"],
  vec!["revision=3","height=18446744073709551616"],vec!["revision=3","tx_in_bytes=18446744073709551616"]]{
  assert_eq!(run(&args).0,2,"{args:?}");}
}
#[test] fn overflow_is_a_fee_refusal_not_a_wrap(){
 // u64::MAX orchard actions: action count fits, fee does not. Exit 1, no JSON.
 let (c,out)=run(&["revision=3","orchard_actions=18446744073709551615"]);
 assert_eq!(c,1); assert!(out.is_empty(),"{out}");
 // Largest orchard count whose 1000-zat fee still fits u64 is accepted.
 let (c,out)=run(&["revision=3","orchard_actions=18446744073709551"]);
 assert_eq!(c,0); assert!(out.contains("18446744073709551000"),"{out}");
 assert_eq!(run(&["revision=3","orchard_actions=18446744073709552"]).0,1);
}
