use std::io::stdin;

fn main() {
    while(true) {
        let mut input: String = String::new();

        println!("Which calculator would you like to use?\n1. Fuel Economy: MPG\n2. Fuel Use: Trip\n3. Fuel Cost: Trip\nQ. quit");
        stdin().read_line(&mut input).expect("Failed to read line");

        match input.to_lowercase().as_str().trim() {
            "1" => mpg_calculator(),
            "2" => fuel_use(),
            "3" => fuel_cost(),
            "q" => return,
            _ => println!("Input not recognized"),
        }
    }
}
fn mpg_calculator() {
    let mut input:String = String::new();
    let miles_traveled:f64;
    let gallons:f64;
    let result:f64;
    println!("Enter miles traveled:");
    stdin().read_line(&mut input).expect("Failed to read line");
    match input.trim().parse::<f64>() {
        Ok(n) => {
            miles_traveled = n;
            input.clear();
        },
        Err(_) => {
            println!("Input not an integer");
            return;
        }
    };
    println!("Enter gallons used:");
    stdin().read_line(&mut input).expect("Failed to read line");
    match input.trim().parse::<f64>(){
        Ok(n) => {
            gallons = n;
        input.clear();
        }
        Err(_) => {
            println!("Input not an integer");
            return
        }
    }
    result = miles_traveled / gallons;
    println!("MPG: {:.1}", result);
}
fn fuel_use() {
    let mut input: String = String::new();
    let mpg: f64;
    let distance: f64;
    let result: f64;

    println!("Enter MPG:");
    stdin().read_line(&mut input).expect("Failed to read line");
    match input.trim().parse::<f64>() {
        Ok(n) => {
            mpg = n;
        input.clear()
        },
        Err(_) => {
            println!("Input not an integer");
            return;
        }
    }
    println!("Enter distance to be traveled: ");
    stdin().read_line(&mut input).expect("Failed to read line");
    match input.trim().parse::<f64>() {
        Ok(n) => {
            distance = n;
            input.clear();
        }
        Err(_) => {
            println!("Input not an integer");
            return;
        }
    }
    result = distance / mpg;
    println!("Fuel Use: {:.1} Gallons", result);
}
fn fuel_cost() {
    let mut input: String = String::new();
    let fuel_cost:f64;
    let mpg: f64;
    let trip_cost:f64;
    let distance:f64;
    let gas_use:f64;
    let result:f64;
    println!("Enter Fuel Cost per gallon:");
    stdin().read_line(&mut input).expect("Failed to read line");
    match input.trim().parse::<f64>() {
        Ok(n) => {
            fuel_cost = n;
            input.clear();
        },
        Err(_) => {
            println!("Input not an integer or float");
            return;
        }
    }
    println!("Enter MPG:");
    stdin().read_line(&mut input).expect("Failed to read line");
    match input.trim().parse::<f64>() {
        Ok(n) => {
            mpg = n;
            input.clear();
        }
        Err(_) => {
            println!("Input not an integer or float");
            return;
        }
    }
    println!("Enter distance to be traveled: ");
    stdin().read_line(&mut input).expect("Failed to read line");
    match input.trim().parse::<f64>() {
        Ok(n) => {
            distance = n;
            input.clear();
        }
        Err(_) => {
            println!("Input not an integer or float");
            return;
        }
    }
    gas_use = distance / mpg;
    result = gas_use * fuel_cost;
    println!("This trip will cost ${:.2}", result);
}