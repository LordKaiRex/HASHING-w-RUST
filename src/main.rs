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
    
    fn genesis() -> Block {
        Block::new(0, "Genesis Block".to_string(), "0".to_string())
    }
    
    fn calculate_hash(&self) -> String {
        let content = format!(
            "{}{}{}{}{}",
            self.index,
            self.timestamp,
            self.data,
            self.previous_hash,
            self.nonce
        );
        let mut hasher = Sha256::new();
        hasher.update(content.as_bytes());
        hex::encode(hasher.finalize())
    }
    
    fn display(&self) {
        println!("\n┌─────────────────────────────────────────┐");
        println!("│ BLOCK #{}                              ", self.index);
        println!("├─────────────────────────────────────────┤");
        
        let data_display = if self.data.len() > 30 {
            format!("{}...", &self.data[..27])
        } else {
            self.data.clone()
        };
        println!("│ Data: {:<33} │", data_display);
        
        if self.previous_hash.len() >= 16 {
            println!("│ Prev: {}...                │", &self.previous_hash[..16]);
        } else {
            println!("│ Prev: {:<33} │", self.previous_hash);
        }
        
        if self.hash.len() >= 16 {
            println!("│ Hash: {}...                │", &self.hash[..16]);
        } else {
            println!("│ Hash: {:<33} │", self.hash);
        }
        
        println!("└─────────────────────────────────────────┘");
    }
}

struct Blockchain {
    blocks: Vec<Block>,

}

impl Blockchain {

    fn new() -> Blockchain {
        println!("Creating new blockchain...");

        let genesis = Block::genesis();

        println!("Genesis block created:");
        genesis.display();

        Blockchain {
            blocks: vec![genesis],

        }


    }

    fn add_block(&mut self, data: String){

        let previous_block = self.blocks.last().unwrap();

        println!("\nAdding new block...");
        println!("Previous block hash: {}", &previous_block.hash[..16]);

        let new_block = Block::new(
            previous_block.index + 1, 
            data, 
            previous_block.hash.clone(),
        );

        println!("New block created: ");
        new_block.display();

        self.blocks.push(new_block);

                println!("✓ Block added to blockchain!");

    }

}

fn main() {
    println!("Hello, world!");
}
