// ============================================================================
// RUST STRUCTS - TOP 5 REAL-LIFE USES
// ============================================================================
// Run: cargo test m2_structs -- --nocapture
//
// WHAT ARE STRUCTS?
// -----------------
// Structs group related data together into a custom type.
// Like objects in JavaScript, but with explicit types.
//
// WHY USE STRUCTS?
// ----------------
// - Organize related data (user info, config, etc.)
// - Add methods to operate on that data
// - Type safety - compiler catches mistakes
// - Clear, self-documenting code
//
// ============================================================================

//   ┌───────────┬────────────────────────────────────────┐
//   │ Signature │                Meaning                 │
//   ├───────────┼────────────────────────────────────────┤
//   │ self      │ Takes ownership, consumes the instance │
//   ├───────────┼────────────────────────────────────────┤
//   │ &self     │ Borrows, read-only access              │
//   ├───────────┼────────────────────────────────────────┤
//   │ &mut self │ Borrows, can modify                    │
//   └───────────┴────────────────────────────────────────┘

#[cfg(test)]
mod test {

    // ========================================================================
    // USE CASE 1: USER PROFILE
    // ========================================================================
    // The most common use - representing an entity with properties.
    // ========================================================================

    #[derive(Debug, Clone)]
    struct User {
        id: u32,
        username: String,
        email: String,
        is_active: bool,
    }

    // impl block: Add methods to the struct
    impl User {
        // Constructor pattern - create new instance
        fn new(id: u32, username: &str, email: &str) -> Self {
            Self {
                id,
                username: username.to_string(),
                email: email.to_string(),
                is_active: true,
            }
        }

        // Method with &self - read-only access
        fn display_name(&self) -> String {
            format!("@{}", self.username)
        }

        // Method with &mut self - can modify the struct
        fn deactivate(&mut self) {
            self.is_active = false;
        }

        fn update_email(&mut self, new_email: &str) {
            self.email = new_email.to_string();
        }
    }

    #[test]
    fn user_example() {
        // Create user with constructor
        let mut user = User::new(1, "alice", "alice@email.com");

        println!("User: {}", user.display_name());
        println!("Active: {}", user.is_active);

        // Modify the user
        user.update_email("alice.new@email.com");
        user.deactivate();

        println!("New email: {}", user.email);
        println!("Still active: {}", user.is_active);

        assert_eq!(user.display_name(), "@alice");
        assert!(!user.is_active);
    }

    // ========================================================================
    // USE CASE 2: CONFIGURATION / SETTINGS
    // ========================================================================
    // Store app configuration in a typed struct.
    // Better than loose variables or untyped JSON.
    // ========================================================================

    #[derive(Debug, Clone)]
    struct AppConfig {
        api_url: String,
        timeout_seconds: u32,
        max_retries: u8,
        debug_mode: bool,
    }

    impl AppConfig {
        // Default configuration
        fn default() -> Self {
            Self {
                api_url: String::from("https://api.example.com"),
                timeout_seconds: 30,
                max_retries: 3,
                debug_mode: false,
            }
        }

        // Builder pattern - modify and return self
        fn with_debug(mut self, enabled: bool) -> Self {
            self.debug_mode = enabled;
            self
        }

        fn with_timeout(mut self, seconds: u32) -> Self {
            self.timeout_seconds = seconds;
            self
        }
    }

    #[test]
    fn config_example() {
        // Use builder pattern for clean configuration
        let config = AppConfig::default()
            .with_debug(true)
            .with_timeout(60);

        println!("API URL: {}", config.api_url);
        println!("Timeout: {}s", config.timeout_seconds);
        println!("Debug: {}", config.debug_mode);

        assert_eq!(config.timeout_seconds, 60);
        assert!(config.debug_mode);
    }

    // ========================================================================
    // USE CASE 3: API REQUEST / RESPONSE
    // ========================================================================
    // Model data coming from or going to an API.
    // In real apps, you'd use serde for JSON serialization.
    // ========================================================================

    #[derive(Debug)]
    struct CreateOrderRequest {
        product_id: u32,
        quantity: u32,
        customer_email: String,
    }

    #[derive(Debug)]
    struct OrderResponse {
        order_id: String,
        total_price: f64,
        status: String,
    }

    impl CreateOrderRequest {
        fn validate(&self) -> Result<(), String> {
            if self.quantity == 0 {
                return Err(String::from("Quantity must be at least 1"));
            }
            if !self.customer_email.contains('@') {
                return Err(String::from("Invalid email address"));
            }
            Ok(())
        }
    }

    fn process_order(request: &CreateOrderRequest) -> Result<OrderResponse, String> {
        // Validate first
        request.validate()?;

        // Simulate processing
        let price_per_unit = 29.99;
        Ok(OrderResponse {
            order_id: format!("ORD-{}", request.product_id * 1000 + request.quantity),
            total_price: price_per_unit * request.quantity as f64,
            status: String::from("confirmed"),
        })
    }

    #[test]
    fn api_request_example() {
        let request = CreateOrderRequest {
            product_id: 42,
            quantity: 3,
            customer_email: String::from("customer@email.com"),
        };

        match process_order(&request) {
            Ok(response) => {
                println!("Order ID: {}", response.order_id);
                println!("Total: ${:.2}", response.total_price);
                println!("Status: {}", response.status);
            }
            Err(e) => println!("Error: {}", e),
        }

        // Test validation
        let invalid_request = CreateOrderRequest {
            product_id: 1,
            quantity: 0,
            customer_email: String::from("bad-email"),
        };
        assert!(invalid_request.validate().is_err());
    }

    // ========================================================================
    // USE CASE 4: COORDINATES / GEOMETRY
    // ========================================================================
    // Structs are perfect for mathematical/geometric data.
    // Methods can implement calculations.
    // ========================================================================

    #[derive(Debug, Clone, Copy)] // Copy allows pass-by-value for small structs
    struct Point {
        x: f64,
        y: f64,
    }

    impl Point {
        fn new(x: f64, y: f64) -> Self {
            Self { x, y }
        }

        fn origin() -> Self {
            Self { x: 0.0, y: 0.0 }
        }

        fn distance_from(&self, other: &Point) -> f64 {
            let dx = self.x - other.x;
            let dy = self.y - other.y;
            (dx * dx + dy * dy).sqrt()
        }

        fn translate(&mut self, dx: f64, dy: f64) {
            self.x += dx;
            self.y += dy;
        }
    }

    #[derive(Debug)]
    struct Rectangle {
        top_left: Point,
        width: f64,
        height: f64,
    }

    impl Rectangle {
        fn area(&self) -> f64 {
            self.width * self.height
        }

        fn contains(&self, point: &Point) -> bool {
            point.x >= self.top_left.x
                && point.x <= self.top_left.x + self.width
                && point.y >= self.top_left.y
                && point.y <= self.top_left.y + self.height
        }
    }

    #[test]
    fn geometry_example() {
        let mut p1 = Point::new(3.0, 4.0);
        let origin = Point::origin();

        println!("Distance from origin: {:.2}", p1.distance_from(&origin));

        p1.translate(1.0, 1.0);
        println!("After translate: ({}, {})", p1.x, p1.y);

        let rect = Rectangle {
            top_left: Point::new(0.0, 0.0),
            width: 10.0,
            height: 5.0,
        };

        println!("Area: {}", rect.area());
        println!("Contains (5, 2): {}", rect.contains(&Point::new(5.0, 2.0)));
        println!("Contains (15, 2): {}", rect.contains(&Point::new(15.0, 2.0)));

        assert_eq!(rect.area(), 50.0);
    }

    // ========================================================================
    // USE CASE 5: DATABASE ENTITY
    // ========================================================================
    // Model a database record with CRUD operations.
    // In real apps, this would connect to an actual database.
    // ========================================================================

    #[derive(Debug, Clone)]
    struct BlogPost {
        id: Option<u32>, // None until saved to database
        title: String,
        content: String,
        author_id: u32,
        published: bool,
    }

    impl BlogPost {
        // Create a new post (not yet saved)
        fn new(title: &str, content: &str, author_id: u32) -> Self {
            Self {
                id: None,
                title: title.to_string(),
                content: content.to_string(),
                author_id,
                published: false,
            }
        }

        // Simulate saving to database
        fn save(&mut self) -> Result<u32, String> {
            if self.title.is_empty() {
                return Err(String::from("Title cannot be empty"));
            }
            // Simulate auto-generated ID
            let new_id = 12345;
            self.id = Some(new_id);
            Ok(new_id)
        }

        fn publish(&mut self) -> Result<(), String> {
            if self.id.is_none() {
                return Err(String::from("Must save before publishing"));
            }
            self.published = true;
            Ok(())
        }

        fn summary(&self) -> String {
            let preview: String = self.content.chars().take(50).collect();
            format!("{} - {}...", self.title, preview)
        }
    }

    #[test]
    fn database_entity_example() {
        let mut post = BlogPost::new(
            "Learning Rust",
            "Rust is a systems programming language focused on safety...",
            1,
        );

        println!("Before save - ID: {:?}", post.id);

        // Save to "database"
        match post.save() {
            Ok(id) => println!("Saved with ID: {}", id),
            Err(e) => println!("Save failed: {}", e),
        }

        println!("After save - ID: {:?}", post.id);
        println!("Summary: {}", post.summary());

        // Publish
        post.publish().unwrap();
        println!("Published: {}", post.published);

        assert!(post.id.is_some());
        assert!(post.published);
    }
}

// ============================================================================
// KEY TAKEAWAYS
// ============================================================================
//
// 1. struct = group related data with named fields
//
// 2. impl block = add methods to a struct:
//    - fn new() -> Self           // Constructor (no self)
//    - fn method(&self)           // Read-only access
//    - fn method(&mut self)       // Mutable access
//    - fn method(self)            // Takes ownership
//
// 3. #[derive(Debug)] = auto-implement debug printing with {:?}
//
// 4. Common patterns:
//    - Constructor: fn new(...) -> Self
//    - Builder: fn with_x(mut self, x) -> Self
//    - Validation: fn validate(&self) -> Result<(), String>
//
// 5. Structs + enums = powerful data modeling
//    - Struct: "this AND that" (all fields together)
//    - Enum: "this OR that" (one variant at a time)
//
// ============================================================================
