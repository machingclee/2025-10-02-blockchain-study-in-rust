mod api_server;
mod blockchain;
mod wallet;
use crate::api_server::ApiServer;

#[actix_web::main]
async fn main() {
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Debug)
        .init();
    let server = ApiServer::new(8080);
    server.run().await
}

fn _main() {
    // let mut wallet = Wallet::new();
    // println!("private key: {}", wallet.private_key_str());
    // println!("public key: {}", wallet.public_key_str());
    // println!("The address {}", wallet.get_address());
    // let mut transaction = wallet.sign_transaction(&"0x1234567890".to_string(), 100);
    // println!("Transaction: {:?}", transaction);
    // transaction.amount += 0;
    // println!("verify: {}", Wallet::verify_transaction(&transaction));

    // let waller_miner = Wallet::new();
    // let mut wallet_a = Wallet::new();
    // let mut wallet_b = Wallet::new();

    // let tx_a_b = wallet_a.sign_transaction(&wallet_b.get_address(), 100);
    // let tx_b_a = wallet_b.sign_transaction(&wallet_a.get_address(), 50);
    // let mut blockchain = BlockChain::new(waller_miner.get_address());

    // blockchain.add_transaction(&tx_a_b);
    // blockchain.mine_last_block();

    // blockchain.add_transaction(&tx_b_a);
    // blockchain.mine_last_block();

    // blockchain.print();

    // println!(
    //     "A: {:?}\n",
    //     blockchain.calculate_total_amount(wallet_a.get_address())
    // );
    // println!(
    //     "B: {:?}\n",
    //     blockchain.calculate_total_amount(wallet_b.get_address())
    // );
    // println!(
    //     "Miner: {:? }",
    //     blockchain.calculate_total_amount(waller_miner.get_address())
    // );
}
