## Build & Run

### 1. Build the project (optimized)
```bash
cargo build --release
```

### 2. Run in dev mode (fast, no real proof)
```bash
RISC0_DEV_MODE=1 cargo run -- 0x1234 16
```

### 3. Generate a real proof
```bash
RUSTFLAGS="-C target-cpu=native" RISC0_DEV_MODE=0 \
  target/release/host 0xDEADBEEF 65536 receipts/iter16.bin
```

### 4. Verify a saved proof
```bash
target/release/host --verify receipts/iter16.bin
```