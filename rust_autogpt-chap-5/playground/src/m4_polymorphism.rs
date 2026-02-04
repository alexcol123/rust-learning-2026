// ============================================================================
// RUST POLYMORPHISM - TOP 5 REAL-LIFE USES
// ============================================================================
// Run: cargo test m4_polymorphism -- --nocapture
//
// WHAT IS POLYMORPHISM?
// ---------------------
// "Many forms" - ONE function that works with DIFFERENT types.
// In Rust, this is achieved through traits + generics.
//
// WHY USE POLYMORPHISM?
// ---------------------
// - Write code once, use with many types
// - Add new types without changing existing code
// - Cleaner, more maintainable code
// - No copy-paste for similar functions
//
// ============================================================================

#[cfg(test)]
mod test {

    // ========================================================================
    // USE CASE 1: STORAGE BACKENDS
    // ========================================================================
    // Save data to different backends (local, S3, database).
    // ONE save function works with ANY storage type.
    // ========================================================================

    trait Storage {
        fn save(&self, key: &str, data: &str) -> Result<(), String>;
        fn load(&self, key: &str) -> Result<String, String>;
    }

    struct LocalStorage {
        base_path: String,
    }

    struct S3Storage {
        bucket: String,
        region: String,
    }

    struct RedisStorage {
        host: String,
    }

    impl Storage for LocalStorage {
        fn save(&self, key: &str, data: &str) -> Result<(), String> {
            println!("Saving to {}/{}: {} bytes", self.base_path, key, data.len());
            Ok(())
        }

        fn load(&self, key: &str) -> Result<String, String> {
            Ok(format!("Data from {}/{}", self.base_path, key))
        }
    }

    impl Storage for S3Storage {
        fn save(&self, key: &str, data: &str) -> Result<(), String> {
            println!(
                "Uploading to s3://{}/{} ({}): {} bytes",
                self.bucket,
                key,
                self.region,
                data.len()
            );
            Ok(())
        }

        fn load(&self, key: &str) -> Result<String, String> {
            Ok(format!("Data from s3://{}/{}", self.bucket, key))
        }
    }

    impl Storage for RedisStorage {
        fn save(&self, key: &str, data: &str) -> Result<(), String> {
            println!("SET {} on Redis {}: {} bytes", key, self.host, data.len());
            Ok(())
        }

        fn load(&self, key: &str) -> Result<String, String> {
            Ok(format!("GET {} from Redis", key))
        }
    }

    // ONE function works with ANY storage backend
    fn backup_user_data<T: Storage>(storage: &T, user_id: u32, data: &str) -> Result<(), String> {
        let key = format!("users/{}/backup.json", user_id);
        storage.save(&key, data)
    }

    #[test]
    fn storage_example() {
        let local = LocalStorage {
            base_path: String::from("/var/data"),
        };
        let s3 = S3Storage {
            bucket: String::from("my-bucket"),
            region: String::from("us-east-1"),
        };
        let redis = RedisStorage {
            host: String::from("localhost:6379"),
        };

        let user_data = r#"{"name": "alice", "email": "alice@example.com"}"#;

        // Same function, three different backends!
        backup_user_data(&local, 1, user_data).unwrap();
        backup_user_data(&s3, 2, user_data).unwrap();
        backup_user_data(&redis, 3, user_data).unwrap();
    }

    // ========================================================================
    // USE CASE 2: NOTIFICATION SYSTEM
    // ========================================================================
    // Send alerts through different channels.
    // Add new channels without modifying existing code.
    // ========================================================================

    trait Notifier {
        fn notify(&self, message: &str) -> bool;
        fn name(&self) -> &str;
    }

    struct EmailNotifier {
        recipient: String,
    }
    struct SmsNotifier {
        phone: String,
    }
    struct PushNotifier {
        device_token: String,
    }

    impl Notifier for EmailNotifier {
        fn notify(&self, message: &str) -> bool {
            println!("📧 Email to {}: {}", self.recipient, message);
            true
        }
        fn name(&self) -> &str {
            "Email"
        }
    }

    impl Notifier for SmsNotifier {
        fn notify(&self, message: &str) -> bool {
            println!("📱 SMS to {}: {}", self.phone, message);
            true
        }
        fn name(&self) -> &str {
            "SMS"
        }
    }

    impl Notifier for PushNotifier {
        fn notify(&self, message: &str) -> bool {
            println!("🔔 Push to {}: {}", self.device_token, message);
            true
        }
        fn name(&self) -> &str {
            "Push"
        }
    }

    // Send alert through ANY notifier
    fn send_alert<T: Notifier>(notifier: &T, message: &str) {
        println!("Sending via {}...", notifier.name());
        if notifier.notify(message) {
            println!("✓ Sent successfully\n");
        } else {
            println!("✗ Failed to send\n");
        }
    }

    #[test]
    fn notification_example() {
        let email = EmailNotifier {
            recipient: String::from("admin@company.com"),
        };
        let sms = SmsNotifier {
            phone: String::from("+1234567890"),
        };
        let push = PushNotifier {
            device_token: String::from("abc123"),
        };

        let alert = "Server CPU at 95%!";

        // Same function, different channels
        send_alert(&email, alert);
        send_alert(&sms, alert);
        send_alert(&push, alert);
    }

    // ========================================================================
    // USE CASE 3: DATA EXPORTERS
    // ========================================================================
    // Export data to different formats (CSV, JSON, XML).
    // ========================================================================

    trait Exporter {
        fn export(&self, data: &[(&str, &str)]) -> String;
        fn extension(&self) -> &str;
    }

    struct CsvExporter;
    struct JsonExporter;
    struct XmlExporter;

    impl Exporter for CsvExporter {
        fn export(&self, data: &[(&str, &str)]) -> String {
            let headers: Vec<&str> = data.iter().map(|(k, _)| *k).collect();
            let values: Vec<&str> = data.iter().map(|(_, v)| *v).collect();
            format!("{}\n{}", headers.join(","), values.join(","))
        }
        fn extension(&self) -> &str {
            "csv"
        }
    }

    impl Exporter for JsonExporter {
        fn export(&self, data: &[(&str, &str)]) -> String {
            let pairs: Vec<String> = data
                .iter()
                .map(|(k, v)| format!(r#""{}": "{}""#, k, v))
                .collect();
            format!("{{{}}}", pairs.join(", "))
        }
        fn extension(&self) -> &str {
            "json"
        }
    }

    impl Exporter for XmlExporter {
        fn export(&self, data: &[(&str, &str)]) -> String {
            let items: Vec<String> = data
                .iter()
                .map(|(k, v)| format!("<{}>{}</{}>", k, v, k))
                .collect();
            format!("<record>{}</record>", items.join(""))
        }
        fn extension(&self) -> &str {
            "xml"
        }
    }

    fn download_report<T: Exporter>(exporter: &T, data: &[(&str, &str)]) {
        let content = exporter.export(data);
        println!("--- report.{} ---", exporter.extension());
        println!("{}", content);
        println!();
    }

    #[test]
    fn exporter_example() {
        let data = vec![("name", "Alice"), ("role", "Admin"), ("active", "true")];

        download_report(&CsvExporter, &data);
        download_report(&JsonExporter, &data);
        download_report(&XmlExporter, &data);
    }

    // ========================================================================
    // USE CASE 4: MULTIPLE TRAIT BOUNDS
    // ========================================================================
    // Require types to implement MULTIPLE traits.
    // ========================================================================

    trait Printable {
        fn print(&self);
    }

    trait Saveable {
        fn save(&self) -> String;
    }

    #[derive(Debug)]
    struct Document {
        title: String,
        content: String,
    }

    impl Printable for Document {
        fn print(&self) {
            println!("=== {} ===", self.title);
            println!("{}", self.content);
        }
    }

    impl Saveable for Document {
        fn save(&self) -> String {
            format!("Saved: {}", self.title)
        }
    }

    // Require BOTH traits: T must be Printable AND Saveable
    fn print_and_save<T: Printable + Saveable>(item: &T) {
        item.print();
        println!("{}", item.save());
    }

    // Alternative syntax with "where" clause (cleaner for many bounds)
    fn process_document<T>(item: &T)
    where
        T: Printable + Saveable,
    {
        item.print();
        println!("{}", item.save());
    }

    #[test]
    fn multiple_traits_example() {
        let doc = Document {
            title: String::from("Quarterly Report"),
            content: String::from("Revenue increased by 25%..."),
        };

        print_and_save(&doc);
        println!();
        process_document(&doc);
    }

    // ========================================================================
    // USE CASE 5: DYNAMIC DISPATCH (dyn Trait)
    // ========================================================================
    // Store different types in a collection using trait objects.
    // Used when you don't know types at compile time.
    // ========================================================================

    trait Drawable {
        fn draw(&self);
        fn area(&self) -> f64;
    }

    struct Circle {
        radius: f64,
    }
    struct Rectangle {
        width: f64,
        height: f64,
    }
    struct Triangle {
        base: f64,
        height: f64,
    }

    impl Drawable for Circle {
        fn draw(&self) {
            println!("Drawing circle with radius {}", self.radius);
        }
        fn area(&self) -> f64 {
            3.14159 * self.radius * self.radius
        }
    }

    impl Drawable for Rectangle {
        fn draw(&self) {
            println!("Drawing {}x{} rectangle", self.width, self.height);
        }
        fn area(&self) -> f64 {
            self.width * self.height
        }
    }

    impl Drawable for Triangle {
        fn draw(&self) {
            println!("Drawing triangle (base={}, height={})", self.base, self.height);
        }
        fn area(&self) -> f64 {
            0.5 * self.base * self.height
        }
    }

    #[test]
    fn dynamic_dispatch_example() {
        // Box<dyn Trait> = store any type that implements Drawable
        let shapes: Vec<Box<dyn Drawable>> = vec![
            Box::new(Circle { radius: 5.0 }),
            Box::new(Rectangle {
                width: 10.0,
                height: 4.0,
            }),
            Box::new(Triangle {
                base: 6.0,
                height: 3.0,
            }),
        ];

        let mut total_area = 0.0;

        for shape in &shapes {
            shape.draw();
            let area = shape.area();
            println!("Area: {:.2}\n", area);
            total_area += area;
        }

        println!("Total area: {:.2}", total_area);
    }
}

// ============================================================================
// KEY TAKEAWAYS
// ============================================================================
//
// 1. Polymorphism = one function, many types
//    fn process<T: Trait>(item: &T) works with ANY type implementing Trait
//
// 2. Static dispatch (generics) = resolved at compile time, faster
//    fn render<T: Drawable>(item: &T)
//
// 3. Dynamic dispatch (dyn) = resolved at runtime, more flexible
//    fn render(item: &dyn Drawable) or Vec<Box<dyn Drawable>>
//
// 4. Multiple bounds = require multiple traits
//    fn process<T: TraitA + TraitB>(item: &T)
//    or: where T: TraitA + TraitB
//
// 5. When to use which:
//    - Generics (static): Know types at compile time, want speed
//    - dyn Trait (dynamic): Need heterogeneous collections, runtime flexibility
//
// ============================================================================
// STATIC VS DYNAMIC DISPATCH
// ============================================================================
//
// STATIC (generics):
//   fn notify<T: Notifier>(n: &T)
//   - Compiler generates code for each type used
//   - Zero runtime cost
//   - Larger binary (more generated code)
//
// DYNAMIC (dyn):
//   fn notify(n: &dyn Notifier) or Vec<Box<dyn Notifier>>
//   - Uses vtable lookup at runtime
//   - Small runtime cost
//   - Smaller binary
//   - Can store mixed types in collections
//
// ============================================================================
