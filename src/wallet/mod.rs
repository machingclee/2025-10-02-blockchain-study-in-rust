use bs58;
use p256::ecdsa::{
    Signature, SigningKey, VerifyingKey,
    signature::{self, SignerMut, Verifier},
};
use rand_core::OsRng;
use ripemd160::{Digest as RipDigest, Ripemd160};
use serde::Serialize;
use sha2::{Digest, Sha256};

pub struct Wallet {
    pub signing_key: SigningKey,
    pub verifying_key: VerifyingKey,
    address: String,
}

#[derive(Serialize, Debug, Clone)]
pub struct Transaction {
    pub sender: String,
    pub recipient: String,
    pub amount: u64,
    pub public_key: String,
    pub signature: String,
}

impl Wallet {
    pub fn new() -> Self {
        let signing_key = SigningKey::random(&mut OsRng);
        let verifying_key = signing_key.verifying_key().clone();
        let mut address = String::new();

        let mut gen_address = || {
            let key_points = verifying_key.to_encoded_point(false);
            if let (Some(x), Some(y)) = (key_points.x(), key_points.y()) {
                let mut pub_key_bytes = Vec::with_capacity(x.len() + y.len());
                pub_key_bytes.extend_from_slice(x);
                pub_key_bytes.extend_from_slice(y);
                let hash = Sha256::digest(&pub_key_bytes);
                let mut hasher = Ripemd160::new();
                hasher.update(&hash);
                let mut hash_result = hasher.finalize().to_vec();
                hash_result.insert(0, 0x00);
                let hash2 = Sha256::digest(&hash_result);
                let hash3 = Sha256::digest(&hash2);
                let checksum = &hash3[0..4];
                let full_hash = [hash_result, checksum.to_vec()].concat();
                address = bs58::encode(full_hash).into_string();
            } else {
            }
        };

        gen_address();

        Self {
            signing_key,
            verifying_key,
            address,
        }
    }

    pub fn private_key_str(&self) -> String {
        hex::encode(self.signing_key.to_bytes())
    }
    pub fn public_key_str(&self) -> String {
        let key_points = self.verifying_key.to_encoded_point(false);
        if let (Some(x), Some(y)) = (key_points.x(), key_points.y()) {
            let pub_str = hex::encode(&x).as_str().to_string() + hex::encode(&y).as_str();
            pub_str
        } else {
            String::new()
        }
    }

    pub fn get_address(&self) -> String {
        self.address.clone()
    }

    pub fn sign_transaction(&mut self, receiver: &String, amount: u64) -> Transaction {
        let mut transaction = Transaction {
            sender: self.address.clone(),
            recipient: receiver.clone(),
            amount,
            signature: String::new(),
            public_key: self.public_key_str(),
        };
        let serialized_str = serde_json::to_string(&transaction).unwrap();
        let serialized_bytes = serialized_str.as_bytes();
        let signature: Signature = self.signing_key.sign(serialized_bytes);
        transaction.signature = hex::encode(signature.to_bytes());
        transaction
    }

    pub fn verify_transaction(transaction: &Transaction) -> bool {
        let signature = transaction.signature.clone();
        let signature_bytes = hex::decode(signature).unwrap();
        let mut transaction_clone = transaction.clone();
        transaction_clone.signature = String::new();

        let message = serde_json::to_string(&transaction_clone).unwrap();
        let msg_bytes = message.as_bytes();

        let signature_array: [u8; 64] = signature_bytes.try_into().unwrap();

        let signature = match Signature::from_bytes(&signature_array.into()) {
            Ok(signature) => signature,
            Err(e) => {
                println!("error: {:?}", e);
                return false;
            }
        };
        let public_key_str = transaction_clone.public_key.clone();
        let mut public_key_bytes = hex::decode(public_key_str).unwrap();
        // The 0x04 prefix is used in SEC1 (Standards for Efficient Cryptography) encoding for uncompressed public keys in elliptic curve cryptography. Here's why:

        // 0x04: Indicates that this is an uncompressed public key format
        // Other prefix values include:
        // 0x02 or 0x03: Used for compressed public key format
        // 0x02: Y coordinate is even
        // 0x03: Y coordinate is odd
        // In the code, when we encode the public key:

        // We start with the raw X and Y coordinates concatenated
        // Add 0x04 at the start to tell the decoder this is an uncompressed key
        // The resulting format is: [0x04 | X coordinate | Y coordinate]
        public_key_bytes.insert(0, 0x04);
        let public_key = VerifyingKey::from_sec1_bytes(&public_key_bytes).unwrap();
        public_key.verify(&msg_bytes, &signature).is_ok()
    }
}
