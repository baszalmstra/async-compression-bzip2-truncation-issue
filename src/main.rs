// Minimal reproducible example showing async-compression BzDecoder silently accepting truncated streams
//
// This demonstrates a data integrity issue where the async BzDecoder returns success (Ok(0))
// when decompressing truncated bzip2 streams, while the sync bzip2::read::BzDecoder correctly
// raises an UnexpectedEof error.

use std::io::{Read, Write};

#[tokio::main]
async fn main() {
    println!("=== Demonstrating async-compression BzDecoder truncation issue ===\n");

    // Step 1: Create some test data and compress it
    let original_data = b"This is test data that will be compressed with bzip2. ".repeat(100);
    println!("Original data size: {} bytes", original_data.len());

    let mut compressor = bzip2::write::BzEncoder::new(Vec::new(), bzip2::Compression::default());
    compressor.write_all(&original_data).unwrap();
    let compressed = compressor.finish().unwrap();
    println!("Compressed data size: {} bytes", compressed.len());

    // Step 2: Create a truncated version (take only first 50% of compressed data)
    let truncated = &compressed[..compressed.len() / 2];
    println!("Truncated data size: {} bytes (50% of compressed)\n", truncated.len());

    // Step 3: Test with sync bzip2::read::BzDecoder
    println!("--- Test 1: Sync bzip2::read::BzDecoder ---");
    let mut sync_decoder = bzip2::read::BzDecoder::new(std::io::Cursor::new(truncated));
    let mut sync_output = Vec::new();

    match sync_decoder.read_to_end(&mut sync_output) {
        Ok(bytes) => {
            println!("✓ Sync decoder succeeded");
            println!("  Bytes decompressed: {}", bytes);
            println!("  Output size: {} bytes", sync_output.len());
            if bytes == 0 {
                println!("  ⚠ WARNING: Decompressed 0 bytes from truncated stream!");
            }
        }
        Err(e) => {
            println!("✗ Sync decoder failed (this is expected for truncated data)");
            println!("  Error: {:?}", e);
        }
    }

    // Step 4: Test with async async-compression BzDecoder
    println!("\n--- Test 2: Async async-compression BzDecoder ---");
    use tokio::io::AsyncReadExt;

    let async_reader = tokio::io::BufReader::new(std::io::Cursor::new(truncated));
    let mut async_decoder = async_compression::tokio::bufread::BzDecoder::new(async_reader);
    let mut async_output = Vec::new();

    match async_decoder.read_to_end(&mut async_output).await {
        Ok(bytes) => {
            println!("✓ Async decoder succeeded");
            println!("  Bytes decompressed: {}", bytes);
            println!("  Output size: {} bytes", async_output.len());
            if bytes == 0 {
                println!("  ⚠ WARNING: Decompressed 0 bytes from truncated stream!");
                println!("  🔴 ISSUE: No error was raised despite receiving truncated data!");
            }
        }
        Err(e) => {
            println!("✗ Async decoder failed (this would be correct behavior)");
            println!("  Error: {:?}", e);
        }
    }

    println!("\n=== Summary ===");
    println!("The async-compression BzDecoder silently accepts truncated bzip2 streams");
    println!("and returns success with 0 bytes decompressed, rather than raising an error.");
    println!("This can lead to silent data corruption in applications that rely on proper");
    println!("error handling for data integrity.");
}
