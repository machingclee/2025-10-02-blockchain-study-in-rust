use crate::blockchain::traits::Serialization;
use crate::blockchain::transaction::BlockchainTransaction;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::cmp::PartialEq;
use std::ops::AddAssign;
use std::time::SystemTime;

#[derive(Debug, Clone, Serialize)]
pub struct Block {
    pub nonce: i32,
    pub previous_hash: Vec<u8>,
    pub time_stamp: u128,
    pub transactions: Vec<Vec<u8>>,
}

impl AddAssign<i32> for Block {
    fn add_assign(&mut self, rhs: i32) {
        self.nonce += rhs;
    }
}

impl PartialEq for Block {
    fn eq(&self, other: &Self) -> bool {
        let self_hash = self.hash();
        let other_hash = other.hash();
        self_hash == other_hash
    }

    fn ne(&self, other: &Self) -> bool {
        !(*self == *other)
    }
}

impl Block {
    pub fn new(nonce: i32, previous_hash: Vec<u8>) -> Self {
        let time_now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap();

        Block {
            nonce: nonce,
            previous_hash: previous_hash,
            time_stamp: time_now.as_nanos(),
            transactions: Vec::<Vec<u8>>::new(),
        }
    }

    pub fn print(&self) {
        println!("timestamp: {:x}", self.time_stamp);
        println!("nonce: {}", self.nonce);
        println!("previous_hash {:?}", self.previous_hash);
        for (index, tx) in self.transactions.iter().enumerate() {
            let transaction = BlockchainTransaction::deserialization(tx.to_vec());
            println!("The {}-th transaciton is: {}", index, transaction);
        }
    }

    pub fn hash(&self) -> Vec<u8> {
        let mut binary = Vec::<u8>::new();
        binary.extend(self.nonce.to_be_bytes());
        binary.extend(self.previous_hash.clone());
        binary.extend(self.time_stamp.to_be_bytes());
        for tx in self.transactions.iter() {
            binary.extend(tx.clone());
        }
        let mut hasher = Sha256::new();
        hasher.update(binary);
        hasher.finalize().to_vec()
    }
}
