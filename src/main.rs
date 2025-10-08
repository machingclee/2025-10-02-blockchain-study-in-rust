mod wallet;

use wallet::Wallet;

fn main() {
    let mut wallet = Wallet::new();
    println!("private key: {}", wallet.private_key_str());
    println!("public key: {}", wallet.public_key_str());
    println!("The address {}", wallet.get_address());
    let mut transaction = wallet.sign_transaction(&"0x1234567890".to_string(), 100);
    println!("Transaction: {:?}", transaction);
    transaction.amount += 0;
    println!("verify: {}", Wallet::verify_transaction(&transaction));
}
