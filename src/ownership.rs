pub fn ownership_examples() {
    println!("-- ownership examples --");

    // move
    let s1 = String::from("hello");
    let s2 = s1; // s1 is moved and can no longer be used
    println!("moved s2 = {}", s2);

    // clone
    let s3 = String::from("world");
    let s4 = s3.clone();
    println!("s3 = {}, s4 = {}", s3, s4);

    // borrow
    let mut num = 10;
    {
        let r = &mut num;
        *r += 5;
        println!("mutable borrow changed num = {}", r);
    }
    println!("after borrow, num = {}", num);

    // returning ownership
    let s5 = give_ownership();
    println!("got ownership back: {}", s5);

    let s6 = String::from("owned here");
    let (s7, len) = take_and_return(s6);
    println!("returned ownership: {}, len = {}", s7, len);
}

fn give_ownership() -> String {
    String::from("owned")
}

fn take_and_return(s: String) -> (String, usize) {
    let length = s.len();
    (s, length)
}
