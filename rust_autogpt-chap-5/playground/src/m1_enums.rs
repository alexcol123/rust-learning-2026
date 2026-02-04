// ============================================================================
// RUST ENUMS - TOP 5 REAL-LIFE USES
// ============================================================================
// Run: cargo test m1_enums -- --nocapture
//
// WHAT ARE ENUMS?
// ---------------
// Enums define a type that can be ONE of several variants.
// Unlike structs (which hold multiple fields), enums are "this OR that".
//
// Think of it like a dropdown menu - you pick ONE option.
//
// WHY USE ENUMS?
// --------------
// - Model states (Loading, Success, Error)
// - Handle "one of many" scenarios
// - Force handling of all cases (compiler checks!)
// - Rust's Option and Result are enums - they're everywhere
//
// ============================================================================



#[cfg(test)]
mod test {

    // ========================================================================
    // USE CASE 1: API RESPONSE STATUS
    // ========================================================================
    // Model the different states an API response can be in.
    // Each variant can hold different data!
    // ========================================================================

    #[derive(Debug)]
    enum ApiResponse {
        Loading,
        Success { data: String, status_code: u16 },
        Error { message: String, status_code: u16 },
    }

    #[test]
    fn api_response_example() {
        // Simulate different API states
        let loading = ApiResponse::Loading;
        let success = ApiResponse::Success {
            data: String::from(r#"{"user": "alice"}"#),
            status_code: 200,
        };
        let error = ApiResponse::Error {
            message: String::from("Not found"),
            status_code: 404,
        };

        // Handle each case
        fn handle_response(response: &ApiResponse) -> String {
            match response {
                ApiResponse::Loading => String::from("Loading..."),
                ApiResponse::Success { data, status_code } => {
                    format!("[{}] Data: {}", status_code, data)
                }
                ApiResponse::Error { message, status_code } => {
                    format!("[{}] Error: {}", status_code, message)
                }
            }
        }

        println!("{}", handle_response(&loading));
        println!("{}", handle_response(&success));
        println!("{}", handle_response(&error));

        assert!(matches!(success, ApiResponse::Success { .. }));
    }

    // ========================================================================
    // USE CASE 2: PAYMENT METHOD
    // ========================================================================
    // Different payment methods need different data.
    // Enums let each variant hold exactly what it needs.
    // ========================================================================

    #[derive(Debug)]
    enum PaymentMethod {
        CreditCard { number: String, expiry: String },
        PayPal { email: String },
        BankTransfer { account: String, routing: String },
        Cash,
    }

    #[test]
    fn payment_method_example() {
        let payment = PaymentMethod::CreditCard {
            number: String::from("****-****-****-1234"),
            expiry: String::from("12/25"),
        };

        fn process_payment(method: &PaymentMethod, amount: f64) -> String {
            match method {
                PaymentMethod::CreditCard { number, .. } => {
                    format!("Charging ${:.2} to card {}", amount, number)
                }
                PaymentMethod::PayPal { email } => {
                    format!("Sending ${:.2} request to {}", amount, email)
                }
                PaymentMethod::BankTransfer { account, .. } => {
                    format!("Transferring ${:.2} to account {}", amount, account)
                }
                PaymentMethod::Cash => {
                    format!("Collect ${:.2} in cash", amount)
                }
            }
        }

        let result = process_payment(&payment, 99.99);
        println!("{}", result);
        assert!(result.contains("1234"));
    }

    // ========================================================================
    // USE CASE 3: Option<T> - HANDLING "MAYBE" VALUES
    // ========================================================================
    // Rust's built-in Option enum handles null/undefined safely.
    // Some(value) = value exists, None = no value
    //
    // This is how Rust eliminates null pointer exceptions!
    // ========================================================================

    #[test]
    fn option_example() {
        // Simulate a database lookup
        fn find_user_email(user_id: u32) -> Option<String> {
            match user_id {
                1 => Some(String::from("alice@email.com")),
                2 => Some(String::from("bob@email.com")),
                _ => None, // User not found
            }
        }

        // Handle both cases
        let email = find_user_email(1);
        let missing = find_user_email(999);

        // Method 1: match
        match &email {
            Some(e) => println!("Found email: {}", e),
            None => println!("No email found"),
        }

        // Method 2: if let (when you only care about Some)
        if let Some(e) = &email {
            println!("User email is: {}", e);
        }

        // Method 3: unwrap_or (provide default)
        let display = missing.unwrap_or(String::from("no-email@default.com"));
        println!("Display: {}", display);

        assert!(email.is_some());
        assert!(find_user_email(999).is_none());
    }

    // ========================================================================
    // USE CASE 4: Result<T, E> - HANDLING OPERATIONS THAT CAN FAIL
    // ========================================================================
    // Rust's built-in Result enum for error handling.
    // Ok(value) = success, Err(error) = failure
    //
    // No exceptions - you MUST handle the error case!
    // ========================================================================

    #[test]
    fn result_example() {
        // Simulate parsing user input
        fn parse_age(input: &str) -> Result<u8, String> {
            match input.parse::<u8>() {
                Ok(age) if age > 0 && age < 150 => Ok(age),
                Ok(_) => Err(String::from("Age must be between 1 and 149")),
                Err(_) => Err(String::from("Invalid number format")),
            }
        }

        let valid = parse_age("25");
        let invalid = parse_age("abc");
        let out_of_range = parse_age("200");

        // Method 1: match
        match &valid {
            Ok(age) => println!("Age is: {}", age),
            Err(e) => println!("Error: {}", e),
        }

        // Method 2: unwrap_or (provide default on error)
        let age = invalid.unwrap_or(0);
        println!("Age (with default): {}", age);

        // Method 3: ? operator (propagate error - used in functions that return Result)
        // fn get_age() -> Result<u8, String> {
        //     let age = parse_age("25")?;  // Returns early if Err
        //     Ok(age)
        // }

        assert!(parse_age("25").is_ok());
        assert!(parse_age("abc").is_err());
        assert!(out_of_range.is_err());
    }

    // ========================================================================
    // USE CASE 5: MESSAGE TYPES (WebSocket / Event System)
    // ========================================================================
    // Model different message types in a chat or event system.
    // Each message type has different associated data.
    // ========================================================================

    #[derive(Debug)]
    enum ChatMessage {
        Text { from: String, content: String },
        Image { from: String, url: String },
        UserJoined { username: String },
        UserLeft { username: String },
        Typing { username: String },
    }

    #[test]
    fn chat_message_example() {
        let messages = vec![
            ChatMessage::UserJoined {
                username: String::from("alice"),
            },
            ChatMessage::Text {
                from: String::from("alice"),
                content: String::from("Hello everyone!"),
            },
            ChatMessage::Typing {
                username: String::from("bob"),
            },
            ChatMessage::Image {
                from: String::from("bob"),
                url: String::from("https://example.com/photo.jpg"),
            },
            ChatMessage::UserLeft {
                username: String::from("alice"),
            },
        ];

        fn render_message(msg: &ChatMessage) -> String {
            match msg {
                ChatMessage::Text { from, content } => {
                    format!("{}: {}", from, content)
                }
                ChatMessage::Image { from, url } => {
                    format!("{} sent an image: {}", from, url)
                }
                ChatMessage::UserJoined { username } => {
                    format!(">>> {} joined the chat", username)
                }
                ChatMessage::UserLeft { username } => {
                    format!("<<< {} left the chat", username)
                }
                ChatMessage::Typing { username } => {
                    format!("{} is typing...", username)
                }
            }
        }

        for msg in &messages {
            println!("{}", render_message(msg));
        }

        assert_eq!(messages.len(), 5);
    }
}

// ============================================================================
// KEY TAKEAWAYS
// ============================================================================
//
// 1. Enums = "one of many" - a value can be ONE variant at a time
//
// 2. Variants can hold different data:
//    - No data: Loading
//    - Named fields: Success { data: String }
//    - Tuple-style: Some(value)
//
// 3. Option<T> and Result<T, E> are just enums!
//    - Option: Some(T) | None
//    - Result: Ok(T) | Err(E)
//
// 4. match forces you to handle ALL variants (exhaustive checking)
//
// 5. Common patterns:
//    - match for handling all cases
//    - if let for handling one case
//    - unwrap_or for providing defaults
//    - ? operator for propagating errors
//
// ============================================================================
