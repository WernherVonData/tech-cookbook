fn main() {
    println!("Hello, world!");
    another_function(5);
    print_labeled(100, 'm');
    println!("Five: {}", five());
}

fn another_function(x: i32) {
    println!("Call from another function: {x}");
}

fn print_labeled(x: i32, unit: char) {
    println!("Print labeled: {x}{unit}");
}

fn five() -> i32 {
    5
}
