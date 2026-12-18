//! ZIP 317 conventional-fee checker across Revisions 0-3, with the NU8
//! Revision 3 v7 rule. Policy, not consensus: ZIP 317 says wallets SHOULD
//! pay this fee. Inputs are public transaction sizes and counts only; no
//! keys, no network, no dependencies. Sources: https://zips.z.cash/zip-0317.html
//! and https://zips.z.cash/zip-0280 (status re-read 2026-12-16).
//!
//! Revision choice: by height when --network/--height are given, else by
//! --revision. Heights: Revision 1 (NU6.3, ZIP 258 Final) from 3428143
//! mainnet / 4134000 testnet; Revision 2 from 3590000 mainnet / 4465026 testnet
//! (ZIP 317, updated 2026-12-11); NU8 testnet 4726000 (ZIP 280 Draft; no activation claim here),
//! mainnet 3685000 (ZIP 280 read firsthand 2026-12-14, Draft; testnet
//! 4726000, branch 0x42E13092). This is the ZIP wallet fee (1000/action
//! from Revision 2), NOT Zebra's current 400/action mempool relay floor
//! (getstandardfee still recommends 1000; Zebra source read 2026-12-14).
//! ZIP 317 status as read 2026-12-16: Revision 2 Proposed, Revision 3
//! Draft. Height mode returns Revision 0 before NU6.3, so Ironwood counts
//! there are refused. Block-template weight_ratio_cap / unpaid actions are
//! outside this conventional-fee checker.
use std::process::ExitCode;

#[derive(Default, Clone, Copy)]
pub struct Tx {
    pub v7: bool,
    pub tx_in_bytes: u64,        // pre-v7 tx_in field size
    pub tx_out_bytes: u64,       // tx_out field size (v7: effecting data only)
    pub legacy_in_bytes: u64,    // v7 T: effecting+auth incl. sighashInfo, no count fields
    pub pq_in_bytes: u64,        // v7 P
    pub pq_outputs: u64,         // v7: +42 bytes each to tx_out size
    pub joinsplits: u64, pub sapling_spends: u64, pub sapling_outputs: u64,
    pub orchard_actions: u64, pub ironwood_actions: u64,
}

fn ceil_div(a: u128, b: u128) -> u128 { if a == 0 { 0 } else { (a + b - 1) / b } }

pub fn revision_for(network: &str, height: u64) -> Result<u8, String> {
    let (nu63, rev2, nu8) = match network {
        "mainnet" => (3_428_143, 3_590_000, 3_685_000),
        "testnet" => (4_134_000, 4_465_026, 4_726_000),
        n => return Err(format!("unknown network {n}")),
    };
    Ok(if height >= nu8 { 3 } else if height >= rev2 { 2 }
       else if height >= nu63 { 1 } else { 0 })
}

/// Returns (logical_actions, conventional_fee_zatoshis).
pub fn fee(tx: &Tx, revision: u8) -> Result<(u64, u64), String> {
    if revision > 3 { return Err(format!("revision {revision} is not in ZIP 317 as read 2026-12-16")); }
    if tx.v7 && revision < 3 { return Err("v7 transactions arrive with NU8 / Revision 3".into()); }
    if tx.v7 && tx.tx_in_bytes != 0 {
        return Err("v7 uses legacy_in_bytes/pq_in_bytes, not tx_in_bytes".into());
    }
    if tx.v7 && tx.joinsplits != 0 {
        return Err("v7 has no Sprout bundle in ZIP 280 Draft as read 2026-12-16".into());
    }
    if !tx.v7 && (tx.legacy_in_bytes | tx.pq_in_bytes | tx.pq_outputs) != 0 {
        return Err("legacy/PQ v7 fields were given for a pre-v7 transaction".into());
    }
    let transparent: u128 = if tx.v7 {
        let inputs = ceil_div(5 * tx.legacy_in_bytes as u128 + tx.pq_in_bytes as u128, 800);
        let out_bytes = tx.tx_out_bytes as u128 + 42 * tx.pq_outputs as u128;
        inputs.max(ceil_div(out_bytes, 34))
    } else {
        let in_size: u128 = if revision >= 3 { 160 } else { 150 };
        ceil_div(tx.tx_in_bytes as u128, in_size).max(ceil_div(tx.tx_out_bytes as u128, 34))
    };
    let actions = transparent
        + 2 * tx.joinsplits as u128
        + tx.sapling_spends.max(tx.sapling_outputs) as u128
        + tx.orchard_actions as u128
        + if revision >= 1 { tx.ironwood_actions as u128 } else { 0 };
    if revision == 0 && tx.ironwood_actions != 0 {
        return Err("Ironwood actions do not exist before Revision 1".into());
    }
    let marginal: u128 = if revision >= 2 { 1_000 } else { 5_000 };
    let zats = marginal * actions.max(2);
    Ok((u64::try_from(actions).map_err(|_| "action count overflows u64")?,
        u64::try_from(zats).map_err(|_| "fee overflows u64")?))
}

fn main() -> ExitCode {
    let mut tx = Tx::default(); let mut revision: Option<u8> = None;
    let mut network: Option<String> = None; let mut height: Option<u64> = None;
    let mut seen = std::collections::HashSet::new();
    for arg in std::env::args_os().skip(1) {
        let Ok(arg) = arg.into_string() else {
            eprintln!("arguments must be UTF-8"); return ExitCode::from(2); };
        let key = arg.split('=').next().unwrap_or("").to_string();
        if !seen.insert(key.clone()) {
            eprintln!("duplicate key {key}"); return ExitCode::from(2); }
        if arg == "--v7" { tx.v7 = true; continue; }
        let Some((k, v)) = arg.split_once('=') else {
            eprintln!("expected key=value or --v7, got {arg}"); return ExitCode::from(2); };
        if k == "network" { network = Some(v.into()); continue; }
        let Ok(n) = v.parse::<u64>() else { eprintln!("{k} needs a whole number"); return ExitCode::from(2); };
        match k {
            "revision" => match u8::try_from(n) {
                Ok(r) => revision = Some(r),
                Err(_) => { eprintln!("revision {n} is out of range"); return ExitCode::from(2); } },
            "height" => height = Some(n),
            "tx_in_bytes" => tx.tx_in_bytes = n, "tx_out_bytes" => tx.tx_out_bytes = n,
            "legacy_in_bytes" => tx.legacy_in_bytes = n, "pq_in_bytes" => tx.pq_in_bytes = n,
            "pq_outputs" => tx.pq_outputs = n, "joinsplits" => tx.joinsplits = n,
            "sapling_spends" => tx.sapling_spends = n, "sapling_outputs" => tx.sapling_outputs = n,
            "orchard_actions" => tx.orchard_actions = n, "ironwood_actions" => tx.ironwood_actions = n,
            _ => { eprintln!("unknown key {k}"); return ExitCode::from(2); }
        }
    }
    if revision.is_some() && (network.is_some() || height.is_some()) {
        eprintln!("give revision=N alone, or network and height, not both");
        return ExitCode::from(2);
    }
    let rev = match (revision, &network, height) {
        (Some(r), _, _) => r,
        (None, Some(n), Some(h)) => match revision_for(n, h) {
            Ok(r) => r, Err(e) => { eprintln!("{e}"); return ExitCode::from(2); } },
        _ => { eprintln!("give revision=N, or network=mainnet|testnet height=H"); return ExitCode::from(2); }
    };
    match fee(&tx, rev) {
        Ok((a, z)) => { let status = match rev { 0|1 => "Active", 2 => "Proposed", _ => "Draft" };
            println!("{{\"revision\":{rev},\"zip_status_2026_12_16\":\"{status}\",\"logical_actions\":{a},\"conventional_fee_zatoshis\":{z}}}");
            ExitCode::SUCCESS }
        Err(e) => { eprintln!("refused: {e}"); ExitCode::from(1) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn zip317_worked_example_and_its_edge() {
        // ZIP 317 Rev 3: 179 legacy + 1505 PQ bytes = 3 input actions; one more PQ byte = 4.
        let t = Tx { v7: true, legacy_in_bytes: 179, pq_in_bytes: 1505, ..Default::default() };
        assert_eq!(fee(&t, 3).unwrap(), (3, 3_000));
        let t = Tx { pq_in_bytes: 1506, ..t };
        assert_eq!(fee(&t, 3).unwrap(), (4, 4_000));
    }
    #[test] fn bonsai_single_key_input_is_ten_actions() {
        // ZIP 317 rationale: a 7,903-byte single-key Bonsai input counts as ten.
        let t = Tx { v7: true, pq_in_bytes: 7_903, ..Default::default() };
        assert_eq!(fee(&t, 3).unwrap(), (10, 10_000));
    }
    #[test] fn revision_boundaries_change_real_fees() {
        let t = Tx { tx_in_bytes: 151, tx_out_bytes: 34, ..Default::default() };
        assert_eq!(fee(&t, 1).unwrap(), (2, 10_000)); // 150-byte divisor, 5000/action, grace 2
        assert_eq!(fee(&t, 2).unwrap(), (2, 2_000));  // marginal fee drops
        assert_eq!(fee(&t, 3).unwrap(), (1, 2_000));  // 160-byte divisor; grace still pays 2
        let big = Tx { tx_in_bytes: 1_600, ..Default::default() };
        assert_eq!(fee(&big, 2).unwrap().0, 11);      // ceil(1600/150)
        assert_eq!(fee(&big, 3).unwrap().0, 10);      // ceil(1600/160), all versions
    }
    #[test] fn pools_grace_and_pq_outputs() {
        assert_eq!(fee(&Tx::default(), 3).unwrap(), (0, 2_000)); // grace floor, empty shape
        let t = Tx { sapling_spends: 1, sapling_outputs: 3, orchard_actions: 2,
            ironwood_actions: 2, joinsplits: 1, ..Default::default() };
        assert_eq!(fee(&t, 3).unwrap(), (3 + 2 + 2 + 2, 9_000));
        let t = Tx { v7: true, pq_outputs: 1, ..Default::default() };
        assert_eq!(fee(&t, 3).unwrap().0, 2); // ceil(42/34)
        let t = Tx { v7: true, legacy_in_bytes: 160, tx_out_bytes: 200, ..Default::default() };
        assert_eq!(fee(&t, 3).unwrap().0, 6); // output term ceil(200/34) wins
    }
    #[test] fn heights_and_refusals() {
        assert_eq!(revision_for("mainnet", 3_589_999).unwrap(), 1);
        assert_eq!(revision_for("mainnet", 3_590_000).unwrap(), 2);
        assert_eq!(revision_for("mainnet", 3_685_000).unwrap(), 3);
        assert_eq!(revision_for("testnet", 4_726_000).unwrap(), 3);
        assert!(revision_for("regtest", 1).is_err());
        assert!(fee(&Tx { v7: true, ..Default::default() }, 2).is_err());
        assert!(fee(&Tx { pq_in_bytes: 1, ..Default::default() }, 3).is_err());
        assert!(fee(&Tx { ironwood_actions: 1, ..Default::default() }, 0).is_err());
        assert!(fee(&Tx::default(), 4).is_err());
        assert!(fee(&Tx { orchard_actions: u64::MAX, ..Default::default() }, 3).is_err()); // fee overflow
        assert!(fee(&Tx { v7: true, tx_in_bytes: 160, ..Default::default() }, 3).is_err());
    }
    #[test] fn zebra_source_constants_2026_12_14() {
        // Zebra zip317.rs read 2026-12-14: 150 pre-NU8, 160 NU8, 800 PQ,
        // weight 5, 34-byte outputs, 42-byte PQ outputs, grace 2 -- same
        // logical actions here. Fee differs by design: Zebra relay floor
        // 400/action, ZIP wallet fee 1000/action from Revision 2.
        assert_eq!(fee(&Tx { tx_in_bytes: 150, ..Default::default() }, 2).unwrap().0, 1);
        assert_eq!(fee(&Tx { tx_in_bytes: 160, ..Default::default() }, 3).unwrap().0, 1);
        assert_eq!(fee(&Tx { v7: true, pq_in_bytes: 800, ..Default::default() }, 3).unwrap(), (1, 2_000));
        assert_eq!(fee(&Tx { v7: true, pq_in_bytes: 801, ..Default::default() }, 3).unwrap().0, 2);
        // rc.1 notes (160-only, pre-800 draft) said 50 actions for a
        // single-key PQ spend; the 800 rule gives 10 for 7,903 bytes.
        assert_eq!((7_903u64).div_ceil(160), 50);
    }
    #[test] fn nu63_boundary_returns_revision_zero() {
        // ZIP 258 Final, read 2026-12-14: NU6.3 mainnet 3428143, testnet 4134000.
        assert_eq!(revision_for("mainnet", 0).unwrap(), 0);
        assert_eq!(revision_for("mainnet", 3_428_142).unwrap(), 0);
        assert_eq!(revision_for("mainnet", 3_428_143).unwrap(), 1);
        assert_eq!(revision_for("testnet", 4_133_999).unwrap(), 0);
        assert_eq!(revision_for("testnet", 4_134_000).unwrap(), 1);
        let t = Tx { ironwood_actions: 3, ..Default::default() };
        assert!(fee(&t, revision_for("mainnet", 3_428_142).unwrap()).is_err());
        assert_eq!(fee(&t, revision_for("mainnet", 3_428_143).unwrap()).unwrap(), (3, 15_000));
    }
    #[test] fn exact_multiple_edges() {
        for (rev, d) in [(0u8,150u64),(1,150),(2,150),(3,160)] {
            for k in 1..=8u64 {
                assert_eq!(fee(&Tx{tx_in_bytes:k*d,..Default::default()},rev).unwrap().0,k);
                assert_eq!(fee(&Tx{tx_in_bytes:k*d+1,..Default::default()},rev).unwrap().0,k+1);
            }
        }
        // 5T+P exactly on 800 multiples, and one byte past
        for (t,p,want) in [(160,0,1),(0,800,1),(0,801,2),(179,1505,3),(320,800,3),(320,801,4)] {
            assert_eq!(fee(&Tx{v7:true,legacy_in_bytes:t,pq_in_bytes:p,..Default::default()},3).unwrap().0,want);
        }
    }
}
