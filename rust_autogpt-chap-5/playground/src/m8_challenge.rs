#![allow(dead_code)]
// ============================================================================
// M8: BUILD CHALLENGE - SIMPLE BANK ACCOUNT SYSTEM
// ============================================================================
// Run: cargo test m8_challenge -- --nocapture
//
// YOUR MISSION: Build a simple bank account system!
//
// Use what you learned in m1-m6:
//   - Enums for account types and transaction types
//   - Structs for Account and Bank
//   - Traits for displaying account info
//   - Pattern matching for handling transactions
//   - Lifetimes for references
//
// Follow the steps below. Replace the TODO comments with your code.
// Run tests after each step to check your progress!
// ============================================================================

// ============================================================================
// STEP 1: CREATE ENUMS
// ============================================================================
// Create two enums:
//
// 1. AccountType with variants:
//    - Checking
//    - Savings
//    - Business
//
// 2. TransactionType with variants:
//    - Deposit { amount: f64 }
//    - Withdraw { amount: f64 }
//    - Transfer { amount: f64, to_account: u32 }
//
// Don't forget #[derive(Debug, Clone, PartialEq)]
// ============================================================================

// TODO: Complete the AccountType enum
#[derive(Debug, Clone, PartialEq)]
enum AccountType {
    Checking,
    // Add more variants: Savings, Business
}

// TODO: Complete the TransactionType enum
#[derive(Debug, Clone)]
enum TransactionType {
    Deposit { amount: f64 },
    // Add more: Withdraw { amount: f64 }, Transfer { amount: f64, to_account: u32 }
}

// ============================================================================
// STEP 2: CREATE ACCOUNT STRUCT
// ============================================================================
// Create an Account struct with:
//   - id: u32
//   - owner: String
//   - account_type: AccountType
//   - balance: f64
//
// Add an impl block with:
//   - new(id, owner, account_type) -> Self  (start with balance 0.0)
//   - deposit(&mut self, amount: f64) -> Result<f64, String>
//   - withdraw(&mut self, amount: f64) -> Result<f64, String>
//     (return Err if insufficient funds)
// ============================================================================

// TODO: Complete the Account struct fields
#[derive(Debug, Clone)]
struct Account {
    id: u32,
    owner: String,
    account_type: AccountType,
    balance: f64,
}

impl Account {
    // TODO: Implement new()
    fn new(_id: u32, _owner: &str, _account_type: AccountType) -> Self {
        // Your code here - replace the todo!() with actual code
        todo!("Implement new()")
    }

    // TODO: Implement deposit() - returns new balance or error
    fn deposit(&mut self, _amount: f64) -> Result<f64, String> {
        // Your code here
        // Hint: Check if amount > 0
        todo!("Implement deposit()")
    }

    // TODO: Implement withdraw() - returns new balance or error
    fn withdraw(&mut self, _amount: f64) -> Result<f64, String> {
        // Your code here
        // Hint: Check if balance >= amount
        todo!("Implement withdraw()")
    }
}

// ============================================================================
// STEP 3: CREATE A TRAIT
// ============================================================================
// Create a trait called Summary with:
//   - fn summary(&self) -> String
//
// Implement it for Account. The summary should return something like:
//   "Account #1 (Checking) - Owner: Alice - Balance: $100.00"
//
// Use pattern matching on account_type to get the type name!
// ============================================================================

// TODO: Define Summary trait (this one is done for you)
trait Summary {
    fn summary(&self) -> String;
}

// TODO: Implement Summary for Account
impl Summary for Account {
    fn summary(&self) -> String {
        // Your code here
        // Hint: Use match on self.account_type
        todo!("Implement summary()")
    }
}

// ============================================================================
// STEP 4: CREATE BANK STRUCT
// ============================================================================
// Create a Bank struct with:
//   - name: String
//   - accounts: Vec<Account>
//   - next_id: u32
//
// Add methods:
//   - new(name) -> Self
//   - create_account(&mut self, owner, account_type) -> u32 (returns account id)
//   - find_account(&self, id) -> Option<&Account>
//   - find_account_mut(&mut self, id) -> Option<&mut Account>
//   - process_transaction(&mut self, account_id, transaction) -> Result<String, String>
// ============================================================================

// TODO: The Bank struct is provided for you
struct Bank {
    name: String,
    accounts: Vec<Account>,
    next_id: u32,
}

impl Bank {
    fn new(_name: &str) -> Self {
        // Your code here
        todo!("Implement new()")
    }

    fn create_account(&mut self, _owner: &str, _account_type: AccountType) -> u32 {
        // Your code here
        // Hint: Create account, push to vec, increment next_id, return id
        todo!("Implement create_account()")
    }

    // LIFETIME: This returns a reference - the compiler will infer the lifetime
    fn find_account(&self, _id: u32) -> Option<&Account> {
        // Your code here
        // Hint: self.accounts.iter().find(|a| a.id == id)
        todo!("Implement find_account()")
    }

    fn find_account_mut(&mut self, _id: u32) -> Option<&mut Account> {
        // Your code here
        todo!("Implement find_account_mut()")
    }

    // PATTERN MATCHING: Handle different transaction types
    fn process_transaction(
        &mut self,
        _account_id: u32,
        _transaction: TransactionType,
    ) -> Result<String, String> {
        // Your code here
        //
        // Step 1: Find the account (handle None case)
        // Step 2: Match on transaction type:
        //   - Deposit: call account.deposit()
        //   - Withdraw: call account.withdraw()
        //   - Transfer: for now, just return Ok("Transfer not implemented")
        //
        // Return success message or error
        todo!("Implement process_transaction()")
    }
}

// ============================================================================
// STEP 5: POLYMORPHIC FUNCTION
// ============================================================================
// Create a generic function:
//   fn print_summary<T: Summary>(item: &T)
//
// It should print the summary of any type that implements Summary
// ============================================================================

// TODO: Create print_summary function
fn print_summary<T: Summary>(_item: &T) {
    // Your code here - print the summary
    todo!("Implement print_summary()")
}

// ============================================================================
// TESTS - Uncomment these as you implement each step!
// ============================================================================

#[cfg(test)]
mod test {
    #[allow(unused_imports)]
    use super::*;

    // Uncomment each test as you complete the steps!

    /*
    #[test]
    fn test_step1_enums() {
        let checking = AccountType::Checking;
        let savings = AccountType::Savings;

        assert_ne!(checking, savings);

        let deposit = TransactionType::Deposit { amount: 100.0 };
        println!("Transaction: {:?}", deposit);
    }
    */

    /*
    #[test]
    fn test_step2_account() {
        let mut account = Account::new(1, "Alice", AccountType::Checking);

        assert_eq!(account.balance, 0.0);

        // Test deposit
        let result = account.deposit(100.0);
        assert!(result.is_ok());
        assert_eq!(account.balance, 100.0);

        // Test withdraw
        let result = account.withdraw(30.0);
        assert!(result.is_ok());
        assert_eq!(account.balance, 70.0);

        // Test insufficient funds
        let result = account.withdraw(1000.0);
        assert!(result.is_err());
    }
    */

    /*
    #[test]
    fn test_step3_trait() {
        let account = Account::new(1, "Alice", AccountType::Savings);
        let summary = account.summary();

        println!("{}", summary);
        assert!(summary.contains("Alice"));
        assert!(summary.contains("Savings"));
    }
    */

    /*
    #[test]
    fn test_step4_bank() {
        let mut bank = Bank::new("Rust National Bank");

        // Create accounts
        let alice_id = bank.create_account("Alice", AccountType::Checking);
        let bob_id = bank.create_account("Bob", AccountType::Savings);

        assert_eq!(alice_id, 1);
        assert_eq!(bob_id, 2);

        // Process transactions
        let result = bank.process_transaction(
            alice_id,
            TransactionType::Deposit { amount: 500.0 }
        );
        assert!(result.is_ok());
        println!("{}", result.unwrap());

        let result = bank.process_transaction(
            alice_id,
            TransactionType::Withdraw { amount: 100.0 }
        );
        assert!(result.is_ok());

        // Check balance
        let alice = bank.find_account(alice_id).unwrap();
        assert_eq!(alice.balance, 400.0);
    }
    */

    /*
    #[test]
    fn test_step5_polymorphism() {
        let account = Account::new(1, "Alice", AccountType::Checking);
        print_summary(&account);  // Should print the summary
    }
    */

    /*
    #[test]
    fn full_demo() {
        println!("\n🏦 BANK SYSTEM DEMO\n");
        println!("==========================================\n");

        let mut bank = Bank::new("Rust National Bank");

        // Create accounts
        let alice = bank.create_account("Alice", AccountType::Checking);
        let bob = bank.create_account("Bob", AccountType::Savings);
        let corp = bank.create_account("TechCorp", AccountType::Business);

        // Deposit money
        bank.process_transaction(alice, TransactionType::Deposit { amount: 1000.0 }).unwrap();
        bank.process_transaction(bob, TransactionType::Deposit { amount: 5000.0 }).unwrap();
        bank.process_transaction(corp, TransactionType::Deposit { amount: 50000.0 }).unwrap();

        // Show all accounts
        println!("📋 All Accounts:");
        for account in &bank.accounts {
            print_summary(account);
        }

        // Make some transactions
        println!("\n💳 Processing transactions...\n");

        match bank.process_transaction(alice, TransactionType::Withdraw { amount: 200.0 }) {
            Ok(msg) => println!("✓ {}", msg),
            Err(e) => println!("✗ {}", e),
        }

        match bank.process_transaction(bob, TransactionType::Withdraw { amount: 10000.0 }) {
            Ok(msg) => println!("✓ {}", msg),
            Err(e) => println!("✗ {}", e),
        }

        // Final balances
        println!("\n📋 Final Balances:");
        for account in &bank.accounts {
            print_summary(account);
        }

        println!("\n==========================================\n");
    }
    */
}

// ============================================================================
// HINTS (Only look if you're stuck!)
// ============================================================================
//
// STEP 1 HINT:
// enum AccountType {
//     Checking,
//     Savings,
//     Business,
// }
//
// STEP 2 HINT:
// fn deposit(&mut self, amount: f64) -> Result<f64, String> {
//     if amount <= 0.0 {
//         return Err(String::from("Amount must be positive"));
//     }
//     self.balance += amount;
//     Ok(self.balance)
// }
//
// STEP 3 HINT:
// fn summary(&self) -> String {
//     let type_name = match self.account_type {
//         AccountType::Checking => "Checking",
//         AccountType::Savings => "Savings",
//         AccountType::Business => "Business",
//     };
//     format!("Account #{} ({}) - Owner: {} - Balance: ${:.2}",
//             self.id, type_name, self.owner, self.balance)
// }
//
// STEP 4 HINT (process_transaction):
// fn process_transaction(&mut self, account_id: u32, transaction: TransactionType) -> Result<String, String> {
//     let account = self.find_account_mut(account_id)
//         .ok_or(format!("Account {} not found", account_id))?;
//
//     match transaction {
//         TransactionType::Deposit { amount } => {
//             account.deposit(amount)?;
//             Ok(format!("Deposited ${:.2}", amount))
//         }
//         TransactionType::Withdraw { amount } => {
//             account.withdraw(amount)?;
//             Ok(format!("Withdrew ${:.2}", amount))
//         }
//         TransactionType::Transfer { .. } => {
//             Ok(String::from("Transfer not implemented"))
//         }
//     }
// }
//
// ============================================================================
// BONUS CHALLENGES (After you complete the basics)
// ============================================================================
//
// 1. Implement the Transfer transaction type
//    - Find both accounts
//    - Withdraw from source, deposit to destination
//
// 2. Add transaction history
//    - Add a Vec<TransactionType> to Account
//    - Record each transaction
//
// 3. Add interest calculation for Savings accounts
//    - Add a method: apply_interest(&mut self, rate: f64)
//
// 4. Create a BankStatement trait
//    - Generate a formatted statement with all transactions
//
// ============================================================================
