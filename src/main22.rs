// Import the SHA-256 hasher from the sha2 library
use sha2::{Sha256, Digest};

// The main function - where your program starts
fn main() {
    // Create a string variable called "data"
    let data = "Hello, Blockchain!";
    
    // Call our hash function and store result
    let hash = calculate_hash(data);
    
    // Print the original data
    println!("Data: {}", data);
    
    // Print the hash
    println!("SHA-256 Hash: {}", hash);
    
    // Hash the same data again
    let hash2 = calculate_hash(data);
    
    // Show that hashes match
    println!("\nHashing again...");
    println!("Hash 2: {}", hash2);
    println!("Hashes match: {}", hash == hash2);
    
    // Try different data
    let different_data = "Hello, Blockchain?";
    let different_hash = calculate_hash(different_data);
    
    println!("\n--- Small Change, Big Difference ---");
    println!("Original: {}", data);
    println!("Hash: {}", hash);
    println!("\nChanged:  {}", different_data);
    println!("Hash: {}", different_hash);
    println!("Are they equal? {}", hash == different_hash);
}

// Our hash function - takes text, returns hash
fn calculate_hash(data: &str) -> String {
    // Create a new SHA-256 hasher
    let mut hasher = Sha256::new();
    
    // Feed the data into the hasher
    hasher.update(data.as_bytes());
    
    // Get the final hash result
    let result = hasher.finalize();
    
    // Convert to hexadecimal and return
    hex::encode(result)
}