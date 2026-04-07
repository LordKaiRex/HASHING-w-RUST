use sha2::{Sha256, Digest};
use std::fs;

fn main() {

let data = "Real MIkey Here!";
let hash = calculate_hash(data);

println!("Data:{}", data);

println!("SHA-256 Hash: {}", hash);

let hash2 = calculate_hash(data);

println!("\nHashing again...");
println!("Hash 2: {}", hash2);
println!("Hashes match: {}", hash == hash2);

let different_data = "Hello, Blockchain?";
let different_hash = calculate_hash(different_data);

println!("\n--- Small Change, Big Difference ---");
println!("Original: {}", data);
println!("Hash: {}", hash);
println!("\nChanged: {}", different_data);
println!("Hash: {}", different_hash);
println!("Are they equal? {}", hash == different_hash);

println!("\n=== Experimenting ===");
    
    let inputs = vec![
        "a",
        "b",
        "Bitcoin",
        "bitcoin",
        "The quick brown fox",
    ];
    
    for input in inputs {
        let hash = calculate_hash(input);
        println!("{:20} → {}", input, hash);
    }

	demonstrate_determinism();

	//hashing the contents of a file
	let contents = fs::read_to_string("test.txt")
	.expect("Failed to read file!");
	
	let hash = calculate_hash("&contents");

	println!("File hash: {}", hash);


}

fn calculate_hash(data: &str) -> String {

let mut hasher = Sha256::new();

hasher.update(data.as_bytes());

let result = hasher.finalize();

hex::encode(result)

}

fn demonstrate_determinism() {

let data = "Blockchain is super cool";

println!("\n=== Deterministic Property ===");
println!("Hashing the same data 5 times: \n");

for i in 1..=5 {

	let hash = calculate_hash(data);

	println!("Attempt {}: {}", i, hash);

	}
      
   println!("\nNotice: All hashes are IDENTICAL!");

}
