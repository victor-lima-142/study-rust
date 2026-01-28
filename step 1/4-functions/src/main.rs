fn main() {
    let x: i32 = 45;
    let y: i32 = 15;
    println!("The value of x is {}", x);
    println!("The value of y is {}", y);

    println!("The sum of x and y is {}", sum(x,y));
    println!("The difference between x and y is {}", difference(x, y));
    println!("The product of x and y is {}", product(x,y));
    println!("The division of y by x is {}", division(x,y));
    println!("The sqrt of y is {}", sqrt(y));
    println!("The sqrt of x is {}", sqrt(x));

    println!("The lcm of x and y is {}", lcm(x, y));

}


fn sum(a: i32, b: i32) -> i32 {
    return a + b;
}

fn difference(a: i32, b: i32) -> i32 {
    a - b
}

fn product(a: i32, b: i32) -> i32 {
    a * b
}

fn division(a: i32, b: i32) -> i32 {
    a / b
}

fn sqrt(a: i32) -> i32 {
    a * a
}

fn gcd(a: i32, b: i32) -> i32 {
    if b == 0 {
        return a;
    }
    return b;
}

fn lcm(a: i32, b: i32) -> i32 {
    a * b / gcd(a, b)
}