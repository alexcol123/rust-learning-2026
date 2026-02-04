// ============================================================================
// RUST PATTERN MATCHING - TOP 5 REAL-LIFE USES
// ============================================================================
// Run: cargo test m6_patterns -- --nocapture
//
// WHAT IS PATTERN MATCHING?
// -------------------------
// Pattern matching checks if data matches a "shape" and extracts values.
// Like a super-powered switch statement that can also UNPACK data.
//
// WHY USE IT?
// -----------
// - Handle all possible cases (compiler forces you)
// - Extract data safely (no null pointer exceptions)
// - Write cleaner code (no nested if-else chains)
//
// ============================================================================

#[cfg(test)]
mod test {

    // ========================================================================
    // USE CASE 1: HTTP STATUS CODE HANDLER
    // ========================================================================
    // Match against exact values. The _ catches everything else.
    // ========================================================================

    #[test]
    fn match_http_status() {
        let status_code: u16 = 404;

        let message = match status_code {
            200 => "OK - Success",
            201 => "Created",
            400 => "Bad Request",
            401 => "Unauthorized",
            404 => "Not Found",
            500 => "Server Error",
            _ => "Unknown status", // Catch-all
        };

        println!("Status {}: {}", status_code, message);
        assert_eq!(message, "Not Found");
    }

    // ========================================================================
    // USE CASE 2: OPTION - DATABASE LOOKUP
    // ========================================================================
    // Option<T> = Some(value) or None. Handle "maybe" values safely.
    // ========================================================================

    #[test]
    fn match_option() {
        fn find_user(id: u32) -> Option<String> {
            match id {
                1 => Some(String::from("Alice")),
                2 => Some(String::from("Bob")),
                _ => None,
            }
        }

        let user = find_user(1);
        let missing = find_user(999);

        // Full match
        let greeting = match user {
            Some(name) => format!("Welcome, {}!", name),
            None => String::from("User not found"),
        };
        println!("{}", greeting);

        // unwrap_or for default value
        let name = missing.unwrap_or(String::from("Guest"));
        println!("Hello, {}", name);

        assert_eq!(greeting, "Welcome, Alice!");
    }

    // ========================================================================
    // USE CASE 3: RESULT - API CALL THAT CAN FAIL
    // ========================================================================
    // Result<T, E> = Ok(value) or Err(error). Handle success/failure.
    // ========================================================================

    #[test]
    fn match_result() {
        fn fetch_price(product_id: u32) -> Result<f64, String> {
            match product_id {
                1 => Ok(29.99),
                2 => Ok(49.99),
                _ => Err(String::from("Product not found")),
            }
        }

        let result = fetch_price(1);
        let error = fetch_price(999);

        // Full match
        match &result {
            Ok(price) => println!("Price: ${:.2}", price),
            Err(e) => println!("Error: {}", e),
        }

        // unwrap_or for default
        let price = error.unwrap_or(0.0);
        println!("Price with default: ${:.2}", price);

        assert!(result.is_ok());
    }

    // ========================================================================
    // USE CASE 4: IF LET - QUICK CHECK FOR ONE CASE
    // ========================================================================
    // When you only care about ONE pattern, use if let instead of match.
    // ========================================================================

    #[test]
    fn if_let_example() {
        let user_role: Option<&str> = Some("admin");
        let config_value: Result<i32, &str> = Ok(42);

        // Instead of verbose match:
        // match user_role {
        //     Some("admin") => println!("Admin access"),
        //     _ => {}
        // }

        // Use if let:
        if let Some("admin") = user_role {
            println!("Welcome, admin!");
        }

        // Works with Result too:
        if let Ok(value) = config_value {
            println!("Config loaded: {}", value);
        }

        // With else:
        if let Some(role) = user_role {
            println!("Role: {}", role);
        } else {
            println!("No role assigned");
        }
    }

    // ========================================================================
    // USE CASE 5: ENUM - ORDER STATUS HANDLER
    // ========================================================================
    // Enums + match = Rust's killer feature. Handle all states cleanly.
    // ========================================================================

    #[derive(Debug)]
    #[allow(dead_code)]
    enum OrderStatus {
        Pending,
        Processing,
        Shipped { tracking: String },
        Delivered,
        Cancelled { reason: String },
    }

    #[test]
    fn match_enum() {
        let orders = vec![
            OrderStatus::Pending,
            OrderStatus::Shipped {
                tracking: String::from("1Z999"),
            },
            OrderStatus::Cancelled {
                reason: String::from("Customer request"),
            },
        ];

        for order in &orders {
            let message = match order {
                OrderStatus::Pending => String::from("⏳ Awaiting payment"),
                OrderStatus::Processing => String::from("📦 Being prepared"),
                OrderStatus::Shipped { tracking } => format!("🚚 Shipped: {}", tracking),
                OrderStatus::Delivered => String::from("✅ Delivered"),
                OrderStatus::Cancelled { reason } => format!("❌ Cancelled: {}", reason),
            };
            println!("{}", message);
        }
    }

    // ========================================================================
    // USE CASE 6: DESTRUCTURING - EXTRACT STRUCT FIELDS
    // ========================================================================
    // Pull out fields directly in the pattern.
    // ========================================================================

    #[derive(Debug)]
    struct User {
        name: String,
        age: u8,
        active: bool,
    }

    #[test]
    fn destructure_struct() {
        let user = User {
            name: String::from("Alice"),
            age: 28,
            active: true,
        };

        // Extract all fields
        let User { name, age, active } = &user;
        println!("{} is {} years old, active: {}", name, age, active);

        // Use in match with conditions
        match &user {
            User { active: true, age, .. } if *age >= 18 => {
                println!("{} is an active adult", user.name);
            }
            User { active: false, .. } => {
                println!("{} is inactive", user.name);
            }
            _ => println!("Other case"),
        }

        // Ignore fields with ..
        let User { name: username, .. } = &user;
        println!("Username: {}", username);
    }
}

// ============================================================================
// KEY TAKEAWAYS
// ============================================================================
//
// 1. match must be EXHAUSTIVE - handle all cases (use _ for catch-all)
//
// 2. Patterns EXTRACT data while matching:
//    Some(value) => now you have 'value' to use
//
// 3. Use "if let" when you only care about ONE case
//
// 4. Option<T>: Some(value) | None - for "maybe" values
//
// 5. Result<T, E>: Ok(value) | Err(error) - for operations that can fail
//
// 6. Enums + match = handle all states of your data cleanly
//
// ============================================================================
// QUICK REFERENCE
// ============================================================================
//
// | Pattern              | Use When                          |
// |----------------------|-----------------------------------|
// | match value { }      | Handle ALL cases                  |
// | if let Some(x) = v   | Only care about one case          |
// | let (a, b) = tuple   | Destructure tuples                |
// | let Struct { x, y }  | Destructure structs               |
// | _ =>                 | Catch-all (ignore value)          |
// | ..                   | Ignore remaining fields           |
//
// ============================================================================
