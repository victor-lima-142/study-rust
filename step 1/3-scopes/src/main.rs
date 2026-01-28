fn main() {
    let mut x = 5;
    println!("The value of x is {}", x);
    {
        x = 3;
        println!("The value of x is {}", x);
        let mut y = 8;
        println!("The value of y is {}", y);
        y = 4;
        println!("The value of y is {}", y);
    }
    // ERROR: OTHER SCOPE = println!("The value of x is {} and y is {}", x, y);
    println!("The value of x is {}", x);

    let z = 5; // unused_variables
    let z = 10;
    println!("The value of z is {}", z);

}
