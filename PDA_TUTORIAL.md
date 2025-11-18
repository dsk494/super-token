# 🎓 PDA Message Board Tutorial

Learn Solana PDAs by building a message board where each user has a personal message stored in a PDA!

## 📋 What You'll Build

A Solana program where:
- Each user can create ONE personal message (stored in a PDA)
- The PDA is derived from `["message", user_wallet_address]`
- Users can update or delete their message
- Anyone can read any user's message

## 🎯 Learning Goals

By the end, you'll understand:
- ✅ What PDAs are and how they work
- ✅ How to derive PDAs from seeds
- ✅ How to use PDAs in Anchor programs
- ✅ How to interact with PDAs from TypeScript
- ✅ Why PDAs are deterministic and powerful

---

## Part 1: The Rust/Anchor Program 🦀

### Step 1: Create the Program File

Create: `programs/pda-message-board/src/lib.rs`

```rust
use anchor_lang::prelude::*;

// This is your program ID - it gets updated when you build
declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod pda_message_board {
    use super::*;

    // TODO: We'll add our instructions here
}

// TODO: We'll add our account structs here
```

**What's happening?**
- `declare_id!` - Your program's unique address on Solana
- `#[program]` - Marks this as an Anchor program module

---

### Step 2: Define the Message Account Structure

Add this BELOW your `#[program]` module:

```rust
#[account]
#[derive(InitSpace)]
pub struct MessageAccount {
    pub author: Pubkey,        // Who created this message (32 bytes)
    #[max_len(280)]
    pub message: String,       // The actual message (4 + 280 bytes)
    pub timestamp: i64,        // When it was created/updated (8 bytes)
    pub bump: u8,              // The PDA bump seed (1 byte)
}
```

**What's happening?**
- `#[account]` - Marks this as an account that Anchor will serialize/deserialize
- `#[derive(InitSpace)]` - Auto-calculates the space needed for this account
- `bump: u8` - We store the bump seed for efficiency (so we don't have to recalculate it)

**Why store the bump?** Finding the bump takes computation. Storing it means we can reuse it in future instructions.

---

### Step 3: Create Your First Instruction - Create Message

Add this INSIDE your `#[program]` module:

```rust
pub fn create_message(ctx: Context<CreateMessage>, message: String) -> Result<()> {
    let message_account = &mut ctx.accounts.message_account;
    let author = &ctx.accounts.author;
    let clock = Clock::get()?;

    // Validate message isn't too long
    require!(message.len() <= 280, ErrorCode::MessageTooLong);

    // Fill in the PDA account data
    message_account.author = author.key();
    message_account.message = message;
    message_account.timestamp = clock.unix_timestamp;
    message_account.bump = ctx.bumps.message_account; // ⭐ The PDA bump!

    msg!("Message created by: {}", author.key());
    Ok(())
}
```

**What's happening?**
- `ctx: Context<CreateMessage>` - Anchor context with accounts we need
- `ctx.bumps.message_account` - Anchor automatically finds the PDA bump for us!
- `Clock::get()?` - Gets current blockchain time

---

### Step 4: Define the CreateMessage Context

Add this BELOW your MessageAccount struct:

```rust
#[derive(Accounts)]
pub struct CreateMessage<'info> {
    #[account(
        init,                                           // Create new account
        payer = author,                                 // Author pays for it
        space = 8 + MessageAccount::INIT_SPACE,         // Space needed
        seeds = [b"message", author.key().as_ref()],    // 🔑 PDA SEEDS!
        bump                                            // Anchor finds bump automatically
    )]
    pub message_account: Account<'info, MessageAccount>,
    
    #[account(mut)]
    pub author: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}
```

**⭐ THIS IS THE KEY PART FOR PDAs! ⭐**

- `seeds = [b"message", author.key().as_ref()]` - The PDA seeds
  - `b"message"` - A constant string seed (all users share this)
  - `author.key().as_ref()` - The user's public key (makes it unique per user)
  
- `bump` - Anchor will find the bump that makes this address a valid PDA

**How it works:**
1. Anchor takes your seeds: `["message", author_pubkey]`
2. Combines them with the program ID
3. Finds a "bump" value that makes it a valid PDA (off the curve)
4. Creates the account at that PDA address

**Result:** Each user gets a unique message account at a predictable address!

---

### Step 5: Add Update Message Instruction

Add this in your `#[program]` module:

```rust
pub fn update_message(ctx: Context<UpdateMessage>, new_message: String) -> Result<()> {
    let message_account = &mut ctx.accounts.message_account;
    let clock = Clock::get()?;

    require!(new_message.len() <= 280, ErrorCode::MessageTooLong);

    message_account.message = new_message;
    message_account.timestamp = clock.unix_timestamp;

    msg!("Message updated!");
    Ok(())
}
```

And the context:

```rust
#[derive(Accounts)]
pub struct UpdateMessage<'info> {
    #[account(
        mut,
        seeds = [b"message", author.key().as_ref()],    // Same seeds!
        bump = message_account.bump,                     // Use stored bump
        has_one = author                                 // Must be original author
    )]
    pub message_account: Account<'info, MessageAccount>,
    
    pub author: Signer<'info>,
}
```

**What's new?**
- `has_one = author` - Security check: the `message_account.author` must match the `author` signer
- `bump = message_account.bump` - We use the bump we stored earlier (efficient!)

---

### Step 6: Add Delete Message Instruction

```rust
pub fn delete_message(_ctx: Context<DeleteMessage>) -> Result<()> {
    msg!("Message deleted!");
    Ok(())
}
```

And the context:

```rust
#[derive(Accounts)]
pub struct DeleteMessage<'info> {
    #[account(
        mut,
        seeds = [b"message", author.key().as_ref()],
        bump = message_account.bump,
        has_one = author,
        close = author    // Close account and return rent to author
    )]
    pub message_account: Account<'info, MessageAccount>,
    
    #[account(mut)]
    pub author: Signer<'info>,
}
```

**What's new?**
- `close = author` - Closes the PDA account and sends the rent (SOL) back to the author

---

### Step 7: Add Error Handling

Add this at the bottom of your file:

```rust
#[error_code]
pub enum ErrorCode {
    #[msg("Message is too long! Maximum 280 characters.")]
    MessageTooLong,
}
```

---

### ✅ Your Complete Program Structure

Your `lib.rs` should now have:
1. ✅ `declare_id!`
2. ✅ `#[program]` module with 3 instructions
3. ✅ `MessageAccount` struct
4. ✅ 3 Context structs (CreateMessage, UpdateMessage, DeleteMessage)
5. ✅ Error enum

---

## Part 2: The TypeScript Client 💻

### Step 8: Create the Client File

Create: `client/demo.ts`

Start with imports:

```typescript
import { Connection, Keypair, PublicKey, SystemProgram } from '@solana/web3.js';
import { Program, AnchorProvider, web3, BN } from '@coral-xyz/anchor';
import * as fs from 'fs';

// Program ID (same as in your Rust code)
const PROGRAM_ID = new PublicKey("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");
```

---

### Step 9: Load Your Wallet

```typescript
async function main() {
    // Load your keypair
    const keypairData = JSON.parse(
        fs.readFileSync('./keyGcZ7ZQqM6wemegSW2BCfe4Z1uYGw6dQW5JDDao3C.json', 'utf-8')
    );
    const wallet = Keypair.fromSecretKey(new Uint8Array(keypairData));
    
    console.log("Your wallet:", wallet.publicKey.toBase58());
    
    // Connect to devnet
    const connection = new Connection("https://api.devnet.solana.com", "confirmed");
    
    // TODO: Next steps...
}

main().catch(console.error);
```

---

### Step 10: Derive the PDA (The Magic Part! ✨)

Add this in your `main()` function:

```typescript
// 🔑 DERIVE THE PDA - This is the key concept!
const [messagePDA, bump] = PublicKey.findProgramAddressSync(
    [
        Buffer.from("message"),      // Same seed as Rust: b"message"
        wallet.publicKey.toBuffer()  // Same seed as Rust: author.key()
    ],
    PROGRAM_ID
);

console.log("\n📍 PDA Information:");
console.log("PDA Address:", messagePDA.toBase58());
console.log("Bump:", bump);
console.log("\n💡 This PDA is derived from:");
console.log("  - Seed 1: 'message'");
console.log("  - Seed 2: Your wallet address");
console.log("  - Program ID:", PROGRAM_ID.toBase58());
console.log("\n✨ Anyone can calculate this same address using those inputs!");
```

**⭐ KEY CONCEPT:**
- `PublicKey.findProgramAddressSync()` does the EXACT same derivation as Anchor
- Same seeds + same program ID = same PDA every time
- This is deterministic - you always know where to find the account!

---

### Step 11: Create a Message

You'll need to build your program first to get the IDL. For now, let's show the manual approach:

```typescript
// Check if the account exists
const accountInfo = await connection.getAccountInfo(messagePDA);

if (accountInfo === null) {
    console.log("\n📝 Creating your message...");
    
    // You would call your program's create_message instruction here
    // For now, this is a placeholder - we'll use anchor deploy & anchor run later
    
    console.log("Message PDA will be at:", messagePDA.toBase58());
} else {
    console.log("\n✅ Message account already exists!");
    console.log("Account data size:", accountInfo.data.length, "bytes");
}
```

---

### Step 12: Understanding the Flow

Add this educational section to your code:

```typescript
console.log("\n🎓 PDA Learning Summary:");
console.log("════════════════════════════════════════════════════════");
console.log("\n1️⃣ DETERMINISTIC:");
console.log("   Your message PDA: " + messagePDA.toBase58());
console.log("   Anyone can calculate this from: ['message', your_wallet_pubkey]");

console.log("\n2️⃣ NO PRIVATE KEY:");
console.log("   This PDA has no private key - only your program can control it");

console.log("\n3️⃣ UNIQUE PER USER:");
console.log("   Your wallet: " + wallet.publicKey.toBase58().slice(0, 8) + "...");
console.log("   Your message PDA: " + messagePDA.toBase58().slice(0, 8) + "...");
console.log("   Different wallet = different PDA!");

console.log("\n4️⃣ PROGRAM CONTROLLED:");
console.log("   Only program " + PROGRAM_ID.toBase58().slice(0, 8) + "... can:");
console.log("   - Create this account");
console.log("   - Modify this account");  
console.log("   - Delete this account");

console.log("\n════════════════════════════════════════════════════════");
```

---

## Part 3: Building & Testing 🛠️

### Step 13: Build Your Program

First, make sure you have Anchor installed:

```bash
# Check if Anchor is installed
anchor --version

# If not installed:
cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
avm install latest
avm use latest
```

Then build:

```bash
# Build the program
anchor build

# This will:
# 1. Compile your Rust code to BPF bytecode
# 2. Generate an IDL (Interface Definition Language) file
# 3. Update the program ID if needed
```

---

### Step 14: Get Your Program ID

After building, your program ID is generated. Update it:

```bash
# Show the program address
anchor keys list

# Copy that address and update it in:
# 1. lib.rs - in declare_id!()
# 2. Anchor.toml - in [programs.devnet]
# 3. client/demo.ts - in PROGRAM_ID
```

Then rebuild:
```bash
anchor build
```

---

### Step 15: Deploy to Devnet

```bash
# Make sure you have SOL on devnet
solana airdrop 2 --url devnet

# Deploy the program
anchor deploy --provider.cluster devnet
```

---

### Step 16: Run Your Client

```bash
# Install dependencies
npm install

# Run the demo
npm test
```

---

## 🎯 Challenge Exercises

Once you have it working, try these to deepen your understanding:

### Challenge 1: Multiple PDAs per User
Modify the program so each user can have multiple messages by adding a message_id to the seeds:
```rust
seeds = [b"message", author.key().as_ref(), &[message_id]]
```

### Challenge 2: Global Message Counter
Add a global PDA that counts total messages:
```rust
seeds = [b"message_counter"]  // No user-specific seed!
```

### Challenge 3: Read Other Users' Messages
In your TypeScript client, derive and read another user's message PDA:
```typescript
const [otherUserPDA] = PublicKey.findProgramAddressSync(
    [Buffer.from("message"), otherUserWallet.toBuffer()],
    PROGRAM_ID
);
```

### Challenge 4: Add Reactions
Create a reaction PDA derived from both the message and the reactor:
```rust
seeds = [b"reaction", message_pda.as_ref(), reactor.key().as_ref()]
```

---

## 🔑 Key Takeaways

1. **PDAs are deterministic**: Same seeds + program ID = same address, always
   
2. **PDAs have no private key**: Only the program can control them

3. **Seeds create uniqueness**: 
   - Global state: `[b"config"]`
   - Per-user state: `[b"user", user_pubkey]`
   - Per-item state: `[b"item", item_id]`

4. **The bump is important**: Store it to avoid recalculating

5. **Security comes from seeds**: Use `has_one` constraints to ensure the right user is acting

---

## 🐛 Common Errors & Solutions

### "Account not found"
- Make sure you derived the PDA with the correct seeds
- Check that the account was actually created

### "Bump seed not found"
- The seeds don't produce a valid PDA
- Check your seeds match between Rust and TypeScript

### "A seeds constraint was violated"
- The PDA derivation doesn't match
- Ensure seeds are in the same order in Rust and TypeScript

### "already in use"
- You're trying to `init` an account that already exists
- Check if the account exists first, or use `update` instead

---

## 🚀 What's Next?

Now that you understand PDAs, you can:
- Build token vaults (escrow programs)
- Create NFT metadata (like Metaplex does)
- Build decentralized exchanges
- Create gaming state management
- Build social media apps (like this message board!)

The key is understanding that PDAs let your program:
1. Own and control accounts
2. Store data at predictable addresses
3. Create secure, deterministic account structures

**Happy coding! 🎉**

---

## 📚 Quick Reference

### Rust Side (Anchor)
```rust
// Define PDA in context
#[account(
    init,
    seeds = [b"seed1", user.key().as_ref()],
    bump,
    payer = user,
    space = 8 + MyAccount::INIT_SPACE
)]
pub my_pda: Account<'info, MyAccount>,

// Store the bump
my_pda.bump = ctx.bumps.my_pda;

// Use stored bump later
#[account(
    mut,
    seeds = [b"seed1", user.key().as_ref()],
    bump = my_pda.bump
)]
```

### TypeScript Side
```typescript
// Derive PDA
const [pda, bump] = PublicKey.findProgramAddressSync(
    [
        Buffer.from("seed1"),
        userPublicKey.toBuffer()
    ],
    programId
);

// Use in transaction
await program.methods
    .myInstruction()
    .accounts({
        myPda: pda,
        user: userPublicKey,
        // ...
    })
    .rpc();
```

---

**Now go code it yourself! Start with Step 1 and work your way through. I'm here if you get stuck! 🚀**

