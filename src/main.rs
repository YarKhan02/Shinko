use std::{fs::{self, File}, io::{self, Read}};
use sha2::{Sha256, Digest};

fn inspect_file(path: &str) -> io::Result<()> {
    let metadata = fs::metadata(path)?;

    println!("Size: {} bytes:", metadata.len());

    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 8192];

    loop {
        let bytes_read = file.read(&mut buffer)?;

        if bytes_read == 0 {
            break;
        }

        hasher.update(&buffer[..bytes_read]);
    }

    let digest = hasher.finalize();
    let digest_hex = digest
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    println!("SHA-256: {digest_hex}");

    Ok(())
}

fn main() {
    if let Err(error) = inspect_file("/Users/yarkhan/Tech/shinko/Cargo.toml") {
        eprintln!("Error: {}", error);
    }
}
