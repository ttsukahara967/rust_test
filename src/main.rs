fn main() {
    // examples: control flow, functions, ownership, structs, enums
    println!("Rust language quick tour examples");

    control::run_control_examples();

    // functions: call, borrow, mutable borrow
    let name = "Alice";
    let greeting = funcs::greet(name);
    println!("greet: {}", greeting);

    let mut val = 3;
    println!("before increment: {}", val);
    funcs::increment(&mut val);
    println!("after increment: {}", val);

    // ownership examples
    ownership::ownership_examples();

    // structs
    let mut p = models::Person::new("Bob", 30);
    println!("person: {}", p.describe());
    p.birthday();
    println!("after birthday: {}", p.describe());

    // enums
    enums::enum_examples();
}

mod control;
mod funcs;
mod ownership;
mod models;
mod enums;
