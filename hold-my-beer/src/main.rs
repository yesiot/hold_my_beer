use beer_holder_rust::{Drinkable, hold_and_drink_bad, hold_and_drink_good};

pub struct Beer {
    name: String,
    abv: f32,
}

impl Beer {
    pub fn new(name: &str, abv: f32) -> Self {
        println!("{} was created", name);
        Self {
            name: name.to_string(),
            abv,
        }
    }
}

impl Drop for Beer {
    fn drop(&mut self) {
        println!("{} was destroyed", self.name);
    }
}

impl Drinkable for Beer {
    fn drink(&self) {
        println!("Drinking {} ({}%)...", self.name, self.abv);
    }
}

fn main() {
    hold_and_drink_good(Box::new(Beer::new("Quantum Ale", 1.5)));

    std::thread::sleep(std::time::Duration::from_secs(5));

    hold_and_drink_bad(Box::new(Beer::new("Null Pint Exception", 1.5)));
}
