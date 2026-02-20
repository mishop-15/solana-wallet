mod mnemonic;
mod wallet;
mod address;
mod rpc;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "wallet")]
#[command(about = "Wallet CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Generate,
    Balance {
        #[arg(long)]
        address: String,
    },
    Airdrop {
        #[arg(long)]
        address: String,
    },
    Send {
        #[arg(long)]
        mnemonic: String,
        #[arg(long)]
        to: String,
        #[arg(long)]
        amount: f64,
    },
}

fn main() -> Result<()> {
     let cli = Cli::parse();
      match cli.command {
        Commands::Generate => {
            let phrase = mnemonic::generate_mnemonic()?;
            let keypair = wallet::derive_keypair(&phrase)?;
            let addr = address::get_address(&keypair);
            println!("mnemonic: {}", phrase);
            println!("address:  {}", addr);
        }
        Commands::Balance { address } => {
            let balance = rpc::get_balance(&address)?;
            println!("balance: {} SOL", balance);
        }
        Commands::Airdrop { address } => {
            rpc::request_airdrop(&address)?;
        }
        Commands::Send { mnemonic, to, amount } => {
            let keypair = wallet::derive_keypair(&mnemonic)?;
            rpc::send_sol(&keypair, &to, amount)?;
        }
    }
    Ok(())
}