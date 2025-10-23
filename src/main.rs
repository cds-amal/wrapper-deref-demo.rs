use std::backtrace::Backtrace;
use std::io::{self, Write};
use std::ops::Deref;

/// The inner type - represents the actual data
#[derive(Debug, Clone)]
struct Block {
    name: String,
    value: i32,
}

impl Block {
    fn new(name: &str, value: i32) -> Self {
        println!("  Creating Block: name='{}', value={}", name, value);
        Block {
            name: name.to_string(),
            value,
        }
    }

    fn display(&self) {
        println!("  Block {{ name: '{}', value: {} }}", self.name, self.value);
    }
}

/// The wrapper type - adds metadata while owning a Block
#[derive(Debug, Clone)]
struct OwnedBlock {
    // Public metadata
    pub block_type: String,
    // Private inner block
    block: Block,
}

impl OwnedBlock {
    fn new(block_type: &str, block: Block) -> Self {
        println!("  Creating OwnedBlock wrapper with type '{}'", block_type);
        OwnedBlock {
            block_type: block_type.to_string(),
            block,
        }
    }

    /// Explicit method to get a reference to the inner block
    pub fn inner(&self) -> &Block {
        println!("\n  ✓ Called .inner() method (no Deref involved)");
        &self.block
    }

    /// Consume self and return the inner block
    pub fn into_inner(self) -> Block {
        println!("  Called .into_inner() method");
        self.block
    }
}

/// Implementing Deref allows OwnedBlock to act like a Block in many contexts
impl Deref for OwnedBlock {
    type Target = Block;

    fn deref(&self) -> &Self::Target {
        println!("\n  ✓ Called Deref::deref()!");
        println!("  Stack trace (relevant frames):");
        let bt = Backtrace::capture();
        let bt_str = format!("{}", bt);

        // Filter to show only relevant frames
        for line in bt_str.lines() {
            // sofa king nice
            if line.contains("wrapper_deref_demo::") || line.contains("core::ops::deref::Deref") {
                println!("  {}", line.trim());
            }
        }
        &self.block
    }
}

/// This function expects a &Block, not a &OwnedBlock
fn process_block(block: &Block) {
    println!("  → Inside process_block():");
    print!("    ");
    block.display();
}

fn print_menu() {
    println!("\n╔════════════════════════════════════════════════════╗");
    println!("║         Wrapper/Deref Pattern Demo                ║");
    println!("╚════════════════════════════════════════════════════╝");
    println!("\nChoose a method to invoke:");
    println!("  1) process_block(&*owned_block)     - Uses Deref via &*");
    println!("  2) process_block(owned_block.inner()) - Direct method call");
    println!("  3) owned_block.display()             - Method via Deref coercion");
    println!("  4) Compare memory addresses");
    println!("  q) Quit");
    print!("\nYour choice: ");
    io::stdout().flush().unwrap();
}

fn main() {
    println!("=== Wrapper/Deref Pattern Interactive Demo ===\n");

    // Create the inner block
    println!("Creating Block and wrapping it in OwnedBlock...");
    let inner_block = Block::new("my_block", 42);
    let owned_block = OwnedBlock::new("action", inner_block);
    println!("✓ Setup complete!\n");

    loop {
        print_menu();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let choice = input.trim();

        match choice {
            "1" => {
                println!("\n▶ Executing: process_block(&*owned_block)");
                process_block(&*owned_block);
            }
            "2" => {
                println!("\n▶ Executing: process_block(owned_block.inner())");
                process_block(owned_block.inner());
            }
            "3" => {
                println!("\n▶ Executing: owned_block.display()");
                owned_block.display();
            }
            "4" => {
                println!("\n▶ Comparing memory addresses:");
                let ref_via_deref: &Block = &*owned_block;
                let ref_via_inner: &Block = owned_block.inner();
                println!("  ref_via_deref points to: {:p}", ref_via_deref as *const Block);
                println!("  ref_via_inner points to: {:p}", ref_via_inner as *const Block);
                println!("  Same location? {}", std::ptr::eq(ref_via_deref, ref_via_inner));
            }
            "q" | "Q" => {
                println!("\n✓ Demo complete. Goodbye!");
                break;
            }
            _ => {
                println!("\n✗ Invalid choice. Please try again.");
            }
        }
    }
}
