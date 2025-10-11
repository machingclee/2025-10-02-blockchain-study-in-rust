use std::fmt;

use serde::Serialize;

use crate::blockchain::traits::Serialization;

#[derive(Debug, Serialize)]
pub struct BlockchainTransaction {
    pub sender_address: Vec<u8>,
    pub recipient_address: Vec<u8>,
    pub value: u64,
}

impl BlockchainTransaction {
    pub fn new(sender: Vec<u8>, recipient: Vec<u8>, value: u64) -> BlockchainTransaction {
        BlockchainTransaction {
            sender_address: sender,
            recipient_address: recipient,
            value,
        }
    }
}

impl fmt::Display for BlockchainTransaction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "\n{}\nSender address: {:?}\nRecipent addresss: {:?}\nValue: {}\n{}",
            "-".repeat(40),
            self.sender_address,
            self.recipient_address,
            self.value,
            "-".repeat(40)
        )
    }
}

impl Serialization<BlockchainTransaction> for BlockchainTransaction {
    fn serialization(&self) -> Vec<u8> {
        let mut bin = Vec::<u8>::new();
        let len_sender = self.sender_address.len();
        // len_sender.to_be_bytes() turns a number (usize) into a byte representation, as usize = u64 in 64-bit system, to_be_bytes always return [u8; 8]
        bin.extend(len_sender.to_be_bytes().to_vec()); // 8 bytes occupied to store information "the length of address" (which is dynamic), how data is stored in memory
        bin.extend(&self.sender_address); // now save the address in bytes
        let len_recipient = self.recipient_address.len();
        bin.extend(len_recipient.to_be_bytes().to_vec()); // again store the information "the length of recipient_address" using 8 bytes
        bin.extend(&self.recipient_address); // now store the recipient_address in bytes
        let len_value = self.value.to_be_bytes().len();
        bin.extend(len_value.to_be_bytes().to_vec()); // store the "length of value" in 8 bytes
        bin.extend(self.value.to_be_bytes().to_vec()); // store the value
        // remark: .extend() do a copy of bytes
        bin
    }
    fn deserialization(bytes: Vec<u8>) -> BlockchainTransaction {
        let mut pos = 0;
        let bytes_representing_len_of_sender_address = bytes[pos..pos + 8].try_into().unwrap();
        // I know that these 8 bytes represent usize integer, give me back from the bytes:
        let len_sender = usize::from_be_bytes(bytes_representing_len_of_sender_address);
        let mut sender_address = Vec::<u8>::new();
        pos += 8;

        sender_address.extend(&bytes[pos..pos + len_sender]);
        pos += len_sender;

        // the rest are the same:
        let len_recipient = usize::from_be_bytes(bytes[pos..pos + 8].try_into().unwrap());
        pos += 8;

        let mut recipient_address = Vec::<u8>::new();
        recipient_address.extend_from_slice(&bytes[pos..pos + len_recipient]);
        pos += len_recipient;

        let len_value = usize::from_be_bytes(bytes[pos..pos + 8].try_into().unwrap());
        pos += 8;

        let value: u64 = u64::from_be_bytes(bytes[pos..pos + len_value].try_into().unwrap());

        BlockchainTransaction {
            sender_address: sender_address,
            recipient_address: recipient_address,
            value,
        }
    }
}
