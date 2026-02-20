use anyhow::Result;
use solana_client::rpc_client::RpcClient;
use solana_sdk::commitment_config::CommitmentConfig;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::Keypair;
use std::str::FromStr;

pub fn get_balance(address: &str) -> Result<f64> {
    let rpc_url = "https://api.devnet.solana.com".to_string();
    let client = RpcClient::new_with_commitment(rpc_url, CommitmentConfig::confirmed());
    let pubkey = Pubkey::from_str(address)?;
    let balance = client.get_balance(&pubkey)
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    let sol = balance as f64 / 1_000_000_000.0;
    Ok(sol)
}

pub fn request_airdrop(address: &str) -> Result<()> {
    let rpc_url = "https://api.devnet.solana.com".to_string();
    let client = RpcClient::new_with_commitment(rpc_url, CommitmentConfig::confirmed());
    let pubkey = Pubkey::from_str(address)?;
    let lamports = 1_000_000_000;
    client.request_airdrop(&pubkey, lamports)
    .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    println!("airdropped 1 sol to {}", address);
    Ok(())
}

pub fn send_sol(from_keypair: &Keypair, to_address: &str, amount_sol: f64) -> Result<()>{
    let rpc_url = "https://api.devnet.solana.com".to_string();
    let client = RpcClient::new_with_commitment(rpc_url, CommitmentConfig::confirmed());
    let to_pubkey = Pubkey::from_str(to_address)?;
    let lamports = (amount_sol * 1_000_000_000.0) as u64;
    let blockhash = client.get_latest_blockhash()
    .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    let tx = solana_sdk::system_transaction::transfer(from_keypair, &to_pubkey, lamports, blockhash);
    let sig = client.send_and_confirm_transaction(&tx)
    .map_err(|e| anyhow::anyhow!(e.to_string()))?;

    println!("transaction sent!");
    println!("signature: https://explorer.solana.com/tx/{}?cluster=devnet", sig);

    
    Ok(())
}