fn main() {
    let success = read_file("/usr/share/something");
    let failed = fail_read_file("/usr/share/something-failed");
    audit_value_file(&success);
    audit_value_file(&failed);
    optional_content();
    if_let_content();
}

fn read_file(path: &str) -> Option<String> {
    Some(format!("Mock content of file in path: {}", path))
}

fn fail_read_file(_: &str) -> Option<String> {
    None
}

fn audit_value_file(opt: &Option<String>) {
    match opt {
        Some(value) => println!("{}", value),
        None => println!("No value")
    }
}

fn optional_content() {
    let file_content = read_file("/usr/share/something");
    match file_content {
        Some(content) => println!("{}", content),
        None => println!("No content")
    }
}

fn if_let_content() {
    let file_content = fail_read_file("/usr/share/something");
    if let Some(content) = file_content {
        println!("{}", content);
    } else {
        println!("No content");
    }
}