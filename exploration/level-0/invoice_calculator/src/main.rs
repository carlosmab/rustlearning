fn main() {
    let mut input_text = String::new();
    const VAT: f64 = 0.19;

    println!("\nAdding products.....\n");

    // 1. Asks for a product name.
    println!("Enter the product name: ");
    let _ = std::io::stdin().read_line(&mut input_text);
    let product_name = input_text.trim().to_string();

    // 2. Asks for the unit price, a decimal number like 12.50.
    println!("Enter the unit price: ");

    input_text.clear();
    let _ = std::io::stdin().read_line(&mut input_text);
    let unit_price = input_text
        .trim()
        .parse::<f64>()
        .expect("The number is invalid.");   

    // 3. Asks for the quantity, a whole number like 3.
    println!("Enter the quantity: ");

    input_text.clear();
    let _ = std::io::stdin().read_line(&mut input_text);
    let quantity = input_text
        .trim()
        .parse::<i32>()
        .expect("The number should be a positive integer.");
    
    // 4. Prints a summary:
    //     Product: Keyboard
    //     3 x 12.50 = 37.50
    //     VAT (21%): 7.88
    //     Total: 45.38

    let subtotal = (quantity as f64) * unit_price;
    let tax = subtotal * VAT;
    let total = subtotal + tax;

    println!("Product: {}", product_name);
    println!("{} x {}, {}", quantity, unit_price, subtotal);
    println!("VAT ({}%): {}", VAT * 100.0, tax);
    println!("Total: ${}", total);
}
