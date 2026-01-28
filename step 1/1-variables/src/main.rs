fn main() {
    println!("Hello, world!\n\n");

    println!("Boolean var");
    boolean_var();
    println!("Boolean MUT var");
    boolean_mut_var();
    println!("\n");

    println!("Integer var");
    int_var();
    println!("Integer MUT var");
    int_mut_var();
    println!("\n");

    println!("Decimal var");
    decimal_var();
    println!("Decimal MUT var");
    decimal_mut_var();
    println!("\n");

    println!("Char var");
    char_var();
    println!("Char MUT var");
    char_mut_var();
    println!("\n");

    println!("String var");
    string_var();
    println!("String MUT var");
    string_mut_var();
    println!("\n");
}

fn boolean_var() {
    let boolean_var = true;
    println!("The value of boolean_var is {} and the size is {}", boolean_var, std::mem::size_of_val(&boolean_var));
}

fn boolean_mut_var() {
    let mut boolean_var = true;
    println!("[MUT] The value of boolean_var is {} and the size is {}", boolean_var, std::mem::size_of_val(&boolean_var));
    boolean_var = false;
    println!("[MUT] The value of boolean_var is {} and the size is {}", boolean_var, std::mem::size_of_val(&boolean_var));
}

fn decimal_var() {
    let decimal_var = 2.5;
    println!("The value of decimal_var is {} and the size is {}", decimal_var, std::mem::size_of_val(&decimal_var));
}

fn decimal_mut_var() {
    let mut decimal_var = 2.5;
    println!("[MUT] The value of decimal_var is {} and the size is {}", decimal_var, std::mem::size_of_val(&decimal_var));
    decimal_var = 3.0;
    println!("[MUT] The value of decimal_var is {} and the size is {}", decimal_var, std::mem::size_of_val(&decimal_var));
}

fn int_var() {
    let int_var = 355;
    println!("The value of int_var is {} and the size is {}", int_var, std::mem::size_of_val(&int_var));
}

fn int_mut_var() {
    let mut int_var = 255;
    println!("[MUT] The value of int_var is {} and the size is {}", int_var, std::mem::size_of_val(&int_var));
    int_var = 300;
    println!("[MUT] The value of int_var is {} and the size is {}", int_var, std::mem::size_of_val(&int_var));
}

fn char_var() {
    let char_var = 'G';
    println!("The value of char_var is {} and the size is {}", char_var, std::mem::size_of_val(&char_var));
}

fn char_mut_var() {
    let mut char_var = 'C';
    println!("[MUT] The value of char_var is {} and the size is {}", char_var, std::mem::size_of_val(&char_var));
    char_var = 'F';
    println!("[MUT] The value of char_var is {} and the size is {}", char_var, std::mem::size_of_val(&char_var));
}

fn string_var() {
    let string_var = 'G';
    println!("The value of string_var is {} and the size is {}", string_var, std::mem::size_of_val(&string_var));
}

fn string_mut_var() {
    let mut string_var = "Hello, world!";
    println!("[MUT] The value of string_var is {} and the size is {}", string_var, std::mem::size_of_val(&string_var));
    string_var = "Hello, Brazil!";
    println!("[MUT] The value of string_var is {} and the size is {}", string_var, std::mem::size_of_val(&string_var));
}

