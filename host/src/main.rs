use std::{env, fs, path::PathBuf, str::FromStr, time::Instant};

use methods::{F_ITER_ELF, F_ITER_ID};
use risc0_zkvm::{default_prover, ExecutorEnv, Receipt};

fn parse_u32_auto(s: &str) -> Result<u32, String> {
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u32::from_str_radix(hex, 16).map_err(|e| e.to_string())
    } else {
        u32::from_str(s).map_err(|e| e.to_string())
    }
}

fn prove(u0: u32, iters: u32) -> anyhow::Result<(Receipt, (u32, u32, u32), f64, f64)> {
    let mut builder = ExecutorEnv::builder();
    builder.write(&u0)?;      // public input u0
    builder.write(&iters)?;   // public input iteration count
    let env = builder.build()?; // -> ExecutorEnv

    let prover = default_prover();

    let t0 = Instant::now();

    let prove_info = prover.prove(env, F_ITER_ELF)?;
    let prove_sec = t0.elapsed().as_secs_f64();

    // Verify with the image ID
    let tv = Instant::now();
    prove_info.receipt.verify(F_ITER_ID)?;
    let verify_sec = tv.elapsed().as_secs_f64();

    let out: (u32, u32, u32) = prove_info
        .receipt
        .journal
        .decode()
        .expect("decode journal");

    Ok((prove_info.receipt, out, prove_sec, verify_sec))
}

fn save_receipt(path: &PathBuf, r: &Receipt) -> anyhow::Result<usize> {
    let bytes = bincode::serialize(r)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, &bytes)?;
    Ok(bytes.len())
}

fn load_receipt(path: &PathBuf) -> anyhow::Result<Receipt> {
    let bytes = fs::read(path)?;
    let r: Receipt = bincode::deserialize(&bytes)?;
    Ok(r)
}

fn main() -> anyhow::Result<()> {
    // Prove:   target/release/f_iter <u> [iters=65536] [out_file]
    // Verify:  target/release/f_iter --verify <receipt_file>
    let args: Vec<String> = env::args().collect();

    if args.len() >= 2 && args[1] == "--verify" {
        if args.len() < 3 {
            eprintln!("Usage: {} --verify <receipt_file>", args[0]);
            std::process::exit(2);
        }
        let path = PathBuf::from(&args[2]);
        let sz = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        let t0 = Instant::now();
        let r = load_receipt(&path)?;
        let tv = Instant::now();
        r.verify(F_ITER_ID)?;
        let verify_sec = tv.elapsed().as_secs_f64();
        let (u0, iters, result): (u32, u32, u32) = r.journal.decode().expect("decode journal");

        println!("verify_file={}", path.display());
        println!("receipt_bytes={}", sz);
        println!("decode_ms={:.3}", t0.elapsed().as_secs_f64() * 1e3);
        println!("verify_ms={:.3}", verify_sec * 1e3);
        println!("journal: u0={}, iters={}, result={}", u0, iters, result);
        return Ok(());
    }

    if args.len() < 2 {
        eprintln!("Usage (prove): {} <u> [iters=65536] [optional_out_path]", args[0]);
        eprintln!("   or (verify): {} --verify <receipt_file>", args[0]);
        std::process::exit(2);
    }

    let u0 = parse_u32_auto(&args[1]).expect("parse u");
    let iters = if args.len() >= 3 {
        parse_u32_auto(&args[2]).expect("parse iters")
    } else {
        65536
    };
    let out_path = if args.len() >= 4 {
        Some(PathBuf::from(&args[3]))
    } else {
        None
    };

    let (receipt, (ju0, jiters, jres), prove_sec, verify_sec) = prove(u0, iters)?;
    let mut saved = 0usize;
    if let Some(path) = out_path {
        saved = save_receipt(&path, &receipt)?;
        println!("saved_receipt={} bytes -> {}", saved, path.display());
    }
    println!("u0={}, iters={}", ju0, jiters);
    println!("result={}", jres);
    println!("prove_ms={:.3}", prove_sec * 1e3);
    println!("verify_ms={:.3}", verify_sec * 1e3);
    if saved > 0 {
        println!("receipt_bytes={}", saved);
    }
    Ok(())
}
