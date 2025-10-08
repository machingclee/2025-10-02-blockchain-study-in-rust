mod blockchain;

use crate::blockchain::{
    block_chain::{BlockChain, BlockSearchResult},
    transaction::Transaction,
};

fn get_block_search_result(result: BlockSearchResult) {
    match result {
        BlockSearchResult::Success(block) => {
            println!("Find given block: {:?}", block);
        }
        BlockSearchResult::FailOfIndex(index) => {
            println!("Fail to find block with index {}", index);
        }
        BlockSearchResult::FailOrEmptyBlocks => {
            println!("the block chain is empty");
        }
        BlockSearchResult::FailOfPreviousHash(hash) => {
            println!("no block has givne previous hash as: {:?}", hash);
        }
        BlockSearchResult::FailOfBlockHash(hash) => {
            println!("no block has hash as: {:?}", hash);
        }
        BlockSearchResult::FailOfNonce(nonce) => {
            println!("no block has nonce as: {:?}", nonce);
        }
        BlockSearchResult::FailOfTimeStamp(time_stamp) => {
            println!("no block has time stamp {:?}", time_stamp);
        }
        BlockSearchResult::FailOfTransaction(transaction) => {
            println!("no blcok contains given transaction as {:?}", transaction)
        }
    }
}

fn main() {
    let my_blockchain_address = "my_blockchain_address";
    let mut block_chain = BlockChain::new(my_blockchain_address.to_string());
    let tx = Transaction::new("A".as_bytes().to_vec(), "B".as_bytes().to_vec(), 1);
    block_chain.add_transaction(&tx);
    block_chain.mine_new_block();

    let tx = Transaction::new("C".as_bytes().to_vec(), "D".as_bytes().to_vec(), 2);
    block_chain.add_transaction(&tx);
    block_chain.mine_new_block();

    let tx = Transaction::new("X".as_bytes().to_vec(), "Y".as_bytes().to_vec(), 3);
    block_chain.add_transaction(&tx);
    block_chain.mine_new_block();

    println!(
        "value for miner: {}",
        block_chain.calculate_total_amount(my_blockchain_address.to_string())
    );

    println!(
        "Value for C: {}",
        block_chain.calculate_total_amount("C".to_string())
    );
    println!(
        "Value for D: {}",
        block_chain.calculate_total_amount("D".to_string())
    );
}
