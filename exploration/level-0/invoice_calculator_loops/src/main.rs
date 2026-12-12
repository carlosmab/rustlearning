fn read_unit_price(prompt: &str) -> f64 {
    loop {
        let mut input_text = String::new();
        println!("{}", prompt);
        let _ = std::io::stdin().read_line(&mut input_text);

        let unit_price = input_text
            .trim()
            .parse::<f64>();

        if unit_price.is_ok() {
            return unit_price.unwrap();
        }

        println!("Invalid number!. Try again...");
    }
}

fn read_quantity(prompt: &str) -> i32 {
    loop {
        let mut input_text = String::new();
        println!("{}", prompt);
        
        let _ = std::io::stdin().read_line(&mut input_text);
        let quantity = input_text
            .trim()
            .parse::<i32>();

        if quantity.is_ok() { 
            return quantity.unwrap();
        }

        println!("Invalid number it should be a positive integer!. Try again...");
    }   
} 

fn get_product_total() -> f64 {
    let mut input_text = String::new();
    const VAT: f64 = 0.19;

    println!("Enter the product name: ");
    let _ = std::io::stdin().read_line(&mut input_text);
    let _product_name = input_text.trim().to_string();

    let unit_price = read_unit_price("Enter the unit_price: ");
    let quantity = read_quantity("Enter the quantity: ");

    unit_price * (quantity as f64) * VAT
}


fn main() {
    let mut item_count: i32 = 0;
    let mut total: f64 = 0.0;
    let mut answer = String::new();

    println!("\nCalcule the invoice with multiple products.");
    println!("\nEnter the products: ");

    loop {
        println!("Product No {}", item_count + 1);
        total = total + get_product_total();
        item_count = item_count + 1;

        answer.clear();
        println!("Add another product? (Y/N): ");
        let _ = std::io::stdin().read_line(&mut answer);    
        if answer.trim() != "Y" { break; }
    }

    println!("\nThe total is: {}", total);
}



