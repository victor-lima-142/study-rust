const MULTIPLIER: u8 = 8;

fn main() {
    let mut count: u8 = 0;
    while count < 10  {
        println!("count = {}, product = {}", count, count * MULTIPLIER);
        count += 1;
    }

    for i in 1..10 {
        println!("count = {}, product = {}", i, i * MULTIPLIER);
    }

    count = 0;
    loop {
        if count % 3 == 0 {
            if (count != 0) {
                continue;
            }
        }
        println!("count = {}, product = {}", count, count * MULTIPLIER);
        count += 1;
        if count >= 10 {
            break;
        }
    }
}
