use rand::{random_bool};

fn main() {
    let u1 = fetch_user("john.doe@mail.com");
    let u2 = fetch_user("john.doe@mail.com");
    let u3 = fetch_user("john.doe@mail.com");
    let users = [u1, u2, u3];
    for user in &users {
        match user {
            Some(u) => println!("Username: {} and Email: {}", u.full_name, u.email),
            None => println!("Username not found"),
        }
    }
}

fn fetch_user(_: &str) -> Option<User> { // Generic <User here>
    let success = random_bool(0.28);
    if success {
        let user = User::new(
            String::from("John Doe"),
            String::from("john.doe@mail.com"),
            String::from("123456"));
        return Some(user)
    }
    None
}

struct User {
    full_name: String,
    email: String,
    _password: String,
}

impl User {
    fn new(full_name: String, email: String, password: String) -> User {
        User {
            full_name,
            email,
            _password: password,
        }
    }

    fn _check_password(&self, pass: String) -> bool {
        pass == self._password
    }
}