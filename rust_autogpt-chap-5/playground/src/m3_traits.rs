// ============================================================================
// RUST TRAITS - TOP 5 REAL-LIFE USES
// ============================================================================
// Run: cargo test m3_traits -- --nocapture
//
// WHAT ARE TRAITS?
// ----------------
// Traits define shared behavior - like interfaces in TypeScript/Java.
// They're a "contract" that types must fulfill.
//
// WHY USE TRAITS?
// ---------------
// - Define common behavior across different types
// - Write functions that work with "anything that can X"
// - Rust's standard library uses traits everywhere (Debug, Clone, Iterator)
// - Enable polymorphism without inheritance
//
// ============================================================================

#[cfg(test)]
mod test {

    // ========================================================================
    // USE CASE 1: PAYMENT PROCESSOR
    // ========================================================================
    // Different payment methods share a common interface.
    // Each implements payment differently, but all can process().
    // ========================================================================

    trait PaymentProcessor {
        fn process(&self, amount: f64) -> Result<String, String>;
        fn refund(&self, transaction_id: &str) -> Result<(), String>;
    }

    struct CreditCard {
        number: String,
        expiry: String,
    }

    struct PayPal {
        email: String,
    }

    struct Crypto {
        wallet_address: String,
    }

    impl PaymentProcessor for CreditCard {
        fn process(&self, amount: f64) -> Result<String, String> {
            // In reality: call credit card API
            Ok(format!("CC-{}-{:.0}", &self.number[..4], amount * 100.0))
        }

        fn refund(&self, transaction_id: &str) -> Result<(), String> {
            println!("Refunding {} to card {}", transaction_id, self.number);
            Ok(())
        }
    }

    impl PaymentProcessor for PayPal {
        fn process(&self, amount: f64) -> Result<String, String> {
            Ok(format!("PP-{}-{:.0}", &self.email[..3], amount * 100.0))
        }

        fn refund(&self, transaction_id: &str) -> Result<(), String> {
            println!("Refunding {} to PayPal {}", transaction_id, self.email);
            Ok(())
        }
    }

    impl PaymentProcessor for Crypto {
        fn process(&self, amount: f64) -> Result<String, String> {
            Ok(format!("BTC-{:.0}", amount * 100.0))
        }

        fn refund(&self, _transaction_id: &str) -> Result<(), String> {
            Err(String::from("Crypto payments cannot be refunded"))
        }
    }

    // ONE function works with ANY payment type!
    fn checkout<T: PaymentProcessor>(processor: &T, amount: f64) -> Result<String, String> {
        println!("Processing ${:.2}...", amount);
        processor.process(amount)
    }

    #[test]
    fn payment_processor_example() {
        let card = CreditCard {
            number: String::from("4111111111111111"),
            expiry: String::from("12/25"),
        };
        let paypal = PayPal {
            email: String::from("user@email.com"),
        };

        // Same function, different types!
        let tx1 = checkout(&card, 99.99).unwrap();
        let tx2 = checkout(&paypal, 49.99).unwrap();

        println!("Card transaction: {}", tx1);
        println!("PayPal transaction: {}", tx2);

        assert!(tx1.starts_with("CC-"));
        assert!(tx2.starts_with("PP-"));
    }

    // ========================================================================
    // USE CASE 2: SERIALIZATION (like serde)
    // ========================================================================
    // Define how types convert to/from JSON or other formats.
    // ========================================================================

    trait Serialize {
        fn to_json(&self) -> String;
    }

    trait Deserialize {
        fn from_json(json: &str) -> Result<Self, String>
        where
            Self: Sized;
    }

    #[derive(Debug)]
    struct Product {
        id: u32,
        name: String,
        price: f64,
    }

    impl Serialize for Product {
        fn to_json(&self) -> String {
            format!(
                r#"{{"id":{},"name":"{}","price":{}}}"#,
                self.id, self.name, self.price
            )
        }
    }

    impl Deserialize for Product {
        fn from_json(json: &str) -> Result<Self, String> {
            // Simplified parsing (real code would use serde)
            if json.contains("id") && json.contains("name") {
                Ok(Product {
                    id: 1,
                    name: String::from("Parsed Product"),
                    price: 29.99,
                })
            } else {
                Err(String::from("Invalid JSON"))
            }
        }
    }

    #[test]
    fn serialization_example() {
        let product = Product {
            id: 42,
            name: String::from("Widget"),
            price: 19.99,
        };

        let json = product.to_json();
        println!("Serialized: {}", json);

        let parsed = Product::from_json(&json).unwrap();
        println!("Deserialized: {:?}", parsed);

        assert!(json.contains("Widget"));
    }

    // ========================================================================
    // USE CASE 3: DATABASE REPOSITORY PATTERN
    // ========================================================================
    // Abstract database operations behind a trait.
    // Can swap implementations (PostgreSQL, SQLite, mock for testing).
    // ========================================================================

    trait UserRepository {
        fn find_by_id(&self, id: u32) -> Option<String>;
        fn save(&self, name: &str) -> u32;
        fn delete(&self, id: u32) -> bool;
    }

    // Real database implementation
    struct PostgresUserRepo {
        connection_string: String,
    }

    impl UserRepository for PostgresUserRepo {
        fn find_by_id(&self, id: u32) -> Option<String> {
            println!("Querying Postgres: {}", self.connection_string);
            Some(format!("User_{}", id))
        }

        fn save(&self, name: &str) -> u32 {
            println!("Inserting {} into Postgres", name);
            12345 // Return new ID
        }

        fn delete(&self, id: u32) -> bool {
            println!("Deleting user {} from Postgres", id);
            true
        }
    }

    // Mock implementation for testing
    struct MockUserRepo;

    impl UserRepository for MockUserRepo {
        fn find_by_id(&self, id: u32) -> Option<String> {
            Some(format!("MockUser_{}", id))
        }

        fn save(&self, _name: &str) -> u32 {
            99999
        }

        fn delete(&self, _id: u32) -> bool {
            true
        }
    }

    // Service that uses ANY UserRepository
    fn get_user_display_name<T: UserRepository>(repo: &T, id: u32) -> String {
        match repo.find_by_id(id) {
            Some(name) => format!("Welcome, {}!", name),
            None => String::from("User not found"),
        }
    }

    #[test]
    fn repository_example() {
        // In production: use real database
        let prod_repo = PostgresUserRepo {
            connection_string: String::from("postgres://localhost/db"),
        };

        // In tests: use mock
        let test_repo = MockUserRepo;

        // Same function works with both!
        let prod_result = get_user_display_name(&prod_repo, 1);
        let test_result = get_user_display_name(&test_repo, 1);

        println!("Production: {}", prod_result);
        println!("Test: {}", test_result);

        assert!(prod_result.contains("User_1"));
        assert!(test_result.contains("MockUser_1"));
    }

    // ========================================================================
    // USE CASE 4: DEFAULT IMPLEMENTATIONS
    // ========================================================================
    // Traits can provide default behavior that types can override.
    // ========================================================================

    trait Notifier {
        fn recipient(&self) -> &str;

        // Default implementation - types can override if needed
        fn send(&self, message: &str) {
            println!("Sending to {}: {}", self.recipient(), message);
        }

        fn send_urgent(&self, message: &str) {
            println!("🚨 URGENT to {}: {}", self.recipient(), message);
        }
    }

    struct EmailNotifier {
        email: String,
    }

    struct SlackNotifier {
        channel: String,
    }

    impl Notifier for EmailNotifier {
        fn recipient(&self) -> &str {
            &self.email
        }
        // Uses default send() and send_urgent()
    }

    impl Notifier for SlackNotifier {
        fn recipient(&self) -> &str {
            &self.channel
        }

        // Override default behavior
        fn send(&self, message: &str) {
            println!("Slack #{}: {}", self.channel, message);
        }

        fn send_urgent(&self, message: &str) {
            println!("Slack #{} @channel: 🔥 {}", self.channel, message);
        }
    }

    #[test]
    fn default_implementation_example() {
        let email = EmailNotifier {
            email: String::from("admin@company.com"),
        };
        let slack = SlackNotifier {
            channel: String::from("alerts"),
        };

        // Email uses default
        email.send("System update complete");

        // Slack uses custom override
        slack.send("System update complete");
        slack.send_urgent("Server down!");
    }

    // ========================================================================
    // USE CASE 5: STANDARD LIBRARY TRAITS
    // ========================================================================
    // Rust's std traits you'll use constantly: Debug, Clone, PartialEq
    // ========================================================================

    // Manually implement Display for custom formatting
    use std::fmt;

    #[derive(Debug, Clone, PartialEq)]
    struct Money {
        amount: i64,      // Store as cents to avoid float issues
        currency: String,
    }

    impl Money {
        fn new(amount: f64, currency: &str) -> Self {
            Self {
                amount: (amount * 100.0) as i64,
                currency: currency.to_string(),
            }
        }

        fn as_float(&self) -> f64 {
            self.amount as f64 / 100.0
        }
    }

    // Implement Display trait for pretty printing
    impl fmt::Display for Money {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            let symbol = match self.currency.as_str() {
                "USD" => "$",
                "EUR" => "€",
                "GBP" => "£",
                _ => "",
            };
            write!(f, "{}{:.2}", symbol, self.as_float())
        }
    }

    #[test]
    fn std_traits_example() {
        let price1 = Money::new(29.99, "USD");
        let price2 = Money::new(29.99, "USD");
        let price3 = price1.clone(); // Clone trait

        // Debug trait (from derive)
        println!("Debug: {:?}", price1);

        // Display trait (custom implementation)
        println!("Display: {}", price1);

        // PartialEq trait (from derive)
        println!("Equal: {}", price1 == price2);
        println!("Clone equal: {}", price1 == price3);

        assert_eq!(price1, price2);
        assert_eq!(format!("{}", price1), "$29.99");
    }
}

// ============================================================================
// KEY TAKEAWAYS
// ============================================================================
//
// 1. trait = define shared behavior (like an interface)
//    trait Drawable { fn draw(&self); }
//
// 2. impl Trait for Type = make a type fulfill the contract
//    impl Drawable for Circle { fn draw(&self) { ... } }
//
// 3. Trait bounds = "accept any type that has this behavior"
//    fn render<T: Drawable>(item: &T) { item.draw(); }
//
// 4. Default implementations = provide fallback behavior
//    Types can override if needed
//
// 5. Common std traits to know:
//    - Debug: {:?} formatting
//    - Clone: .clone() method
//    - Display: {} formatting (custom)
//    - PartialEq: == comparison
//    - Default: default values
//
// ============================================================================
