use ahmcoin_core::{Ledger, SignedTransaction};
use std::env;
use std::fs;

fn usage() {
    eprintln!("AHMCOIN experimental local ledger CLI");
    eprintln!("Usage:");
    eprintln!("  ahmcoin-node init   --data <snapshot.json> [--producer-fee-percent <0..100>]");
    eprintln!("  ahmcoin-node status --data <snapshot.json>");
    eprintln!("  ahmcoin-node verify --data <snapshot.json>");
    eprintln!("  ahmcoin-node apply  --data <snapshot.json> --tx <signed-tx.json> --producer <ahm1...>");
    eprintln!("This is a local single-process development tool, not a P2P node or mainnet client.");
}

fn value(args: &[String], key: &str) -> Result<String, String> {
    let index = args.iter().position(|v| v == key)
        .ok_or_else(|| format!("missing required argument {key}"))?;
    args.get(index + 1).cloned().ok_or_else(|| format!("missing value after {key}"))
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(command) = args.first().map(String::as_str) else {
        usage();
        return Err("missing command".into());
    };
    let data = value(&args, "--data")?;
    match command {
        "init" => {
            if std::path::Path::new(&data).exists() {
                return Err(format!("refusing to overwrite existing state file: {data}"));
            }
            let fee = if args.iter().any(|v| v == "--producer-fee-percent") {
                value(&args, "--producer-fee-percent")?.parse::<u8>()
                    .map_err(|_| "producer fee must be an integer from 0 to 100".to_string())?
            } else { 70 };
            let ledger = Ledger::new(fee).map_err(|e| format!("invalid ledger config: {e:?}"))?;
            ledger.save_to_path(&data).map_err(|e| format!("cannot save state: {e:?}"))?;
            println!("Initialized empty local ledger at {data}");
            println!("Chain ID: {}", ahmcoin_core::signed_transaction::CHAIN_ID);
            println!("Producer fee share: {fee}%");
            println!("No coins were minted; no genesis allocation was created.");
        }
        "verify" => {
            let ledger = Ledger::load_from_path(&data)
                .map_err(|e| format!("snapshot verification failed: {e:?}"))?;
            println!("Snapshot valid.");
            println!("Accounts: {}", ledger.account_count());
            println!("Treasury: {} AHM base units", ledger.treasury_balance());
        }
        "status" => {
            let ledger = Ledger::load_from_path(&data)
                .map_err(|e| format!("cannot load state: {e:?}"))?;
            println!("AHMCOIN local ledger status");
            println!("Chain ID: {}", ahmcoin_core::signed_transaction::CHAIN_ID);
            println!("Accounts: {}", ledger.account_count());
            println!("Treasury: {} AHM base units", ledger.treasury_balance());
            println!("Producer fee share: {}%", ledger.producer_fee_percent());
        }
        "apply" => {
            let tx_path = value(&args, "--tx")?;
            let producer = value(&args, "--producer")?;
            let raw = fs::read(&tx_path).map_err(|e| format!("cannot read transaction: {e}"))?;
            let tx: SignedTransaction = serde_json::from_slice(&raw)
                .map_err(|e| format!("invalid transaction JSON: {e}"))?;
            let mut ledger = Ledger::load_from_path(&data)
                .map_err(|e| format!("cannot load state: {e:?}"))?;
            let split = ledger.apply_signed_transaction(&tx, &producer)
                .map_err(|e| format!("transaction rejected: {e:?}"))?;
            ledger.save_to_path(&data).map_err(|e| format!("cannot persist state: {e:?}"))?;
            println!("Transaction accepted and persisted: {}", tx.txid);
            println!("Producer fee: {} AHM base units", split.producer);
            println!("Treasury fee: {} AHM base units", split.treasury);
        }
        _ => {
            usage();
            return Err(format!("unknown command: {command}"));
        }
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error}");
        std::process::exit(2);
    }
}
