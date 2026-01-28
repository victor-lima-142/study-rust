fn main() {
    match success() {
        Ok(n) => println!("OK: {}", n),
        Err(e) => println!("Error: {}", e),
    }
    match error() {
        Ok(n) => println!("OK: {}", n),
        Err(e) => println!("Error: {}", e),
    }
    match panic_error() {
        Ok(n) => println!("OK: {}", n),
        Err(e) => panic!("Error: {}", e),
    }

}

fn success() -> Result<String, u8> {
    Ok("success".to_string())
}
fn error() -> Result<String, u8> {
    Err(5)
}

fn panic_error() -> Result<String, u8> {
    Err(5)
}