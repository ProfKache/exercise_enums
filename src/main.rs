mod my_types;

use std::f64::consts::PI;

use my_types::{Command, Day, LibraryItem, OrderStatus, Season, Shape, Shape2, TrafficLight};

fn describe(season: Season) {
    match season {
        Season::Spring => println!("Flowers are blooming"),
        Season::Summer => println!("It's hot"),
        Season::Fall => println!("Leaves are falling"),
        Season::Winter => println!("It's cold"),
    }
}

fn instruction(light: TrafficLight) {
    match light {
        TrafficLight::Red => println!("Red"),
        TrafficLight::Yellow => println!("Yellow"),
        TrafficLight::Green => println!("Green"),
    }
}

fn display_shape(shape: Shape) {
    match shape {
        Shape::Square(n) => println!("Square with side {}", n as i32),
        Shape::Circle(n) => println!("Circle with radius {}", n as i32),
    }
}

fn is_weekend(day: Day) -> bool {
    match day {
        Day::Saturday | Day::Sunday => true,
        _ => false,
    }
}

fn area(shape: Shape2) -> f64 {
    match shape {
        Shape2::Circle(radius) => PI * radius * radius,
        Shape2::Rectangle(length, width) => length * width,
    }
}

fn execute(cmd: Command) {
    match cmd {
        Command::Login(name) => println!("User {} logged in", name),
        Command::Logout => println!("User logged out"),
        Command::Exit => println!("Program exited"),
    }
}

fn find_even(nums: &[i32]) -> Option<i32> {
    for num in nums {
        if num % 2 == 0 {
            return Some(*num);
        }
    }
    return None;
}

fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err("Cannot divide by zero".to_string())
    } else {
        let result = a / b;
        Ok(result)
    }
}

fn print_item(item: LibraryItem) {
    match item {
        LibraryItem::Book { title, pages } => println!("Book: {title}({pages} pages)"),
        LibraryItem::Magazine { title, issues } => println!("Magazine: {title} (Issue {issues})"),
    }
}

fn next_status(status: OrderStatus) -> Option<OrderStatus> {
    match status {
        OrderStatus::Pending => Some(OrderStatus::Processing),
        OrderStatus::Processing => Some(OrderStatus::Shipped),
        OrderStatus::Shipped => Some(OrderStatus::Delivered),
        OrderStatus::Delivered | OrderStatus::Cancelled => None,
    }
}

fn main() {
    println!("\nSeasons");
    describe(Season::Spring);
    describe(Season::Summer);
    describe(Season::Fall);
    describe(Season::Winter);

    println!("\nTraffic Lights");
    instruction(TrafficLight::Green);
    instruction(TrafficLight::Red);
    instruction(TrafficLight::Yellow);

    println!("\nShapes with Data");
    display_shape(Shape::Square(5.5));
    display_shape(Shape::Circle(10.5));

    println!("\nIs it Weekend yet?");
    println!("Is it weekend? {}", is_weekend(Day::Saturday));
    println!("Is it weekend? {}", is_weekend(Day::Monday));
    println!("Is it weekend? {}", is_weekend(Day::Tuesday));
    println!("Is it weekend? {}", is_weekend(Day::Wednesday));
    println!("Is it weekend? {}", is_weekend(Day::Thursday));
    println!("Is it weekend? {}", is_weekend(Day::Friday));
    println!("Is it weekend? {}", is_weekend(Day::Sunday));

    println!("\nCalculating Area of Shape");
    print!("Area of a circle with radius: {} is: ", 5.0);
    println!("{}", area(Shape2::Circle(5.)));

    print!(
        "Area of a rectangle with length: {} and width: {} is: ",
        5.0, 4.0
    );
    println!("{}", area(Shape2::Rectangle(5., 4.)));

    println!("\nCommands Demo");
    execute(Command::Login(String::from("Prof.Kache")));
    execute(Command::Logout);
    execute(Command::Exit);

    println!("\nFind Even Number");
    println!("Finding Even number....{:?}", find_even(&[1, 3, 5]));
    println!("Finding Even number....{:?}", find_even(&[2, 4, 6]));
    println!("Finding Even number...{:?}", find_even(&[]));

    println!("\nHandling Result enum types");
    println!("{:?}", divide(10.0, 5.0));
    println!("{:?}", divide(10.0, 0.0));

    println!("\nLibrary Item Management");
    let book = LibraryItem::Book {
        title: "Rust Progarmming".to_string(),
        pages: 522,
    };

    let magazine = LibraryItem::Magazine {
        title: String::from("Tech Weekly"),
        issues: 42,
    };

    print_item(book);
    print_item(magazine);

    println!("\nBonus Challenge - Finite State Machine");
    let status = OrderStatus::Pending;
    let next = next_status(status);
    println!("The status is now: {:?} and next is: {:?}", status, next);

    let status = OrderStatus::Processing;
    let next = next_status(status);
    println!("The status is now: {:?} and next is: {:?}", status, next);

    let status = OrderStatus::Shipped;
    let next = next_status(status);
    println!("The status is now: {:?} and next is: {:?}", status, next);

    let status = OrderStatus::Delivered;
    let next = next_status(status);
    println!("The status is now: {:?} and next is: {:?}", status, next);

    let status = OrderStatus::Cancelled;
    let next = next_status(status);
    println!("The status is now: {:?} and next is: {:?}", status, next);
}
