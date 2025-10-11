use serde::Serialize;

use crate::blockchain::{block::Block, traits::Serialization, transaction::BlockchainTransaction};
use crate::wallet::{Transaction as WalletTransaction, Wallet};
use std::ops::Index;
use std::time::Instant;

#[derive(Debug, Clone, Serialize)]
pub struct BlockChain {
    transaction_pool: Vec<Vec<u8>>,
    chain: Vec<Block>,
    blockchain_address: String, // miner add
}

pub enum BlockSearch {
    SearchByIndex(usize),
    SearchByPreviousHash(Vec<u8>),
    SearchByBlockHash(Vec<u8>),
    SearchByNonce(i32),
    SearchByTimestamp(u128),
    SearchByTransaction(Vec<u8>),
}

pub enum BlockSearchResult<'a> {
    Success(&'a Block),
    FailOrEmptyBlocks,
    FailOfIndex(usize),
    FailOfPreviousHash(Vec<u8>),
    FailOfBlockHash(Vec<u8>),
    FailOfNonce(i32),
    FailOfTimeStamp(u128),
    FailOfTransaction(Vec<u8>),
}

impl BlockChain {
    const DIFFICULTY: usize = 3;
    const MINING_SENDER: &str = "THE BLOCKCHAIN";
    const MINING_REWARD: u64 = 1;

    pub fn new(address: String) -> Self {
        let mut bc = BlockChain {
            transaction_pool: Vec::<Vec<u8>>::new(),
            chain: Vec::<Block>::new(),
            blockchain_address: address,
        };
        bc.mine_last_block();
        bc
    }

    pub fn create_block(&mut self) {
        let last_block_option = self.last_block();
        let last_block: &Block = match &last_block_option {
            None => {
                self.chain.push(Block::new(0, vec![0 as u8; 32]));
                return;
            }
            Some(blk) => blk,
        };

        let mut new_block = Block::new(last_block.nonce, last_block.previous_hash.clone());
        for tx in self.transaction_pool.iter() {
            new_block.transactions.push(tx.clone());
        }
        self.transaction_pool.clear();

        let now = Instant::now();
        let (nonce, hash) = BlockChain::do_proof_of_work(&mut new_block);
        new_block.nonce = nonce;
        new_block.previous_hash = hash.clone();
        let elapsed = now.elapsed();
        println!(
            "Compute Time: {:?}\nProof for the current block is :{:?}",
            elapsed,
            hex::encode(&hash)
        );

        self.chain.push(new_block);
    }

    pub fn print(&self) {
        for (i, block) in self.chain.iter().enumerate() {
            println!("Chain {}", i);
            block.print();
        }
    }

    pub fn last_block(&self) -> Option<&Block> {
        if self.chain.len() == 0 {
            return None;
        } else if self.chain.len() > 1 {
            return Some(&self.chain[self.chain.len() - 1]);
        } else {
            return Some(&self.chain[0]);
        }
    }

    pub fn search_block(&self, search: BlockSearch) -> BlockSearchResult {
        for (idx, block) in self.chain.iter().enumerate() {
            match search {
                BlockSearch::SearchByIndex(index) => {
                    if idx == index {
                        return BlockSearchResult::Success(block);
                    }
                    if idx >= self.chain.len() {
                        return BlockSearchResult::FailOfIndex(index);
                    }
                }

                BlockSearch::SearchByPreviousHash(ref hash) => {
                    if block.previous_hash == *hash {
                        return BlockSearchResult::Success(block);
                    }
                    if idx >= self.chain.len() {
                        return BlockSearchResult::FailOfBlockHash(hash.to_vec());
                    }
                }

                BlockSearch::SearchByBlockHash(ref hash) => {
                    if block.hash() == *hash {
                        return BlockSearchResult::Success(block);
                    }
                    if idx >= self.chain.len() {
                        return BlockSearchResult::FailOfBlockHash(hash.to_vec());
                    }
                }

                BlockSearch::SearchByNonce(nonce) => {
                    if block.nonce == nonce {
                        return BlockSearchResult::Success(block);
                    }
                    if idx >= self.chain.len() {
                        return BlockSearchResult::FailOfNonce(nonce);
                    }
                }

                BlockSearch::SearchByTimestamp(time_stamp) => {
                    if block.time_stamp == time_stamp {
                        return BlockSearchResult::Success(block);
                    }
                    if idx >= self.chain.len() {
                        return BlockSearchResult::FailOfTimeStamp(time_stamp);
                    }
                }

                BlockSearch::SearchByTransaction(ref transaction) => {
                    for tx in block.transactions.iter() {
                        if tx == transaction {
                            return BlockSearchResult::Success(block);
                        }
                    }

                    if idx >= self.chain.len() {
                        return BlockSearchResult::FailOfTransaction(transaction.to_vec());
                    }
                }
            }
        }
        return BlockSearchResult::FailOrEmptyBlocks;
    }

    pub fn add_transaction(&mut self, tx: &WalletTransaction) -> bool {
        if tx.sender == self.blockchain_address {
            println!("minner cannot send money to himself");
            return false;
        }

        if tx.sender != BlockChain::MINING_SENDER && !Wallet::verify_transaction(tx) {
            print!("invalid transaction");
            return false;
        }

        // if tx.sender != BlockChain::MINING_SENDER
        //     && self.calculate_total_amount(tx.sender.clone()) < tx.amount as i64
        // {
        //     println!("sender does not have enough balance");
        //     return false;
        // }

        let blk_chain_tx = BlockchainTransaction::new(
            tx.sender.as_bytes().to_vec(),
            tx.recipient.as_bytes().to_vec(),
            tx.amount,
        );

        for tx_in_pool in self.transaction_pool.iter() {
            if *tx_in_pool == blk_chain_tx.serialization() {
                break;
            }
        }

        self.transaction_pool.push(blk_chain_tx.serialization());
        true
    }

    fn do_proof_of_work(block: &mut Block) -> (i32, Vec<u8>) {
        loop {
            let hash = block.hash();
            let hash_str = hex::encode(&hash);
            let first_few_letters = &hash_str[0..BlockChain::DIFFICULTY];
            if first_few_letters == "0".repeat(BlockChain::DIFFICULTY) {
                return (block.nonce, hash);
            }
            *block += 1;
        }
    }

    pub fn mine_last_block(&mut self) {
        if self.chain.len() > 0 {
            let tx = WalletTransaction {
                sender: BlockChain::MINING_SENDER.try_into().unwrap(),
                recipient: self.blockchain_address.clone().into(),
                amount: BlockChain::MINING_REWARD,
                public_key: "".to_string(), // if the transaciton is created by the block chain itself, we don't need to do verification, we simply do a reward for mining
                signature: "".to_string(),
            };
            self.add_transaction(&tx);
        }
        self.create_block();
    }

    pub fn calculate_total_amount(&self, address: String) -> i64 {
        let mut total_amount: i64 = 0;
        for i in 0..self.chain.len() {
            let block = &self[i];
            for t in block.transactions.iter() {
                let tx = BlockchainTransaction::deserialization(t.clone());
                let address_in_bytes = address.clone().into_bytes();
                let value = tx.value;

                if address_in_bytes == tx.recipient_address {
                    total_amount += value as i64;
                }

                if address_in_bytes == tx.sender_address {
                    total_amount -= value as i64;
                }
            }
        }
        total_amount
    }
}

impl Index<usize> for BlockChain {
    type Output = Block;
    fn index(&self, index: usize) -> &Self::Output {
        let res = self.chain.get(index);
        match res {
            Some(block) => {
                return block;
            }
            None => {
                panic!("index out of range for the chain");
            }
        }
    }
}
