use anyhow::Result;
use bip39::{Mnemonic, Seed, Language};
use solana_sdk::signature::{Keypair, SeedDerivable};

pub fn derive_keypair(mnemonic_phrase: &str) -> Result<Keypair> {
    let mnemonic = Mnemonic::from_phrase(mnemonic_phrase, Language::English)?;
    let seed = Seed::new(&mnemonic, "");
    let keypair = Keypair::from_seed(seed.as_bytes())
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    Ok(keypair)
}