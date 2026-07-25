#[derive(Debug)]
pub enum Color {
    Red,
    Green,
    Blue(u8, u8, u8),
}

pub fn enum_examples() {
    println!("-- enum examples --");
    let c1 = Color::Red;
    let c2 = Color::Blue(10, 20, 30);

    match c1 {
        Color::Red => println!("Color is Red"),
        Color::Green => println!("Color is Green"),
        Color::Blue(r, g, b) => println!("Color Blue({}, {}, {})", r, g, b),
    }

    println!("Debug print c2: {:?}", c2);
}
