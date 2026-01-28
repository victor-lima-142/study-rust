fn main() {
    let user: User = build_user("john.american@mail.com".to_string(), "123456".to_string());
    let holder: Holder = build_holder(user, "John Doe American".to_string(), "98765432115".to_string());
    let mut account: Account = build_account(holder, "xx-234".to_string(), "yy-654".to_string());

    let user2: User = build_user("rose.australian@mail.com".to_string(), "654321".to_string());
    let holder2: Holder = build_holder(user2, "Rose Kimberly Australian".to_string(), "95175365485".to_string());
    let mut account2: Account = build_account(holder2, "xx-742".to_string(), "yy-677".to_string());
    account.receive(500f64);
    account2.receive(565f64);
    account.print();
    account2.print();

    transfer_account(&mut account, &mut account2, 100f64);
    transfer_account(&mut account2, &mut account, 1000f64);

    account.print();
    account2.print();
}

fn transfer_account(sender: &mut Account, target: &mut Account, amount: f64) {
    let transfer_result = sender.transfer_to(amount, target);
    match transfer_result {
        Ok(success) => println!("Account successfully transferred: {}\n", success),
        Err(message) => println!("Account was not transferred: {}\n", message),
    }
}

struct User {
    email: String,
    password: String,
}
struct Holder {
    user: User,
    full_name: String,
    tax_id: String,
}
struct Account {
    holder: Holder,
    account_number: String,
    account_name: String,
    _balance: f64,
}

impl Account {
    fn print(&self) {
        println!("Account Name: {}\nAccount Number: {}\nEmail: {}\nName: {}\nTax ID: {}\nBalance: {}\n",
                 self.account_name,
                 self.account_number,
                 self.holder.user.email,
                 self.holder.full_name,
                 self.holder.tax_id,
                 self._balance);
    }

    fn transfer_to(&mut self, amount: f64, target: &mut Account) -> Result<String, String> {
        if self._balance - amount < 0f64 || self._balance < amount {
            let message = format!("Insufficient balance. Current: $ {} | Want: $ {} ", self._balance, amount);
            return Err(message);
        }
        self._balance -= amount;
        target.receive(amount);
        let message = format!("{} transferred $ {} to {} ", self.holder.full_name, amount, target.holder.full_name);
        Ok(message)
    }

    fn receive(&mut self, amount: f64) {
        self._balance += amount;
    }
}

fn build_user(email: String, password: String) -> User {
    User {
        email,
        password,
    }
}

fn build_holder(user: User, full_name: String, tax_id: String) -> Holder {
    Holder {
        user,
        full_name,
        tax_id,
    }
}

fn build_account(holder: Holder, account_number: String, account_name: String) -> Account {
    Account {
        holder,
        account_name,
        account_number,
        _balance: 0f64,
    }
}