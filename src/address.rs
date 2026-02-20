use solana_sdk::signature::Keypair;
use solana_sdk::signer::Signer;

pub fn get_address(keypair: &Keypair) -> String {
    keypair.pubkey().to_string()
}