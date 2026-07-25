pub struct Person {
    pub name: String,
    pub age: u8,
}

impl Person {
    pub fn new(name: &str, age: u8) -> Self {
        Self { name: name.to_string(), age }
    }

    pub fn birthday(&mut self) {
        self.age = self.age.saturating_add(1);
    }

    pub fn describe(&self) -> String {
        format!("{} is {} years old", self.name, self.age)
    }
}
