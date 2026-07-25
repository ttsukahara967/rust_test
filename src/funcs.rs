pub fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

pub fn increment(v: &mut i32) {
    *v += 1;
}

pub fn takes_ownership(s: String) {
    println!("takes_ownership received: {}", s);
}

pub fn borrows(s: &String) {
    println!("borrows received: {}", s);
}
