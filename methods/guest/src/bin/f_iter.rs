#![no_main]
use risc0_zkvm::guest::env;

risc0_zkvm::guest::entry!(main);

#[inline(always)]
fn step(u: u32) -> u32 {
    // (u * u mod 2^32) XOR u
    u.wrapping_mul(u) ^ u
}

pub fn main() {
    // Read public inputs from the host: initial u and iteration count
    let u0: u32 = env::read();
    let iters: u32 = env::read();

    // Compute u_{n+1} = f(u_n) for `iters` steps
    let mut u = u0;
    let mut n = iters;
    while n != 0 {
        u = step(u);
        n -= 1;
    }

    env::commit(&u0);
    env::commit(&iters);
    env::commit(&u);
}