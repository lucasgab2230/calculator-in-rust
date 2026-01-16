// Calculator program with user input supporting infinite numbers in Rust
fn main() {
    println!("Advanced Calculator - Infinite Numbers Support");
    
    loop {
        // Get numbers from user
        let mut numbers = Vec::new();
        let mut number_count = 1;
        
        loop {
            println!("Enter number {} (or type 'done' when finished): ", number_count);
            let mut input = String::new();
            std::io::stdin().read_line(&mut input).expect("Failed to read line");
            let trimmed = input.trim();
            
            if trimmed == "done" || trimmed == "finish" || trimmed == "" {
                break;
            }
            
            match trimmed.parse::<f64>() {
                Ok(num) => {
                    numbers.push(num);
                    number_count += 1;
                },
                Err(_) => {
                    println!("Invalid input. Please enter a valid number or 'done' to finish.");
                }
            }
        }
        
        if numbers.is_empty() {
            println!("No numbers entered. Please enter at least one number.");
            continue;
        }
        
        // Get operation from user
        println!("Choose operation (+, -, *, /): ");
        let mut op_input = String::new();
        std::io::stdin().read_line(&mut op_input).expect("Failed to read line");
        let op = op_input.trim();
        
        // Validate operation
        if !["+", "-", "*", "/"].contains(&op) {
            println!("Invalid operation. Please choose +, -, *, or /.");
            continue;
        }
        
        // Perform calculation based on operation
        let result = match op {
            "+" => numbers.iter().fold(0.0, |acc, &x| acc + x),
            "-" => {
                if numbers.len() < 2 {
                    println!("Error: Subtraction requires at least 2 numbers.");
                    continue;
                }
                let mut result = numbers[0];
                for &num in &numbers[1..] {
                    result -= num;
                }
                result
            },
            "*" => numbers.iter().fold(1.0, |acc, &x| acc * x),
            "/" => {
                if numbers.len() < 2 {
                    println!("Error: Division requires at least 2 numbers.");
                    continue;
                }
                let mut result = numbers[0];
                for &num in &numbers[1..] {
                    if num == 0.0 {
                        println!("Error: Division by zero is not allowed.");
                        continue;
                    }
                    result /= num;
                }
                result
            },
            _ => {
                println!("Invalid operation.");
                continue;
            }
        };
        
        // Display all numbers and result
        let numbers_str: Vec<String> = numbers.iter().map(|&x| x.to_string()).collect();
        println!("{} {} = {}", numbers_str.join(" "), op, result);
        
        // Ask if user wants to continue
        println!("Do you want to perform another calculation? (y/n)");
        let mut continue_input = String::new();
        std::io::stdin().read_line(&mut continue_input).expect("Failed to read line");
        if continue_input.trim().to_lowercase() != "y" {
            break;
        }
    }
}