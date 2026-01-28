fn main() {
    println!("Can I drink with 21 yo? {}", can_drink(21));
    println!("Can I drink with 12 yo? {}", can_drink(12));
    println!("Can I drink with 15 yo? {}", can_drink(15));

    println!("Can I travel with 14 yo? {}", can_travel(14, false));
    println!("Can I travel with 20 yo? {}", can_travel(20, false));
    println!("Can I travel with 16 yo? {}", can_travel(16, true));

    println!("Can I give money? {}", can_give_money(260.0, 20.0));
    println!("Can I give money? {}", can_give_money(130.0, 25.0));
    println!("Can I give money? {}", can_give_money(60.0, 200.0));
    println!("Can I give money? {}", can_give_money(20.0, 320.0));
}


fn can_drink(age: i32) -> bool {
    age > 18
}

fn can_give_money(balance: f64, money_to_give: f64) -> bool {
    if balance >= money_to_give {
        return true;
    } else {
        money_to_give * 0.2 < balance
    }
}

fn can_travel(age: i32, authorized_by_parent: bool) -> bool {
    if (can_drink(age)) {
        return true;
    } else if authorized_by_parent {
        return true;
    }
    false
}