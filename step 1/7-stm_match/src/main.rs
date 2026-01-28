fn main() {
    let language = "Rust";

    let purpose = match language {
        "Rust" => "Low level",
        "C" => "Systems",
        "Go" => "Microservices",
        "Java" => "Enterprise",
        _ => "Unknown"
    };

    println!("language: {}", language);
    println!("purpose: {}", purpose);
}
