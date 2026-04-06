use sha2::{Sha256, Digest};
use chrono::Utc;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
struct Block {

index: u64,

timestamp: i64,

data: String,

previous_hash: String,

hash: String,

nonce: u64,
}

impl Block {

fn new(index: u64, data: String, previous_hash: String) -> Block {

let timestamp = Utc::now().timestamp();

let mut block = Block {
	index,
	timestamp,
	data,
	previous_hash,
	hash: String::new(),
	nonce: 0,
};

	block.hash = block.calculate_hash();

	block 
	}

	fn calculate_hash(&self) -> String {

		let content = format!("{}{}{}{}{}", 
	self.index,
	self.timestamp,
	self.data,
	self.previous_hash,
	self.nonce
	); 

	let mut hasher = Sha256::new();
	hasher.update(content.as_bytes());
	let result = hasher.finalize();

	hex::encode(result)

	}


	fn display(&self) {

		println!("\n╔═══════════════════════════════════════════════╗");
        println!("║              BLOCK #{}                        ", self.index);
        println!("╠═══════════════════════════════════════════════╣");
        println!("║ Timestamp:     {}                    ", self.timestamp);
        println!("║ Data:          {:<30}", self.data);
        
        // FIX: Check if hash is empty before slicing
        if self.previous_hash.len() >= 16 {
            println!("║ Previous Hash: {}...", &self.previous_hash[..16]);
        } else {
            println!("║ Previous Hash: {:<30}", self.previous_hash);
        }
        
        // Show hash (first 16 chars if long enough)
        if self.hash.len() >= 16 {
            println!("║ Hash:          {}...", &self.hash[..16]);
        } else {
            println!("║ Hash:          {:<30}", self.hash);
        }
        
        println!("║ Nonce:         {:<30}", self.nonce);
        println!("╚═══════════════════════════════════════════════╝");
	}
	
	fn genesis() -> Block {
		Block::new(
			0,
			"Genesis Block".to_string(),
			"0".to_string(),
		)


	}

	fn is_valid(&self) -> bool {

		self.hash == self.calculate_hash()

	}

}

fn main() {

	let blocker = Block::new(
		3, 
		"Test data".to_string(), 
		"0".to_string()
	);

	println!("Block valid: {}", blocker.is_valid());

	let mut tampered = blocker.clone();
	tampered.hash = "New test data".to_string();

	println!("Tampered Block valid: {}", tampered.is_valid());

	blocker.display();

	    println!("=== Demonstrating Hash Immutability ===\n");

		let mut blocky = Block::new(
			2, 
			"Alice sending 300 ZKC to lisa".to_string(), 
			"0".to_string()
		);

		println!("Original Block: ");
		blocky.display();
		println!("Hash: {}", &blocky.hash[..32]);

		// changing the data
		println!("\n⚠️  Changing data...");
		blocky.data = "Alice sending 3000 ZKC to lisa".to_string();

		// Now recalculate hash

	let new_hash = blocky.calculate_hash();

	println!("\nModified block:");
	println!("New data: {}", blocky.data);
    println!("Old hash: {}", &blocky.hash[..32]);
    println!("New hash: {}", &new_hash[..32]);
    println!("\nHashes match: {}", blocky.hash == new_hash);
    println!("💡 Changing ANY data changes the hash!");

		println!("=== Creating Genesis Block ===\n");

		let genesis = Block::genesis();
		genesis.display();

		println!("\n=== Creating Block 1 ===\n");

		let block1st = Block::new(
			1, 
			"Lincoln sent 7 BTC to Aisha".to_string(),
			genesis.hash.clone(),
	);

	block1st.display();

	println!("\n=== Verifying Link ===");
	println!("Genesis hash: 		{}", &genesis.hash[..32]);
	println!("Block 1 previous_hash: {}", &block1st.previous_hash[..32]);
	println!("Match: {}", genesis.hash == block1st.previous_hash);
}
