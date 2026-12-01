fn main() {
    println!("Hello, world!");

    another_function(5);
    print_label_measurement(5, 'h');

    // Start (of let) Statement
    let y = { // Start (Block) Expression
        let x = 3; // (let) Statement inside (Block) Expression
        x + 1 // (Tail) Expression evaluating to 4
    }; // } Ends (Block) Expression AND ; Ends (let) Statement
    // y is initialized to 4
    println!("The value of y is: {y}");

    let x = five();
    println!("The value of x is: {x}");

    let x = plus_one(5);
    println!("The value of x is: {x}");

    println!("{}", f({
        let y = 1;
        y + 1
    })); // Prints 3
}

fn another_function(x: i32) {
    println!("The value of x is: {x}");
}

fn print_label_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}

fn five() -> i32 {
    5 // No Semicolon (Expression)
}

fn plus_one(x: i32) -> i32 {
    x + 1 // No Semicolon (Expression)
}

// fn plus_one(x: i32) -> i32 {
//     x + 1; // Semicolon (Statement)
// }

fn f(x: i32) -> i32 { x + 1 }