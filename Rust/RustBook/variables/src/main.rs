fn main() {
    let mut x = 5;
    println!("x is {x}");
    x += 10;
    println!("x is {x}");
    let x = 6;
    println!("x is {x}");

    let y = 5;
    let y = y + 1;

    {
        let y = y + 10;
        println!("y in inner scope is {y}");
    }
    println!("y normally is {y}");
}
