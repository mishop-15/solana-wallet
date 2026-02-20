use anyhow::Result;
use bip39::{Mnemonic, MnemonicType, Language};

pub fn generate_mnemonic() -> Result<String> {
    let mnemonic = Mnemonic::new(MnemonicType::Words12, Language::English);
    let phrase = mnemonic.phrase().to_string();
    Ok(phrase)
}