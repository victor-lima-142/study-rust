fn main() {
    pattern_matching();
}

fn pattern_matching() {
    for x in 0..31 {
        println!("{}:{}", x, match x {
            1..10 => "a little",
            10..15 => "a tiny bit more",
            15..25 => "more or less",
            25..31 => "a lot",
            _ => "anything"
        });
    }
}