fn main() {
    ownership();
    referenced_ownership();
}

fn ownership() {
    let string = String::from("Hello, world!");
    let same_string_pointer = ownership_shared(string);
    // ownership_single(string); => WILL GIVE ERROR
    ownership_single(same_string_pointer);
}

fn ownership_shared(str: String) -> String {
    println!("I'm current owner, but I'll share again {}", str);
    str
}

fn ownership_single(str: String) {
    println!("I'm current owner, but I'll not share again {}", str);
}

fn referenced_ownership() {
    let mut string = String::from("Hello");
    borrower(&string);
    borrower_changer(&mut string);
    println!("[referenced_ownership] I'm current owner  {}", string);
}

fn borrower(string: &String) {
    println!("I'm current owner, but you can use too: {}", string);
}

fn borrower_changer(string: &mut String) {
    string.push_str(", world!");
    println!("I'm current owner, I'll change but you can use too: {}", string);
}