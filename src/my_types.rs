pub enum Season {
    Spring,
    Summer,
    Fall,
    Winter,
}

pub enum TrafficLight {
    Red,
    Yellow,
    Green,
}

pub enum Shape {
    Square(f64),
    Circle(f64),
}

pub enum Day {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

pub enum Shape2 {
    Circle(f64),
    Rectangle(f64, f64),
}

pub enum Command {
    Login(String),
    Logout,
    Exit,
}

pub enum LibraryItem {
    Book { title: String, pages: u32 },
    Magazine { title: String, issues: u32 },
}

#[derive(Debug, Clone, Copy)]
pub enum OrderStatus {
    Pending,
    Processing,
    Shipped,
    Delivered,
    Cancelled,
}
