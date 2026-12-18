# zip317-fee-check

Offline, dependency-free Rust checker for the ZIP 317 conventional wallet fee. No keys, no network.

    cargo test --offline

19 tests (8 unit + 11 CLI, including hostile overflow/rounding/boundary/CLI plants) in this tree. A prior internal oracle/mutant verification (2026-12-14) is not included in this tree, so no count from it is claimed here.

Status as read on zips.z.cash 2026-12-16: ZIP 317 Revision 0 and Revision 1 (NU6.3) Active, Revision 2 Proposed, Revision 3 (NU8) Draft; ZIP 280 Draft, NU8 testnet 4726000, mainnet 3685000 in the ZIP. Recheck release state before use: Draft can move, and node releases may lag the ZIP (Zebra rc.1 counts a 7,903-byte single-key post-quantum input as 50 actions under 160 bytes; the Draft 800-byte rule gives 10).

This is the ZIP wallet fee (1,000 zatoshis per logical action from Revision 2), not Zebra's 400/action relay floor. Height mode returns Revision 0 before NU6.3 (mainnet 3428143, testnet 4134000, ZIP 258 Final), so Ironwood counts there are refused. Block-template weight_ratio_cap and unpaid actions are outside this conventional-fee checker. Caller supplies sizes (count fields excluded, T includes sighashInfo; v7 tx_out_bytes is the size before this checker adds 42 bytes per pq_output, so do not include that allowance; an explicit zero field is the same as absent); no live node getstandardfee comparison; an empty shape returns the grace fee, not a valid-transaction claim; v7 JoinSplits are refused (no Sprout bundle in ZIP 280 Draft as read 2026-12-16), other validity is the caller's.

CLI output names the ZIP status read on 2026-12-16, so height mode never silently presents Proposed Revision 2 or Draft Revision 3 as settled. No licence is declared yet; a licence ruling is owed before any storage.
